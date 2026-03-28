//use core::time::Duration;

use crate::image::{Color, Image};
use embassy_stm32::Peri;
use embassy_stm32::gpio::*;
use embassy_stm32::peripherals::*;
use embassy_time::Ticker;
//use embassy_time::Delay;
//use embedded_hal::delay::DelayNs as _;
use embassy_time::{Duration, Timer};

pub struct Matrix<'a> {
    sb: Output<'a>,
    lat: Output<'a>,
    #[allow(dead_code)]
    rst: Output<'a>,
    sck: Output<'a>,
    sda: Output<'a>,
    rows: [Output<'a>; 8],
}

impl Matrix<'_> {
    /// Create a new matrix from the control registers and the individual
    /// unconfigured pins. SB and LAT will be set high by default, while
    /// other pins will be set low. After 100ms, RST will be set high, and
    /// the bank 0 will be initialized by calling `init_bank0()` on the
    /// newly constructed structure.
    /// The pins will be set to very high speed mode.
    #[expect(clippy::too_many_arguments)] // Necessary to avoid a Clippy warning
    pub async fn new(
        pa2: Peri<'static, PA2>,
        pa3: Peri<'static, PA3>,
        pa4: Peri<'static, PA4>,
        pa5: Peri<'static, PA5>,
        pa6: Peri<'static, PA6>,
        pa7: Peri<'static, PA7>,
        pa15: Peri<'static, PA15>,
        pb0: Peri<'static, PB0>,
        pb1: Peri<'static, PB1>,
        pb2: Peri<'static, PB2>,
        pc3: Peri<'static, PC3>,
        pc4: Peri<'static, PC4>,
        pc5: Peri<'static, PC5>,
    ) -> Self {
        // Configure the pins, with the correct speed and their initial state

        let sb = Output::new(pc5, Level::High, Speed::VeryHigh);
        let lat = Output::new(pc4, Level::High, Speed::VeryHigh);
        let mut rst = Output::new(pc3, Level::Low, Speed::VeryHigh);
        let sck = Output::new(pb1, Level::Low, Speed::VeryHigh);
        let sda = Output::new(pa4, Level::Low, Speed::VeryHigh);
        let c0 = Output::new(pb2, Level::Low, Speed::VeryHigh);
        let c1 = Output::new(pa15, Level::Low, Speed::VeryHigh);
        let c2 = Output::new(pa2, Level::Low, Speed::VeryHigh);
        let c3 = Output::new(pa7, Level::Low, Speed::VeryHigh);
        let c4 = Output::new(pa6, Level::Low, Speed::VeryHigh);
        let c5 = Output::new(pa5, Level::Low, Speed::VeryHigh);
        let c6 = Output::new(pb0, Level::Low, Speed::VeryHigh);
        let c7 = Output::new(pa3, Level::Low, Speed::VeryHigh);

        //Delay.delay_ms(100);
        Timer::after(Duration::from_millis(100)).await;
        rst.set_high();

        let mut matrix = Self {
            sb,
            lat,
            rst,
            sck,
            sda,
            rows: [c0, c1, c2, c3, c4, c5, c6, c7],
        };
        matrix.init_bank0();
        matrix
    }

    /// Make a brief high pulse of the SCK pin
    fn pulse_sck(&mut self) {
        self.sck.set_high();
        // Delay.delay_ms(100);
        self.sck.set_low();
    }

    /// Make a brief low pulse of the LAT pin
    fn pulse_lat(&mut self) {
        self.lat.set_low();
        // Delay.delay_ms(100);
        self.lat.set_high();
    }

    /// Send a byte on SDA starting with the MSB and pulse SCK high after each bit
    fn send_byte(&mut self, pixel: u8) {
        for i in 0..8 {
            if ((pixel >> (7 - i)) & 1) == 1 {
                self.sda.set_high();
            } else {
                self.sda.set_low();
            }
            self.pulse_sck();
        }
    }

    /// Send a full row of bytes in BGR order and pulse LAT low. Gamma correction
    /// must be applied to every pixel before sending them. The previous row must
    /// be deactivated and the new one activated.
    pub fn send_row(&mut self, row: usize, pixels: &[Color]) {
        self.sb.set_high();
        for r in self.rows.iter_mut() {
            r.set_low();
        }
        for pixel in pixels {
            let corrected = pixel.gamma_correct();

            self.send_byte(corrected.b);
            self.send_byte(corrected.g);
            self.send_byte(corrected.r);
        }

        self.pulse_lat();
        self.rows[row].set_high();
    }

    /// Initialize bank0 by temporarily setting SB to low and sending 144 one bits,
    /// pulsing SCK high after each bit and pulsing LAT low at the end. SB is then
    /// restored to high.
    fn init_bank0(&mut self) {
        self.sb.set_low();
        self.sda.set_high();

        for _ in 0..144 {
            self.pulse_sck();
        }
        self.pulse_lat();

        self.sb.set_high();
    }

    /// Display a full image, row by row, as fast as possible.
    pub async fn display_image(&mut self, image: &Image, ticker: &mut Ticker) {
        // Do not forget that image.row(n) gives access to the content of row n,
        // and that self.send_row() uses the same format.
        for row in 0..8 {
            ticker.next().await;
            self.send_row(row, image.row(row));
        }
    }
}
