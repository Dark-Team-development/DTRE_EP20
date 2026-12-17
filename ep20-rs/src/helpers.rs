#![allow(non_snake_case)]

use core::ffi::c_void;

use crate::rts::Rt;
use crate::API;

pub(crate) static mut G_CABIN: *mut c_void = core::ptr::null_mut();

#[inline]
pub(crate) unsafe fn rd32(p: *mut u8, off: usize) -> u32 {
    *(p.add(off) as *const u32)
}

#[inline]
pub(crate) unsafe fn wr32(p: *mut u8, off: usize, v: u32) {
    *(p.add(off) as *mut u32) = v;
}

#[inline]
pub(crate) unsafe fn rdf(p: *mut u8, off: usize) -> f32 {
    *(p.add(off) as *const f32)
}

#[inline]
pub(crate) unsafe fn wrf(p: *mut u8, off: usize, v: f32) {
    *(p.add(off) as *mut f32) = v;
}

pub(crate) unsafe fn refresh_cabin(loco: *mut c_void) -> *mut c_void {
    let api = match API {
        Some(ref a) => a,
        None => return core::ptr::null_mut(),
    };
    let f = match api.GetLocoObject {
        Some(f) => f,
        None => return core::ptr::null_mut(),
    };
    let cabin = f(api.dll, loco as Rt, 7, 0, -1);
    G_CABIN = cabin;
    cabin
}

pub(crate) fn cab_word(id: i32) -> i32 {
    unsafe {
        let cabin = G_CABIN;
        if cabin.is_null() {
            return -1;
        }
        let api = match API {
            Some(ref a) => a,
            None => return -1,
        };
        let f = match api.GetCabObject {
            Some(f) => f,
            None => return -1,
        };
        let obj = f(api.dll, cabin as Rt, 1, id, -1);
        if obj.is_null() {
            return -1;
        }
        *(obj.add(0x2C) as *const i32)
    }
}

pub(crate) unsafe fn set_preset(id: i32, value: i32, now: bool) {
    let api = match API {
        Some(ref a) => a,
        None => return,
    };
    let f = match api.GetCabObject {
        Some(f) => f,
        None => return,
    };
    let cabin = G_CABIN;
    if cabin.is_null() {
        return;
    }
    let obj = f(api.dll, cabin as Rt, 1, id, -1);
    if obj.is_null() {
        return;
    }
    *(obj.add(0x30) as *mut i32) = value;
    if now {
        *(obj.add(0x2C) as *mut i32) = value;
    }
}

#[inline]
pub(crate) fn cab_obj(cab: *mut c_void, code: i32, idx: i32) -> *mut u8 {
    unsafe {
        let api = match API {
            Some(ref a) => a,
            None => return core::ptr::null_mut(),
        };
        let f = match api.GetCabObject {
            Some(f) => f,
            None => return core::ptr::null_mut(),
        };
        f(api.dll, cab as Rt, code, idx, -1) as *mut u8
    }
}

pub(crate) fn disp_float(cab: *mut c_void, idx: i32) -> f32 {
    let obj = cab_obj(cab, 2, idx);
    if obj.is_null() {
        return 0.0;
    }
    unsafe { *(obj.add(0x68) as *const f32) }
}

pub(crate) fn disp_word(cab: *mut c_void, idx: i32) -> u32 {
    let obj = cab_obj(cab, 2, idx);
    if obj.is_null() {
        return 0;
    }
    unsafe { *(obj.add(0x2C) as *const u32) }
}

pub(crate) fn set_disp_word(cab: *mut c_void, idx: i32, value: i32) {
    let obj = cab_obj(cab, 2, idx);
    if obj.is_null() {
        return;
    }
    unsafe { *(obj.add(0x2C) as *mut i32) = value; }
}

pub(crate) fn set_disp_float(cab: *mut c_void, idx: i32, v: f32) {
    let obj = cab_obj(cab, 2, idx);
    if obj.is_null() {
        return;
    }
    unsafe { *(obj.add(0x68) as *mut f32) = v; }
}

#[inline]
pub(crate) fn x87_trunc(v: f64) -> i32 {
    if v.is_nan() || v >= 9223372036854775808.0 || v < -9223372036854775808.0 {
        0
    } else {
        (v as i64) as i32
    }
}

