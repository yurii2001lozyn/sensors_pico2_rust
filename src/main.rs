#![no_std]
#![no_main]

mod bme280_driver;
mod compensation;
mod types;

use defmt::info;
use embassy_executor::Spawner;
use embassy_rp::gpio::{Level, Output};
use embassy_time::Timer;
use embedded_hal_async::i2c::I2c;

use embassy_rp::bind_interrupts;
use embassy_rp::i2c::{self, Config, InterruptHandler};
use embassy_rp::peripherals::I2C1;

use crate::bme280_driver::{get_calibration, get_meas_register, read_all, set_meas_register};

use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    I2C1_IRQ => InterruptHandler<I2C1>;
});

/// Scan I2C bus and return the first responding device address.
async fn get_address<T: I2c>(i2c_inst: &mut T) -> Option<u8> {
    let mut buf = [0u8; 1];
    for addr in 0x00u8..=0x7F {
        if i2c_inst.read(addr, &mut buf).await.is_ok() {
            return Some(addr);
        }
    }
    None
}

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_rp::init(Default::default());
    let mut led = Output::new(p.PIN_25, Level::Low);

    let sda = p.PIN_2;
    let scl = p.PIN_3;

    let mut i2c = i2c::I2c::new_async(p.I2C1, scl, sda, Irqs, Config::default());

    info!("BME280 driver start");

    let addr = get_address(&mut i2c).await.expect("No I2C device found");
    info!("Device found at: {:#x}", addr);

    // Verify chip ID (BME280 always returns 0x60)
    let mut id_buf = [0u8; 1];
    i2c.write_read(addr, &[0xD0], &mut id_buf).await.ok();
    info!("Chip id: {:#x}", id_buf[0]);

    let calib = get_calibration(&mut i2c, addr)
        .await
        .expect("Failed to read calibration");

    // Configure humidity oversampling (must be set before ctrl_meas)
    i2c.write(addr, &[0xF2, 0x01]).await.ok();

    // Configure temperature, pressure oversampling and normal mode
    set_meas_register(&mut i2c, addr, 1, 1, 3)
        .await
        .expect("Failed to set meas register");

    if let Some(regs) = get_meas_register(&mut i2c, addr).await {
        info!("Meas register: {:?}", regs);
    }

    Timer::after_millis(100).await;

    loop {
        if let Some(sd) = read_all(&mut i2c, addr, &calib).await {
            info!("Temp {}.{}°C", sd.temperature / 100, sd.temperature % 100);
            info!(
                "Pressure {}.{} hPa",
                sd.pressure / 25600,
                (sd.pressure % 25600) / 256
            );
            info!(
                "Humidity {}.{}%",
                sd.humidity / 1024,
                (sd.humidity % 1024) * 100 / 1024
            );
        }

        led.set_high();
        Timer::after_millis(500).await;
        led.set_low();
        Timer::after_millis(500).await;
    }
}