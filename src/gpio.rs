use core::marker::PhantomData;
use core::sync::atomic::{AtomicBool,Ordering};

const GPIO_BASE: usize = 0x3F20_0000;

// GPIO register offset
const GPFSEL0: usize = GPIO_BASE;
const GPSET0: usize = GPIO_BASE + 0x1C;
const GPCLR0: usize = GPIO_BASE + 0x28;
const GPLEV0: usize = GPIO_BASE + 0x34;

const GPFSEL1: usize = 0x04;
const GPIOSEL2: usize = 0x08;


pub struct Input;
pub struct Output;
pub struct Unconfigured;

static GPIO_TAKEN: AtomicBool = AtomicBool::new(false);

macro_rules!  define_gpio_pins{
    ($($field:ident : $number:literal), *$(,)?) => {
        pub struct Pins
        {
            $(
                pub $field : Pin<$number, Unconfigured>,
            )*
        }

        impl Gpio
        {
            pub fn split(self) -> Pins
            {
                let _ = self;

                Pins
                {
                    $(
                        $field: Pin{
                            mode: PhantomData,
                        },
                    )*
                }
            }
        }
        
    };
}

define_gpio_pins!
{
    gpio0 : 0,
    gpio1 : 1,
    gpio2 : 2,
    gpio3 : 3,
    gpio4 : 4,
    gpio5 : 5,
    gpio6 : 6,
    gpio7 : 7,
    gpio8 : 8,
    gpio9 : 9,
    gpio10 : 10,
    gpio11 : 11,
    gpio12 : 12,
    gpio13 : 13,
    gpio14 : 14,
    gpio15 : 15,
    gpio16 : 16,
    gpio17 : 17,
    gpio18 : 18,
    gpio19 : 19,
    gpio20 : 20
}

pub struct Pin<const N: u8, MODE>
{
    mode : PhantomData<MODE>
}


pub struct Gpio
{
    _private : (),
}

impl Gpio
{
    pub fn take() -> Option<Self>
    {
        if GPIO_TAKEN.compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed).is_ok()
        {
            Some(Self{_private:()})
        }
        else 
        {
            None
        }
    }

    // pub fn get_pin(&mut self, pin: u8) -> GpioPin<'_, Unconfigured>
    // {
    //     GpioPin { pin, data: PhantomData }
    // }

    // pub fn split(self) -> Pins
    // {
    //     Pins { gpio17: Pin{mode: PhantomData}, gpio22: Pin{mode: PhantomData} }
    // }
}


pub struct GpioPin<'a,T>
{
    pin:u8,
    data: PhantomData<(&'a mut Gpio, T)>
}

impl<'a> GpioPin<'a,Unconfigured>
{

    pub fn into_input(self) -> GpioPin<'a,Input>
    {
        self.configure(0b000);

        GpioPin { pin:self.pin, data: PhantomData }
    }

    pub fn input_output(self) -> GpioPin<'a,Output>
    {
        set_output_latch(self.pin,false);
        self.configure(0b001);

        GpioPin { pin:self.pin, data: PhantomData }

    }
}

impl<'a> GpioPin<'a,Input>
{
    pub fn into_output(self) -> GpioPin<'a, Output>
    {
        set_output_latch(self.pin,false);
        self.configure(0b001);

        GpioPin { pin: self.pin, data: PhantomData }
    }

    pub fn is_high(&self) -> bool
    {
        assert!(self.pin < 54);

        let bank = (self.pin / 32) as usize;
        let bit = self.pin % 32;


        unsafe
        {
            let address = GPIO_BASE + GPLEV0 + bank*4;
            let value = core::ptr::read_volatile(address as *mut u32);

            (value & (1 << bit)) != 0
        }
    }
}

impl<'a> GpioPin<'a,Output>
{
    pub fn into_input(self) -> GpioPin<'a, Input>
    {
        self.configure(0b000);
        GpioPin { pin: self.pin, data: PhantomData }
    }

    pub fn set_high(&mut self)
    {
        self.write_level(true);
    }

