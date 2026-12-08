<a id="readme-top"></a>

[![Contributors][contributors-shield]][contributors-url]
[![Forks][forks-shield]][forks-url]
[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![License][license-shield]][license-url]

<br />
<div align="center">
  <a href="https://github.com/akiciemir/tile">
    <img src="assets/logo.svg" alt="Logo" width="80" height="80">
  </a>

  <h3 align="center">Tile</h3>

  <p align="center">
    Keyboard-driven tiling window manager for Windows. Hyprland-style auto tiling or manual zones, switched in one config file.
    <br />
    <a href="#usage"><strong>Explore the docs »</strong></a>
    <br />
    <br />
    <a href="https://github.com/akiciemir/tile/releases/latest">Download</a>
    &middot;
    <a href="https://github.com/akiciemir/tile/issues/new?labels=bug">Report Bug</a>
    &middot;
    <a href="https://github.com/akiciemir/tile/issues/new?labels=enhancement">Request Feature</a>
    <br />
    English | <a href="README.tr.md">Türkçe</a>
  </p>
</div>

<details>
  <summary>Table of Contents</summary>
  <ol>
    <li><a href="#about-the-project">About The Project</a><ul><li><a href="#built-with">Built With</a></li></ul></li>
    <li><a href="#getting-started">Getting Started</a><ul><li><a href="#prerequisites">Prerequisites</a></li><li><a href="#installation">Installation</a></li></ul></li>
    <li><a href="#usage">Usage</a></li>
    <li><a href="#roadmap">Roadmap</a></li>
    <li><a href="#contributing">Contributing</a></li>
    <li><a href="#license">License</a></li>
    <li><a href="#contact">Contact</a></li>
    <li><a href="#acknowledgments">Acknowledgments</a></li>
  </ol>
</details>

<a id="about-the-project"></a>

## About The Project

### Features

