.section .text._start, "ax"
.global _start

_start:

    // Read CPU identification register
    mrs x0, mpidr_el1

    // Extract CPU core ID
    and x0, x0, #0x3

    // Only CPU core 0 is allowed to continue
    cbz x0, primary_core

secondary_core:
    wfe
    b secondary_core

primary_core:

    // Initialize stack pointer
    ldr x0, =__boot_stack_top
    mov sp, x0

    // Clear the BSS section
    ldr x0, =__bss_start
    ldr x1, =__bss_end

clear_bss:
    cmp x0, x1
    b.hs bss_done
    str xzr, [x0], #8
    b clear_bss

bss_done:

    // Call our Rust function
    bl rust_main

halt:
    wfe
    b halt