    pub fn set_low(&mut self)
    {
        self.write_level(false);
    }

    fn write_level(&mut self, value: bool)
    {
        assert!(self.pin < 54);

        let bank = (self.pin / 32) as usize;
        let bit = self.pin % 32;

        let register_offset = if value {GPSET0} else {GPCLR0};

        unsafe 
        {
            let address = GPIO_BASE + register_offset + bank*4;

            core::ptr::write_volatile(address as *mut u32, 1 << bit);
        }
    }

}

impl<'a,T> GpioPin<'a,T>
{
    fn configure(&self, function: u32)
    {
        assert!(self.pin < 54);

        let register_index = (self.pin / 10) as usize;        
        let bit_position = (( self.pin % 10 ) *3) as u32;

        unsafe
        {
            let address = GPIO_BASE + (register_index*4);
            let register = address as *mut u32;

            let mut value = core::ptr::read_volatile(register);

            value &= !(0b111 << bit_position);

            value |= function << bit_position;

            core::ptr::write_volatile(register, value);
        }
    }


}

fn set_output_latch(pin: u8, high: bool)
{
    let bank = (pin /32) as usize;
    let bit = pin % 32;

    let offset = if high {GPSET0} else {GPCLR0};

    unsafe 
    {
        let address = GPIO_BASE + offset + bank*4;

        core::ptr::write_volatile(address as *mut u32, 1u32 << bit);
    }
}


fn set_function(pin: u8, function : u32)
{
    let register = GPFSEL0 + ((pin as usize) / 10)*4;
    let shift = ((pin as usize) % 10)*3;

    unsafe 
    {
        let reg = register as *mut u32;
        let mut value = core::ptr::read_volatile(reg);

        value &= !(0b111 << shift);
        value |= function << shift;

        core::ptr::write_volatile(reg, value);
    }
}

impl<const N:u8> Pin<N,Unconfigured>
{
    pub fn into_output(self) -> Pin<N,Output>
    {
        assert!(N < 54);

        unsafe 
        {
            core::ptr::write_volatile(GPCLR0 as *mut u32, 1 << N);
        }

        set_function(N,0b001);

        Pin { mode: PhantomData }
    }

    pub fn into_input(self) -> Pin<N,Input>
    {
        assert!(N < 54);

        set_function(N,0b000);

        Pin { mode: PhantomData }
    }

}

impl<const N: u8> Pin<N, Output>
{
    pub fn set_high(&mut self)
    {
        unsafe 
        {
            core::ptr::write_volatile(GPSET0 as *mut u32, 1 << N);
        }
    }

    pub fn set_low(&mut self)
    {
        unsafe 
        {
            core::ptr::write_volatile(GPCLR0 as *mut u32, 1 << N);
        }
    }

    pub fn into_input(self) -> Pin<N,Input>
    {
        set_function(N, 0b000);

        Pin { mode: PhantomData }
    }
}

impl<const N: u8> Pin<N, Input>
{
    pub fn is_high(&self) -> bool
    {
        unsafe 
        {
            let value = core::ptr::read_volatile(GPLEV0 as *const u32);
            (value & (1<<N)) != 0
        }
    }


    pub fn into_output(self) -> Pin<N,Output>
    {
        unsafe 
        {
            core::ptr::write_volatile(GPCLR0 as *mut u32, 1 << N);
        }

        set_function(N, 0b001);

        Pin { mode: PhantomData }
    }
}

fn write_gpio_register(base : usize, pin: u8)
{
    let bank = (pin as usize) / 32;
    let bit = (pin as usize) % 32;

    unsafe 
    {
        core::ptr::write_volatile((base + bank*4) as *mut u32, 1 << bit);
    }
}

fn read_gpio_register(pin:u8) -> bool
{
    let bank = (pin as usize) / 32;
    let bit = (pin as usize) % 32;

    unsafe 
    {
        let value = core::ptr::read_volatile((GPLEV0 + bank*4) as *const u32);
        (value & (1 << bit)) != 0
    }
}