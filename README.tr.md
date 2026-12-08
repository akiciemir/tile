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
    Windows için klavyeyle yönetilen döşemeli pencere yöneticisi. Hyprland tarzı otomatik döşeme ya da elle bölgeler, tek bir config dosyasından seçilir.
    <br />
    <a href="#usage"><strong>Belgelere göz at »</strong></a>
    <br />
    <br />
    <a href="https://github.com/akiciemir/tile/releases/latest">İndir</a>
    &middot;
    <a href="https://github.com/akiciemir/tile/issues/new?labels=bug">Hata Bildir</a>
    &middot;
    <a href="https://github.com/akiciemir/tile/issues/new?labels=enhancement">Özellik İste</a>
    <br />
    <a href="README.md">English</a> | Türkçe
  </p>
</div>

<details>
  <summary>İçindekiler</summary>
  <ol>
    <li><a href="#about-the-project">Proje Hakkında</a><ul><li><a href="#built-with">Kullanılan Teknolojiler</a></li></ul></li>
    <li><a href="#getting-started">Başlarken</a><ul><li><a href="#prerequisites">Gereksinimler</a></li><li><a href="#installation">Kurulum</a></li></ul></li>
    <li><a href="#usage">Kullanım</a></li>
    <li><a href="#roadmap">Yol Haritası</a></li>
    <li><a href="#contributing">Katkı</a></li>
    <li><a href="#license">Lisans</a></li>
    <li><a href="#contact">İletişim</a></li>
    <li><a href="#acknowledgments">Teşekkürler</a></li>
  </ol>
</details>

<a id="about-the-project"></a>

## Proje Hakkında

### Özellikler

- **İki mod.** `auto` her yeni pencereyi kendiliğinden döşer (dwindle ya da master-stack). `manual` pencerelere, siz kısayolla bir bölgeye gönderene kadar dokunmaz.
- **Önce klavye.** Fareye dokunmadan odak değiştirme, takas, boyutlandırma, yüzdürme, tam ekran ve monitörler arası taşıma.
- **Bölgeler ve profiller.** Her monitör için kendi bölgelerinizi tanımlar, profillerde toplar, uygulamaları bölgelere atarsınız.
- **Pencere kuralları.** Pencereleri exe, sınıf ya da başlığa göre yüzdürür, yok sayar, zorla döşer ya da bir monitöre gönderir.
- **Görünüm.** Etkin, etkin olmayan ve yüzen pencere için kenarlık rengi, yuvarlak ya da köşeli kenarlar, saydamlık.
- **Her şey `config.json` ile özelleştirilebilir**, değişiklikler dosyayı kaydettiğiniz an uygulanır.
- Birden fazla monitör, farklı DPI'lar ve görev çubuğunun yer değiştirmesi için yapıldı (bkz. [Bilinen sınırlar](#bilinen-sınırlar)). Duraklatma, yeniden döşeme ve config'e hızlı erişim sunan tepsi ikonu.
- `aea-win11-tools` ailesinin parçası.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="built-with"></a>

### Kullanılan Teknolojiler

* [![Rust][Rust-badge]][Rust-url]
* [![Win32][Win32-badge]][Win32-url]

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="getting-started"></a>

## Başlarken

<a id="prerequisites"></a>

### Gereksinimler

- Windows 10 ya da 11, x64. Kenarlık rengi ve köşe stili Windows 11 ister.
- Kaynaktan derlemek için Rust 1.88 ya da üstü.

<a id="installation"></a>

### Kurulum

```powershell
irm https://raw.githubusercontent.com/akiciemir/tile/main/install.ps1 | iex
```

`tile.exe` dosyasını `%LOCALAPPDATA%\tile` altına koyar, Windows ile başlatır ve Başlat menüsüne kısayol ekler. Klonlanmış repoda `.\install.ps1 -FromSource` yerel kodu derleyip kurar.

#### Kaldırma

```powershell
irm https://raw.githubusercontent.com/akiciemir/tile/main/uninstall.ps1 | iex
```

Programı, otomatik başlatma kaydını, kısayolu ve `%USERPROFILE%\.config\aea\.tile` klasörünü siler. Config'inizi korumak için `.\uninstall.ps1 -KeepData` çalıştırın.

#### Derleme ve test

```powershell
cargo build --release
cargo test
```

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="usage"></a>

## Kullanım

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

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="roadmap"></a>

## Yol Haritası

- [x] Otomatik mod (dwindle, master) ve profilli elle bölgeler
- [x] Pencere kuralları, kenarlık, köşe ve saydamlık
- [x] config.json canlı yeniden yükleme
- [ ] Çoklu monitör ve farklı DPI ile deneme

Önerilen özelliklerin (ve bilinen sorunların) tam listesi için [açık issue'lara](https://github.com/akiciemir/tile/issues) bakın.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="contributing"></a>

## Katkı

Katkılarınızı bekliyoruz. Önce [CONTRIBUTING.md](CONTRIBUTING.md) dosyasını (İngilizce) okuyun, sonra:

1. Projeyi fork edin
2. Özellik dalınızı açın (`git checkout -b feature/AmazingFeature`)
3. Değişikliklerinizi commit edin (`git commit -m 'feat: add AmazingFeature'`)
4. Dalı push edin (`git push origin feature/AmazingFeature`)
5. Bir Pull Request açın

### En çok katkı verenler:

<a href="https://github.com/akiciemir/tile/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=akiciemir/tile" alt="contrib.rocks image" />
</a>

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="license"></a>

## Lisans

GPL-3.0 lisansıyla dağıtılır. Ayrıntılar için [`LICENSE.md`](LICENSE.md) dosyasına bakın.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="contact"></a>

## İletişim

Emir Akıcı - [akici.is-a.dev](https://akici.is-a.dev) - [@akiciemir](https://github.com/akiciemir)

Proje Bağlantısı: [https://github.com/akiciemir/tile](https://github.com/akiciemir/tile)

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="acknowledgments"></a>

## Teşekkürler

* [Hyprland](https://hyprland.org/) for the auto tiling idea
* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Img Shields](https://shields.io)

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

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
