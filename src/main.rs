#![no_std]
#![no_main]

use core::arch::{asm, global_asm};
use core::panic::PanicInfo;

mod gpio;
mod delay;

global_asm!(include_str!("boot.s"));

// 0x3F20 0008 turn pin 21 output
// 0x3F20 001C set 21 on
// 0x3F20 0028 set 21 off


#[no_mangle]
pub extern "C" fn rust_main() -> !
{
    gpio::init();

    loop {
        gpio::set_high();

        delay::sleep();

        gpio::set_low();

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