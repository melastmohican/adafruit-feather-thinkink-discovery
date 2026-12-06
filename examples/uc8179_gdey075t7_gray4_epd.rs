//! # GDEY075T7 7.5" 4-Level Grayscale (Gray4) E-Paper Example (`epdsi`)
//!
//! Companion to `uc8179_gdey075t7_epd` (1-bit monochrome): same board, panel and wiring, but it
//! drives the panel's **4-level grayscale** mode, White/Light/Dark/Black, through
//! `Uc8179RefreshMode::Gray4`. The unit is a SeekInk `HINK-T075A04-A0` module used through the
//! `GDEY075T7` alias.
//!
//! **Not yet bench verified.** Good Display's `A32-GDEY075T7-FP4G-20241217` demo ships
//! `EPD_Init_4G()` and `EPD_WhiteScreen_ALL_4G()`. The init is the fast init with a forced temperature
//! of `0x5F`, which the demo's comment says selects 4 Gray. There is no LUT upload. The two planes
//! carry the 2-bit pixel code: epdsi's `BlackWhite` plane goes to the chip's old plane and
//! `RedYellow` to the new plane, both with `Gray4Polarity::ADAFRUIT_SSD1677` (white is `1`).
//!
//! ## What to look for
//!
//! - Screen 1: four swatches. Left to right they should read Black, Dark, Light, White, with the
//!   two middle ones clearly different from each other.
//! - Screen 2: concentric rounded rectangles in Light, Dark, Black and White.
//! - If the Dark and Light swatches look swapped, that is a plane-mapping finding, not a bug in
//!   the example.
//!
//! ## Hardware
//!
//! - **Board:** Adafruit Feather RP2040 ThinkInk
//! - **Display:** SeekInk HINK-T075A04-A0 7.5" Monochrome (800x480), used through the `GDEY075T7` alias
//! - **Wiring:** fixed by the ThinkInk FPC socket (SCK=GPIO22, MOSI=GPIO23, CS=GPIO19,
//!   DC=GPIO18, RST=GPIO17, BUSY=GPIO16). Logs go over the USB CDC pump; see the
//!   `ssd1677_gdeq0426t82_epd` example docs for the monitor recipe.
//! - **Flex contacts:** the ThinkInk ZIF takes contacts on one face only. This panel's flex plugs in
//!   as supplied (verified 5 Dec 2026), unlike the `GDEY029F51H` flex, whose contacts are on the rear
//!   and which needs a Type-D cable here.
//!
//! ## Run
//!
//! This board has no SWD header, so there is no probe-rs. **Put the board in bootloader mode
//! first**: hold **BOOT**, press and release **RESET**, then release **BOOT**. The `RPI-RP2` USB
//! mass-storage volume has to be mounted before `cargo run` can flash it (`elf2uf2-rs` runner).
//!
//! ```bash
//! cargo run --release --example uc8179_gdey075t7_gray4_epd
//! until ls /dev | grep -q "^cu\.usbmodemEPD"; do sleep 1; done
//! cat /dev/cu.usbmodemEPD* | defmt-print -e target/thumbv6m-none-eabi/release/examples/uc8179_gdey075t7_gray4_epd
//! ```
//!
#![no_std]
#![no_main]

use adafruit_feather_rp2040 as bsp;
use adafruit_feather_thinkink_discovery::usb_report::{spawn_usb_log_pump, Core1Handles, UsbParts};
use bsp::hal::clocks::init_clocks_and_plls;
use bsp::hal::fugit::RateExtU32;
use bsp::hal::gpio::{FunctionSpi, Pins};
use bsp::hal::{spi, Clock, Sio, Timer, Watchdog};
use bsp::{entry, pac, XOSC_CRYSTAL_FREQ};

// defmt-bbq is the global logger here, not defmt-rtt. Only one may be linked.
use defmt_bbq as _;
use panic_probe as _;

use embedded_graphics::geometry::{Point, Size};
use embedded_graphics::mono_font::ascii::FONT_10X20;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{PrimitiveStyle, Rectangle, RoundedRectangle};
use embedded_graphics::text::Text;
use embedded_hal::delay::DelayNs;
use embedded_hal_bus::spi::ExclusiveDevice;
use epdsi::prelude::*;

/// Frame buffer size per bit-plane: 100 bytes per row x 480 rows = 48,000 bytes.
const FRAME_BYTES: usize = GDEY075T7::WIDTH.div_ceil(8) as usize * GDEY075T7::HEIGHT as usize;

const VIEW_W: u32 = GDEY075T7::WIDTH;
const VIEW_H: u32 = GDEY075T7::HEIGHT;

