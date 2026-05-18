#![no_std]
#![no_main]

use esp_backtrace as _;
esp_bootloader_esp_idf::esp_app_desc!();
use esp_hal::{
    gpio::{Level, Output, OutputConfig},
    main,
    time::Duration,
    timer::{timg::TimerGroup, PeriodicTimer},
};


// Probar con: cargo espflash flash --monitor
// Compilar en release: cargo espflash flash --release --monitor

// cargo run --bin blinky_timer_polling
// cargo run --bin led_fade_in_out
#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let mut led = Output::new(peripherals.GPIO2, Level::Low ,OutputConfig::default());

    // crear el timer

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    let mut timer = PeriodicTimer::new(timg0.timer0);

    timer.start(Duration::from_millis(500)).unwrap();

    loop {
        timer.wait();
        led.toggle();
    }

}
