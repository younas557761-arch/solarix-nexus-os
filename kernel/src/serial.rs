use core::arch::asm;
pub fn init() { unsafe { outb(0x3F9,0); outb(0x3FB,0x80); outb(0x3F8,3); outb(0x3F9,0); outb(0x3FB,3); outb(0x3FA,0xC7); outb(0x3FC,0x0B); } }
pub fn write(s:&str) { for b in s.bytes() { unsafe { outb(0x3F8,b); } } }
unsafe fn outb(port:u16,value:u8) { asm!("out dx, al",in("dx") port,in("al") value,options(nomem,nostack,preserves_flags)); }