/// Both planes have white as `1`, the same as the SSD1683 Gray4 examples.
const POLARITY: Gray4Polarity = Gray4Polarity::ADAFRUIT_SSD1677;

/// Screen 1: a title block and four swatches, one per gray level.
fn draw_banner(page: &mut GrayBufferPair) {
    let title = MonoTextStyle::new(&FONT_10X20, Gray4Color::Black);
    let dark = MonoTextStyle::new(&FONT_10X20, Gray4Color::Dark);
    let light = MonoTextStyle::new(&FONT_10X20, Gray4Color::Light);
    let on_dark = MonoTextStyle::new(&FONT_10X20, Gray4Color::White);
    let on_light = MonoTextStyle::new(&FONT_10X20, Gray4Color::Black);

    Text::new("UC8179 Gray4", Point::new(24, 40), title)
        .draw(page)
        .unwrap();
    Text::new("GDEY075T7 800x480", Point::new(24, 72), dark)
        .draw(page)
        .unwrap();
    Text::new("epdsi Gray4 demo", Point::new(24, 104), light)
        .draw(page)
        .unwrap();

    const BAR_Y: i32 = 140;
    const BAR_H: u32 = 300;
    const BAR_W: u32 = VIEW_W / 4;

    let bands = [
        (0u32, Gray4Color::Black, "Black", on_dark),
        (1u32, Gray4Color::Dark, "Dark", on_dark),
        (2u32, Gray4Color::Light, "Light", on_light),
        (3u32, Gray4Color::White, "White", on_light),
    ];
    for (index, fill, label, label_style) in bands {
        let x = (index * BAR_W) as i32;
        Rectangle::new(Point::new(x, BAR_Y), Size::new(BAR_W, BAR_H))
            .into_styled(PrimitiveStyle::with_fill(fill))
            .draw(page)
            .unwrap();
        Text::new(label, Point::new(x + 16, BAR_Y + 150), label_style)
            .draw(page)
            .unwrap();
    }
    // Outline the White swatch so it reads against the white background.
    Rectangle::new(Point::new(3 * BAR_W as i32, BAR_Y), Size::new(BAR_W, BAR_H))
        .into_styled(PrimitiveStyle::with_stroke(Gray4Color::Black, 2))
        .draw(page)
        .unwrap();
}

/// Screen 2: concentric rounded rectangles through all four levels.
fn draw_geometric(page: &mut GrayBufferPair) {
    let stroke = PrimitiveStyle::with_stroke(Gray4Color::Black, 2);
    Rectangle::new(Point::new(0, 0), Size::new(VIEW_W, VIEW_H))
        .into_styled(stroke)
        .draw(page)
        .unwrap();

    let rings: [(u32, u32, Gray4Color); 4] = [
        (24, 32, Gray4Color::Light),
        (72, 24, Gray4Color::Dark),
        (120, 24, Gray4Color::Black),
        (168, 16, Gray4Color::White),
    ];
    for (pad, radius, fill) in rings {
        let rect = Rectangle::new(
            Point::new(pad as i32, pad as i32),
            Size::new(VIEW_W - 2 * pad, VIEW_H - 2 * pad),
        );
        RoundedRectangle::with_equal_corners(rect, Size::new(radius, radius))
            .into_styled(PrimitiveStyle::with_fill(fill))
            .draw(page)
            .unwrap();
    }

    let label = "4-Level Gray";
    let style = MonoTextStyle::new(&FONT_10X20, Gray4Color::Black);
    let width = label.len() as i32 * 10;
    Text::new(
        label,
        Point::new((VIEW_W as i32 - width) / 2, VIEW_H as i32 / 2),
        style,
    )
    .draw(page)
    .unwrap();
}

/// Writes the two planes, A (`BlackWhite`) then B (`RedYellow`).
fn write_planes<BUS, C, P>(epd: &mut EpdDriver<BUS, C, P>, plane_a: &[u8], plane_b: &[u8])
where
    C: EpdController<BUS>,
    C::Error: core::fmt::Debug,
    P: EpdPanel,
{
    epd.set_window(0, 0, GDEY075T7::WIDTH - 1, GDEY075T7::HEIGHT - 1)
        .unwrap();
    epd.write_frame(ColorChannel::BlackWhite, plane_a).unwrap();
    epd.write_frame(ColorChannel::RedYellow, plane_b).unwrap();
}

