#![no_std]
#![no_main]


use esp_hal::{Config};
use esp_backtrace as _;
esp_bootloader_esp_idf::esp_app_desc!();
use esp_hal::delay::Delay;
use esp_hal::gpio::{Level, Input, InputConfig, Output, OutputConfig, Pull};
use esp_hal::main;


#[main]
fn main() -> ! {

    let peripherals = esp_hal::init(Config::default());
    let mut led = Output::new(peripherals.GPIO2, Level::Low, OutputConfig::default());
    let config = InputConfig::default().with_pull(Pull::Up);
    let mut button = Input::new(peripherals.GPIO0, config);
    loop{
        led.set_low();

        if button.is_low(){
            led.set_high();
        }
        if button.is_high(){
            led.set_low();
        }
    }

}
