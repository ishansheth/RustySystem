ENTRY(_start)

SECTIONS
{
    . = 0x80000;

    .text :
    {
        KEEP(*(.text._start))
        *(.text .text.*)
    }

    .rodata :
    {
        *(.rodata .rodata.*)
    }

    .data :
    {
        *(.data .data.*)
    }

    .bss :
    {
        . = ALIGN(16);

        __bss_start = .;

        *(.bss .bss.*)
        *(COMMON)

        . = ALIGN(16);
        __bss_end = .;

        /* Reserve 16 KB for our initial stack */
        . += 0x4000;

        __boot_stack_top = .;
    }

    /DISCARD/ :
    {
        *(.eh_frame*)
        *(.comment)
        *(.note*)
    }
}