- **Two modes.** `auto` tiles every new window by itself (dwindle or master-stack layout). `manual` leaves windows alone until you send one to a zone with a shortcut.
- **Keyboard first.** Move focus, swap, resize, float, fullscreen and send windows across monitors without touching the mouse.
- **Zones and profiles.** Define your own screen zones per monitor, group them in profiles and pin apps to zones.
- **Window rules.** Float, ignore, force-tile or send windows to a monitor by exe, class or title.
- **Looks.** Border colors for the active, inactive and floating windows, rounded or square corners, window opacity.
- **Everything is configurable** in `config.json`, and changes apply the moment you save the file.
- Built for multiple monitors, mixed DPI and taskbar moves (see [Known limits](#known-limits)). Tray icon with pause, retile and quick access to the config.
- Part of the `aea-win11-tools` family.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="built-with"></a>

### Built With

* [![Rust][Rust-badge]][Rust-url]
* [![Win32][Win32-badge]][Win32-url]

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="getting-started"></a>

## Getting Started

<a id="prerequisites"></a>

### Prerequisites

- Windows 10 or 11, x64. Border colors and corner styles need Windows 11.
- Building from source needs Rust 1.88 or newer.

<a id="installation"></a>

### Installation

```powershell
irm https://raw.githubusercontent.com/akiciemir/tile/main/install.ps1 | iex
```

This puts `tile.exe` in `%LOCALAPPDATA%\tile`, starts it with Windows and adds a Start menu shortcut. From a clone, `.\install.ps1 -FromSource` builds and installs the local code.

#### Uninstall

```powershell
irm https://raw.githubusercontent.com/akiciemir/tile/main/uninstall.ps1 | iex
```

Removes the program, the autostart entry, the shortcut and `%USERPROFILE%\.config\aea\.tile`. Run `.\uninstall.ps1 -KeepData` to keep your config.

#### Build and test

```powershell
cargo build --release
cargo test
```

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="usage"></a>

## Usage

### Default keys

| Keys | Action |
|---|---|
| `Win` + arrow | Focus the window in that direction |
| `Win+Shift` + arrow | Move the window: swap with the neighbor, or go to the next monitor |
| `Win+Alt` + arrow | Resize: right and down grow, left and up shrink |
| `Win+Alt+Space` | Float or tile the focused window |
| `Win+Shift+F` | Fullscreen on and off |
| `Win+Alt+1` … `Win+Alt+9` | Manual mode: send the window to zone 1 to 9 |
| `Win+Alt+P` | Manual mode: next profile |
| `Win+Alt+T` | Retile everything |
| `Win+Alt+Esc` | Pause and resume Tile |

Tile takes over the Windows Snap keys (`Win` + arrows, `Win+Shift+Left/Right`). It leaves `Win+Ctrl+Left/Right` (virtual desktops), `Win+1..9` (taskbar), `Win+Shift+Space` (keyboard layout), the Game Bar keys and the shortcuts of the other aea tools alone.

### Modes

**auto.** A new window joins the layout of the monitor it opened on.

- `dwindle` splits the focused window in two: side by side when it is wide, stacked when it is tall.
- `master` keeps one or more main windows on the left and stacks the rest on the right.

Dialogs, fixed-size windows and always-on-top windows float. Maximized windows are left alone until you restore them. Dragging a tiled window onto another one swaps the two.

**manual.** Windows open where they like. `zone N` puts the focused window into zone N of its monitor, `move` jumps to the neighboring zone, also across monitors. Several windows can share a zone. Dragging a window with the mouse frees it from its zone.

Switching from `auto` to `manual` leaves windows where they are. Switching back tiles every window except the ones you floated.

### Customization

**Everything is configurable in `config.json`.** The file lives at `%USERPROFILE%\.config\aea\.tile\config.json`. Tile writes it with every key and its default on first start. Save the file and the change applies within a second, no restart needed. Tray menu → *Open config* opens it.

A missing key takes its default. An unknown key or a wrong value is an error: Tile keeps the previous config and shows the line and column of the problem.

#### General

| Key | Default | Meaning |
|---|---|---|
| `mode` | `"auto"` | `"auto"` or `"manual"` |
| `language` | `"auto"` | Tray menu language: `"auto"` (follows Windows), `"en"`, `"tr"` |
| `gaps` | | Space around windows, in pixels |
| `gaps.inner` | `8` | Between two windows (0–200) |
| `gaps.outer` | `8` | Between windows and the screen edge (0–200) |

#### auto mode

| Key | Default | Meaning |
|---|---|---|
| `auto` | | Settings for auto mode |
| `auto.layout` | `"dwindle"` | `"dwindle"` or `"master"` |
| `auto.split_ratio` | `0.5` | Share of the first half when a window is split (0.1–0.9) |
| `auto.master_ratio` | `0.55` | Width share of the master area (0.1–0.9) |
| `auto.master_count` | `1` | Number of main windows in the master area |
| `auto.resize_step` | `0.05` | How much one resize press moves a split (0.01–0.5) |
| `auto.drag_to_swap` | `true` | Dragging a tiled window onto another swaps them; when false it snaps back |

#### manual mode

| Key | Default | Meaning |
|---|---|---|
| `manual` | | Settings for manual mode |
| `manual.profile` | `"default"` | Active profile, by name |
| `manual.resize_step_px` | `50` | Pixels one resize press adds or removes (also used for floating windows) |
| `manual.layouts` | `[]` | Your own zone layouts, added to the built-in ones |
| `manual.profiles` | one `"default"` profile | Profiles: a zone layout per monitor plus app assignments |

A zone layout has a `name` and `zones`, each zone being `[x, y, width, height]` in percent of the monitor's work area. Built-in layouts: `halves`, `thirds`, `two-thirds-left`, `grid-2x2`. A layout of your own with a built-in name replaces it.

A profile has a `name`, `monitors` (monitor number → layout name; a monitor not listed uses `halves`) and `apps` (`exe`, `monitor`, `zone`). Assigned apps go to their zone when they open, when the profile becomes active and on retile. Tile does not start apps.

Monitor numbers: the primary monitor is 1, the others follow left to right, then top to bottom.

```json
"manual": {
  "profile": "work",
  "layouts": [
    { "name": "code", "zones": [[0, 0, 60, 100], [60, 0, 40, 50], [60, 50, 40, 50]] }
  ],
  "profiles": [
    {
      "name": "work",
      "monitors": { "1": "code", "2": "halves" },
      "apps": [{ "exe": "code.exe", "monitor": 1, "zone": 1 }]
    }
  ]
}
```

#### Look

| Key | Default | Meaning |
|---|---|---|
| `border` | | Window border colors and corners |
| `border.enabled` | `true` | When false, borders keep the Windows color |
| `border.active_color` | `"#89b4fa"` | Border of the focused window |
| `border.inactive_color` | `"default"` | Border of the other managed windows |
| `border.floating_color` | `"default"` | Border of floating windows |
| `border.corners` | `"default"` | `"default"`, `"round"`, `"small"` or `"square"` |
| `opacity` | | Window transparency |
| `opacity.active` | `1.0` | Focused window (0.1–1.0, 1.0 is opaque) |
| `opacity.inactive` | `1.0` | Other managed windows |
| `opacity.floating` | `1.0` | Floating windows |
| `opacity.exclude` | `[]` | Exe names that always stay opaque, such as games or video players |

Colors are `"#RRGGBB"`, `"default"` (the Windows color) or `"none"` (no border).

#### Rules

`rules` is a list. Each rule matches on `exe`, `class` and `title` (at least one; all given fields must match) and the first match wins. `exe` and `class` match exactly, `title` matches any part of the title, all case-insensitive.

| Field | Meaning |
|---|---|
| `action` | `"float"`, `"ignore"` (Tile leaves the window completely alone) or `"tile"` (tiles even a window that would float). Left out: Tile decides by the window's shape |
| `monitor` | Monitor number the window goes to when it opens |

```json
"rules": [
  { "exe": "steam.exe", "action": "float" },
  { "title": "Picture-in-picture", "action": "ignore" },
  { "exe": "spotify.exe", "monitor": 2 }
]
```

#### Keys

`keys` maps a shortcut to an action. A shortcut is modifiers (`win`, `ctrl`, `alt`, `shift`) plus one key (`a`–`z`, `0`–`9`, `f1`–`f24`, `left`, `right`, `up`, `down`, `space`, `enter`, `escape`, `tab`, `backspace`), joined with `+`.

Actions: `focus <dir>`, `move <dir>`, `resize <dir>` (dir: `left`, `right`, `up`, `down`), `toggle float`, `fullscreen`, `zone <1-9>`, `profile next`, `retile`, `pause`, `reload`, or `none` to disable a shortcut.

When `keys` is present it replaces the whole default set. The generated file already lists every default, so edit that list.

```json
"keys": {
  "alt+h": "focus left",
  "alt+shift+h": "move left",
  "win+alt+space": "none"
}
```

### Tray and command line

The tray menu shows the mode and offers *Pause*, *Retile*, *Open config*, *Open log folder* and *Quit*. Starting `tile.exe` again while it runs reloads the config. `tile.exe --quit` stops the running copy cleanly.

### Data

| Path | Content |
|---|---|
| `%USERPROFILE%\.config\aea\.tile\config.json` | Settings |
| `%USERPROFILE%\.config\aea\.tile\tile.log` | Log, rotated at 1 MB |
| `%LOCALAPPDATA%\tile\tile.exe` | The program |

Pausing or quitting puts every border color, corner and opacity change back.

### Known limits

- This is a first release. So far it has been tested on a single monitor only. Multiple monitors, mixed DPI and windows running as administrator are handled in code but not yet tested on real hardware. Please open an issue if something goes wrong.
- Tile takes over the Windows Snap keys while it runs (see [Default keys](#default-keys)). Pause or quit Tile to get them back.
- On Windows 10 there are no border colors or corner styles.
- Windows cannot be dropped into zones with the mouse; zones work from the keyboard.
- `tile.exe` is not code-signed, so SmartScreen or an antivirus may warn the first time it runs.
- To catch shortcuts Tile uses a low-level keyboard hook. Keys are only compared with your shortcuts: they are never logged, stored or sent, and Tile makes no network connections.
- Windows that run as administrator cannot be moved unless Tile also runs as administrator; Tile lets them float.
- Border thickness cannot be changed (Windows draws the border). Some apps that draw their own frame do not show the border color.
- No workspaces: that is the job of Spaces, another aea tool. Switching Windows virtual desktops re-adds windows, so their order may change.
- No window animations: moving other programs' windows step by step flickers.
- If Tile is killed (Task Manager), border and opacity changes stay until Tile starts and quits again.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="roadmap"></a>

## Roadmap

- [x] Auto mode (dwindle, master) and manual zones with profiles
- [x] Window rules, borders, corners and transparency
- [x] Live reload of config.json
- [ ] Test with several monitors and mixed DPI

See the [open issues](https://github.com/akiciemir/tile/issues) for a full list of proposed features (and known issues).

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="contributing"></a>

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first, then:

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'feat: add AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

### Top contributors:

<a href="https://github.com/akiciemir/tile/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=akiciemir/tile" alt="contrib.rocks image" />
</a>

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="license"></a>

## License

Distributed under the GPL-3.0 License. See [`LICENSE.md`](LICENSE.md) for more information.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="contact"></a>

## Contact

Emir Akıcı - [akici.is-a.dev](https://akici.is-a.dev) - [@akiciemir](https://github.com/akiciemir)

Project Link: [https://github.com/akiciemir/tile](https://github.com/akiciemir/tile)

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="acknowledgments"></a>

## Acknowledgments

* [Hyprland](https://hyprland.org/) for the auto tiling idea
* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Img Shields](https://shields.io)

<p align="right">(<a href="#readme-top">back to top</a>)</p>

[contributors-shield]: https://img.shields.io/github/contributors/akiciemir/tile.svg?style=for-the-badge
[contributors-url]: https://github.com/akiciemir/tile/graphs/contributors
[forks-shield]: https://img.shields.io/github/forks/akiciemir/tile.svg?style=for-the-badge
[forks-url]: https://github.com/akiciemir/tile/network/members
[stars-shield]: https://img.shields.io/github/stars/akiciemir/tile.svg?style=for-the-badge
[stars-url]: https://github.com/akiciemir/tile/stargazers
[issues-shield]: https://img.shields.io/github/issues/akiciemir/tile.svg?style=for-the-badge
[issues-url]: https://github.com/akiciemir/tile/issues
[license-shield]: https://img.shields.io/github/license/akiciemir/tile.svg?style=for-the-badge
[license-url]: https://github.com/akiciemir/tile/blob/main/LICENSE.md
[Rust-badge]: https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white
[Rust-url]: https://www.rust-lang.org/
[Win32-badge]: https://img.shields.io/badge/Win32_API-0078D4?style=for-the-badge&logo=windows11&logoColor=white
[Win32-url]: https://github.com/microsoft/windows-rs
