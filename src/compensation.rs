use crate::types::{SensorData};

pub struct CalibrationT {
    pub(crate) dig_t1: u16,
    pub(crate) dig_t2: i16,
    pub(crate) dig_t3: i16,
}

pub struct CalibrationP {
    pub(crate) dig_p1: u16,
    pub(crate) dig_p2: i16,
    pub(crate) dig_p3: i16,
    pub(crate) dig_p4: i16,
    pub(crate) dig_p5: i16,
    pub(crate) dig_p6: i16,
    pub(crate) dig_p7: i16,
    pub(crate) dig_p8: i16,
    pub(crate) dig_p9: i16,
}

pub struct CalibrationH {
    pub(crate) dig_h1: u8,
    pub(crate) dig_h2: i16,
    pub(crate) dig_h3: u8,
    pub(crate) dig_h4: i16,
    pub(crate) dig_h5: i16,
    pub(crate) dig_h6: i8,
}

pub struct CalibrationParams {
    pub(crate) calibration_t: CalibrationT,
    pub(crate) calibration_p: CalibrationP,
    pub(crate) calibration_h: CalibrationH,
}

fn compensate_temp(raw: i32, calib: &CalibrationParams) -> (i32, i32) {
    let dig_t1 = calib.calibration_t.dig_t1 as i32;
    let dig_t2 = calib.calibration_t.dig_t2 as i32;
    let dig_t3 = calib.calibration_t.dig_t3 as i32;

    let var1 = ((raw >> 3) - (dig_t1 << 1)) * dig_t2 >> 11;
    let var2 = (((raw >> 4) - dig_t1) * ((raw >> 4) - dig_t1) >> 12) * dig_t3 >> 14;

    let t_fine = var1 + var2;
    ((t_fine * 5 + 128) >> 8, t_fine)
}

fn compensate_pressure(raw: i32, calib: &CalibrationParams, t_fine: i32) -> u32 {
    let dig_p1 = calib.calibration_p.dig_p1 as i64;
    let dig_p2 = calib.calibration_p.dig_p2 as i64;
    let dig_p3 = calib.calibration_p.dig_p3 as i64;
    let dig_p4 = calib.calibration_p.dig_p4 as i64;
    let dig_p5 = calib.calibration_p.dig_p5 as i64;
    let dig_p6 = calib.calibration_p.dig_p6 as i64;
    let dig_p7 = calib.calibration_p.dig_p7 as i64;
    let dig_p8 = calib.calibration_p.dig_p8 as i64;
    let dig_p9 = calib.calibration_p.dig_p9 as i64;

    let mut var1 = (t_fine as i64) - 128000;
    let mut var2 = var1 * var1 * dig_p6;
    var2 = var2 + ((var1 * dig_p5) << 17);
    var2 = var2 + (dig_p4 << 35);
    var1 = ((var1 * var1 * dig_p3) >> 8) + ((var1 * dig_p2) << 12);
    var1 = (((1i64) << 47) + var1) * dig_p1 >> 33;

    if var1 == 0 {
        return 0;
    }

    let mut p = 1048576i64 - raw as i64;
    p = (((p << 31) - var2) * 3125) / var1;
    var1 = (dig_p9 * (p >> 13) * (p >> 13)) >> 25;
    var2 = (dig_p8 * p) >> 19;
    p = ((p + var1 + var2) >> 8) + (dig_p7 << 4);

    p as u32
}

fn compensate_humidity(raw: i32, calib: &CalibrationParams, t_fine: i32) -> u32 {
    let dig_h1 = calib.calibration_h.dig_h1 as i64;
    let dig_h2 = calib.calibration_h.dig_h2 as i64;
    let dig_h3 = calib.calibration_h.dig_h3 as i64;
    let dig_h4 = calib.calibration_h.dig_h4 as i64;
    let dig_h5 = calib.calibration_h.dig_h5 as i64;
    let dig_h6 = calib.calibration_h.dig_h6 as i64;
    let raw = raw as i64;
    let t_fine = t_fine as i64;

    let mut v = t_fine - 76800;
    v = ((((raw << 14) - (dig_h4 << 20) - (dig_h5 * v)) + 16384) >> 15)
        * ((((((v * dig_h6) >> 10) * (((v * dig_h3) >> 11) + 32768)) >> 10) + 2097152) * dig_h2
            + 8192)
        >> 14;
    v = v - (((((v >> 15) * (v >> 15)) >> 7) * dig_h1) >> 4);
    v = if v < 0 { 0 } else { v };
    v = if v > 419430400 { 419430400 } else { v };

    (v >> 12) as u32
}

pub fn compensate_data(
    raw_t: i32,
    raw_h: i32,
    raw_p: i32,
    calib: &CalibrationParams,
) -> SensorData {
    let (temp, t_fine) = compensate_temp(raw_t, &calib);
    let hum = compensate_humidity(raw_h, calib, t_fine);
    let pres = compensate_pressure(raw_p, calib, t_fine);

    SensorData {
        temperature: temp,
        pressure: pres,
        humidity: hum,
    }
}
