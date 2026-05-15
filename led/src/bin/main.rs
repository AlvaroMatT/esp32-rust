#![no_std]
#![no_main]

use esp_backtrace as _;
esp_bootloader_esp_idf::esp_app_desc!();
use esp_hal::delay::Delay;
use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::main;


#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    //Set led gpios as an output
    let mut led2 = Output::new(peripherals.GPIO2, Level::Low, OutputConfig::default());

    let delay = Delay::new();
    

    loop{
        led2.toggle();
        delay.delay_millis(10000);
    }

}
