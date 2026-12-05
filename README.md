# larp — klavye/fare ve klavye tuş gösterimi

CNF'nin **larp** derlemesine, **Darner** derlemesinden iki özelliğin taşınmış halidir:

- **Klavye ve fare desteği**: tuşlar ve fare oyuna bir kol gibi verilir (fare = sağ çubuk).
- **Klavye tuş gösterimi**: oyunun ekranda gösterdiği Xbox tuş resimleri, atanmış klavye
  tuşları olarak çizilir.

Başka hiçbir şey değiştirilmedi. emretascii'nin Türkçe yaması ([gta6-tr-yama](https://github.com/emretascii/gta6-tr-yama)) bu derlemeyle birlikte
çalışır; nasıl ekleneceği [aşağıda](#türkçe-yama-isteğe-bağlı) anlatılır.

larp, bir Xbox Series oyununu kullanıcının kendi dosyalarından Windows'ta çalıştıran bir
uyumluluk katmanıdır.

**Bu depoda oyuna ait hiçbir dosya, kod ya da içerik yoktur.** Oyunun kendi kopyası gerekir.
Oyunun geliştiricisi ya da yayıncısıyla bir bağı yoktur.

> **Series S notu:** Oyun Series S olarak (`series-s.cmd`) açıldığında en fazla **1920x1080**
> çözünürlükle çalışır. `data\<oyun kimliği>\settings.ini` dosyasındaki (örnek:
> `data\7952987A\settings.ini`) `resolution` satırında daha yüksek bir çözünürlük yazıyorsa oyun
> çöker. Satırı boş bırakıp (`resolution = `) oyunu yeniden başlatınca düzelir.

## Emeği geçenler

- **larp — CNF.** Bu deponun temeli CNF'nin yaptığı ve kaynağını paylaştığı larp derlemesidir.
  İlk commit, CNF'nin paylaştığı kaynağın dokunulmamış halidir; buradaki her şey onun üzerine
  kuruludur. CNF'nin kendi İngilizce README'si [README.en.md](README.en.md) dosyasında durur.
- **[VIctory](https://github.com/Marvisak/VIctory) — Marvisak ve katkıda bulunanlar.** larp'ın
  (ve Darner'ın) temeli: yükleyici, çalışma zamanı servisleri, Direct3D 12 arka ucu ve
  gölgelendirici çevirici.
- **Darner — Darner ekibi ve katkıda bulunanlar.** Klavye/fare girdisi (`mnk`) ve tuş gösterimi
  (`prompts`, `gfx`, `pad`) kodları Darner'dan alınıp larp'a uyarlandı. Darner,
  [foxhound](https://github.com/readmet3xt-lab/foxhound) (readmet3xt-lab) üzerine kuruludur.
- **[XCL](https://github.com/ivall/xcl) — ivall ve katkıda bulunanlar** (GPL-2.0-only). CNF'nin
  README'sinde belirttiği gibi, aynı oyunun başka bir katmanda nasıl davrandığına bakmak için
  kaynak olarak kullanılmıştır.
- **[gta6-tr-yama](https://github.com/emretascii/gta6-tr-yama) — emretascii** (MIT). Türkçe yama.
  Bu depoda dosyası yoktur; [aşağıda](#türkçe-yama-isteğe-bağlı) nasıl ekleneceği anlatılır.

larp, VIctory ve Darner GPL-3.0-or-later lisanslıdır; bu depo da öyle.

## Gerekenler

- Windows 10/11 x64 ve güncel sürücülü bir NVIDIA ekran kartı.
- Oyunun kendi Xbox Series dosyaları (içinde `game_scarlett_master.exe` olan klasör).
- **CNF'nin larp release paketi.** Bu depo yalnızca kaynağı ve `larp.exe`'yi içerir; oyunun
  çalışması için gereken diğer dosyalar CNF'nin paketinden gelir ve burada **yoktur**:

  | Paketteki dosya | Ne işe yarar |
  |---|---|
  | `bin\dlss\` (`nvngx_dlss.dll`, `nvngx_dlssd.dll`, `nvngx_dlssg.dll`) | DLSS ve DLSS kare üretimi |
  | `bin\fsr\` (`amd_fidelityfx_*.dll`) | FSR ve FSR kare üretimi |
  | `bin\D3D12\` (`D3D12Core.dll`, `d3d12SDKLayers.dll`) | Direct3D 12 çalışma zamanı |
  | `bin\SDL3.dll`, `bin\msvcp140.dll`, `bin\vcruntime140*.dll` | Kol girdisi ve C++ çalışma zamanı |
  | `bin\shader-replace\` | Derlenmiş yedek gölgelendiriciler (bunlar olmadan `larp.exe` açılmaz) |
  | `bin\launch.ps1`, `configure.cmd`, `series-x.cmd`, `series-s.cmd`, `options.ini` | Başlatıcı ve ayarlar |

## Kurulum

1. **CNF'nin larp release paketini** bir klasöre aç (örnek: `C:\Oyun\larp`).
2. Bu deponun [Releases](../../releases) sayfasından **`larp-kbm-win64.zip`** dosyasını indir.
3. Zip'i paketin klasörüne aç ve "üzerine yaz" de. Yalnızca `bin\larp.exe` değişir.
   Geri dönebilmek için önce paketteki `bin\larp.exe` dosyasını `larp.orig.exe` adıyla
   kopyalaman iyi olur.
4. İlk kurulumda **`configure.cmd`** çalıştır ve oyunun klasörünü göster.
5. **`series-x.cmd`** ile başlat (Series S olarak görmesi için `series-s.cmd`).

Paketi zaten kullanıyorsan yalnızca 2. ve 3. adım yeterlidir; kayıtların ve ayarların
(`data\`, `cache\`) yerinde kalır.

İlk açılışlarda gölgelendiriciler çevrildiği için yüklemeler yavaştır. Oyun içinde F9 performans
panelini, F10 ayar menüsünü (DLSS/FSR, kare üretimi, Reflex) açar; bunlar CNF'nin paketindeki
gibidir.

> Bu exe, CNF'nin 5 Aralık 2026'da paylaştığı kaynaktan derlendi ve aynı tarihli paketle
> denendi. Daha eski ya da daha yeni bir paketle uyuşmayabilir.

## Tuşlar

Tuşlar **`data\bindings.ini`** dosyasındadır (paketin klasöründe). Dosya ilk açılışta
varsayılanlarla yazılır; oyun kapalıyken Not Defteri ile düzenlenir, değişiklik sonraki açılışta
geçerli olur. Ekrandaki tuş resimleri de bu dosyaya göre çizilir.

Varsayılanlar:

| Klavye / fare | Kol karşılığı |
|---|---|
| W A S D | Sol çubuk (hareket) |
| Fare | Sağ çubuk (bakış) |
| Sol tık / sağ tık | RT / LT |
| Shift veya Enter | A |
| R veya Backspace | B |
| Space | X |
| F | Y |
| Tab / Q | LB / RB |
| Ctrl / orta tık | LS / RS |
| Esc / V | Menu / View |
| Ok tuşları | D-pad |

Dosyanın yazımı:

```ini
# KolTuşu = Tuş, İkinciTuş
Y = F
A = Shift, Enter
RT = Mouse1
Sensitivity = 0.135
Enabled = 1
```

- **Kol tuşları (sol taraf):** `A B X Y LB RB LT RT LS RS Menu View`,
  `DpadUp DpadDown DpadLeft DpadRight`, `MoveUp MoveDown MoveLeft MoveRight` (sol çubuk),
  `LookUp LookDown LookLeft LookRight` (sağ çubuğu tuşla itmek için).
- **Tuş adları (sağ taraf):** `A`–`Z`, `0`–`9`, `Space Shift Ctrl Alt Tab Enter Esc Backspace`,
  `Up Down Left Right`, `Mouse1` (sol) `Mouse2` (sağ) `Mouse3` (orta) `Mouse4 Mouse5`,
  `WheelUp WheelDown`, ya da `0x70` (F1) gibi bir Windows tuş kodu.
- **`Sensitivity`:** fare hassasiyeti; büyüdükçe hızlanır.
- **`Enabled = 0`:** klavye/fareyi ve tuş gösterimini kapatır; oyun kol ile eskisi gibi oynanır.

Dosyada yazım hatası olursa klavye/fare o açılışta kapalı kalır ve `logs\play.log` içindeki
`mouse and keyboard: off, ...` satırı hatayı söyler.

`Enabled = 1` iken kol takılı olsa da ekranda klavye tuşları görünür.

### Dosyada olmayan tuşlar

Darner'daki gibi, dosyada bağlamadığın bazı tuşların yerleşik bir işlevi vardır. Bir tuşu dosyada
bağlarsan o tuş yalnızca dosyada yazanı yapar; bağlamadıkların aşağıdaki işlevini korur.
Varsayılan dosyayla şunlar da çalışır:

| Klavye | Kol karşılığı |
|---|---|
| E | RB |
| X / Y | X / Y |
| H | RS |
| Z / C | LT / RT |
| I J K L | Sağ çubuk (bakış) |

Yerleşik tuşların tamamı: `Esc` Menu, `Tab` View, `Enter` ve `Space` A, `Backspace` ve `R` B,
`X` X, `Y` Y, ok tuşları D-pad, `Q` LB, `E` RB, `F` ve `Shift` LS, `H` ve `Ctrl` RS, `Z` LT,
`C` RT, `W A S D` sol çubuk, `I J K L` sağ çubuk.

### Araç kullanırken

Sürücü koltuğundayken tuşlar Darner'daki gibi değişir:

| Klavye / fare | Araçta |
|---|---|
| W | Gaz (RT) |
| S | Fren / geri (LT) |
| A / D | Direksiyon (sol çubuk) |
| Sol tık / sağ tık | RB / LB (tetik çekmez) |
| Sol Shift / sol Ctrl | Sol çubuğu ileri / geri iter (dosyadaki işleviyle birlikte) |

Yaya, yolcu ya da uçak/helikopter pilotuyken tuşlar yukarıdaki tablolardaki gibidir. Koltuk,
oyunun belleğinden okunur; yalnızca oyunun **Series X 1.0.2.1** derlemesinde çalışır, başka bir
derlemede `W`/`S` araçta da sol çubuğu iter.

## Çalıştığını doğrulama

Oyunu açtıktan sonra `logs\play.log` içinde şu satırlar olmalı:

```
mouse and keyboard: on, keys from ...\data\bindings.ini
keys           driving keys: the vehicle seat is read
prompts        keyboard keys: hook placed
prompts: the title loads the icon movie with key caps
```

Araca binip inerken `mouse and keyboard: vehicle seat changed` satırı da yazılır.

İkinci satır yerine `prompts        gamepad pictures: ...` yazıyorsa tuş gösterimi devreye
girmemiştir (oyun yine de açılır, klavye/fare çalışır). Tuş gösterimi yalnızca oyunun
**Series X 1.0.2.1** derlemesi için tanımlıdır.

## Türkçe yama (isteğe bağlı)

Oyunun metinlerini Türkçeleştiren
**[gta6-tr-yama](https://github.com/emretascii/gta6-tr-yama)** (emretascii, açık kaynak, MIT) bu
derlemeyle birlikte çalışır. Yama ayrı bir projedir ve emretascii'nin emeğidir; dosyaları **bu
depoda yoktur**, kendi sayfasından indirilir. İki parçadan oluşur: `winmm.dll` ve içinde çeviri
dosyaları (`*.tsv`) ile `tr_yama.ini` bulunan `tr_yama` klasörü.

Kurulum:

1. Yamanın [Releases](https://github.com/emretascii/gta6-tr-yama/releases) sayfasından
   `GTA6-TR-Yama.zip` dosyasını indir ve aç.
2. İçindeki **`winmm.dll`** dosyasını ve **`tr_yama`** klasörünü paketin **`bin\`** klasörüne,
   `larp.exe`'nin yanına kopyala:

   ```
   larp\
     bin\
       larp.exe
       winmm.dll        <- yamadan
       tr_yama\         <- yamadan
         tr_yama.ini
         01_ui_prompts.tsv ...
     series-x.cmd
   ```

   Paketin kök klasörüne (`series-x.cmd`'nin yanına) konursa yama **yüklenmez**; `larp.exe`
   yalnızca kendi yanındaki `winmm.dll` dosyasını görür.
3. Oyunu her zamanki gibi `series-x.cmd` ile başlat.

Çalıştığını `bin\tr_yama\tr_yama.log` dosyasından görebilirsin:

```
[gta6-tr-yama] hook installed | base=... call_site=... trampoline=...
[gta6-tr-yama] active | dir=...\bin\tr_yama | enabled=true | ... | files=7 | entries=...
[gta6-tr-yama] first Turkish translation served (hash=...)
```

- `skipped large module ... (bytes differ)` yazıyorsa yama oyunun bu sürümüyle uyuşmuyordur.
- Log hiç oluşmuyorsa `winmm.dll` yanlış klasördedir.

Ayarlar `bin\tr_yama\tr_yama.ini` dosyasındadır: `enabled = 0` yamayı kapatır (İngilizce),
`safe_font = 1` oyun fontunda olmayan harfleri (ğ, ş, ı, İ) en yakın harfle değiştirir.
Yamayı tümden kaldırmak için `bin\winmm.dll` dosyasını silmek yeter.

> 5 Aralık 2026 tarihli CNF paketi ve oyunun Series X 1.0.2.1 derlemesiyle denendi; klavye/fare
> ve tuş gösterimiyle birlikte çalışıyor. Yama VIctory için yazılmıştır; larp ile çalışması
> yapımcısının verdiği bir söz değildir, sorun olursa önce `tr_yama.log` dosyasına bak.
> `winmm.dll` oyunla birlikte çalışan bir programdır: yalnızca yapımcısının kendi sayfasından indir.

## Geri alma

- Türkçe yamayı kaldırmak: `bin\winmm.dll` dosyasını sil.
- Klavye/fareyi ve tuş gösterimini kapatmak: `data\bindings.ini` içinde `Enabled = 0`.
- Eski programa dönmek: yedeklediğin `bin\larp.orig.exe` dosyasını `bin\larp.exe` olarak geri
  kopyala.

## Taşınmayanlar

Darner'da olup buraya taşınmayanlar:

- Birebir (1:1) fare nişanı. Burada fare sağ çubuğu taklit eder; his gerçek fare nişanı gibi
  olmayabilir.
- Harita ve menülerde fare imleci.
- Araçtayken harita ve silah çarkı açıkken Darner'ın yaptığı özel tuş davranışları. Araçta
  haritada `W`/`S` gaz/fren olarak gidebilir.
- Araç içi tuş ipuçları: ekranda gaz/fren için hâlâ fare tuşları görünür, gerçekte `W`/`S` çalışır.
- PlayStation tuş gösterimi.
- Oyun içi F1 tuş atama menüsü (tuşlar yalnızca `bindings.ini` ile değişir).

## Kaynaktan derleme

Gerekenler: Windows 10/11 x64, Rust (`rust-toolchain.toml` sürümü sabitler), bir C++17
derleyicisi (Visual Studio Build Tools) ve `dxc` (Windows SDK ile gelir).

```powershell
cargo build --release -p larp
```

Çıkan `target\release\larp.exe` dosyasını CNF paketinin `bin\` klasörüne kopyala. Exe tek başına
çalışmaz: yanında paketin `shader-replace` klasörünü ve diğer dosyalarını arar. Depodaki
`dist\larp.exe` bu derlemenin hazır halidir.

Testler:

```powershell
cargo test --release -p larp-core -p larp-formats -p larp-game
cargo test --release -p larp-hle gameinput
```

## Neler değişti

İlk commit CNF'nin kaynağıdır; taşıma ondan sonraki commit'lerdedir
(`git diff` ile ilk commit'e karşı görülebilir).

- Yeni: `crates/larp-hle/src/modules/gameinput/mnk.rs` ve `bindings.ini` (klavye/fare).
- Yeni: `crates/larp-hle/src/modules/gameinput/seat.rs` (sürücü koltuğunu okuma; Darner'ın
  `mousehook.rs` dosyasından, yalnızca bellek okumaları, kanca yok).
- Yeni: `crates/larp-game/src/prompts.rs`, `prompts/font.rs`, `prompts/hook.rs`,
  `crates/larp-formats/src/gfx.rs`, `crates/larp-core/src/pad.rs` (tuş gösterimi).
- Değişen: `crates/larp-hle/src/modules/gameinput.rs`, `lifecycle.rs`, `settings.rs`,
  `settings/menu.rs`, `crates/larp-loader/src/windows.rs`, `apps/larp/src/run.rs`.

## Lisans

GPL-3.0-or-later. Bkz. [LICENSE](LICENSE).
