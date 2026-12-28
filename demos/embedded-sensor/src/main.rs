#![no_std]
#![no_main]

use embedded_hal::adc::OneShot;
use embedded_hal::digital::v2::OutputPin;
use panic_halt as _;

struct SensorReading {
    temperature_c: f32,
    humidity: f32,
    co2_ppm: u16,
}

impl SensorReading {
    fn read(adc: &mut impl AdcTrait, led: &mut impl OutputPin) -> Self {
        // Simulasi pembacaan sensor I2C/SPI
        let raw_temp: u16 = 25_000; // placeholder
        let raw_hum: u16 = 60_000;
        let raw_co2: u16 = 800;

        // Konversi mentah ke satuan nyata
        let temperature_c = raw_temp as f32 / 1000.0;
        let humidity = raw_hum as f32 / 1000.0;
        let co2_ppm = raw_co2;

        // Nyalakan LED indikator saat pembacaan berhasil
        let _ = led.set_high();

        Self {
            temperature_c,
            humidity,
            co2_ppm,
        }
    }

    fn is_safe(&self) -> bool {
        self.temperature_c < 40.0 && self.co2_ppm < 1000
    }
}

trait AdcTrait {
    fn read(&mut self) -> u16;
}

#[entry]
fn main() -> ! {
    // Inisialisasi hardware (placeholder untuk mikrocontroller ARM Cortex-M)
    let mut led = LedPlaceholder;
    let mut adc = AdcPlaceholder;

    loop {
        let reading = SensorReading::read(&mut adc, &mut led);

        if reading.is_safe() {
            // Operasi normal
        } else {
            // Pergingatan: nilai sensor di ambang bahas
        }

        // Tunggu siklus berikutnya (delay non-blocking di embedded Rust biasanya via timer)
    }
}

struct LedPlaceholder;
impl OutputPin for LedPlaceholder {
    type Error = ();
    fn set_high(&mut self) -> Result<(), Self::Error> { Ok(()) }
    fn set_low(&mut self) -> Result<(), Self::Error> { Ok(()) }
}

struct AdcPlaceholder;
impl AdcTrait for AdcPlaceholder {
    fn read(&mut self) -> u16 { 0 }
}