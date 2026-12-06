# adafruit-feather-thinkink-discovery

This project explores the **Adafruit RP2040 Feather ThinkInk** board using Rust. It provides a set of working examples adapted specifically for this hardware's integrated e-Ink display and onboard sensors/LEDs.

## Project Creation

The project was initialized using the `rp2040-project-template`:

```bash
cargo generate --git https://github.com/rp-rs/rp2040-project-template
🤷   Project Name: adafruit-feather-thinkink-discovery
🔧   Destination: ~/src/adafruit-feather-thinkink-discovery ...
🔧   project-name: adafruit-feather-thinkink-discovery ...
🔧   Generating template ...
✔ 🤷   Which flashing method do you intend to use? · picotool
[ 1/17]   Done: .cargo/config.toml
...
✨   Done! New project created ~/src/adafruit-feather-thinkink-discovery
```

## Hardware Supported

- **Board**: [Adafruit RP2040 Feather ThinkInk](https://www.adafruit.com/product/5727)
- **Displays**: Seven panels across five controller ICs have been driven through the
  [`epdsi`](https://github.com/melastmohican/epdsi) framework from the onboard modular
  24-pin FPC connector, all verified on hardware — see [the panel examples](#16-22-e-paper-panels-via-epdsi).
  Two are also driven by the standalone drivers in this repo:
  - 1.54" Tri-Color (Red/Black/White) e-Paper display ([GDEM0154Z90](https://www.good-display.com/product/436.html)). Controller: **SSD1681**.
  - 2.13" Quad-Color (Red/Yellow/Black/White) e-Paper display ([Product 6373](https://www.adafruit.com/product/6373)). Controller: **JD79661**.
- **NeoPixel**: Onboard WS2812 (Power: GP20, Data: GP21).
- **LED**: Onboard Red LED (GP13).

## Examples

The following examples have been adapted for the ThinkInk hardware:

### 1. Blinky (`examples/blinky.rs`)

Blinks the onboard red LED (GPIO 13).

```bash
cargo run --example blinky
```

### 2. NeoPixel Rainbow (`examples/neopixel_rainbow.rs`)

Cycles through a smooth rainbow on the onboard NeoPixel.

```bash
cargo run --example neopixel_rainbow
```

### 3. SSD1681 e-Ink Text (`examples/ssd1681.rs`)

Displays text and basic geometric primitives on the integrated e-Ink display.

```bash
cargo run --example ssd1681
```

### 4. SSD1681 Tri-Color Image (`examples/ssd1681_image.rs`)

Displays a high-quality, dithered tri-color image (`mocha200x200.bmp`) on the e-Ink display.

```bash
cargo run --example ssd1681_image
```

### 5. JD79661 Quad-Color Text (`examples/jd79661.rs`)

Displays text and shapes in 4 colors (Black, White, Red, Yellow) on the 2.13" display ([Product 6373](https://www.adafruit.com/product/6373)).

```bash
cargo run --example jd79661
```

### 6. JD79661 Quad-Color Image (`examples/jd79661_image.rs`)

Displays a 4-color dithered image on the 2.13" JD79661 display.

```bash
cargo run --example jd79661_image
```

![ThinkINK JD79661 Quad-Color Image](thinkink_jd79661.jpg)

### 7. BME280 Sensor (`examples/bme280_i2c.rs`)

Reads temperature, humidity, and pressure from a BME280 sensor via the STEMMA QT (I2C1) port.

```bash
cargo run --example bme280_i2c
```

### 8. SSD1306 OLED Image (`examples/ssd1306.rs`)

Displays a 1-bit black and white image on an SSD1306 OLED via STEMMA QT.

```bash
cargo run --example ssd1306
```

### 9. SSD1306 OLED Text (`examples/ssd1306_text.rs`)

Displays text and graphic primitives on an SSD1306 OLED via STEMMA QT.

```bash
cargo run --example ssd1306_text
```

### 10. Combined BME280 + SSD1306 (`examples/bme280_ssd1306.rs`)

Reads data from the BME280 and displays live measurements on the SSD1306 OLED. Useful for seeing data without a hardware debugger.

```bash
cargo run --example bme280_ssd1306
```

### 11. SH1107 OLED Image (`examples/sh1107_i2c.rs`)

Displays a 1-bit black and white image on the Adafruit FeatherWing OLED - 128x64 OLED (SH1107).

**Hardware:**

- [Adafruit FeatherWing OLED - 128x64 OLED](https://www.adafruit.com/product/4650)

**Wiring:**

- Stack the FeatherWing on top of the Feather board using the header pins.

```bash
cargo run --example sh1107_i2c
```

### 12. USB Serial Defmt (`examples/usb_serial_defmt.rs`)

Demonstrates `defmt` logging over the board's native USB Serial port. This is ideal for high-performance logging without a hardware debugger.

**How to run:**

1. Put the board in BOOTSEL mode (hold BOOT, press RESET).
2. Run the example:

    ```bash
    cargo run --example usb_serial_defmt
    ```

3. In a **separate terminal**, decode the logs:

    ```bash
    cat /dev/cu.usbmodem* | defmt-print -e target/thumbv6m-none-eabi/debug/examples/usb_serial_defmt
    ```

### 13. USB Serial Log (`examples/usb_serial_log.rs`)

Simple text logging over USB Serial that works with `screen` or `minicom` (no decoder required).

```bash
cargo run --example usb_serial_log
```

### 14. GC9A01 SPI Image (`examples/gc9a01_spi.rs`)

Displays images (Ferris and Rust logo) on a 240x240 round LCD (GC9A01) via SPI1.

**Wiring:**

- **SCK**: GPIO 14
- **MOSI**: GPIO 15
- **CS**: GPIO 6
- **DC**: GPIO 5
- **RST**: GPIO 9

```bash
cargo run --example gc9a01_spi
```

![GC9A01 SPI Image](gc9a01.png)

### 15. GC9A01 SPI Text (`examples/gc9a01_spi_text.rs`)

Displays text and geometric shapes on a 240x240 round LCD.

```bash
cargo run --example gc9a01_spi_text
```

### 16-22. e-Paper panels via `epdsi`

![Seven e-paper panels driven by epdsi on one Feather RP2040 ThinkInk: GDEM0154Z90, GDEM0213B74, ZJY122250, GDEY0266Z90, SE0352N14, GDEY037T03, GDEQ0426T82](thinkink_epdsi.jpg)

*All seven driven by the same board through [`epdsi`](https://crates.io/crates/epdsi) — left to
right: `GDEM0154Z90` (SSD1681, 1.54" tri-color), `GDEM0213B74` (SSD1680, 2.13" mono), `ZJY122250`
(JD79661, 2.13" quad-color), `GDEY0266Z90` (SSD1680, 2.66" tri-color), `SE0352N14` (UC8253, 3.52"
tri-color), `GDEY037T03` (UC8253, 3.7" mono) and `GDEQ0426T82` (SSD1677, 4.26" mono). Seven panels,
five controller ICs, one 24-pin socket and no wiring — changing panel is a swap and a reflash.*


Seven panels driven through the [`epdsi`](https://crates.io/crates/epdsi) framework, all ported
from [`rust-rpico2-discovery`](https://github.com/melastmohican/rust-rpico2-discovery) with
everything above `main()` unchanged — only board bring-up, the BUSY pull and the reporting differ.
**All use the same 24-pin FPC socket, so testing another panel is a swap and nothing else.** Swap
with the board unpowered.

| # | Example | Panel | Controller |
| :-- | :--- | :--- | :--- |
| 16 | `ssd1681_gdem0154z90_epd` | 1.54" Tri-Color, 200x200 | SSD1681 |
| 17 | `ssd1680_gdem0213b74_epd` | 2.13" Mono, 122x250 | SSD1680 |
| 18 | `jd79661_zjy122250_epd` | 2.13" Quad-Color, 122x250. Logs the panel's `R70H` first (needs `epdsi` 0.8.1 or later; verified on the Feather RP2040 ThinkInk, 12 Oct 2026) | JD79661 |
| 19 | `ssd1680_gdey0266z90_epd` | 2.66" Tri-Color, 152x296 | SSD1680 |
| 20 | `uc8253_se0352n14_epd` | 3.52" Tri-Color, 240x360 | UC8253 |
| 21 | `uc8253_gdey037t03_epd` | 3.7" Mono, 240x416 | UC8253 |
| 22 | `ssd1677_gdeq0426t82_epd` | 4.26" Mono, 800x480 | SSD1677 |
| 23 | `uc8151d_gdew0215t12_epd` | 2.15" Mono, 112x208, four screens: full, whole-frame partial, two windowed partials (needs `epdsi` 0.9.1; runs in about 11 s, verified on this board) | UC8151D |
| 24 | `jd79661_gdey029f52_epd` | 2.9" Quad-Color, 128x296, two full refreshes with a 20 s rest. Logs the panel's `R70H` first (`83 02 01` on the `029SW-F52-B2` unit). Needs the `GDEY029F52` panel type, newer than `epdsi` 0.10.1; verified on this board, 5 Nov 2026, 15285 ms and 15293 ms | JD79661 |

```bash
cargo run --release --example ssd1681_gdem0154z90_epd   # and so on
```

**All seven are verified on hardware on this board**, each on the first attempt. Measured:

| Panel | Full refresh | Partial / fast |
| :--- | ---: | ---: |
| 1.54" Tri-Color (SSD1681) | 17881 ms | 17881 ms (windowed — no saving) |
| 2.13" Mono (SSD1680) | 3893 ms | 1017 ms (differential) |
| 2.13" Quad-Color (JD79661) | 20041 ms | — |
| 2.66" Tri-Color (SSD1680) | 20044 ms | 16176 ms (`FastFull`) |
| 3.52" Tri-Color (UC8253) | 17366 ms | — |
| 3.7" Mono (UC8253) | 2615 ms | 410 ms (`FastPartial`) |
| 4.26" Mono (SSD1677) | 3744 ms | 500 ms |

Two results worth drawing out. The **colour panels have no fast path** — the 1.54" windowed refresh
costs exactly what a full one does, because narrowing the RAM window reduces what is redrawn, not
what it costs. And the **two UC8253 panels both work here**, though
`xiao-esp32c3-blinky/BRINGUP.md` records them as not working at all; that module was later found
faulty, and these runs are evidence the driver was never the problem.

Each example's docs carry its measured output and, where one exists, the RP2350 figure beside it.
Two references disagree with this board — the 1.54"'s ~14 s and the 4.26"'s ~1000 ms partial — and
both are flagged as unresolved in the relevant example rather than quietly corrected.

#### Additional `epdsi` examples (added after the seven above; not yet in the timing table or photo)

| Example | Panel | Controller |
| :--- | :--- | :--- |
| `jd79660_gdem0154f51h_epd` | 1.54" Quad-Color, 200x200 | JD79660A |
| `ssd2681_gdem0154f61h_epd` | 1.54" Quad-Color, 200x200 (not the F51H: check the `0154SW-F61H-B2` sticker). Phase 1 `Ssd2681RefreshMode::Full`, phase 2 `Fast`, both timed. Needs `epdsi` 0.9.2 or later. Verified on the Feather RP2040 ThinkInk on 17 Oct 2026: Full 20593 ms, Fast 12342 ms (XIAO ESP32-C3: 20588 and 12338 ms) | SSD2681 |
| `jd79676_gdey0213f52_epd` | 2.13" Quad-Color, 122x250 (not the F51: check the `0213SW-F52-B2` sticker). It logs the panel's `R70H` revision first. Phase 2 refreshes with `Jd7966xRefreshMode::Fast` and needs `epdsi` 0.8.1 or later; verified on the Feather RP2040 ThinkInk on 12 Oct 2026: Full 15914 ms, Fast 10944 ms | JD79676A |
| `ist7163_gdem037f51_epd` | 3.7" Quad-Color, 240x416 (needs `epdsi` 0.7.1, verified on the Feather RP2040 ThinkInk) | IST7163 |
| `ssd1680_gdey0266z90_tri_epd` | 2.66" Tri-Color, `PageBufferPair` API | SSD1680 |
| `ssd1681_gdem0154z90_tri_epd` | 1.54" Tri-Color, `PageBufferPair` API | SSD1681 |
| `uc8253_se0352n14_tri_epd` | 3.52" Tri-Color, `PageBufferPair` API | UC8253 |
| `ssd1680_gdey0266t90_epd` | 2.66" Mono, 152x296 | SSD1680 |
| `ssd1680_gdey0266t90_gray4_epd` | 2.66" 4-level grayscale | SSD1680 |
| `ssd1685_gdey0266t90h_epd` | 2.66" Mono, 184x360 (a different glass from `GDEY0266T90`; needs `epdsi` 0.8.0) | SSD1685 |
| `ssd1683_gdey042t81_epd` | 4.2" Mono, 400x300 (needs `epdsi` 0.10.1) | SSD1683 |
| `ssd1683_gdey042t81_gray4_epd` | 4.2" 4-level grayscale on the built-in waveform (`Gray4Otp`) | SSD1683 |
| `ssd1677_gdeq0426t82_gray4_epd` | 4.26" 4-level grayscale | SSD1677 |
| `ssd1677_gdeq0426t82_macpaint` | 4.26" Mono, 800x480 landscape: 640x480 MacPaint canvas plus 361 windowed `0xFC` partial updates (handwriting animation) | SSD1677 |
| `uc8179_gdey075t7_epd` | 7.5" Mono, 800x480, a SeekInk HINK-T075A04 module through the `GDEY075T7` alias: ten labelled screens (full, fast, base map, partial, windowed partial). Needs `epdsi` 0.10.6 or later. Verified on this board, 5 Dec 2026: the panel's flex plugs into the ThinkInk ZIF as supplied. Measured: full 4.45 s, fast 2.4 s, windowed partial about 1.35 s | UC8179 |
| `uc8179_gdey075t7_gray4_epd` | 7.5" 4-level grayscale on the built-in waveform (`Uc8179RefreshMode::Gray4`). Needs `epdsi` 0.10.6 or later. Verified on this board, 5 Dec 2026: four distinct grays in order | UC8179 |
| `uc8179_gdey075t7_macpaint` | 7.5" Mono: 640x480 MacPaint canvas plus windowed partial updates, 5 points per update (73 updates at 853 ms each). Needs `epdsi` 0.10.6 or later. Verified on this board, 5 Dec 2026 | UC8179 |
| `ssd1680_gdem0213b74_gray4_epd` | 2.13" 4-level grayscale, 122x250 | SSD1680 |
| `ssd1680_gdey0213b74_epd` | 2.13" Mono, 122x250, the newer `GDEY0213B74` glass (flex `FPC-A002`). Needs `epdsi` 0.10.4 or later; verified on this board, 3 Dec 2026: Full 2197 ms, Partial 766 ms | SSD1680 |
| `ssd1680_gdey0213b74_gray4_epd` | 2.13" 4-level grayscale on the `GDEY0213B74`; verified on this board, 3 Dec 2026: four tones, 12573 ms per screen | SSD1680 |

The three `_tri_epd` entries are full-parity companions to their base example (`ssd1680_gdey0266z90_epd`,
`ssd1681_gdem0154z90_epd`, `uc8253_se0352n14_epd` — same phases, content, hardware) drawn entirely
through `PageBufferPair`/`TriColor` instead of two separate `PageBuffer`s and panel-specific ink
polarity choices; `jd79660_gdem0154f51h_epd` shares its SPI register table with
`jd79661_zjy122250_epd` (both wrap `Jd7966xController`). `GDEY0266T90::GRAY4` and
`GDEQ0426T82::GRAY4` are both Adafruit_EPD-sourced (not Good Display/Seeed/Waveshare material) —
see each panel's `epdsi` doc for the provenance note. `GDEQ0426T82`'s Gray4 mode is two-pass
(`Ssd1677RefreshMode::Gray4Preclear` then `Gray4`, with an LUT reload between), unlike
`GDEY0266T90`'s single-pass mode.

**Hardware status differs per entry — checked against each example's own doc comment, not
assumed:**
- The three `_tri_epd` variants: confirmed on this board, real measured output below.
- `ssd1677_gdeq0426t82_gray4_epd`: confirmed rendering four distinct gray levels on this board.
- `ssd1677_gdeq0426t82_macpaint`: confirmed on this board (17 Oct 2026): MacPaint canvas draws, then the
  handwriting animation plays.
- `ssd1680_gdey0266t90_epd`: **not yet confirmed on this board** — its doc comment only quotes an
  RP2350 reference figure and says it "logs its own measured timings," not that it has been run
  here.
- `ssd1685_gdey0266t90h_epd`: confirmed on this board (11 Oct 2026). Measured: Phase 1 Full
  1191 ms, Phase 2 partial 356 ms each (five updates), Phase 3 cleanup 1191 ms. Phase 4 `FastFull`
  measured 1678 ms against 1191 ms for Full, the same as on the Pico 2 and XIAO, so it is slower on
  this panel. Needs `epdsi` 0.8.0, so this
  repo carries a temporary `[patch.crates-io]` path override until that release.
- `ssd1683_gdey042t81_epd`: confirmed on this board (5 Nov 2026). Measured: Phase 1 Full 1585 ms,
  Phase 2 partial 411 ms each (five updates), Phase 3 cleanup 1585 ms, Phase 4 `FastFull` 1667 ms, so
  `FastFull` is slower than `Full` on this panel. Needs `epdsi` 0.10.1 or later.
- `ssd1683_gdey042t81_gray4_epd`: confirmed on this board (5 Nov 2026). Both screens render correctly;
  the `Gray4Otp` refresh takes about 2.4 s including the plane writes.
- `ssd1680_gdey0266t90_gray4_epd`: **explicitly not yet verified on hardware**, per its own doc
  comment ("This example is exactly that verification: run it, and see what actually lights up").
- `jd79660_gdem0154f51h_epd`: **explicitly not yet run on physical hardware**, per its own doc
  comment — written against a local, unreleased `epdsi` checkout, not yet flashed here.
- `ssd1680_gdem0213b74_gray4_epd`: confirmed rendering four distinct gray levels on this board,
  despite its panel being stamped `FPC-7528B` (see the example's own doc comment for why that
  revision was worth watching here specifically). The `_colstart` offset either doesn't apply to
  this unit or doesn't matter for Gray4; no shift was observed.

```text
=== GDEY0266Z90 2.66" Tri-Color, PageBufferPair (epdsi SSD1680, Feather RP2040) ===
Phase 1 Full: 20044 ms · Phase 3 FastFull: 16176 ms · Phase 4 BaseMap/Partial: 19905 ms
(same shape as ssd1680_gdey0266z90_epd's own numbers — only the buffer construction changed)

=== GDEM0154Z90 1.54" Tri-Color, PageBufferPair (epdsi SSD1681, Feather RP2040) ===
Phase 1 Full: 17881 ms (carried over from ssd1681_gdem0154z90_epd, not re-measured)

=== SE0352N14TNGA0 3.52" Tri-Color, PageBufferPair (epdsi UC8253, Feather RP2040) ===
Phase 1 panel test: 17366 ms · Phase 2 Full tri-color: 17365 ms
```

```bash
cargo run --release --example jd79660_gdem0154f51h_epd
cargo run --release --example ssd2681_gdem0154f61h_epd
cargo run --release --example ssd1680_gdey0266z90_tri_epd
cargo run --release --example ssd1681_gdem0154z90_tri_epd
cargo run --release --example uc8253_se0352n14_tri_epd
cargo run --release --example ssd1680_gdey0266t90_epd
cargo run --release --example ssd1680_gdey0266t90_gray4_epd
cargo run --release --example ssd1685_gdey0266t90h_epd
cargo run --release --example ssd1683_gdey042t81_epd
cargo run --release --example ssd1683_gdey042t81_gray4_epdcargo run --release --example ssd1677_gdeq0426t82_gray4_epd
cargo run --release --example ssd1680_gdem0213b74_gray4_epd
cargo run --release --example ssd1680_gdey0213b74_epd
cargo run --release --example ssd1680_gdey0213b74_gray4_epd
```

### 23. SSD1680 Partial-Refresh Bisect (`examples/epd_diag_partial.rs`)

Diagnostic rather than demo, for the 2.13" panel. Times three cases — full frame on `Full`, full
frame on `Partial`, and a banded window on `Partial` — so a partial-refresh fault can be narrowed
to the fast LUT or the windowed write. The same test exists in `rust-rpico2-discovery` and
`xiao-esp32c3-blinky`, so figures are directly comparable across hosts; that cross-host comparison
is what identified a failing XIAO ESP32-C3.

```bash
cargo run --release --example epd_diag_partial
```

### 24. SSD1680 Partial, Then Full With No `init` (`examples/epd_diag_partial_then_full.rs`)

Diagnostic for the 2.13" panel. After a `Partial` refresh the SSD1680 has been hard-reset, so this
checks whether going back to `Full` needs `init` again or only `set_refresh_mode(Full)`. It draws a
striped pattern with a block in each corner, goes `Partial` then `Full` with no `init`, and holds the
result for 20 seconds so it can be photographed. It then repeats with an `init` as the control. A
sideways shift or a different border colour in the no-`init` photo means the reset lost registers.

```bash
cargo run --release --example epd_diag_partial_then_full
```

### 25. SSD1677 Partial, Then Full With No `init` (`examples/epd_diag_partial_then_full_ssd1677.rs`)

The same check as example 24, for the 4.26" `GDEQ0426T82`. The SSD1677 partial path also hard-resets
the chip before the refresh, so this goes `Partial` then `Full` with no `init` and holds the result
for 20 seconds to photograph, then repeats with an `init` as the control. The pattern is native
800x480 bands with a block in each corner, so a wrong gate count or a shifted image shows up as
missing corner blocks. Swap panels with the board unpowered.

```bash
cargo run --release --example epd_diag_partial_then_full_ssd1677
```

> Examples 16-25 report over USB serial, logged live as each phase completes — see
> [Logging without a probe](#logging-without-a-probe).

## Flashing and logging

Two routes, in `.cargo/config.toml`. Only the first needs no extra hardware and no working
`picotool`, which is why it is the current default.

### 1. `elf2uf2-rs` — mass storage (default)

```toml
runner = "elf2uf2-rs -d"
```

```bash
# hold BOOT, press RESET, release BOOT — the RPI-RP2 volume appears
cargo run --example blinky
```

This converts the ELF to UF2 and copies it to the mounted `RPI-RP2` volume. That volume *is* the
RP2040 ROM bootloader's mass-storage interface, so this works whenever the board enumerates in
BOOT mode at all, with no debug hardware. The equivalent by hand, useful when `cargo run` is
unavailable:

```bash
elf2uf2-rs target/thumbv6m-none-eabi/debug/examples/<name> /tmp/fw.uf2
cp /tmp/fw.uf2 /Volumes/RPI-RP2/
```

`cp` will report `could not copy extended attributes` — that is macOS complaining about a FAT
volume, and it is harmless: the data blocks land first, the bootloader flashes them and reboots,
which is why the volume disappears mid-copy.

### 2. `picotool` — PICOBOOT

```toml
runner = "picotool load --update --verify --execute -t elf"
```

Uses a *different* bootloader interface from route 1 — vendor-specific USB over libusb rather than
mass storage. **Known broken here:** picotool v2.3.0 on Apple Silicon segfaults (exit 139) on any
command touching USB, `picotool info` included. Its file-only paths such as `uf2 convert` still
work, so the fault is in its USB layer rather than the binary as a whole. Check with:

```bash
picotool info; echo "exit=$?"   # 139 means the segfault is still there
```

Note that `picotool info | head` masks this — you get `head`'s exit code, not picotool's.

### Logging without a probe

This board has no way to reach RTT: unlike the plain Feather RP2040, which has solderable
SWCLK/SWDIO pads and an unpopulated 2×5 0.05" debug header footprint on the back, the ThinkInk
variant (product 5727) has neither — confirmed against Adafruit's own pinouts and schematic for
this specific board. There is no `probe-rs`/SWD route here at all, not even one that needs
soldering. `defmt-bbq` over USB CDC is the only logging path — see `usb_serial_defmt.rs` and the
eight e-paper examples.

USB CDC needs `usb_dev.poll()` every few milliseconds, and an e-paper refresh blocks for seconds
at a time. The e-paper examples solve this by servicing USB on the RP2040's **second core**
(`src/usb_report.rs`): core1 brings USB up and polls it independently of whatever core0 is doing,
so the serial device enumerates within about a second of boot regardless of how long the panel
work takes, and each phase's `defmt::info!` line reaches the host live as it completes — not
buffered until the run finishes.

> **`zsh: no matches found: /dev/cu.usbmodem*` right after flashing just means enumeration hasn't
> finished yet** — it should clear within a second or two now, not the length of the panel run. If
> it doesn't clear quickly, confirm the board was actually in bootloader mode before flashing (see
> route 1 above).
>
> Note the wait loop below is deliberately glob-free. In zsh an unmatched glob is a hard error
> raised by the shell *before* the command runs, so `ls /dev/cu.usbmodemEPD* 2>/dev/null` prints
> `no matches found` on every iteration and never executes `ls` — the redirect cannot suppress a
> message the shell itself emits, and the `&& break` never fires. Listing `/dev` and grepping
> avoids expansion entirely and works the same in bash and zsh.

Only the ELF path changes between examples:

```bash
until ls /dev | grep -q "^cu\.usbmodemEPD"; do sleep 1; done
cat /dev/cu.usbmodemEPD* | defmt-print -e target/thumbv6m-none-eabi/release/examples/<name>
```

`cat` does not exit on its own — Ctrl-C once the output has printed. The frames are binary, so
`screen` shows garbage; `defmt-print` is required, and it must be given the **matching** ELF —
a mismatch produces garbled or missing lines rather than an error. Every example here is run
with `--release`, so the ELF path only ever differs in its final component.

### Identifying which firmware is on the board

Every example uses the **same USB serial** (`EPD`), so the device node is always
`/dev/cu.usbmodemEPD*` and the command above never changes — no per-example lookup table, and
nothing to remember as more panels are added.

Identification lives in the USB **product string** instead, which does not affect the device name:

```bash
ioreg -r -c IOUSBHostDevice -l | grep -o '"USB Product Name" = "Feather[^"]*"'
# "USB Product Name" = "Feather RP2040 GDEY0266Z90"
```

New examples should follow the same pattern: keep `.serial_number("EPD")`, and put the panel or
purpose in `.product("Feather RP2040 <thing>")`. The first decoded log line should name it too, so
the information survives even if you only have the log.

## Utilities

### Image Conversion Scripts

#### Tri-Color (1.54" SSD1681)

```bash
cd examples
./convert_bmp_tri.sh my_image.jpg output.bmp
```

#### Quad-Color (2.13" JD79661)

```bash
cd examples
./convert_bmp_quad.sh my_image.jpg output.bmp
```

## Development Features

- **panic-probe**: Provides detailed crash reports over RTT.
- **defmt**: High-efficiency logging for embedded systems.
- **picotool**: Seamless deployment using BOOTSEL mode (via USB).
