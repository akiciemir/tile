#![windows_subsystem = "windows"]

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::SystemTime;

use tile::config::{self, Config, ConfigError};
use tile::i18n::{self, Text};
use tile::keys::{self, Action};
use tile::manager::{Cmd, Event, Manager, Monitor};
use tile::tray::Tray;
use tile::win::events::WinEvents;
use tile::win::keyboard_hook::{self, KeyboardHook};
use tile::win::queue::{self, Raw, TrayCmd, WM_APP_WAKE};
use tile::win::style::Styler;
use tile::win::{self, monitors, windows};
use tile::{instance, log};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_DESTROY,
    EVENT_OBJECT_HIDE, EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_SHOW,
    EVENT_OBJECT_UNCLOAKED, EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND,
    EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MOVESIZEEND, GetCursorPos, GetForegroundWindow,
    GetMessageW, KillTimer, MB_ICONWARNING, MB_SETFOREGROUND, MB_TOPMOST, MSG, MessageBoxW,
    PostMessageW, PostQuitMessage, RegisterClassW, SPI_SETWORKAREA, SW_SHOWNORMAL, SetTimer,
    TranslateMessage, WM_CLOSE, WM_DISPLAYCHANGE, WM_SETTINGCHANGE, WM_TIMER, WNDCLASSW,
    WS_EX_TOOLWINDOW, WS_POPUP,
};

const CONFIG_TIMER: usize = 1;
const SETTLE_TIMER: usize = 2;
// Windows 11 open animations report a skewed frame for a moment; placements are checked again after this.
const SETTLE_MS: u32 = 400;

struct App {
    manager: Manager,
    config: Config,
    monitors: Vec<Monitor>,
    path: PathBuf,
    mtime: Option<SystemTime>,
    paused: bool,
    tray: Option<Tray>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    // Kept apart from APP so the panic hook can still undo styles mid-update.
    static STYLER: RefCell<Styler> = RefCell::new(Styler::default());
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|cell| {
        let mut guard = cell.try_borrow_mut().ok()?;
        guard.as_mut().map(f)
    })
}

/// Executes commands; windows Windows refused to move go back to the manager until none are left.
fn run(mut cmds: Vec<Cmd>, manager: &mut Manager) {
    while !cmds.is_empty() {
        let failed = STYLER.with_borrow_mut(|s| win::execute(cmds, s));
        cmds = failed.into_iter().flat_map(|e| manager.handle(e)).collect();
    }
}

fn mtime(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn warn(e: &ConfigError, tr: bool) {
    log::line(&format!("config: {e}"));
    let (body, title) = (
        wide(&e.to_string()),
        wide(i18n::text(tr, Text::ConfigError)),
    );
    // A thread of its own so the message box never stalls window management.
    std::thread::spawn(move || unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            body.as_ptr(),
            title.as_ptr(),
            MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST,
        );
    });
}

fn apply_keys(c: &Config) {
    let (map, warnings) = keys::keymap(&c.keys);
    keyboard_hook::set_map(map);
    for w in warnings {
        log::line(&format!("keys: {w}"));
    }
}

fn update_tray(app: &App) {
    if let Some(t) = &app.tray {
        t.update(
            i18n::turkish(app.config.language),
            app.config.mode,
            app.paused,
        );
    }
}

