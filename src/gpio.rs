const GPIO_BASE: usize = 0x3F20_0000;

// GPIO register offset
const GPFSEL1: usize = 0x04;
const GPSET0: usize = 0x1C;
const GPCLR0: usize = 0x28;

// GPIO pin number
const LED_PIN:u32 = 17;

#[inline(always)]
unsafe fn mmio_write(address: usize, value: u32)
{
    core::ptr::write_volatile(address as *mut u32, value);
} 

#[inline(always)]
unsafe fn mmio_read(address: usize) -> u32
{
    core::ptr::read_volatile(address as *const u32)
} 


// GPIO initialization
pub fn init()
{
    unsafe{
        let reg = GPIO_BASE + GPFSEL1;

        let mut value = mmio_read(reg);

        value &= !(0b111 << 21);

        value |= 0b001 << 21;

        mmio_write(reg,value);

    }
}

pub fn set_high()
{
    unsafe{
        mmio_write(GPIO_BASE + GPSET0, 1 << LED_PIN);
    }
}

pub fn set_low()
{
    unsafe{
        mmio_write(GPIO_BASE + GPCLR0, 1 << LED_PIN);
    }
}
