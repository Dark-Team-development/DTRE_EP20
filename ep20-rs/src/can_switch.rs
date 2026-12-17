#![allow(non_snake_case, dead_code)]

use core::ffi::c_void;

use crate::rts::Rt;
use crate::API;

const DAT_410AA0: f32 = 0.0;
const DAT_410AA4: f32 = 5.0;
const DAT_410AB0: f32 = 30.0;

use crate::helpers::{cab_word, rd32, refresh_cabin, rdf, wr32, wrf, G_CABIN};

unsafe fn push_event(obj: *mut u8, code: i32) -> bool {
    if code == 0 {
        return false;
    }
    let start = *(obj.add(200) as *const u16);
    let mut i = start;
    while i < 0x60 {
        let slot = obj.add(8 + i as usize * 2) as *mut u16;
        if *slot == 0 {
            *slot = code as u16;
            return true;
        }
        i += 1;
    }
    if i == 0x60 {
        let mut j: u16 = 0;
        while j < start {
            let slot = obj.add(8 + j as usize * 2) as *mut u16;
            if *slot == 0 {
                *slot = code as u16;
                return true;
            }
            j += 1;
        }
    }
    false
}

pub(crate) unsafe fn sound(car: *mut c_void, code: i32) -> bool {
    unsafe {
        let api = match API {
            Some(ref a) => a,
            None => return true,
        };
        let f = match api.GetLocoObject {
            Some(f) => f,
            None => return true,
        };
        let obj = f(api.dll, car as Rt, 0x11, 1, -1);
        if obj.is_null() {
            return true;
        }
        push_event(obj as *mut u8, code)
    }
}

pub(crate) unsafe fn gate(car: *mut c_void, code: i32) -> bool {
    unsafe {
        let mut r = true;
        let api = match API {
            Some(ref a) => a,
            None => return r,
        };
        let f = match api.GetLocoObject {
            Some(f) => f,
            None => return r,
        };
        let o1 = f(api.dll, car as Rt, 0x11, 0, -1);
        let o2 = f(api.dll, car as Rt, 0x11, 1, -1);
        if !o1.is_null() {
            r = push_event(o1 as *mut u8, code);
        }
        if !o2.is_null() {
            let r2 = push_event(o2 as *mut u8, code);
            r = r2 && r;
        }
        r
    }
}

unsafe fn dispatch_cmd(eng: *mut u8, car: *mut c_void, _value: i32, id: u32) {
    let blk = *(eng.add(0x14) as *const *mut u8);
    let pi5 = blk.add(0x2c) as *mut i32;
    let pi6 = blk.add(0x78) as *mut i32;

    match id {
        0x141 | 0x79 => {
            if rd32(blk, 0) & 0x800000 == 0 {
                if cab_word(2) != 1 || cab_word(0xca) != 1 {
                    wr32(blk, 0, rd32(blk, 0) | 0x800000);
                    sound(car, 0x131);
                }
            } else {
                wr32(blk, 0, rd32(blk, 0) & 0xff7f_ffff);
                if rd32(blk, 0) & 0x100 == 0 {
                    sound(car, 0x130);
                } else {
                    sound(car, 0x12f);
                }
            }
        }
        0x142 | 0x7b => {
            if rd32(blk, 0) & 0x800000 != 0 {
                *(eng.add(0x80) as *mut i32) = 1;
                sound(car, 0x12d);
            }
        }
        0x143 | 0x7a => {
            if rd32(blk, 0) & 0x800000 != 0 {
                *(eng.add(0x80) as *mut i32) = -1;
                sound(car, 0x12e);
            }
        }
        0x147 | 0x7f => {
            if rd32(blk, 0) & 0x800000 != 0 && *pi5 > 0 {
                *pi5 -= 1;
            }
        }
        0x149 | 0x81 => {
            if rd32(blk, 0) & 0x800000 != 0 && *pi5 < 100 {
                *pi5 += 1;
            }
        }
        _ => {}
    }

    if !((0x154..=0x16c).contains(&id) || (0x172..=0x18a).contains(&id)) {
        return;
    }
    if rdf(blk, 8) < 20.0 {
        return;
    }
    if *blk.add(0x79) & 2 != 0 {
        if id != 0x15e && id != 0x17c {
            return;
        }
        *pi6 = 0;
        sound(car, 0xed7);
        return;
    }
    let mut lab = false;
    if id < 0x173 {
        if id == 0x172 || id == 0x154 {
            if *pi6 == 0x200 {
                return;
            }
            *pi6 = 0;
            sound(car, 0xed7);
            return;
        }
        if id == 0x155 {
            lab = true;
        } else if id != 0x156 {
            return;
        }
    } else {
        if id == 0x173 {
            lab = true;
        } else if id != 0x174 {
            return;
        }
    }
    if lab {
        if *pi6 != 0 && *pi6 != 1 {
            return;
        }
        *pi6 = 0x200;
        sound(car, 0xed7);
        return;
    }
    if *pi6 == 0 {
        *pi6 = 1;
        sound(car, 0xed7);
    }
}