fn open(target: &Path) {
    let (verb, path) = (wide("open"), wide(&target.to_string_lossy()));
    let r = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            path.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // 32 and below mean failure, usually no program is associated with .json.
    if r as isize <= 32 {
        let notepad = wide("notepad.exe");
        unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                notepad.as_ptr(),
                path.as_ptr(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
    }
}

fn start_managing(app: &mut App) {
    app.monitors = monitors::list();
    app.manager = Manager::new(app.config.clone(), app.monitors.clone());
    let cmds = app.manager.startup(windows::enumerate(&app.monitors));
    run(cmds, &mut app.manager);
    let fg = unsafe { GetForegroundWindow() };
    let cmds = app.manager.handle(Event::Focused(windows::id(fg)));
    run(cmds, &mut app.manager);
}

fn stop_managing(app: &mut App) {
    let cmds = app.manager.shutdown();
    run(cmds, &mut app.manager);
    STYLER.with_borrow_mut(Styler::reset_all);
}

fn toggle_pause(app: &mut App) {
    if app.paused {
        start_managing(app);
    } else {
        stop_managing(app);
    }
    app.paused = !app.paused;
    keyboard_hook::set_paused(app.paused);
    log::line(if app.paused { "paused" } else { "resumed" });
    update_tray(app);
}

fn reload(app: &mut App, force: bool) {
    let now = mtime(&app.path);
    if !force && now.is_some() && now == app.mtime {
        return;
    }
    match config::load_or_create(&app.path) {
        Ok(c) => {
            apply_keys(&c);
            if !app.paused {
                let cmds = app.manager.set_config(c.clone());
                run(cmds, &mut app.manager);
            }
            app.config = c;
            log::line("config reloaded");
            update_tray(app);
        }
        Err(e) => warn(&e, i18n::turkish(app.config.language)),
    }
    app.mtime = mtime(&app.path);
}

fn cursor() -> (i32, i32) {
    let mut p = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

fn win_event(app: &mut App, event: u32, raw: isize) {
    let h = raw as HWND;
    let id = windows::id(h);
    let snap = |app: &App| windows::snapshot(h, &app.monitors);
    let ev = match event {
        EVENT_OBJECT_SHOW | EVENT_OBJECT_UNCLOAKED => snap(app).map(Event::Opened),
        EVENT_OBJECT_NAMECHANGE => snap(app).map(Event::TitleChanged),
        EVENT_OBJECT_DESTROY => {
            STYLER.with_borrow_mut(|s| s.forget(id));
            Some(Event::Closed(id))
        }
        EVENT_OBJECT_HIDE | EVENT_OBJECT_CLOAKED => {
            STYLER.with_borrow_mut(|s| s.reset(id));
            Some(Event::Closed(id))
        }
        EVENT_SYSTEM_MINIMIZESTART => Some(Event::Minimized(id)),
        EVENT_SYSTEM_MINIMIZEEND => snap(app).map(Event::Restored),
        EVENT_SYSTEM_FOREGROUND => Some(Event::Focused(id)),
        EVENT_SYSTEM_MOVESIZEEND => windows::frame_rect(h).map(|rect| Event::UserMoved {
            id,
            rect,
            cursor: cursor(),
        }),
        EVENT_OBJECT_LOCATIONCHANGE if windows::is_maximized(h) => Some(Event::Maximized(id)),
        EVENT_OBJECT_LOCATIONCHANGE => snap(app).map(Event::Unmaximized),
        _ => None,
    };
    if let Some(ev) = ev {
        let cmds = app.manager.handle(ev);
        if cmds.iter().any(|c| matches!(c, Cmd::Place { .. })) {
            unsafe {
                SetTimer(
                    queue::WAKE.load(Ordering::Relaxed) as HWND,
                    SETTLE_TIMER,
                    SETTLE_MS,
                    None,
                )
            };
        }
        run(cmds, &mut app.manager);
    }
}

fn quit(app: &mut App) {
    if !app.paused {
        stop_managing(app);
    }
    app.tray = None;
    log::line("stopped");
    unsafe { PostQuitMessage(0) };
}

fn process_queue() {
    for raw in queue::drain() {
        let done = with_app(|app| {
            match raw {
                Raw::Tray(TrayCmd::Quit) => {
                    quit(app);
                    return true;
                }
                Raw::Tray(TrayCmd::OpenConfig) => open(&app.path),
                Raw::Tray(TrayCmd::OpenLogs) => open(&config::config_dir()),
                Raw::Tray(TrayCmd::Pause) | Raw::Key(Action::Pause) => toggle_pause(app),
                Raw::Key(Action::Reload) | Raw::Reload => reload(app, true),
                _ if app.paused => {}
                Raw::Tray(TrayCmd::Retile) => {
                    let cmds = app.manager.action(Action::Retile);
                    run(cmds, &mut app.manager);
                }
                Raw::Key(a) => {
                    let cmds = app.manager.action(a);
                    run(cmds, &mut app.manager);
                }
                Raw::WinEvent(event, h) => win_event(app, event, h),
            }
            false
        });
        if done == Some(true) {
            return;
        }
    }
}

fn monitors_changed(app: &mut App) {
    app.monitors = monitors::list();
    if !app.paused {
        let cmds = app.manager.handle(Event::Monitors(app.monitors.clone()));
        run(cmds, &mut app.manager);
    }
}

unsafe extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // WM_CLOSE comes from `taskkill /IM tile.exe` (no /F): a clean exit that undoes styles.
    let watched = matches!(msg, WM_APP_WAKE | WM_TIMER | WM_DISPLAYCHANGE | WM_CLOSE)
        || (msg == WM_SETTINGCHANGE && wp as u32 == SPI_SETWORKAREA);
    if !watched {
        return unsafe { DefWindowProcW(h, msg, wp, lp) };
    }
    // A window call made during an update can deliver messages here; retry them afterwards.
    if APP.with(|c| c.try_borrow_mut().is_err()) {
        if msg != WM_TIMER {
            unsafe { PostMessageW(h, msg, wp, lp) };
        }
        return 0;
    }
    match msg {
        WM_APP_WAKE => process_queue(),
        WM_CLOSE => {
            with_app(quit);
        }
        WM_TIMER if wp == SETTLE_TIMER => {
            unsafe { KillTimer(h, SETTLE_TIMER) };
            with_app(|app| {
                if !app.paused {
                    let cmds = app.manager.resend();
                    run(cmds, &mut app.manager);
                }
            });
        }
        WM_TIMER => {
            with_app(|app| reload(app, false));
        }
        _ => {
            with_app(monitors_changed);
        }
    }
    0
}

fn hidden_window() -> HWND {
    let class = wide("TileHidden");
    let module = unsafe { GetModuleHandleW(std::ptr::null()) };
    let wc = WNDCLASSW {
        lpfnWndProc: Some(wndproc),
        hInstance: module,
        lpszClassName: class.as_ptr(),
        ..unsafe { std::mem::zeroed() }
    };
    unsafe { RegisterClassW(&wc) };
    let title = wide("Tile");
    // A real top-level window: message-only windows miss display and work area broadcasts.
    unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            module,
            std::ptr::null(),
        )
    }
}

