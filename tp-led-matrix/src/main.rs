#![no_std]
#![no_main]

//use cortex_m_rt::entry;
use defmt_rtt as _;
use embassy_stm32 as _; // Links Embassy (provides the vector table)
use embassy_stm32::Config;
use embassy_stm32::Peripherals;
use embassy_stm32::rcc::*;
use panic_probe as _;

use embassy_stm32::Peri;
use embassy_stm32::gpio::*;
use embassy_stm32::peripherals::*;

use embassy_time::{Duration, Ticker, Timer};
use tp_led_matrix::{Color, Image, Matrix};

use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;
use embassy_sync::mutex::Mutex;

use embassy_stm32::bind_interrupts;
use embassy_stm32::usart::InterruptHandler;
use embassy_stm32::usart::{self, UartRx};

bind_interrupts!(struct Irqs {
    USART1 => InterruptHandler<USART1>;
    DMA1_CHANNEL5 => embassy_stm32::dma::InterruptHandler<DMA1_CH5>;
});

static IMAGE: Mutex<ThreadModeRawMutex, Image> = Mutex::new(Image::new_solid(Color::RED));

#[embassy_executor::main]
async fn main(spawner: embassy_executor::Spawner) -> () {
    defmt::info!("defmt correctly initialized");

    // Setup the clocks at 80MHz using MSI, stabilized by the LSE:
    // 4MHz (MSI) / 1 * 40 / 2 = 80MHz. The flash wait
    // states will be configured accordingly.
    let mut config = Config::default();
    config.rcc.msi = Some(MSIRange::RANGE4M); // MSI at 4MHz
    config.rcc.ls = LsConfig::default_lse(); // LSE at 32.768kHz
    config.rcc.pll = Some(Pll {
        source: PllSource::MSI,  // 4MHz
        prediv: PllPreDiv::DIV1, // 4MHz / 1 = 4MHz
        mul: PllMul::MUL40,      // 4MHz / 1 * 40 = 160MHz
        divp: None,
        divq: None,
        divr: Some(PllRDiv::DIV2), // 4MHz / 1 * 40 / 2 = 80MHz
    });
    config.rcc.sys = Sysclk::PLL1_R;

    let p: Peripherals = embassy_stm32::init(config);
    let matrix: Matrix<'static> = Matrix::new(
        p.PA2, p.PA3, p.PA4, p.PA5, p.PA6, p.PA7, p.PA15, p.PB0, p.PB1, p.PB2, p.PC3, p.PC4, p.PC5,
    )
    .await;

    spawner.spawn(blinker(p.PB14)).unwrap();
    spawner.spawn(display(matrix)).unwrap();
    spawner
        .spawn(serial_receiver(p.USART1, p.PB7, p.DMA1_CH5))
        .unwrap();

    // let mut ticker = Ticker::every(Duration::from_hz(1));

    // let images = [
    //     Image::new_solid(Color::WHITE),
    //     Image::new_solid(Color::RED),
    //     Image::new_solid(Color::GREEN),
    //     Image::new_solid(Color::BLUE),
    // ];

    // let mut index = 0;

    // loop {
    //     {
    //         let mut image = IMAGE.lock().await;
    //         *image = images[index];
    //     } // mutex released here

    //     index = (index + 1) % images.len();
    //         ticker.next().await;
    // }

    core::future::pending::<()>().await
}

#[embassy_executor::task]
async fn blinker(pb14: Peri<'static, PB14>) -> () {
    let mut pb14 = Output::new(pb14, Level::Low, Speed::VeryHigh);
    loop {
        for _ in 0..4 {
            pb14.set_high();
            Timer::after(Duration::from_millis(60)).await;
            pb14.set_low();
            Timer::after(Duration::from_millis(60)).await;
        }
        Timer::after(Duration::from_millis(1000)).await;
    }
}

#[embassy_executor::task]
async fn display(mut matrix: Matrix<'static>) {
    // let image: Image = Image::gradient(Color { r: 0, g: 0, b: 255 });
    let mut ticker = Ticker::every(Duration::from_hz(640));
    loop {
        let image = {
            let guard = IMAGE.lock().await;
            *guard
        };
        matrix.display_image(&image, &mut ticker).await;
        ticker.next().await;
    }
}

#[embassy_executor::task]
async fn serial_receiver(
    usart: Peri<'static, USART1>,
    rx_pin: Peri<'static, PB7>,
    rx_dma: Peri<'static, DMA1_CH5>,
) {
    let mut config = usart::Config::default();
    config.baudrate = 38_400;

    let mut uart_rx = UartRx::new(usart, rx_pin, rx_dma, Irqs, config).unwrap();

    let mut marker = [0u8; 1];
    let mut buf = [0u8; 192];

    loop {
        // Step 1: wait for the 0xff marker
        loop {
            uart_rx.read(&mut marker).await.unwrap();
            if marker[0] == 0xff {
                defmt::info!("marker received");
                break;
            }
        }

        // After the marker, we currently have N = 0 image bytes
        let mut n = 0usize;

        loop {
            // Step 2: receive the missing 192 - N bytes starting at offset N
            uart_rx.read(&mut buf[n..]).await.unwrap();
            defmt::info!("received chunk, n={}", n);

            // Step 3: look for a 0xff in the received buffer, from the end
            if let Some(marker_index) = buf.iter().rposition(|&b| b == 0xff) {
                // Number of bytes after the marker = bytes belonging to the new image
                let new_n = 192 - (marker_index + 1);
                defmt::info!("resync: marker in buffer, new_n={}", new_n);

                // Shift buffer right by new_n positions
                buf.rotate_right(new_n);

                // We now already have new_n bytes of the next image
                n = new_n;

                // Continue receiving the rest of that new image
                continue;
            }

            // No 0xff found: we have a full valid image
            {
                let mut image = IMAGE.lock().await;
                image.as_mut().copy_from_slice(&buf);
            }

            defmt::info!("full image copied");
            break;
        }
    }
}
