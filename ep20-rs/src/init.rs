#![allow(non_snake_case)]

use core::ffi::{c_char, c_int, c_void};

use crate::helpers::{rd32, refresh_cabin, rdf, set_preset, wr32, wrf};
use crate::API;

const HKEY_LOCAL_MACHINE: *mut c_void = 0x8000_0002usize as *mut c_void;
const KEY_QUERY_VALUE: u32 = 1;

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExA(
        hkey: *mut c_void,
        lpSubKey: *const c_char,
        ulOptions: u32,
        samDesired: u32,
        phkResult: *mut *mut c_void,
    ) -> i32;
    fn RegQueryValueExA(
        hkey: *mut c_void,
        lpValueName: *const c_char,
        lpReserved: *mut u32,
        lpType: *mut u32,
        lpData: *mut u8,
        lpcbData: *mut u32,
    ) -> i32;
}

#[inline]
fn preset(id: i32, value: i32, now: bool) {
    unsafe { set_preset(id, value, now) }
}

#[no_mangle]
pub extern "C" fn _Init(eng: *mut c_void, loco: *mut c_void, state: c_int) -> c_int {
    unsafe { run(eng as *mut u8, loco as *mut u8, state as u32) }
}

unsafe fn run(eng: *mut u8, loco: *mut u8, state: u32) -> c_int {
    refresh_cabin(loco as *mut c_void);

    let blk = *(eng.add(0x14) as *const *mut u8);

    let mut off = 0usize;
    while off <= 0x60 {
        wr32(blk, off, 0);
        off += 4;
    }
    for o in [0x78usize, 0x7c, 0x80, 0x84, 0x88, 0x90, 0x94, 0x98] {
        wr32(blk, o, 0);
    }

    wr32(blk, 0x28, 0);
    wr32(blk, 0x2c, 0);
    wr32(blk, 0x00, 0);
    wr32(blk, 0x20, 0);
    wrf(blk, 0x14, -5.0);
    wrf(blk, 0x18, -5.0);

    wrf(loco, 0x194, 0.0);
    wrf(loco, 0x64, 0.0);
    wrf(loco, 0x38, 0.0);
    wrf(eng, 0x54, 0.0);
    wrf(loco, 0x60, 0.0);
    wrf(loco, 0x34, 0.0);
    wrf(blk, 0x58, 1.0);

    let mut buf = [0u8; 0x20];
    let mut len: u32 = 0x20;
    let mut h: *mut c_void = core::ptr::null_mut();
    if RegOpenKeyExA(
        HKEY_LOCAL_MACHINE,
        b"SOFTWARE\\WOW6432Node\\Microsoft\\Microsoft Games\\Train Simulator\\1.0\0".as_ptr()
            as *const c_char,
        0,
        KEY_QUERY_VALUE,
        &mut h,
    ) == 0
    {
        RegQueryValueExA(
            h,
            b"MVer\0".as_ptr() as *const c_char,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            buf.as_mut_ptr(),
            &mut len,
        );
        if (buf[0] as i8) > 0 {
            wr32(blk, 0x58, 0);
        }
    }

    if state & 0x100 != 0 {
        let p = loco.add(0x184) as *mut u32;
        *p |= 1;
    }

    match state & 0xff {
        0 => {
            wrf(loco, 0x194, 0.0);
            wrf(loco, 0x64, 0.0);
            wrf(loco, 0x38, 5.0);
            wrf(eng, 0x54, 0.0);
            wrf(eng, 0x1c, 0.0);
            wrf(eng, 0x20, 0.0);
            wrf(loco, 0x60, 0.0);
            wrf(eng, 0x34, 0.0);
            wrf(eng, 0x38, 0.0);
            wrf(eng, 0x88, 0.0);
            *(eng.add(0x80) as *mut i32) = 0;
            *(eng.add(0x6a) as *mut u16) = 0;
            *eng.add(0xd1) = 0;
            *eng.add(0xd0) = 0;
        }
        1 => {
            preset(200, 5, true);
            preset(0xc9, 0, true);
            preset(0xca, 1, true);
            preset(0xcd, 3, true);
            preset(0xce, 3, true);
            preset(0xcf, 1, false);
            preset(0xe5, 1, true);
            preset(0xee, 1, true);
            preset(0x25, 1, true);
            preset(0x1d6, 2, true);
            preset(0x1d7, 1, true);
            preset(0x1d8, 1, true);
            preset(0x1e0, 1, true);
            set_direction(loco);
            wrf(loco, 0x194, 7.0);
            wrf(loco, 0x64, 5.0);
            wrf(loco, 0x38, 5.2);
            wrf(eng, 0x54, 5.0);
            wrf(eng, 0x1c, 0.0);
            wrf(eng, 0x20, 0.0);
            wrf(loco, 0x60, 0.0);
            wrf(eng, 0x34, 4.0);
            wrf(eng, 0x38, 0.0);
            wrf(eng, 0x88, 0.0);
            *(eng.add(0x80) as *mut i32) = 0;
            *(eng.add(0x6a) as *mut u16) = 1;
            *eng.add(0xd1) = 1;
            *eng.add(0xd0) = 0xf;
            *loco.add(0xd) = 0xf;
            wr32(blk, 0x00, 0x1d);
            wrf(blk, 0x04, 6.0);
            wrf(blk, 0x08, 30.0);
            wrf(blk, 0x1c, 5.0);
            wrf(blk, 0x10, 5.0);
            wrf(blk, 0x14, 0.0);
            wrf(blk, 0x18, 0.0);
            wr32(blk, 0x20, rd32(blk, 0x20) | 0x100);
        }
        2 | 3 => {
            preset(0x1d6, 2, true);
            preset(0x1d7, 1, true);
            preset(0x1d8, 1, true);
            preset(0x1e0, 1, true);
            set_direction(loco);

            let vel_neg = rdf(loco, 0x44) < 0.0;
            let dir_one = *(loco.add(0x1a8) as *const i32) == 1;
            if vel_neg == dir_one {
                *(eng.add(0x80) as *mut i32) = 1;
                preset(200, 5, true);
                preset(0xc9, 4, true);
                preset(0xca, 3, true);
                preset(0xcd, 3, true);
                preset(0xce, 3, true);
                preset(0xcf, 1, false);
                preset(0xe1, 1, true);
                preset(0xe5, 1, true);
                preset(0xed, 1, true);
                preset(0xee, 1, true);
                preset(0x25, 1, true);
            } else {
                *(eng.add(0x80) as *mut i32) = -1;
                preset(0, 5, true);
                preset(1, 4, true);
                preset(2, 3, true);
                preset(5, 3, true);
                preset(6, 3, true);
                preset(7, 1, false);
                preset(0x19, 1, true);
                preset(0x1d, 1, true);
                preset(0x25, 1, true);
                preset(0x26, 1, true);
                preset(0xed, 1, true);
            }
            if *loco.add(0x1c) & 1 != 0 {
                let p = eng.add(0x80) as *mut i32;
                *p = -*p;
            }

            wrf(loco, 0x194, 9.0);
            wrf(loco, 0x64, 5.0);
            wrf(loco, 0x38, 5.2);
            wrf(eng, 0x54, 5.0);
            wrf(eng, 0x1c, 0.0);
            wrf(eng, 0x20, 0.0);
            wrf(loco, 0x60, 0.0);
            wrf(eng, 0x34, 0.0);
            wrf(eng, 0x38, 0.0);
            wrf(eng, 0x88, 0.0);
            *(eng.add(0x80) as *mut i32) = 0;
            *(eng.add(0x6a) as *mut u16) = 1;
            *eng.add(0xd1) = 1;
            *eng.add(0xd0) = 0xf;
            *loco.add(0xd) = 0xf;
            wr32(blk, 0x00, 0x41d);
            wrf(blk, 0x04, 6.0);
            wrf(blk, 0x08, 30.0);
            wrf(blk, 0x1c, 5.0);
            wrf(blk, 0x10, 5.0);
            wrf(blk, 0x14, 0.0);
            wrf(blk, 0x18, 0.0);
            wr32(blk, 0x20, rd32(blk, 0x20) | 0x100);
        }
        _ => {}
    }
    1
}

unsafe fn set_direction(loco: *mut u8) {
    let p = loco.add(0x184) as *mut u32;
    *p |= 1;
    let api = match API {
        Some(ref a) => a,
        None => return,
    };
    let f = match api.SetIntegerG {
        Some(f) => f,
        None => return,
    };
    let v = if *(loco.add(0x1a8) as *const i32) == 1 {
        -1
    } else {
        1
    };
    f(loco as crate::rts::Rt, 6, v);
}
