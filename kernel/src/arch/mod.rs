//! Architecture-specific CPU primitives.

#[inline]
pub fn halt() {
    x86_64::instructions::hlt();
}

#[inline]
pub fn disable_interrupts() {
    x86_64::instructions::interrupts::disable();
}

#[inline]
pub fn enable_interrupts() {
    x86_64::instructions::interrupts::enable();
}