#[entry]
fn main() -> ! {
    let bbq = defmt_bbq::init().unwrap();

    let mut pac = pac::Peripherals::take().unwrap();
    let mut watchdog = Watchdog::new(pac.WATCHDOG);
    let mut sio = Sio::new(pac.SIO);

    let clocks = init_clocks_and_plls(
        XOSC_CRYSTAL_FREQ,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .ok()
    .unwrap();

    let mut timer = Timer::new(pac.TIMER, &mut pac.RESETS, &clocks);

    let pins = Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    // ThinkInk EPD connections, fixed by the board's FPC socket.
    let sck = pins.gpio22.into_function::<FunctionSpi>();
    let mosi = pins.gpio23.into_function::<FunctionSpi>();
    let miso = pins.gpio20.into_function::<FunctionSpi>();
    let cs = pins.gpio19.into_push_pull_output();
    let dc = pins.gpio18.into_push_pull_output();
    let rst = pins.gpio17.into_push_pull_output();
    // UC8179 BUSY is active-LOW, so pull up: a floating line reads "idle".
    let busy = pins.gpio16.into_pull_up_input();

    let spi = spi::Spi::<_, _, _, 8>::new(pac.SPI0, (mosi, miso, sck)).init(
        &mut pac.RESETS,
        clocks.peripheral_clock.freq(),
        4_000_000u32.Hz(),
        embedded_hal::spi::MODE_0,
    );

    // `pac.RESETS` is free of further borrows past this point, so hand USB servicing to core1: it
    // polls independently of whatever core0 does next, so `epd.refresh()` can block for as long as
    // it needs to without starving the USB device.
    spawn_usb_log_pump(
        Core1Handles {
            psm: &mut pac.PSM,
            ppb: &mut pac.PPB,
            fifo: &mut sio.fifo,
        },
        "GDEY075T7 7.5\" Gray4 (epdsi UC8179, Feather RP2040)",
        "Feather RP2040 GDEY075T7 7.5\" Gray4",
        UsbParts {
            regs: pac.USBCTRL_REGS,
            dpram: pac.USBCTRL_DPRAM,
            clock: clocks.usb_clock,
        },
        pac.RESETS,
        watchdog,
        bbq,
    );

    // `SpiBusWrapper` expects the `SpiDevice` to own CS.
    let spi_device = ExclusiveDevice::new_no_delay(spi, cs).unwrap();
    let epd_bus = SpiBusWrapper::new(spi_device, dc, rst, busy);
    // Gray4 is the chip's built-in waveform, so there is no LUT bundle to pass.
    let controller = Uc8179Controller::new(GDEY075T7::WIDTH, GDEY075T7::HEIGHT)
        .with_refresh_mode(Uc8179RefreshMode::Gray4);
    let mut epd = EpdBuilder::<_, GDEY075T7>::new(controller).build(epd_bus);

    defmt::info!("Initializing UC8179 epdsi EPD driver (Gray4)...");
    epd.init(&mut timer).unwrap();

    // Two 48,000-byte bit-plane buffers, held as plain stack arrays.
    let mut plane_a_buf = [0u8; FRAME_BYTES];
    let mut plane_b_buf = [0u8; FRAME_BYTES];

    defmt::info!("--- Screen 1: Banner & 4-Level Swatch ---");
    {
        let mut page = GrayBufferPair::new(
            &mut plane_a_buf,
            &mut plane_b_buf,
            GDEY075T7::WIDTH,
            GDEY075T7::HEIGHT,
            0,
            POLARITY,
        );
        page.clear();
        draw_banner(&mut page);

        defmt::info!("Gray4 refresh (expect about 4 s)...");
        write_planes(
            &mut epd,
            page.plane_a().as_slice(),
            page.plane_b().as_slice(),
        );
        epd.refresh(&mut timer).unwrap();
    }

    timer.delay_ms(8000);

    defmt::info!("--- Screen 2: Concentric Geometric Grayscale Test Pattern ---");
    {
        let mut page = GrayBufferPair::new(
            &mut plane_a_buf,
            &mut plane_b_buf,
            GDEY075T7::WIDTH,
            GDEY075T7::HEIGHT,
            0,
            POLARITY,
        );
        page.clear();
        draw_geometric(&mut page);

        defmt::info!("Gray4 refresh (expect about 4 s)...");
        write_planes(
            &mut epd,
            page.plane_a().as_slice(),
            page.plane_b().as_slice(),
        );
        epd.refresh(&mut timer).unwrap();
    }

    // Deep sleep. init() must be called again before any further frame.
    epd.sleep(&mut timer).unwrap();
    defmt::info!("Display complete, controller asleep.");

    // Blink status LED to indicate completion
    loop {
        timer.delay_ms(1000);
    }
}
