#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use esp_hal::Config;
esp_bootloader_esp_idf::esp_app_desc!();
use esp_hal::analog::adc::{Adc, AdcConfig, Attenuation};
use esp_hal::delay::Delay;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull};
use esp_hal::main;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(Config::default());
    let mut led = Output::new(peripherals.GPIO2, Level::Low, OutputConfig::default());
    let delay = Delay::new();
    // ADC Configuration

    let mut adc_config: AdcConfig<esp_hal::peripherals::ADC1> = AdcConfig::new();
    let mut adc_pin = adc_config.enable_pin(peripherals.GPIO5, Attenuation::_11dB);
    let mut adc = Adc::new(peripherals.ADC1, adc_config);
    loop {

        let sample: u16 = nb::block!(adc.read_oneshot(&mut adc_pin)).unwrap();
        println!("sample: {}", sample);

        let delay_ms = ((sample as u32).saturating_sub(1900) * 950 / 2100) + 50;
        led.set_high();
        delay.delay_millis(delay_ms);
        led.set_low();
        delay.delay_millis(delay_ms);
    }
}
