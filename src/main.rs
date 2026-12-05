#![no_std]
#![no_main]

use core::arch::{asm, global_asm};
use core::panic::PanicInfo;

use crate::gpio::{GpioPin, Unconfigured};

mod gpio;
mod delay;

global_asm!(include_str!("boot.s"));

#[no_mangle]
pub extern "C" fn rust_main() -> !
{

    let mut gpio = gpio::Gpio::take().expect("GPIO peripheral already taken");
    let pins = gpio.split();

    let mut led = pins.gpio17.into_output();
    let button = pins.gpio2.into_input();

    loop {
        led.set_high();

        delay::sleep();

        led.set_low();

        delay::sleep();

    }
}

#[panic_handler]
fn panic(_info : &core::panic::PanicInfo) -> !
{
    loop {
        core::hint::spin_loop();
    }
}