pub(crate) type TByte = (u64, u16);
pub(crate) const TB_001: TByte = (0x8312_6e97_8d4f_df3b, 0x3ff5);
pub(crate) const TB_01: TByte = (0xcccc_cccc_cccc_cccd, 0x3ffb);
pub(crate) const TB_00529748: TByte = (0xd8fc_1a90_7a02_b5b6, 0x3ffa);
pub(crate) const TB_1_12: TByte = (0xaaaa_aaaa_aaaa_aaab, 0x3ffb);
pub(crate) const TB_001_704: TByte = (0xa3d7_0a3d_70a3_d70a, 0x3ff8);
pub(crate) const TB_0434216: TByte = (0xde51_9749_b2da_fda0, 0x3ffd);
pub(crate) const TB_1_6: TByte = (0xaaaa_aaaa_aaaa_aaab, 0x3ffc);

pub(crate) fn mul_tbyte_f64(x: f64, tb: TByte) -> f64 {
    let (lo, hi) = tb;
    let sign = x.is_sign_negative() ^ ((hi >> 15) & 1 != 0);
    let sgn = |v: f64| if sign { -v } else { v };
    if x.is_nan() || (hi & 0x7fff) == 0x7fff {
        return f64::NAN;
    }
    if lo == 0 && (hi & 0x7fff) == 0 {
        return if sign { -0.0 } else { 0.0 };
    }
    if x == 0.0 || lo == 0 {
        return if sign { -0.0 } else { 0.0 };
    }
    if x.is_infinite() {
        return sgn(f64::INFINITY);
    }
    let bits = x.to_bits();
    let raw = ((bits >> 52) & 0x7ff) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    let (mx, ex) = if raw == 0 {
        (frac as u128, -1074i32)
    } else {
        (((1u64 << 52) | frac) as u128, raw - 1023 - 52)
    };
    let et = ((hi & 0x7fff) as i32) - 16383 - 63;
    let m = mx * (lo as u128);
    if m == 0 {
        return if sign { -0.0 } else { 0.0 };
    }
    let e = ex + et;
    let hb = 127 - m.leading_zeros() as i32;
    let mut exp = e + hb;
    if exp > 1023 {
        return sgn(f64::INFINITY);
    }
    if exp >= -1022 {
        let shift = hb - 52;
        let mut q: u128;
        if shift > 0 {
            let sh = shift as u32;
            q = m >> sh;
            let rem = m & ((1u128 << sh) - 1);
            let half = 1u128 << (sh - 1);
            if rem > half || (rem == half && (q & 1) != 0) {
                q += 1;
            }
            if q == (1u128 << 53) {
                q >>= 1;
                exp += 1;
                if exp > 1023 {
                    return sgn(f64::INFINITY);
                }
            }
        } else {
            q = m << ((-shift) as u32);
        }
        let ef = (exp + 1023) as u64;
        let fb = (q as u64) & ((1u64 << 52) - 1);
        let out = (if sign { 1u64 << 63 } else { 0 }) | (ef << 52) | fb;
        return f64::from_bits(out);
    }
    let sc = e + 1074;
    let f: u128;
    if sc >= 0 {
        let sh = sc as u32;
        if sh >= 128 {
            return sgn(f64::INFINITY);
        }
        f = m << sh;
    } else {
        let sh = (-sc) as u32;
        if sh > 127 {
            return if sign { -0.0 } else { 0.0 };
        }
        let mut q = m >> sh;
        let rem = m & ((1u128 << sh) - 1);
        let half = 1u128 << (sh - 1);
        if rem > half || (rem == half && (q & 1) != 0) {
            q += 1;
        }
        f = q;
    }
    if f == (1u128 << 52) {
        let out = (if sign { 1u64 << 63 } else { 0 }) | (1u64 << 52);
        return f64::from_bits(out);
    }
    let out = (if sign { 1u64 << 63 } else { 0 }) | ((f as u64) & ((1u64 << 52) - 1));
    f64::from_bits(out)
}

