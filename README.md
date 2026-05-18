# BME280 Driver for RP2350 (Raspberry Pi Pico 2)

Async BME280 environmental sensor driver running on the Raspberry Pi Pico 2 (RP2350), written in Rust with the [Embassy](https://embassy.dev/) framework.

Reads temperature, pressure, and humidity over I2C and logs values via RTT (defmt). The onboard LED blinks on each measurement cycle.

## Features

- Custom BME280 driver over async I2C (no external sensor crate)
- Full Bosch compensation formulas for temperature, pressure, and humidity
- Auto-detects I2C device address by scanning the bus
- Async/await with Embassy executor — no RTOS, no blocking waits
- RTT logging via `defmt` + `probe-rs`

## Hardware

| Component | Details |
|-----------|---------|
| MCU | RP2350 (Raspberry Pi Pico 2) |
| Sensor | BME280 |
| Interface | I2C1 |
| SDA | GPIO 2 (PIN_2) |
| SCL | GPIO 3 (PIN_3) |
| Debug/Flash | Debugprobe via SWD |

### Wiring

```
Pico 2          BME280
------          ------
3.3V    ──────  VCC
GND     ──────  GND
GPIO 2  ──────  SDA
GPIO 3  ──────  SCL
```

## Prerequisites

- Rust stable toolchain with `thumbv8m.main-none-eabihf` target:
  ```sh
  rustup target add thumbv8m.main-none-eabihf
  ```
- [probe-rs](https://probe.rs/docs/getting-started/installation/) for flashing and RTT logging:
  ```sh
  cargo install probe-rs-tools
  ```
- A [Debugprobe](https://github.com/raspberrypi/debugprobe) (or another SWD-compatible debug probe) connected to the Pico 2's SWD pins.

## Build & Flash

```sh
# Build only
cargo build --release

# Build, flash, and open RTT log
cargo run --release
```

`cargo run` uses `probe-rs run --chip RP235x` as configured in `.cargo/config.toml`.

## Example RTT Output

```
INFO  BME280 driver start
INFO  Device found at: 0x76
INFO  Chip id: 0x60
INFO  Meas register: MeasRegister { oversampling_p: 1, oversampling_t: 1, settings_mode: 3 }
INFO  Temp 23.45°C
INFO  Pressure 1013.25 hPa
INFO  Humidity 48.82%
```

## Project Structure

```
src/
├── main.rs           — entry point: I2C init, sensor loop, LED blink
├── bme280_driver.rs  — I2C register reads/writes (calibration, measurements)
├── compensation.rs   — Bosch compensation formulas (integer math, no floats)
└── types.rs          — SensorData struct
```

## License

MIT
