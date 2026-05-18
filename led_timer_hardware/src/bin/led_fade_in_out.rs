#![no_std]
#![no_main]

use esp_backtrace as _;
esp_bootloader_esp_idf::esp_app_desc!();
use esp_hal::analog::adc::{Adc, AdcConfig, Attenuation};
use esp_hal::{
    gpio::DriveMode,
    ledc::{
        LSGlobalClkSource, Ledc, LowSpeed,
        channel::{self, ChannelIFace},
        timer::{self, TimerIFace},
    },
    main,
    time::Rate,
};

// cargo run --bin blinky_timer_polling
// cargo run --bin led_fade_in_out
#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    // Paso 1: Crear el LEDC
    let mut ledc = Ledc::new(peripherals.LEDC);
    ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);

    // Paso 2: Configurar un timer
    let mut lstimer0 = ledc.timer::<LowSpeed>(timer::Number::Timer0);
    lstimer0
        .configure(timer::config::Config {
            duty: timer::config::Duty::Duty8Bit, // 256 niveles de brillo
            clock_source: timer::LSClockSource::APBClk,
            frequency: Rate::from_hz(1000), // 1000 Hz
        })
        .unwrap();

    // Paso 3: Configurar un channel
    let mut channel0 = ledc.channel(
        channel::Number::Channel0,
        peripherals.GPIO2, // tu LED integrado
    );
    channel0
        .configure(channel::config::Config {
            timer: &lstimer0,
            duty_pct: 0, // empieza apagadom
            drive_mode: DriveMode::PushPull,
        })
        .unwrap();


    let mut adc_config: AdcConfig<esp_hal::peripherals::ADC1> = AdcConfig::new();
    let mut adc_pin = adc_config.enable_pin(peripherals.GPIO5, Attenuation::_11dB);
    let mut adc = Adc::new(peripherals.ADC1, adc_config);
    loop {
        // leo el valor
        let sample: u16 = nb::block!(adc.read_oneshot(&mut adc_pin)).unwrap();
        // println!("sample: {}", sample);

        //mapeo
        let sample_u32 = sample as u32;
        let brillo = if sample_u32 < 1900 {
            0_u8
        } else {
            ((sample_u32 - 1900) * 100 / (4095 - 1900)) as u8
        }; // establezco el valor del brillo
        channel0.set_duty(brillo).unwrap();
    }
}