pub(crate) fn peer_block(car: *mut c_void) -> Option<*mut u8> {
    const NAME: [u16; 7] = [b'U' as u16, b'S' as u16, b'A' as u16, b'V' as u16, b'P' as u16, b'L' as u16, 0];
    unsafe {
        let api = match API {
            Some(ref a) => a,
            None => return None,
        };
        let f = match api.GetLocoObjectByName {
            Some(f) => f,
            None => return None,
        };
        let obj = f(api.dll, car as Rt, 0x16, NAME.as_ptr(), -1);
        if obj.is_null() {
            return None;
        }
        Some(rd32(obj as *mut u8, 0x14) as *mut u8)
    }
}

#[inline]
fn toggle(w: u32, bit: u32) -> (u32, bool) {
    let on = w & bit == 0;
    (if on { w | bit } else { w & !bit }, on)
}

#[inline]
fn commit(blk: *mut u8, id: u32) {
    unsafe {
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, id);
    }
}

#[no_mangle]
pub extern "C" fn _CanSwitch(
    car: *mut c_void,
    eng: *mut c_void,
    switch_id: u32,
    value: i32,
) -> i32 {
    unsafe { run(car, eng, switch_id, value) }
}

unsafe fn run(car_ptr: *mut c_void, eng_ptr: *mut c_void, id: u32, val: i32) -> i32 {
    let car = car_ptr as *mut u8;
    let eng = eng_ptr as *mut u8;
    let blk = *(eng.add(0x14) as *const *mut u8);

    G_CABIN = refresh_cabin(car_ptr);
    if val != 0 {
        dispatch_cmd(eng, car_ptr, val, id);
    }

    if cab_word(0x204) != 0
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
        && (cab_word(0x1d) != 0 || cab_word(0xe5) != 0)
        && val != 0
    {
        if matches!(id, 0x57 | 0x5b | 0x5d | 0x61) {
            sound(car_ptr, 0x9d);
        }
        if matches!(id, 0x58 | 0x5c | 0x5e | 0x62) {
            sound(car_ptr, 0x9e);
        }
        if matches!(id, 0x59 | 0x5a | 0x5f | 0x60) {
            sound(car_ptr, 0xa3);
        }
    }

    let peer = peer_block(car_ptr);
    if matches!(id, 0 | 3 | 4 | 7 | 8 | 200 | 0xcb | 0xcc | 0xcf | 0xd0) {
        if let Some(ob) = peer {
            let w = rd32(ob, 0x3c);
            if w & 0x18 == 0x18 {
                sound(car_ptr, 0xe7f);
                wr32(ob, 0x3c, w & !0x8);
            }
        }
    }

    if id == 5 && cab_word(0xcd) != 0 {
        return 0;
    }
    if id == 0xcd && cab_word(5) != 0 {
        return 0;
    }

    if id == 0x191 && val != 0 {
        let w = rd32(blk, 0x20);
        wr32(
            blk,
            0x20,
            if (*blk.add(0x21) & 2) == 0 { w | 0x200 } else { w & !0x200 },
        );
    }
    if id == 0x1af && val != 0 {
        let w = rd32(blk, 0x20);
        wr32(
            blk,
            0x20,
            if (*blk.add(0x21) & 4) == 0 { w | 0x400 } else { w & !0x400 },
        );
    }
    if id == 0x2c && val != 0 && cab_word(5) != 0 {
        wr32(blk, 0x20, rd32(blk, 0x20) & !0x800);
    }
    if id == 0xf4 && val != 0 && cab_word(0xcd) != 0 {
        wr32(blk, 0x20, rd32(blk, 0x20) & !0x1000);
    }
    if id == 0x2d && val != 0 && cab_word(5) != 0 {
        wr32(blk, 0x20, rd32(blk, 0x20) | 0x800);
    }
    if id == 0xf5 && val != 0 && cab_word(0xcd) != 0 {
        wr32(blk, 0x20, rd32(blk, 0x20) | 0x1000);
    }
    if id == 0x2f && val != 0 && cab_word(5) != 0 {
        wr32(blk, 0x20, rd32(blk, 0x20) & !0x2000);
    }
    if id == 0xf7 && val != 0 && cab_word(0xcd) != 0 {
        wr32(blk, 0x20, rd32(blk, 0x20) & !0x4000);
    }
    if id == 0x2e && val != 0 && cab_word(5) != 0 {
        wr32(blk, 0x20, rd32(blk, 0x20) | 0x2000);
    }
    if id == 0xf6 && val != 0 {
        wr32(blk, 0x20, rd32(blk, 0x20) | 0x4000);
    }
    if id == 0x31 && val != 0 && cab_word(5) != 0 {
        wr32(blk, 0x20, rd32(blk, 0x20) & !0x8000);
    }
    if id == 0xf9 && val != 0 && cab_word(0xcd) != 0 {
        wr32(blk, 0x20, rd32(blk, 0x20) & !0x10000);
    }
    if id == 0x30 && val != 0 && cab_word(5) != 0 {
        wr32(blk, 0x20, rd32(blk, 0x20) | 0x8000);
    }
    if id == 0xf8 && val != 0 && cab_word(0xcd) != 0 {
        wr32(blk, 0x20, rd32(blk, 0x20) | 0x10000);
    }

    if id == 2 {
        if cab_word(0xca) != 1 {
            return 0;
        }
        if (rd32(blk, 0) & 1) != 0 {
            if val == 1 && rdf(blk, 0x38) <= DAT_410AA0 {
                return 0;
            }
            if val == 0 {
                sound(car_ptr, 0x12e);
            }
            if val == 2 {
                sound(car_ptr, 0x12d);
            }
        }
        if val != 1 {
            let v: i32 = if val == 2 { -1 } else { 1 };
            wr32(eng, 0x80, v as u32);
        }
    }
    if id == 0xca {
        if cab_word(2) != 1 {
            return 0;
        }
        if (rd32(blk, 0) & 1) != 0 {
            if val == 1 && rdf(blk, 0x38) <= DAT_410AA0 {
                return 0;
            }
            if val == 0 {
                sound(car_ptr, 0x12e);
            }
            if val == 2 {
                sound(car_ptr, 0x12d);
            }
        }
        if val != 1 {
            let v: i32 = if val == 2 { 1 } else { -1 };
            wr32(eng, 0x80, v as u32);
        }
    }

    if (rd32(blk, 0) & 1) != 0 && id == 8 && val == 1 && cab_word(5) != 0 {
        if rd32(blk, 0x2c) as i32 == 0 {
            wrf(blk, 0x38, 5.0);
        } else {
            wr32(blk, 0, rd32(blk, 0) | 0x80000);
            if (rd32(blk, 0) & 0x100) != 0 {
                wr32(blk, 0, rd32(blk, 0) & !0x100);
                sound(car_ptr, 0x130);
                wrf(blk, 0x40, 0.5);
                wr32(blk, 0x44, 0xf);
            }
        }
    }
    if (rd32(blk, 0) & 1) != 0 && id == 9 && val == 1 && cab_word(5) != 0 {
        if (rd32(blk, 0) & 4) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 4);
            sound(car_ptr, 0x89);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !4);
            sound(car_ptr, 0x8a);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 9);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 10 && val == 1 && cab_word(5) != 0 {
        if (rd32(blk, 0) & 8) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 8);
            sound(car_ptr, 0x89);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !8);
            sound(car_ptr, 0x8a);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 10);
    }
    if (*car.add(0xd) & 0xf) != 0
        && DAT_410AA4 <= rdf(blk, 0x10)
        && DAT_410AA0 < rdf(car, 0x1f8)
        && id == 0xb
        && val == 1
        && cab_word(5) != 0
        && (rd32(blk, 0x60) & 2) == 0
    {
        if (rd32(blk, 0) & 0x10) == 0 && rd32(blk, 0x2c) != 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x100000);
            wr32(blk, 0x60, rd32(blk, 0x60) | 4);
        } else {
            if (rd32(blk, 0) & 0x10) == 0 {
                wr32(blk, 0, rd32(blk, 0) | 0x10);
            } else {
                wr32(blk, 0, rd32(blk, 0) & !0x10);
            }
            wrf(blk, 0x40, 0.5);
            wr32(blk, 0x44, 0xb);
        }
    }
    if DAT_410AA4 <= rdf(blk, 0x1c)
        && id == 0xc
        && val == 1
        && cab_word(5) != 0
        && (rd32(blk, 0x60) & 1) == 0
    {
        if (rd32(blk, 0) & 0x20) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x20);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x20);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xc);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0xd && val == 1 && cab_word(5) != 0 {
        if (rd32(blk, 0) & 0x40) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x40);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x40);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xd);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0xe && val == 1 && cab_word(5) != 0 {
        if let Some(ob) = peer_block(car_ptr) {
            let w = rd32(ob, 0x3c);
            if (rd32(blk, 0) & 0x80) == 0 {
                if (*ob.add(0x3c) & 0x10) != 0 {
                    wr32(ob, 0x3c, w | 0x18);
                }
            } else if w & 0x18 != 0 {
                wr32(ob, 0x3c, w & !0x8);
            }
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xe);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0xf && val == 1 && cab_word(5) != 0 {
        if (rd32(blk, 0) & 0x100) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x100);
            sound(car_ptr, 0x12f);
            let x = rdf(car, 0x44) as f64 * 3.6;
            wr32(blk, 0x28, crate::helpers::x87_trunc(x.abs()) as u32);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x100);
            sound(car_ptr, 0x130);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xf);
    }
    if (rd32(blk, 0) & 1) != 0
        && DAT_410AB0 <= rdf(blk, 0x1c)
        && DAT_410AA0 < rdf(car, 0x1f8)
        && id == 0x13
        && val == 1
        && cab_word(5) != 0
    {
        if (rd32(blk, 0) & 0x200) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x200);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x200);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0x13);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0x11 && val == 1 && cab_word(5) != 0 {
        if (rd32(blk, 0) & 0x400) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x400);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x400);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0x11);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0x12 && val == 1 && cab_word(5) != 0 {
        if (rd32(blk, 0) & 0x1000) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x1000);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x1000);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0x12);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0x14 && val == 1 && cab_word(5) != 0 {
        if (rd32(blk, 0) & 0x2000) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x2000);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x2000);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0x14);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0x15 && val == 1 && cab_word(5) != 0 {
        if (rd32(blk, 0) & 0x4000) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x4000);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x4000);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0x15);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0x16 && val == 1 && cab_word(5) != 0 {
        if (rd32(blk, 0) & 0x8000) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x8000);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x8000);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0x16);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0x18 && val == 1 && cab_word(5) != 0 {
        if (rd32(blk, 0) & 0x10000) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x10000);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x10000);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0x18);
    }
    if (rd32(blk, 0) & 1) != 0 && (id == 0x10 || id == 0xd8) && val == 1 {
        let mut b = rd32(blk, 0x60);
        const BITS: [u32; 14] = [
            0x2000, 0x1000, 0x800, 0x400, 0x200, 0x100, 0x80, 0x40, 0x20, 0x10, 8, 4, 2, 1,
        ];
        for &bit in BITS.iter() {
            if b & bit != 0 {
                b &= !bit;
                if bit == 1 {
                    wr32(blk, 0, rd32(blk, 0) & !0x20);
                }
                break;
            }
        }
        wr32(blk, 0x60, b);
        if (rd32(blk, 0) & 0x100000) != 0 && rd32(blk, 0x60) == 0 {
            wr32(blk, 0, rd32(blk, 0) & !0x100000);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, id);
    }

    if (rd32(blk, 0) & 1) != 0 && id == 0xd0 && val == 1 && cab_word(0xcd) != 0 {
        if rd32(blk, 0x2c) as i32 == 0 {
            wrf(blk, 0x38, 5.0);
        } else {
            wr32(blk, 0, rd32(blk, 0) | 0x80000);
            if (rd32(blk, 0) & 0x100) != 0 {
                wr32(blk, 0, rd32(blk, 0) & !0x100);
                sound(car_ptr, 0x130);
                wrf(blk, 0x40, 0.5);
                wr32(blk, 0x44, 0xd7);
            }
        }
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0xd1 && val == 1 && cab_word(0xcd) != 0 {
        if (rd32(blk, 0) & 4) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 4);
            sound(car_ptr, 0x89);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !4);
            sound(car_ptr, 0x8a);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xd1);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0xd2 && val == 1 && cab_word(0xcd) != 0 {
        if (rd32(blk, 0) & 8) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 8);
            gate(car_ptr, 0x89);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !8);
            sound(car_ptr, 0x8a);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xd2);
    }
    if (*car.add(0xd) & 0xf) != 0
        && DAT_410AA4 <= rdf(blk, 0x10)
        && DAT_410AA0 < rdf(car, 0x1f8)
        && id == 0xd3
        && val == 1
        && cab_word(0xcd) != 0
        && (rd32(blk, 0x60) & 2) == 0
    {
        if (rd32(blk, 0) & 0x10) == 0 && rd32(blk, 0x2c) != 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x100000);
            wr32(blk, 0x60, rd32(blk, 0x60) | 4);
        } else {
            if (rd32(blk, 0) & 0x10) == 0 {
                wr32(blk, 0, rd32(blk, 0) | 0x10);
            } else {
                wr32(blk, 0, rd32(blk, 0) & !0x10);
            }
            wrf(blk, 0x40, 0.5);
            wr32(blk, 0x44, 0xd3);
        }
    }
    if DAT_410AA4 <= rdf(blk, 0x1c)
        && id == 0xd4
        && val == 1
        && cab_word(0xcd) != 0
        && (rd32(blk, 0x60) & 1) == 0
    {
        if (rd32(blk, 0) & 0x20) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x20);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x20);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xd4);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0xd5 && val == 1 && cab_word(0xcd) != 0 {
        if (rd32(blk, 0) & 0x40) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x40);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x40);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xd5);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0xd6 && val == 1 && cab_word(0xcd) != 0 {
        if let Some(ob) = peer_block(car_ptr) {
            let w = rd32(ob, 0x3c);
            if (rd32(blk, 0) & 0x80) == 0 {
                if (*ob.add(0x3c) & 0x10) != 0 {
                    wr32(ob, 0x3c, w | 0x18);
                }
            } else if w & 0x18 != 0 {
                wr32(ob, 0x3c, w & !0x8);
            }
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xd6);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0xd7 && val == 1 && cab_word(0xcd) != 0 {
        if (rd32(blk, 0) & 0x100) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x100);
            sound(car_ptr, 0x12f);
            let x = rdf(car, 0x44) as f64 * 3.6;
            wr32(blk, 0x28, x.abs() as i32 as u32);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x100);
            sound(car_ptr, 0x130);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xd7);
    }
    if (rd32(blk, 0) & 1) != 0
        && DAT_410AB0 <= rdf(blk, 0x1c)
        && DAT_410AA0 < rdf(car, 0x1f8)
        && id == 0xdb
        && val == 1
        && cab_word(0xcd) != 0
    {
        if (rd32(blk, 0) & 0x200) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x200);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x200);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xdb);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0xd9 && val == 1 && cab_word(0xcd) != 0 {
        if (rd32(blk, 0) & 0x400) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x400);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x400);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xd9);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0xda && val == 1 && cab_word(0xcd) != 0 {
        if (rd32(blk, 0) & 0x1000) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x1000);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x1000);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xda);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0xdc && val == 1 && cab_word(0xcd) != 0 {
        if (rd32(blk, 0) & 0x2000) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x2000);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x2000);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xdc);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0xdd && val == 1 && cab_word(0xcd) != 0 {
        if (rd32(blk, 0) & 0x4000) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x4000);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x4000);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xdd);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0xde && val == 1 && cab_word(0xcd) != 0 {
        if (rd32(blk, 0) & 0x8000) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x8000);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x8000);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xde);
    }
    if (rd32(blk, 0) & 1) != 0 && id == 0xe0 && val == 1 && cab_word(0xcd) != 0 {
        if (rd32(blk, 0) & 0x10000) == 0 {
            wr32(blk, 0, rd32(blk, 0) | 0x10000);
        } else {
            wr32(blk, 0, rd32(blk, 0) & !0x10000);
        }
        wrf(blk, 0x40, 0.5);
        wr32(blk, 0x44, 0xe0);
    }

    dispatch_event(car_ptr, id);
    1
}

