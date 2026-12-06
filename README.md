<p align="center"><img src="assets/logo.svg" width="96" alt="Tile"></p>
<h1 align="center">Tile</h1>
<p align="center">Keyboard-driven tiling window manager for Windows. Hyprland-style auto tiling or manual zones, switched in one config file.</p>
<p align="center">English | <a href="#türkçe">Türkçe</a></p>

---

## Features

- **Two modes.** `auto` tiles every new window by itself (dwindle or master-stack layout). `manual` leaves windows alone until you send one to a zone with a shortcut.
- **Keyboard first.** Move focus, swap, resize, float, fullscreen and send windows across monitors without touching the mouse.
- **Zones and profiles.** Define your own screen zones per monitor, group them in profiles and pin apps to zones.
- **Window rules.** Float, ignore, force-tile or send windows to a monitor by exe, class or title.
- **Looks.** Border colors for the active, inactive and floating windows, rounded or square corners, window opacity.
- **Everything is configurable** in `config.json`, and changes apply the moment you save the file.
- Built for multiple monitors, mixed DPI and taskbar moves (see [Known limits](#known-limits)). Tray icon with pause, retile and quick access to the config.
- Part of the `aea-win11-tools` family.

## Requirements

- Windows 10 or 11, x64. Border colors and corner styles need Windows 11.
- Building from source needs Rust 1.88 or newer.

## Install

```powershell
irm https://raw.githubusercontent.com/akiciemir/tile/main/install.ps1 | iex
```

This puts `tile.exe` in `%LOCALAPPDATA%\tile`, starts it with Windows and adds a Start menu shortcut. From a clone, `.\install.ps1 -FromSource` builds and installs the local code.

## Default keys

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

## Modes

**auto.** A new window joins the layout of the monitor it opened on.

- `dwindle` splits the focused window in two: side by side when it is wide, stacked when it is tall.
- `master` keeps one or more main windows on the left and stacks the rest on the right.

Dialogs, fixed-size windows and always-on-top windows float. Maximized windows are left alone until you restore them. Dragging a tiled window onto another one swaps the two.

**manual.** Windows open where they like. `zone N` puts the focused window into zone N of its monitor, `move` jumps to the neighboring zone, also across monitors. Several windows can share a zone. Dragging a window with the mouse frees it from its zone.

Switching from `auto` to `manual` leaves windows where they are. Switching back tiles every window except the ones you floated.

## Customization

**Everything is configurable in `config.json`.** The file lives at `%USERPROFILE%\.config\aea\.tile\config.json`. Tile writes it with every key and its default on first start. Save the file and the change applies within a second, no restart needed. Tray menu → *Open config* opens it.

A missing key takes its default. An unknown key or a wrong value is an error: Tile keeps the previous config and shows the line and column of the problem.

### General

| Key | Default | Meaning |
|---|---|---|
| `mode` | `"auto"` | `"auto"` or `"manual"` |
| `language` | `"auto"` | Tray menu language: `"auto"` (follows Windows), `"en"`, `"tr"` |
| `gaps` | | Space around windows, in pixels |
| `gaps.inner` | `8` | Between two windows (0–200) |
| `gaps.outer` | `8` | Between windows and the screen edge (0–200) |

### auto mode

| Key | Default | Meaning |
|---|---|---|
| `auto` | | Settings for auto mode |
| `auto.layout` | `"dwindle"` | `"dwindle"` or `"master"` |
| `auto.split_ratio` | `0.5` | Share of the first half when a window is split (0.1–0.9) |
| `auto.master_ratio` | `0.55` | Width share of the master area (0.1–0.9) |
| `auto.master_count` | `1` | Number of main windows in the master area |
| `auto.resize_step` | `0.05` | How much one resize press moves a split (0.01–0.5) |
| `auto.drag_to_swap` | `true` | Dragging a tiled window onto another swaps them; when false it snaps back |

### manual mode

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

### Look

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

### Rules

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

### Keys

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

## Tray and command line

The tray menu shows the mode and offers *Pause*, *Retile*, *Open config*, *Open log folder* and *Quit*. Starting `tile.exe` again while it runs reloads the config. `tile.exe --quit` stops the running copy cleanly.

## Data

| Path | Content |
|---|---|
| `%USERPROFILE%\.config\aea\.tile\config.json` | Settings |
| `%USERPROFILE%\.config\aea\.tile\tile.log` | Log, rotated at 1 MB |
| `%LOCALAPPDATA%\tile\tile.exe` | The program |

Pausing or quitting puts every border color, corner and opacity change back.

## Known limits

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

## Uninstall

```powershell
irm https://raw.githubusercontent.com/akiciemir/tile/main/uninstall.ps1 | iex
```

Removes the program, the autostart entry, the shortcut and `%USERPROFILE%\.config\aea\.tile`. Run `.\uninstall.ps1 -KeepData` to keep your config.

## Build and test

```powershell
cargo build --release
cargo test
```

## License

GPL-3.0-only. See [LICENSE.md](LICENSE.md).

---

<a id="türkçe"></a>

## Türkçe

Windows için klavyeyle yönetilen döşemeli pencere yöneticisi. Hyprland tarzı otomatik döşeme ya da elle bölgeler, tek bir config dosyasından seçilir.

### Özellikler

- **İki mod.** `auto` her yeni pencereyi kendiliğinden döşer (dwindle ya da master-stack). `manual` pencerelere, siz kısayolla bir bölgeye gönderene kadar dokunmaz.
- **Önce klavye.** Fareye dokunmadan odak değiştirme, takas, boyutlandırma, yüzdürme, tam ekran ve monitörler arası taşıma.
- **Bölgeler ve profiller.** Her monitör için kendi bölgelerinizi tanımlar, profillerde toplar, uygulamaları bölgelere atarsınız.
- **Pencere kuralları.** Pencereleri exe, sınıf ya da başlığa göre yüzdürür, yok sayar, zorla döşer ya da bir monitöre gönderir.
- **Görünüm.** Etkin, etkin olmayan ve yüzen pencere için kenarlık rengi, yuvarlak ya da köşeli kenarlar, saydamlık.
- **Her şey `config.json` ile özelleştirilebilir**, değişiklikler dosyayı kaydettiğiniz an uygulanır.
- Birden fazla monitör, farklı DPI'lar ve görev çubuğunun yer değiştirmesi için yapıldı (bkz. [Bilinen sınırlar](#bilinen-sınırlar)). Duraklatma, yeniden döşeme ve config'e hızlı erişim sunan tepsi ikonu.
- `aea-win11-tools` ailesinin parçası.

### Gereksinimler

- Windows 10 ya da 11, x64. Kenarlık rengi ve köşe stili Windows 11 ister.
- Kaynaktan derlemek için Rust 1.88 ya da üstü.

### Kurulum

```powershell
irm https://raw.githubusercontent.com/akiciemir/tile/main/install.ps1 | iex
```

`tile.exe` dosyasını `%LOCALAPPDATA%\tile` altına koyar, Windows ile başlatır ve Başlat menüsüne kısayol ekler. Klonlanmış repoda `.\install.ps1 -FromSource` yerel kodu derleyip kurar.

### Varsayılan kısayollar

| Tuşlar | Eylem |
|---|---|
| `Win` + ok | O yöndeki pencereye odaklan |
| `Win+Shift` + ok | Pencereyi taşı: komşuyla takas et ya da sonraki monitöre geç |
| `Win+Alt` + ok | Boyutlandır: sağ ve aşağı büyütür, sol ve yukarı küçültür |
| `Win+Alt+Space` | Odaktaki pencereyi yüzdür ya da döşe |
| `Win+Shift+F` | Tam ekranı aç/kapat |
| `Win+Alt+1` … `Win+Alt+9` | manual mod: pencereyi 1–9. bölgeye gönder |
| `Win+Alt+P` | manual mod: sonraki profil |
| `Win+Alt+T` | Her şeyi yeniden döşe |
| `Win+Alt+Esc` | Tile'ı duraklat / devam ettir |

Tile, Windows Snap kısayollarını (`Win` + oklar, `Win+Shift+Sol/Sağ`) devralır. `Win+Ctrl+Sol/Sağ` (sanal masaüstü), `Win+1..9` (görev çubuğu), `Win+Shift+Space` (klavye dili), Game Bar kısayolları ve diğer aea araçlarının kısayollarına dokunmaz.

### Modlar

**auto.** Yeni pencere, açıldığı monitörün düzenine girer.

- `dwindle` odaktaki pencereyi ikiye böler: genişse yan yana, yüksekse üst üste.
- `master` bir ya da daha fazla ana pencereyi solda tutar, diğerlerini sağda üst üste dizer.

Diyaloglar, boyutu sabit pencereler ve her zaman üstte duranlar yüzer. Büyütülmüş pencereye, normal boyuta dönene kadar dokunulmaz. Döşenmiş bir pencereyi fareyle başka bir pencerenin üstüne sürüklemek ikisinin yerini değiştirir.

**manual.** Pencereler istedikleri yerde açılır. `zone N` odaktaki pencereyi kendi monitöründeki N. bölgeye koyar, `move` komşu bölgeye atlar (monitörler arasında da). Bir bölgede birden fazla pencere olabilir. Fareyle sürüklenen pencere bölgesinden çıkar.

`auto`'dan `manual`'e geçince pencereler yerinde kalır. Geri dönünce yüzdürdükleriniz dışındaki tüm pencereler döşenir.

### Özelleştirme

**Her şey `config.json` ile özelleştirilebilir.** Dosya `%USERPROFILE%\.config\aea\.tile\config.json` yolundadır. Tile ilk açılışta tüm anahtarları varsayılan değerleriyle yazar. Dosyayı kaydedin, değişiklik bir saniye içinde uygulanır, yeniden başlatmak gerekmez. Tepsi menüsü → *Config'i aç* dosyayı açar.

Eksik anahtar varsayılan değeri alır. Bilinmeyen anahtar ya da yanlış değer hatadır: Tile önceki config'le devam eder ve sorunun satırını ve sütununu gösterir.

#### Genel

| Anahtar | Varsayılan | Anlamı |
|---|---|---|
| `mode` | `"auto"` | `"auto"` ya da `"manual"` |
| `language` | `"auto"` | Tepsi menüsünün dili: `"auto"` (Windows'u izler), `"en"`, `"tr"` |
| `gaps` | | Pencerelerin çevresindeki boşluk, piksel |
| `gaps.inner` | `8` | İki pencere arası (0–200) |
| `gaps.outer` | `8` | Pencerelerle ekran kenarı arası (0–200) |

#### auto modu

| Anahtar | Varsayılan | Anlamı |
|---|---|---|
| `auto` | | auto modu ayarları |
| `auto.layout` | `"dwindle"` | `"dwindle"` ya da `"master"` |
| `auto.split_ratio` | `0.5` | Pencere bölünürken ilk parçanın payı (0.1–0.9) |
| `auto.master_ratio` | `0.55` | Ana alanın genişlik payı (0.1–0.9) |
| `auto.master_count` | `1` | Ana alandaki pencere sayısı |
| `auto.resize_step` | `0.05` | Bir boyutlandırma basışının bölmeyi kaydırdığı miktar (0.01–0.5) |
| `auto.drag_to_swap` | `true` | Döşenmiş pencereyi başka birinin üstüne sürüklemek takas eder; false ise yerine geri oturur |

#### manual modu

| Anahtar | Varsayılan | Anlamı |
|---|---|---|
| `manual` | | manual modu ayarları |
| `manual.profile` | `"default"` | Etkin profilin adı |
| `manual.resize_step_px` | `50` | Bir boyutlandırma basışının eklediği ya da çıkardığı piksel (yüzen pencerelerde de) |
| `manual.layouts` | `[]` | Hazır düzenlere eklenen kendi bölge düzenleriniz |
| `manual.profiles` | tek bir `"default"` profili | Profiller: her monitör için bir bölge düzeni ve uygulama atamaları |

Bölge düzeninin bir `name` alanı ve `zones` listesi vardır. Her bölge, monitörün çalışma alanının yüzdesi olarak `[x, y, genişlik, yükseklik]` biçimindedir. Hazır düzenler: `halves`, `thirds`, `two-thirds-left`, `grid-2x2`. Hazır bir düzenle aynı adı taşıyan kendi düzeniniz onun yerine geçer.

Profilde `name`, `monitors` (monitör numarası → düzen adı; listede olmayan monitör `halves` kullanır) ve `apps` (`exe`, `monitor`, `zone`) bulunur. Atanan uygulamalar açıldıklarında, profil etkinleşince ve yeniden döşemede bölgelerine konur. Tile uygulama başlatmaz.

Monitör numaraları: birincil monitör 1, diğerleri soldan sağa, sonra yukarıdan aşağıya.

Örnek için İngilizce bölümdeki `manual` örneğine bakın.

#### Görünüm

| Anahtar | Varsayılan | Anlamı |
|---|---|---|
| `border` | | Kenarlık renkleri ve köşeler |
| `border.enabled` | `true` | false ise kenarlıklar Windows'un renginde kalır |
| `border.active_color` | `"#89b4fa"` | Odaktaki pencerenin kenarlığı |
| `border.inactive_color` | `"default"` | Diğer yönetilen pencerelerin kenarlığı |
| `border.floating_color` | `"default"` | Yüzen pencerelerin kenarlığı |
| `border.corners` | `"default"` | `"default"`, `"round"`, `"small"` ya da `"square"` |
| `opacity` | | Pencere saydamlığı |
| `opacity.active` | `1.0` | Odaktaki pencere (0.1–1.0, 1.0 tamamen opak) |
| `opacity.inactive` | `1.0` | Diğer yönetilen pencereler |
| `opacity.floating` | `1.0` | Yüzen pencereler |
| `opacity.exclude` | `[]` | Hep opak kalacak exe adları; oyunlar, video oynatıcılar gibi |

Renkler `"#RRGGBB"`, `"default"` (Windows'un rengi) ya da `"none"` (kenarlık yok) olabilir.

#### Kurallar

`rules` bir listedir. Her kural `exe`, `class` ve `title` alanlarına göre eşleşir (en az biri gerekli; verilen tüm alanlar tutmalı) ve ilk eşleşen kural geçerli olur. `exe` ve `class` tam eşleşir, `title` başlığın herhangi bir parçasıyla eşleşir; hepsi büyük-küçük harf duyarsızdır.

| Alan | Anlamı |
|---|---|
| `action` | `"float"`, `"ignore"` (Tile pencereye hiç dokunmaz) ya da `"tile"` (normalde yüzecek pencereyi de döşer). Yazılmazsa Tile pencerenin şekline göre karar verir |
| `monitor` | Pencerenin açılınca gideceği monitör numarası |

#### Kısayollar

`keys` bir kısayolu bir eyleme bağlar. Kısayol, değiştirici tuşlar (`win`, `ctrl`, `alt`, `shift`) ve bir tuştan (`a`–`z`, `0`–`9`, `f1`–`f24`, `left`, `right`, `up`, `down`, `space`, `enter`, `escape`, `tab`, `backspace`) oluşur, `+` ile birleştirilir.

Eylemler: `focus <yön>`, `move <yön>`, `resize <yön>` (yön: `left`, `right`, `up`, `down`), `toggle float`, `fullscreen`, `zone <1-9>`, `profile next`, `retile`, `pause`, `reload`; bir kısayolu kapatmak için `none`.

`keys` yazıldığında varsayılan kısayolların tamamının yerine geçer. Oluşturulan dosya tüm varsayılanları zaten listeler; o listeyi düzenleyin.

### Tepsi ve komut satırı

Tepsi menüsü modu gösterir; *Duraklat*, *Yeniden döşe*, *Config'i aç*, *Log klasörünü aç* ve *Çıkış* sunar. Tile açıkken `tile.exe`'yi yeniden çalıştırmak config'i yeniden yükler. `tile.exe --quit` çalışan kopyayı düzgünce kapatır.

### Veriler

| Yol | İçerik |
|---|---|
| `%USERPROFILE%\.config\aea\.tile\config.json` | Ayarlar |
| `%USERPROFILE%\.config\aea\.tile\tile.log` | Log, 1 MB'da döndürülür |
| `%LOCALAPPDATA%\tile\tile.exe` | Program |

Duraklatmak ya da çıkmak, tüm kenarlık rengi, köşe ve saydamlık değişikliklerini geri alır.

### Bilinen sınırlar

- Bu ilk sürüm. Şimdiye kadar yalnızca tek monitörde denendi. Birden fazla monitör, farklı DPI'lar ve yönetici olarak çalışan pencereler kodda ele alınıyor ama gerçek donanımda henüz denenmedi. Bir sorun çıkarsa lütfen issue açın.
- Tile çalışırken Windows Snap kısayollarını devralır (bkz. [Varsayılan kısayollar](#varsayılan-kısayollar)). Geri almak için Tile'ı duraklatın ya da kapatın.
- Windows 10'da kenarlık rengi ve köşe ayarı yoktur.
- Pencereler fareyle bölgelere bırakılamaz; bölgeler klavyeyle kullanılır.
- `tile.exe` kod imzalı değildir; ilk çalıştırmada SmartScreen ya da antivirüs uyarı verebilir.
- Kısayolları yakalamak için Tile düşük seviyeli bir klavye kancası kullanır. Tuşlar yalnızca kısayollarınızla karşılaştırılır: hiçbir zaman loglanmaz, saklanmaz ya da gönderilmez; Tile hiçbir ağ bağlantısı kurmaz.
- Yönetici olarak çalışan pencereler, Tile de yönetici olarak çalışmıyorsa taşınamaz; Tile onları yüzer bırakır.
- Kenarlık kalınlığı değiştirilemez (kenarlığı Windows çizer). Kendi çerçevesini çizen bazı uygulamalarda kenarlık rengi görünmez.
- Çalışma alanı yok: bu, başka bir aea aracı olan Spaces'ın işi. Windows sanal masaüstü değişince pencereler düzene yeniden girer, sıraları değişebilir.
- Pencere animasyonu yok: başka programların pencerelerini adım adım taşımak titrer.
- Tile zorla kapatılırsa (Görev Yöneticisi) kenarlık ve saydamlık değişiklikleri, Tile yeniden açılıp kapatılana kadar kalır.

### Kaldırma

```powershell
irm https://raw.githubusercontent.com/akiciemir/tile/main/uninstall.ps1 | iex
```

Programı, otomatik başlatma kaydını, kısayolu ve `%USERPROFILE%\.config\aea\.tile` klasörünü siler. Config'inizi korumak için `.\uninstall.ps1 -KeepData` çalıştırın.

### Derleme ve test

```powershell
cargo build --release
cargo test
```

### Lisans

GPL-3.0-only. Ayrıntılar [LICENSE.md](LICENSE.md) dosyasında.