pub(crate) fn f152c(
    cab: *mut c_void,
    index: i32,
    target: f32,
    max: i32,
    rate: i32,
    dt: f32,
) {
    let mut local8 = disp_float(cab, index);
    let mut localc = x87_trunc(disp_word(cab, index) as f64 - max as f64);

    if dt >= 1.0 {
        localc = 0;
        local8 = target;
    }

    let factor = 60.0f64 / (1.0f64 / dt as f64);

    if local8 < target && localc < max + rate {
        let inc = (if localc < 0 { 2 } else { 1 }) * rate;
        localc = x87_trunc(localc as f64 + factor * inc as f64);
    }
    if local8 > target && localc > -(max + rate) {
        let inc = (if localc > 0 { 2 } else { 1 }) * rate;
        localc = x87_trunc(localc as f64 - factor * inc as f64);
    }

    let diff = (local8 as f64 - target as f64).abs();

    let obj = cab_obj(cab, 2, index);
    if !obj.is_null() {
        let obj38 = unsafe { *(obj.add(0x38) as *const f32) } as f64;
        if diff < mul_tbyte_f64(obj38, TB_001_704)
            && (localc as f64) < mul_tbyte_f64(max as f64, TB_01)
            && localc > 0
        {
            localc = 0;
        }
    }

    local8 = (local8 as f64 + mul_tbyte_f64(localc as f64, TB_001_704)) as f32;
    if local8 < 0.0 {
        local8 = 0.0;
    }

    let obj = cab_obj(cab, 2, index);
    if !obj.is_null() {
        let obj38 = unsafe { *(obj.add(0x38) as *const f32) };
        if obj38 < local8 {
            localc = -localc;
        }
    }

    set_disp_word(cab, index, localc + max);
    set_disp_float(cab, index, local8);
}

#[inline]
fn loco_obj(loco: *mut c_void, code: i32, index: i32) -> *mut u8 {
    unsafe {
        let api = match API {
            Some(ref a) => a,
            None => return core::ptr::null_mut(),
        };
        let f = match api.GetLocoObject {
            Some(f) => f,
            None => return core::ptr::null_mut(),
        };
        f(api.dll, loco as Rt, code, index, -1) as *mut u8
    }
}

pub(crate) fn f414(loco: *mut c_void) -> *mut u8 {
    loco_obj(loco, 0x11, 1)
}

pub(crate) fn f434(loco: *mut c_void) -> *mut u8 {
    loco_obj(loco, 0x11, 0)
}

pub(crate) fn f454(loco: *mut c_void, index: i32, on: bool) {
    let obj = loco_obj(loco, 0x10, index & 0xffff);
    if obj.is_null() {
        return;
    }
    unsafe {
        let p = obj as *mut u32;
        let v = core::ptr::read_unaligned(p);
        core::ptr::write_unaligned(p, if on { v | 8 } else { v & !8 });
    }
}

pub(crate) fn f4c0(cab: *mut c_void, index: i32, v: u32) {
    let obj = cab_obj(cab, 0xf, index);
    if obj.is_null() {
        return;
    }
    unsafe {
        core::ptr::write_unaligned(obj.add(0x50) as *mut u32, v);
    }
}

pub(crate) fn f4f4(cab: *mut c_void, name: *const u16) -> *mut u8 {
    unsafe {
        let api = match API {
            Some(ref a) => a,
            None => return core::ptr::null_mut(),
        };
        let f = match api.GetCabObjectByName {
            Some(f) => f,
            None => return core::ptr::null_mut(),
        };
        f(api.dll, cab as Rt, 0xe, name, -1) as *mut u8
    }
}

pub(crate) fn f514(cab: *mut c_void, index: i32, v: u16) {
    let obj = cab_obj(cab, 0x12, index);
    if obj.is_null() {
        return;
    }
    unsafe {
        core::ptr::write_unaligned(obj.add(0xa) as *mut u16, v);
    }
}

pub(crate) fn peer_blk_named(loco: *mut c_void, name: *const u16) -> Option<*mut u8> {
    unsafe {
        let api = match API {
            Some(ref a) => a,
            None => return None,
        };
        let f = match api.GetLocoObjectByName {
            Some(f) => f,
            None => return None,
        };
        let obj = f(api.dll, loco as Rt, 0x16, name, -1);
        if obj.is_null() {
            return None;
        }
        Some(rd32(obj as *mut u8, 0x14) as *mut u8)
    }
}
