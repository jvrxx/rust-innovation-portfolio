#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;

/// Mock trait untuk pin output digital (LED indikator)
trait OutputPin {
    type Error;
    fn set_high(&mut self) -> Result<(), Self::Error>;
    fn set_low(&mut self) -> Result<(), Self::Error>;
}

/// Mock trait untuk ADC (pembacaan sensor analog)
trait AdcChannel {
    fn read(&mut self) -> u16;
}

struct SensorReading {
    temperature_c: f32,
    humidity: f32,
    co2_ppm: u16,
}

impl SensorReading {
    fn read(adc: &mut impl AdcChannel, led: &mut impl OutputPin) -> Self {
        // Simulasi pembacaan sensor I2C/SPI (nilai placeholder)
        let _raw = adc.read(); // tidak digunakan dalam simulasi ini

        let temperature_c = 25.0;
        let humidity = 60.0;
        let co2_ppm = 800;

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

struct LedPlaceholder;
impl OutputPin for LedPlaceholder {
    type Error = ();
    fn set_high(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
    fn set_low(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}

struct AdcPlaceholder;
impl AdcChannel for AdcPlaceholder {
    fn read(&mut self) -> u16 {
        0
    }
}

#[entry]
fn main() -> ! {
    let mut led = LedPlaceholder;
    let mut adc = AdcPlaceholder;

    loop {
        let reading = SensorReading::read(&mut adc, &mut led);

        if reading.is_safe() {
            // Operasi normal - nilai dalam ambang batas
        } else {
            // Pergingatan: nilai sensor di ambang bahas
        }

        // Tunggu siklus berikutnya (di hardware riil: timer delay / sleep / WFI)
    }
}