fn main() {
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let quit = std::env::args().any(|a| a == instance::QUIT_ARG);
    if !instance::claim(quit) {
        return;
    }
    let hwnd = hidden_window();
    queue::WAKE.store(hwnd as isize, Ordering::Relaxed);

    let path = config::config_dir().join("config.json");
    let config = config::load_or_create(&path).unwrap_or_else(|e| {
        warn(&e, i18n::turkish(Config::default().language));
        Config::default()
    });
    apply_keys(&config);

    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::line(&format!("panic: {info}"));
        let _ = STYLER.try_with(|s| {
            if let Ok(mut s) = s.try_borrow_mut() {
                s.reset_all();
            }
        });
        default_hook(info);
    }));

    let _keyboard = KeyboardHook::install()
        .inspect_err(|e| log::line(&format!("keyboard hook: {e}")))
        .ok();
    let _events = WinEvents::install();
    let tray = Tray::build(i18n::turkish(config.language), config.mode)
        .inspect_err(|e| log::line(&format!("tray: {e}")))
        .ok();

    let monitors = monitors::list();
    APP.set(Some(App {
        manager: Manager::new(config.clone(), monitors.clone()),
        config,
        monitors,
        mtime: mtime(&path),
        path,
        paused: false,
        tray,
    }));
    with_app(start_managing);
    unsafe { SetTimer(hwnd, CONFIG_TIMER, 1000, None) };
    log::line("started");

    let mut msg: MSG = unsafe { std::mem::zeroed() };
    while unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } > 0 {
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
