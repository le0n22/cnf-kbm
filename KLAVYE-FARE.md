# Klavye/fare ve klavye tuş gösterimi (Darner'dan taşıma)

Bu depo, CNF `larp` kaynağına Darner derlemesinden iki özelliğin
taşınmış halidir. Başka hiçbir şey değiştirilmedi. Lisans: GPL-3.0-or-later (CNF ve Darner ile aynı).

- **Klavye ve fare**: `bindings.ini` içindeki tuşlar ve fare, oyuna bir kol gibi verilir
  (fare = sağ çubuk).
- **Klavye tuş gösterimi**: oyunun Xbox tuş resimleri, atanmış klavye tuşları olarak çizilir
  (yalnızca Series X 1.0.2.1 derlemesi için).

İlk commit dokunulmamış CNF kaynağıdır; ikinci commit taşımanın tamamıdır
(`git show --stat HEAD` ile görülebilir).

## Hazır exe

`dist/larp.exe` bu kaynaktan derlenmiş halidir (`cargo build --release -p larp`).
Mevcut CNF paketinde `bin\larp.exe` yerine konur; paket eskisi gibi `series-x.cmd` ile açılır.
Paketin geri kalanı (SDL3, DLSS/FSR dosyaları, `shader-replace`) bu depoda yoktur.

## Tuşlar

`<paket>\data\bindings.ini` — ilk açılışta varsayılanlarla yazılır, oyun kapalıyken düzenlenir.

- Satır biçimi: `KolTuşu = Tuş, İkinciTuş` (ör. `Y = F`, `A = Shift, Enter`, `RT = Mouse1`).
- Kol tuşları: `A B X Y LB RB LT RT LS RS Menu View`, `DpadUp/Down/Left/Right`,
  `MoveUp/Down/Left/Right`, `LookUp/Down/Left/Right`.
- Tuş adları: `A`–`Z`, `0`–`9`, `Space Shift Ctrl Alt Tab Enter Esc Backspace`,
  `Up Down Left Right`, `Mouse1`–`Mouse5`, `WheelUp`, `WheelDown`, ya da `0x70` gibi bir
  Windows tuş kodu.
- `Sensitivity`: fare hassasiyeti. `Enabled = 0`: özelliği kapatır.

## Taşınmayanlar

Darner'ın birebir fare nişanı, harita/menü fare imleci, PlayStation tuş gösterimi ve
F1 tuş atama menüsü.

## Değişen dosyalar

- `crates/larp-core/src/pad.rs`, `crates/larp-formats/src/gfx.rs` (yeni)
- `crates/larp-game/src/prompts.rs`, `prompts/font.rs`, `prompts/hook.rs` (yeni)
- `crates/larp-hle/src/modules/gameinput/mnk.rs`, `bindings.ini` (yeni)
- `crates/larp-hle/src/modules/gameinput.rs`, `lifecycle.rs`, `settings.rs`, `settings/menu.rs`
- `crates/larp-loader/src/windows.rs`, `apps/larp/src/run.rs`
