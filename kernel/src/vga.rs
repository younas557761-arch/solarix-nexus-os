use core::ptr::write_volatile;
const VGA:*mut u8=0xb8000 as *mut u8;
static mut CURSOR:usize=0;
pub fn clear(){unsafe{for i in 0..2000{write_volatile(VGA.add(i*2),b' ');write_volatile(VGA.add(i*2+1),0x07);}CURSOR=0;}}
pub fn write(s:&str){unsafe{for b in s.bytes(){if b==b'\n'{CURSOR=((CURSOR/80)+1)*80;}else if CURSOR<2000{write_volatile(VGA.add(CURSOR*2),b);write_volatile(VGA.add(CURSOR*2+1),0x0b);CURSOR+=1;}}}}
