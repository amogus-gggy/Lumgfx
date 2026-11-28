#![no_std]

use core::arch::asm;

const INDEX: u16 = 0x1ce;
const DATA: u16 = 0x1cf;
const ENABLE: u16 = 4;
const CRTC: u16 = 0x3d4;
const GRAPHICS: u16 = 0x3ce;
const CRTC_REGS: [u8; 7] = [1, 7, 9, 0x12, 0x13, 0x17, 0x18];
const GRAPHICS_REGS: [u8; 2] = [5, 6];

pub struct Display {
    framebuffer: *mut u8,
    size: usize,
    crtc: [u8; CRTC_REGS.len()],
    graphics: [u8; GRAPHICS_REGS.len()],
}

impl Display {
    /// # Safety
    ///
    /// The caller must own the x86 VGA registers and supply a kernel mapping
    /// of PCI BAR 0 of the QEMU Standard VGA device for the full frame size.
    pub unsafe fn enable(framebuffer: *mut u8, width: u16, height: u16) -> Option<Self> {
        if framebuffer.is_null()
            || width == 0
            || height == 0
            || width % 8 != 0
            || !(0xb0c2..=0xb0c5).contains(&read(0))
            || read(ENABLE) & 1 != 0
        {
            return None;
        }
        let display = Self {
            framebuffer,
            size: usize::from(width) * usize::from(height) * 4,
            crtc: CRTC_REGS.map(|index| read_vga(CRTC, index)),
            graphics: GRAPHICS_REGS.map(|index| read_vga(GRAPHICS, index)),
        };
        write(1, width);
        write(2, height);
        write(3, 32);
        write(ENABLE, 0x41); // enabled, linear framebuffer
        if read(1) != width || read(2) != height || read(3) != 32 {
            return None;
        }
        Some(display)
    }

    pub fn write(&mut self, offset: usize, data: &[u8]) -> bool {
        if offset % 4 != 0
            || data.len() % 4 != 0
            || offset > self.size
            || data.len() > self.size - offset
        {
            return false;
        }
        unsafe {
            asm!(
                "cld",
                "rep movsd",
                inout("rdi") self.framebuffer.add(offset) => _,
                inout("rsi") data.as_ptr() => _,
                inout("rcx") data.len() / 4 => _,
                options(nostack),
            );
        }
        true
    }
}

impl Drop for Display {
    fn drop(&mut self) {
        write(ENABLE, 0);
        let protection = read_vga(CRTC, 0x11);
        write_vga(CRTC, 0x11, protection & !0x80);
        for (index, value) in CRTC_REGS.into_iter().zip(self.crtc) {
            write_vga(CRTC, index, value);
        }
        write_vga(CRTC, 0x11, protection);
        for (index, value) in GRAPHICS_REGS.into_iter().zip(self.graphics) {
            write_vga(GRAPHICS, index, value);
        }
    }
}

fn read(index: u16) -> u16 {
    let value: u16;
    unsafe {
        asm!("out dx, ax", in("dx") INDEX, in("ax") index, options(nomem, nostack, preserves_flags));
        asm!("in ax, dx", in("dx") DATA, out("ax") value, options(nomem, nostack, preserves_flags));
    }
    value
}

fn write(index: u16, value: u16) {
    unsafe {
        asm!("out dx, ax", in("dx") INDEX, in("ax") index, options(nomem, nostack, preserves_flags));
        asm!("out dx, ax", in("dx") DATA, in("ax") value, options(nomem, nostack, preserves_flags));
    }
}

fn read_vga(port: u16, index: u8) -> u8 {
    let value: u8;
    unsafe {
        asm!("out dx, al", in("dx") port, in("al") index, options(nomem, nostack, preserves_flags));
        asm!("in al, dx", in("dx") port + 1, out("al") value, options(nomem, nostack, preserves_flags));
    }
    value
}

fn write_vga(port: u16, index: u8, value: u8) {
    unsafe {
        asm!(
            "out dx, ax",
            in("dx") port,
            in("ax") u16::from_le_bytes([index, value]),
            options(nomem, nostack, preserves_flags)
        );
    }
}