fn dispatch_event(car: *mut c_void, id: u32) {
    let sub = |k: u32| id.wrapping_sub(k);
    unsafe {
        if (id as i32) > 0xce {
            if (id as i32) < 0x1d7 {
                if id != 0x1d6 && sub(0xe1) > 8 && sub(0xed) > 1 && sub(0x136) > 3 {
                    return;
                }
            } else {
                if sub(0x1d7) < 3 || sub(0x1e0) < 0x32 {
                    sound(car, 0x9a);
                    return;
                }
                if sub(0x212) > 4 {
                    return;
                }
            }
            sound(car, 300);
            return;
        }
        if id == 0xce {
            sound(car, 0x12);
            return;
        }
        if (id as i32) < 0x25 {
            if id == 2 {
                sound(car, 0x0f);
                return;
            }
            if id == 5 {
                sound(car, 0x13);
                return;
            }
            if id == 6 {
                sound(car, 0x12);
                return;
            }
            if sub(0x19) > 8 {
                return;
            }
        } else if sub(0x25) > 1 && sub(0x6e) > 3 {
            if id == 0xca {
                sound(car, 0x0f);
                return;
            }
            if id == 0xcd {
                sound(car, 0x13);
                return;
            }
            return;
        }
        sound(car, 300);
    }
}
