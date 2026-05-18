use crate::compensation::{CalibrationH, CalibrationP, CalibrationT};
pub use crate::compensation::{CalibrationParams, compensate_data};
use crate::types::SensorData;
use embedded_hal_async::i2c::I2c;

/// Current oversampling settings and sensor mode from ctrl_meas register (0xF4).
#[derive(defmt::Format)]
pub struct MeasRegister {
    oversampling_p: u8,
    oversampling_t: u8,
    settings_mode: u8,
}

/// Read all calibration data from the sensor (temperature, pressure, humidity).
pub async fn get_calibration<T: I2c>(i2c_inst: &mut T, addr: u8) -> Option<CalibrationParams> {
    let mut buf_tp = [0u8; 24];
    let mut buf_h1 = [0u8; 1];
    let mut buf_h = [0u8; 7];

    i2c_inst.write_read(addr, &[0x88], &mut buf_tp).await.ok()?;
    i2c_inst.write_read(addr, &[0xA1], &mut buf_h1).await.ok()?;
    i2c_inst.write_read(addr, &[0xE1], &mut buf_h).await.ok()?;

    Some(CalibrationParams {
        calibration_t: CalibrationT {
            dig_t1: u16::from_le_bytes([buf_tp[0], buf_tp[1]]),
            dig_t2: i16::from_le_bytes([buf_tp[2], buf_tp[3]]),
            dig_t3: i16::from_le_bytes([buf_tp[4], buf_tp[5]]),
        },
        calibration_p: CalibrationP {
            dig_p1: u16::from_le_bytes([buf_tp[6], buf_tp[7]]),
            dig_p2: i16::from_le_bytes([buf_tp[8], buf_tp[9]]),
            dig_p3: i16::from_le_bytes([buf_tp[10], buf_tp[11]]),
            dig_p4: i16::from_le_bytes([buf_tp[12], buf_tp[13]]),
            dig_p5: i16::from_le_bytes([buf_tp[14], buf_tp[15]]),
            dig_p6: i16::from_le_bytes([buf_tp[16], buf_tp[17]]),
            dig_p7: i16::from_le_bytes([buf_tp[18], buf_tp[19]]),
            dig_p8: i16::from_le_bytes([buf_tp[20], buf_tp[21]]),
            dig_p9: i16::from_le_bytes([buf_tp[22], buf_tp[23]]),
        },
        calibration_h: CalibrationH {
            dig_h1: buf_h1[0],
            dig_h2: i16::from_le_bytes([buf_h[0], buf_h[1]]),
            dig_h3: buf_h[2],
            dig_h4: ((buf_h[3] as i16) << 4) | ((buf_h[4] & 0x0F) as i16),
            dig_h5: ((buf_h[5] as i16) << 4) | ((buf_h[4] >> 4) as i16),
            dig_h6: buf_h[6] as i8,
        },
    })
}

/// Read the current measurement control register (oversampling settings and mode).
pub async fn get_meas_register<T: I2c>(i2c_inst: &mut T, addr: u8) -> Option<MeasRegister> {
    let mut buf = [0u8; 1];
    i2c_inst.write_read(addr, &[0xF4], &mut buf).await.ok()?;
    Some(MeasRegister {
        oversampling_p: (buf[0] & 0b11100000) >> 5,
        oversampling_t: (buf[0] & 0b00011100) >> 2,
        settings_mode: buf[0] & 0b00000011,
    })
}

/// Write oversampling settings and sensor mode to ctrl_meas (0xF4).
pub async fn set_meas_register<T: I2c>(
    i2c_inst: &mut T,
    addr: u8,
    oversampling_p: u8,
    oversampling_t: u8,
    settings_mode: u8,
) -> Result<(), T::Error> {
    let cmd = (oversampling_p << 5) | (oversampling_t << 2) | settings_mode;
    i2c_inst.write(addr, &[0xF4, cmd]).await
}

/// Read raw sensor data and return compensated temperature, pressure and humidity.
pub async fn read_all<T: I2c>(
    i2c_inst: &mut T,
    addr: u8,
    calib: &CalibrationParams,
) -> Option<SensorData> {
    let mut buf = [0u8; 8];
    i2c_inst.write_read(addr, &[0xF7], &mut buf).await.ok()?;

    let raw_pres = (buf[0] as i32) << 12 | (buf[1] as i32) << 4 | (buf[2] as i32) >> 4;
    let raw_temp = (buf[3] as i32) << 12 | (buf[4] as i32) << 4 | (buf[5] as i32) >> 4;
    let raw_hum = (buf[6] as i32) << 8 | buf[7] as i32;

    Some(compensate_data(raw_temp, raw_hum, raw_pres, calib))
}
