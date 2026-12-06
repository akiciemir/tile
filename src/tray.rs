use std::error::Error;

use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::config::Mode;
use crate::i18n::{Text, text};
use crate::win::queue::{Raw, TrayCmd, push};

/// Resource id of the icon build.rs embeds from assets/tile.ico.
const ICON_RESOURCE: u16 = 1;

pub struct Tray {
    icon: TrayIcon,
    mode: MenuItem,
    pause: MenuItem,
    retile: MenuItem,
    config: MenuItem,
    logs: MenuItem,
    quit: MenuItem,
}

impl Tray {
    pub fn build(tr: bool, mode: Mode) -> Result<Tray, Box<dyn Error>> {
        let item = |t: Text, enabled: bool| MenuItem::new(text(tr, t), enabled, None);
        let (mode_item, pause, retile) = (
            item(Text::Mode(mode), false),
            item(Text::Pause, true),
            item(Text::Retile, true),
        );
        let (config, logs, quit) = (
            item(Text::OpenConfig, true),
            item(Text::OpenLogs, true),
            item(Text::Quit, true),
        );
        let menu = Menu::new();
        menu.append(&mode_item)?;
        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&pause)?;
        menu.append(&retile)?;
        menu.append(&config)?;
        menu.append(&logs)?;
        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&quit)?;

        let ids = [
            (pause.id().clone(), TrayCmd::Pause),
            (retile.id().clone(), TrayCmd::Retile),
            (config.id().clone(), TrayCmd::OpenConfig),
            (logs.id().clone(), TrayCmd::OpenLogs),
            (quit.id().clone(), TrayCmd::Quit),
        ];
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
            if let Some((_, cmd)) = ids.iter().find(|(id, _)| *id == e.id) {
                push(Raw::Tray(*cmd));
            }
        })));

        let icon = Icon::from_resource(ICON_RESOURCE, Some((32, 32)))
            .or_else(|_| Icon::from_rgba([0x89, 0xb4, 0xfa, 0xff].repeat(16 * 16), 16, 16))?;
        let icon = TrayIconBuilder::new()
            .with_tooltip(format!("Tile — {}", mode_name(mode)))
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(true)
            .build()?;
        Ok(Tray {
            icon,
            mode: mode_item,
            pause,
            retile,
            config,
            logs,
            quit,
        })
    }

    pub fn update(&self, tr: bool, mode: Mode, paused: bool) {
        self.mode.set_text(text(tr, Text::Mode(mode)));
        self.pause
            .set_text(text(tr, if paused { Text::Resume } else { Text::Pause }));
        self.retile.set_text(text(tr, Text::Retile));
        self.config.set_text(text(tr, Text::OpenConfig));
        self.logs.set_text(text(tr, Text::OpenLogs));
        self.quit.set_text(text(tr, Text::Quit));
        let state = if paused {
            text(tr, Text::Paused)
        } else {
            mode_name(mode)
        };
        let _ = self.icon.set_tooltip(Some(format!("Tile — {state}")));
    }
}

fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Auto => "auto",
        Mode::Manual => "manual",
    }
}
