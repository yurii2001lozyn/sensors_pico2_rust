pub struct SensorData {
    pub temperature: i32,  // °C * 100
    pub pressure: u32,     // Pa * 256
    pub humidity: u32,     // %RH * 1024
}
