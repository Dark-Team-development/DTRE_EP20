#![allow(non_snake_case)]
#![allow(dead_code)]

use core::ffi::c_void;

use crate::f1cb0_data::*;
use crate::helpers::*;
use crate::rts::Rt;
use crate::API;

#[repr(C)]
pub(crate) struct SystemTime {
    wYear: u16,
    wMonth: u16,
    wDayOfWeek: u16,
    wDay: u16,
    wHour: u16,
    wMinute: u16,
    wSecond: u16,
    wMilliseconds: u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn lstrcpynW(dst: *mut u16, src: *const u16, n: i32) -> *mut u16;
    fn GetLocalTime(lpSystemTime: *mut SystemTime);
}

impl SystemTime {
    fn zero() -> SystemTime {
        SystemTime { wYear: 0, wMonth: 0, wDayOfWeek: 0, wDay: 0, wHour: 0, wMinute: 0, wSecond: 0, wMilliseconds: 0 }
    }
}

#[inline]
unsafe fn get_integer(loco: *mut c_void, code: i32, index: i32) -> i32 {
    let api = match API {
        Some(ref a) => a,
        None => return 0,
    };
    match api.GetInteger {
        Some(f) => f(loco as Rt, code, index),
        None => 0,
    }
}

#[inline]
unsafe fn sel() -> i32 {
    if cab_word(5) == 0 {
        0xb7
    } else {
        0xb6
    }
}

#[inline]
unsafe fn selb() -> i32 {
    if cab_word(5) == 0 {
        0xb9
    } else {
        0xb8
    }
}

#[inline]
unsafe fn p17a0(id: i32, val: i32) {
    set_disp_word(G_CABIN, id, val);
}

static mut SCRATCH: [u8; 0x200] = [0; 0x200];

#[inline]
fn scratch_ptr() -> *mut u8 {
    core::ptr::addr_of_mut!(SCRATCH) as *mut u8
}

fn cab_obj_sub(cab: *mut c_void, code: i32, idx: i32, sub: i32) -> *mut u8 {
    unsafe {
        let api = match API {
            Some(ref a) => a,
            None => return core::ptr::null_mut(),
        };
        let f = match api.GetCabObject {
            Some(f) => f,
            None => return core::ptr::null_mut(),
        };
        f(api.dll, cab as Rt, code, idx, sub) as *mut u8
    }
}

#[inline]
unsafe fn w750(idx: i32, sub: i32, val: i32) {
    let o = cab_obj_sub(G_CABIN, 0xb, idx, sub);
    if !o.is_null() {
        wr32(o, 0xa4, val as u32);
    }
}

#[inline]
unsafe fn t788(idx: i32, sub: i32, text: *const u16) {
    let o = cab_obj_sub(G_CABIN, 0xb, idx, sub);
    if o.is_null() || rd32(o, 4) != 3 {
        return;
    }
    let dst = rd32(o, 0x18) as *mut u16;
    if dst.is_null() {
        return;
    }
    if !text.is_null() {
        let n = rdf(o, 0x50) as i32;
        lstrcpynW(dst, text, n);
    } else {
        *dst = 0;
    }
}

#[inline]
unsafe fn r7f4(idx: i32, sub: i32, val: f32) {
    let o = cab_obj_sub(G_CABIN, 0xb, idx, sub);
    if !o.is_null() {
        wrf(o, 0x88, val);
    }
}

#[inline]
unsafe fn s1808(idx: i32, sub: i32, val: f32) {
    let t = (0.00174f64 * val as f64) as f32;
    let o = cab_obj_sub(G_CABIN, 0xb, idx, sub);
    if o.is_null() {
        return;
    }
    wrf(o, 0x20, t);
    wrf(o, 0x28, ((t as f64) + 1.0f64) as f32);
}

#[inline]
unsafe fn s1860(idx: i32, sub: i32, val: f32) {
    let mut v = val;
    if v < 0.0 {
        v = 0.0;
    }
    if v > 4000.0 {
        v = 4000.0;
    }
    let t = (8.15e-05f64 * v as f64) as f32;
    let o = cab_obj_sub(G_CABIN, 0xb, idx, sub);
    if o.is_null() {
        return;
    }
    wrf(o, 0x1c, ((t as f64) - 0.163f64) as f32);
    wrf(o, 0x24, (((t as f64) + 1.0f64) - 0.163f64) as f32);
}

unsafe fn f882c(loco: *mut c_void, name: *const u16, def: *const u16) -> *const u16 {
    static mut NAME_BUF: [u16; 64] = [0; 64];
    let api = match API {
        Some(ref a) => a,
        None => return def,
    };
    let f = match api.GetLocoObjectByName {
        Some(f) => f,
        None => return def,
    };
    let obj = f(api.dll, loco as Rt, 0x13, name, -1) as *mut u8;
    if obj.is_null() {
        return def;
    }
    let p = rd32(obj, 8) as *const u16;
    if !p.is_null() {
        return p;
    }
    const FMT: [u16; 6] = [0x25, 0x2e, 0x30, 0x33, 0x66, 0];
    let buf = core::ptr::addr_of_mut!(NAME_BUF) as *mut [u16; 64];
    wfmt(&mut *buf, &FMT, &[Arg::F(rdf(obj, 4) as f64)]);
    (*buf).as_ptr()
}

pub(crate) enum Arg {
    I(i64),
    F(f64),
    S(*const u16),
}

fn pow10_pos(n: i32) -> f64 {
    const P: [f64; 23] = [
        1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11,
        1e12, 1e13, 1e14, 1e15, 1e16, 1e17, 1e18, 1e19, 1e20, 1e21, 1e22,
    ];
    if n <= 22 {
        P[n as usize]
    } else {
        10f64.powi(n)
    }
}

#[inline]
fn put_b(out: &mut [u8; 64], n: &mut usize, b: u8) {
    if *n < 64 {
        out[*n] = b;
        *n += 1;
    }
}

fn fmt_fixed_orig(a: f64, pr: usize, out: &mut [u8; 64]) -> usize {
    let p = pr as i32;
    let zero_out = |out: &mut [u8; 64]| -> usize {
        let mut n = 0usize;
        put_b(out, &mut n, b'0');
        if p > 0 {
            put_b(out, &mut n, b'.');
            for _ in 0..p {
                put_b(out, &mut n, b'0');
            }
        }
        n
    };
    if a == 0.0 {
        return zero_out(out);
    }
    let bits = a.to_bits();
    let raw_exp = ((bits >> 52) & 0x7ff) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    let (e, top) = if raw_exp == 0 {
        let hb = 63 - frac.leading_zeros() as i32;
        let mant = frac << (63 - hb);
        (hb - 1074, ((mant >> 56) & 0xff) as i32)
    } else {
        let mant = (1u64 << 63) | (frac << 11);
        (raw_exp - 1023, ((mant >> 56) & 0xff) as i32)
    };
    let top2 = (top * 2) & 0xff;
    let u = e * 0x4d10 + top2 * 0x4d;
    let mut l18 = u >> 16;
    if (u & 0xffff) != 0 {
        l18 += 1;
    }
    let param2 = if p == 0 { 0 } else { -p };
    let mut edi = if param2 <= 0 { l18 - param2 } else { param2 };
    if edi < 0 {
        return zero_out(out);
    }
    if edi > 19 {
        edi = 19;
    }
    let esi = edi - l18;
    let mut v = a;
    if esi > 0 {
        v *= pow10_pos(esi);
    } else if esi < 0 {
        v /= pow10_pos(-esi);
    }
    let p10_edi = pow10_pos(edi);
    if !(p10_edi >= v) {
        l18 += 1;
        edi += 1;
    } else {
        let p10_prev = if edi >= 1 { pow10_pos(edi - 1) } else { 0.1f64 };
        if !(p10_prev <= v) {
            l18 -= 1;
            edi -= 1;
        }
    }
    if edi < 0 {
        return zero_out(out);
    }
    let n: u64 = if v < 9223372036854775808.0 {
        v.round_ties_even() as u64
    } else if v < 18446744073709551616.0 {
        v as u64
    } else {
        0x8000_0000_0000_0000
    };
    let mut digits = [0u8; 64];
    let mut dlen: usize;
    if edi == 0 {
        if (n & 0xff) != 1 {
            return zero_out(out);
        }
        l18 += 1;
        digits[0] = b'1';
        dlen = 1;
    } else {
        let cnt = edi as usize;
        dlen = cnt;
        let mut tmp = n;
        let mut any = false;
        for i in (0..cnt.min(64)).rev() {
            let d = (tmp % 10) as u8;
            digits[i] = b'0' + d;
            if d != 0 {
                any = true;
            }
            tmp /= 10;
        }
        if !any {
            l18 += 1;
            if dlen < 64 {
                digits[dlen] = b'0';
                dlen += 1;
            }
            digits[0] = b'1';
        }
    }
    let target = (l18 + p).min(40);
    if target > 0 && (dlen as i32) < target {
        while (dlen as i32) < target && dlen < 64 {
            digits[dlen] = b'0';
            dlen += 1;
        }
    }
    let mut nout = 0usize;
    if p == 0 {
        for i in 0..dlen {
            put_b(out, &mut nout, digits[i]);
        }
    } else if l18 < 1 {
        put_b(out, &mut nout, b'0');
        put_b(out, &mut nout, b'.');
        for _ in 0..(-l18) {
            put_b(out, &mut nout, b'0');
        }
        for i in 0..dlen {
            put_b(out, &mut nout, digits[i]);
        }
    } else {
        let l = l18 as usize;
        if l <= dlen {
            for i in 0..l {
                put_b(out, &mut nout, digits[i]);
            }
            put_b(out, &mut nout, b'.');
            for i in l..dlen {
                put_b(out, &mut nout, digits[i]);
            }
        } else {
            for i in 0..dlen {
                put_b(out, &mut nout, digits[i]);
            }
            for _ in dlen..l {
                put_b(out, &mut nout, b'0');
            }
            put_b(out, &mut nout, b'.');
        }
    }
    nout
}

pub(crate) unsafe fn wfmt(buf: &mut [u16; 64], fmt: &[u16], args: &[Arg]) {
    let mut out: [u16; 64] = [0; 64];
    let mut n = 0usize;
    let mut ai = 0usize;
    let mut i = 0usize;
    let put = |out: &mut [u16], n: &mut usize, c: u16| {
        if *n < 63 {
            out[*n] = c;
            *n += 1;
        }
    };
    while i < fmt.len() && fmt[i] != 0 {
        if fmt[i] != b'%' as u16 {
            put(&mut out, &mut n, fmt[i]);
            i += 1;
            continue;
        }
        i += 1;
        let mut zero = false;
        let mut left = false;
        while i < fmt.len() {
            match fmt[i] as u8 {
                b'0' => {
                    zero = true;
                    i += 1;
                }
                b'-' => {
                    left = true;
                    i += 1;
                }
                _ => break,
            }
        }
        let mut width = 0usize;
        while i < fmt.len() && (fmt[i] as u8).is_ascii_digit() {
            width = width * 10 + (fmt[i] as u8 - b'0') as usize;
            i += 1;
        }
        let mut prec: Option<usize> = None;
        if i < fmt.len() && fmt[i] == b'.' as u16 {
            i += 1;
            let mut p = 0usize;
            while i < fmt.len() && (fmt[i] as u8).is_ascii_digit() {
                p = p * 10 + (fmt[i] as u8 - b'0') as usize;
                i += 1;
            }
            prec = Some(p);
        }
        if i >= fmt.len() {
            break;
        }
        let spec = fmt[i] as u8;
        i += 1;
        let arg = if ai < args.len() {
            let a = &args[ai];
            ai += 1;
            Some(a)
        } else {
            None
        };
        let mut tmp: [u16; 64] = [0; 64];
        let mut tn = 0usize;
        match spec {
            b'd' => {
                let mut v: i64 = match arg {
                    Some(Arg::I(x)) => *x,
                    Some(Arg::F(f)) => f.to_bits() as u32 as i32 as i64,
                    _ => 0,
                };
                let neg = v < 0;
                let mut digits = [0u8; 24];
                let mut dn = 0usize;
                if v == 0 {
                    digits[0] = b'0';
                    dn = 1;
                } else {
                    if neg {
                        v = -v;
                    }
                    while v > 0 && dn < 24 {
                        digits[dn] = b'0' + (v % 10) as u8;
                        dn += 1;
                        v /= 10;
                    }
                }
                let total = dn + if neg { 1 } else { 0 };
                if !zero && width > total && !left {
                    for _ in 0..(width - total) {
                        put(&mut tmp, &mut tn, b' ' as u16);
                    }
                }
                if neg {
                    put(&mut tmp, &mut tn, b'-' as u16);
                }
                if zero && width > total && !left {
                    for _ in 0..(width - total) {
                        put(&mut tmp, &mut tn, b'0' as u16);
                    }
                }
                for k in (0..dn).rev() {
                    put(&mut tmp, &mut tn, digits[k] as u16);
                }
            }
            b's' => {
                if let Some(Arg::S(p)) = arg {
                    let mut k = 0usize;
                    while k < 63 && *p.add(k) != 0 {
                        put(&mut tmp, &mut tn, *p.add(k));
                        k += 1;
                    }
                }
            }
            b'f' => {
                if let Some(Arg::F(v)) = arg {
                    let pr = prec.unwrap_or(6);
                    let v = *v;
                    let mut num = [0u8; 64];
                    let sign: Option<u8>;
                    let nlen: usize;
                    if v.is_nan() {
                        sign = Some(if v.is_sign_negative() { b'-' } else { b'+' });
                        num[0] = b'N';
                        num[1] = b'A';
                        num[2] = b'N';
                        nlen = 3;
                    } else if v.is_infinite() {
                        sign = Some(if v.is_sign_negative() { b'-' } else { b'+' });
                        num[0] = b'I';
                        num[1] = b'N';
                        num[2] = b'F';
                        nlen = 3;
                    } else {
                        sign = if v.is_sign_negative() { Some(b'-') } else { None };
                        nlen = fmt_fixed_orig(v.abs(), pr, &mut num);
                    }
                    let total = nlen + if sign.is_some() { 1 } else { 0 };
                    if !zero && width > total && !left {
                        for _ in 0..(width - total) {
                            put(&mut tmp, &mut tn, b' ' as u16);
                        }
                    }
                    if let Some(sc) = sign {
                        put(&mut tmp, &mut tn, sc as u16);
                    }
                    if zero && width > total && !left {
                        for _ in 0..(width - total) {
                            put(&mut tmp, &mut tn, b'0' as u16);
                        }
                    }
                    for k in 0..nlen {
                        put(&mut tmp, &mut tn, num[k] as u16);
                    }
                }
            }
            _ => {}
        }
        if width > tn && !left {
            let pad = if zero && spec != b's' { b'0' } else { b' ' };
            for _ in 0..(width - tn) {
                put(&mut out, &mut n, pad as u16);
            }
        }
        for k in 0..tn {
            put(&mut out, &mut n, tmp[k]);
        }
    }
    out[63] = 0;
    *buf = out;
}

#[allow(unused_variables, unused_mut, dead_code)]
pub(crate) unsafe fn f1cb0(eng: *mut u8, loco: *mut c_void, dt: f32) {
    let lp = loco as *mut u8;
    let base = rd32(eng, 0x14) as *mut u8;
    let p8 = base as *mut u32;
    let pc = base.add(0x08) as *mut f32;
    let p10 = base.add(0x0c) as *mut f32;
    let p14 = base.add(0x10) as *mut f32;
    let p18 = base.add(0x1c) as *mut f32;
    let p1c = base.add(0x20);
    let p20 = base.add(0x28) as *mut i32;
    let p24 = base.add(0x2c) as *mut i32;
    let p28 = base.add(0x40) as *mut f32;
    let p2c = base.add(0x44) as *mut i32;
    let p30 = base.add(0x38) as *mut f32;
    let _p34 = base.add(0x48);
    let p38 = base.add(0x50) as *mut f32;
    let _p3c = base.add(0x5c);
    let p40 = base.add(0x60) as *mut u32;
    let p44 = base.add(0x74) as *mut f32;
    let p48 = base.add(0x78);
    let _p4c = base.add(0x7c);
    let p50 = base.add(0x80) as *mut i32;
    let p54 = base.add(0x84) as *mut f32;

    let peer1 = peer_blk_named(loco, D_0041B220.as_ptr());
    let _l58 = match peer1 {
        Some(b) => b.add(0x28),
        None => scratch_ptr(),
    };
    let peer2 = peer_blk_named(loco, D_0041B22E.as_ptr());
    let l5c = match peer2 {
        Some(b) => b.add(0xb4) as *mut u32,
        None => scratch_ptr() as *mut u32,
    };
    let peer3 = peer_blk_named(loco, D_0041B23C.as_ptr());
    let l60 = match peer3 {
        Some(b) => b.add(0x3c) as *mut u32,
        None => scratch_ptr() as *mut u32,
    };

    let fv = (rdf(lp, 0x44) as f64).abs();
    let p38_prod = mul_tbyte_f64(fv * dt as f64, TB_001);
    *p38 = (p38_prod + *p38 as f64) as f32;

    let mut l64 = 0xc;
    while l64 < 0x22 {
        w750(0xb6, l64, 0);
        l64 += 1;
    }
    let mut l68 = 0;
    while l68 < 0xc {
        w750(0xb6, l68, -1);
        l68 += 1;
    }
    if (*p48.add(1) & 2) == 0 {
        *l5c &= !1;
    } else {
        *l5c |= 1;
    }
    *p44 = ((dt as f64) + (*p44 as f64)) as f32;
    if (*p44 as f64) > D_00408650 {
        *p44 = 0.0;
    }

    w750(0xb6, 0x12, 0);
    w750(0xb6, 0x13, 0);
    w750(0xb6, 0x14, 0);
    w750(0xb6, 0x15, 0);
    w750(0xb6, 0x16, 0);
    w750(0xb6, 0x17, -1);
    w750(0xb6, 0x1f, -1);
    w750(0xb6, 0x20, -1);
    w750(0xb6, 0x21, -1);
    t788(0xb6, 0xc, D_0041B24A.as_ptr());
    t788(0xb6, 0xd, D_0041B254.as_ptr());
    t788(0xb6, 0xe, D_0041B25E.as_ptr());
    t788(0xb6, 0xf, D_0041B268.as_ptr());
    t788(0xb6, 0x10, D_0041B272.as_ptr());
    t788(0xb6, 0x11, D_0041B27C.as_ptr());
    t788(0xb6, 0x18, D_0041B286.as_ptr());
    if *p44 == D_00408658 {
        t788(0xb6, 0x19, D_0041B28E.as_ptr());
        t788(0xb6, 0x1a, D_0041B292.as_ptr());
        t788(0xb6, 0x1b, D_0041B296.as_ptr());
        t788(0xb6, 0x1c, D_0041B29A.as_ptr());
        t788(0xb6, 0x1d, D_0041B29E.as_ptr());
        t788(0xb6, 0x1e, D_0041B2A2.as_ptr());
    }
    w750(0xb6, 0x23, 0);
    t788(0xb6, 0x23, D_0041B2A6.as_ptr());
    r7f4(0xb6, 0x22, 0.0);
    w750(0xb6, 0x45, -1);
    r7f4(0xb6, 0x45, 0.0);
    w750(0xb6, 0x24, -1);
    w750(0xb6, 0x25, -1);
    w750(0xb6, 0x26, -1);
    w750(0xb6, 0x27, -1);
    w750(0xb6, 0x28, -1);
    w750(0xb6, 0x29, -1);
    w750(0xb6, 0x2a, -1);
    w750(0xb6, 0x2b, -1);
    w750(0xb6, 0x2c, -1);
    if *p44 == D_00408658 {
        w750(0xb6, 0x2d, -1);
        t788(0xb6, 0x2f, D_0041B2A8.as_ptr());
        t788(0xb6, 0x30, D_0041B2AC.as_ptr());
        w750(0xb6, 0x31, -1);
        t788(0xb6, 0x33, D_0041B2B0.as_ptr());
        t788(0xb6, 0x34, D_0041B2B4.as_ptr());
        w750(0xb6, 0x35, -1);
        w750(0xb6, 0x36, -1);
        t788(0xb6, 0x35, D_0041B2B8.as_ptr());
        t788(0xb6, 0x36, D_0041B2C0.as_ptr());
        w750(0xb6, 0x37, -1);
        t788(0xb6, 0x37, D_0041B2C8.as_ptr());
        w750(0xb6, 0x32, -1);
        w750(0xb6, 0x38, -1);
    }
    w750(0xb6, 0xe8, -1);
    w750(0xb6, 0xe9, -1);
    w750(0xb6, 0x40, -1);
    w750(0xb6, 0x41, -1);
    w750(0xb6, 0x42, -1);
    w750(0xb6, 0x43, -1);
    w750(0xb6, 0x44, -1);
    t788(0xb6, 0x40, D_0041B2CC.as_ptr());
    t788(0xb6, 0x41, D_0041B2D4.as_ptr());
    w750(0xb6, 0x46, -1);
    w750(0xb6, 0x47, -1);
    w750(0xb6, 0x48, -1);
    w750(0xb6, 0x49, -1);
    w750(0xb6, 0xea, -1);
    t788(0xb6, 0xeb, D_0041B2DC.as_ptr());
    t788(0xb6, 0xec, D_0041B2DE.as_ptr());
    t788(0xb6, 0xed, D_0041B2E0.as_ptr());
    w750(0xb6, 0x4c, -1);

    let mut l6c = 0xc;
    while l6c < 0x22 {
        w750(0xb7, l6c, 0);
        l6c += 1;
    }
    let mut l70 = 0;
    while l70 < 0xc {
        w750(0xb7, l70, -1);
        l70 += 1;
    }
    w750(0xb7, 0x12, 0);
    w750(0xb7, 0x13, 0);
    w750(0xb7, 0x14, 0);
    w750(0xb7, 0x15, 0);
    w750(0xb7, 0x16, 0);
    w750(0xb7, 0x17, -1);
    w750(0xb7, 0x1f, -1);
    w750(0xb7, 0x20, -1);
    w750(0xb7, 0x21, -1);
    t788(0xb7, 0xc, D_0041B2E2.as_ptr());
    t788(0xb7, 0xd, D_0041B2EC.as_ptr());
    t788(0xb7, 0xe, D_0041B2F6.as_ptr());
    t788(0xb7, 0xf, D_0041B300.as_ptr());
    t788(0xb7, 0x10, D_0041B30A.as_ptr());
    t788(0xb7, 0x11, D_0041B314.as_ptr());
    t788(0xb7, 0x18, D_0041B31E.as_ptr());
    if *p44 == D_00408658 {
        t788(0xb7, 0x19, D_0041B326.as_ptr());
        t788(0xb7, 0x1a, D_0041B32A.as_ptr());
        t788(0xb7, 0x1b, D_0041B32E.as_ptr());
        t788(0xb7, 0x1c, D_0041B332.as_ptr());
        t788(0xb7, 0x1d, D_0041B336.as_ptr());
        t788(0xb7, 0x1e, D_0041B33A.as_ptr());
    }
    w750(0xb7, 0x23, 0);
    t788(0xb7, 0x23, D_0041B33E.as_ptr());
    r7f4(0xb7, 0x22, 0.0);
    w750(0xb7, 0x45, -1);
    r7f4(0xb7, 0x45, 0.0);
    w750(0xb7, 0x24, -1);
    w750(0xb7, 0x25, -1);
    w750(0xb7, 0x26, -1);
    w750(0xb7, 0x27, -1);
    w750(0xb7, 0x28, -1);
    w750(0xb7, 0x29, -1);
    w750(0xb7, 0x2a, -1);
    w750(0xb7, 0x2b, -1);
    w750(0xb7, 0x2c, -1);
    if *p44 == D_00408658 {
        w750(0xb7, 0x2d, -1);
        t788(0xb7, 0x2f, D_0041B340.as_ptr());
        t788(0xb7, 0x30, D_0041B344.as_ptr());
        w750(0xb7, 0x31, -1);
        t788(0xb7, 0x33, D_0041B348.as_ptr());
        t788(0xb7, 0x34, D_0041B34C.as_ptr());
        w750(0xb7, 0x35, -1);
        w750(0xb7, 0x36, -1);
        t788(0xb7, 0x35, D_0041B350.as_ptr());
        t788(0xb7, 0x36, D_0041B358.as_ptr());
        w750(0xb7, 0x37, -1);
        t788(0xb7, 0x37, D_0041B360.as_ptr());
        w750(0xb7, 0x32, -1);
        w750(0xb7, 0x38, -1);
    }
    w750(0xb7, 0xe8, -1);
    w750(0xb7, 0xe9, -1);
    w750(0xb7, 0x40, -1);
    w750(0xb7, 0x41, -1);
    w750(0xb7, 0x42, -1);
    w750(0xb7, 0x43, -1);
    w750(0xb7, 0x44, -1);
    t788(0xb7, 0x40, D_0041B364.as_ptr());
    t788(0xb7, 0x41, D_0041B36C.as_ptr());
    w750(0xb7, 0x46, -1);
    w750(0xb7, 0x47, -1);
    w750(0xb6, 0x48, -1);
    w750(0xb6, 0x49, -1);
    w750(0xb7, 0xea, -1);
    t788(0xb7, 0xeb, D_0041B374.as_ptr());
    t788(0xb7, 0xec, D_0041B376.as_ptr());
    t788(0xb7, 0xed, D_0041B378.as_ptr());
    w750(0xb7, 0x4c, -1);
    w750(0xb6, 0xee, -1);
    w750(0xb7, 0xee, -1);
    w750(0xb6, 0x4d, -1);
    w750(0xb7, 0x4d, -1);

    set_disp_word(G_CABIN, 0xc6, 0);
    set_disp_word(G_CABIN, 199, 0);
    let mut l74 = 0x4f;
    while l74 < 0x6a {
        w750(0xb6, l74, -1);
        w750(0xb7, l74, -1);
        l74 += 1;
    }
    let mut l78 = 0x3c;
    while l78 < 0x45 {
        set_disp_word(G_CABIN, l78, 0);
        l78 += 1;
    }
    let mut l7c = 0xa0;
    while l7c < 0xa9 {
        set_disp_word(G_CABIN, l7c, 0);
        l7c += 1;
    }

    let mut l17c: [u16; 64] = [0; 64];
    let mut l1fc: [u16; 64] = [0; 64];
    let mut l20c = SystemTime::zero();
    let _ = &mut l1fc;

    if D_0040865C <= *pc {
        w750(sel(), 0, 1);
        w750(sel(), 5, 1);
        r7f4(sel(), 0x22, 0.0);
        if *p44 == D_00408658 {
            w750(sel(), 0x2d, 1);
            w750(sel(), 0x31, 1);
            s1808(sel(), 0x2d, 0.0);
            s1808(sel(), 0x31, 0.0);
        }
        w750(sel(), 0x35, 0);
        w750(sel(), 0x36, 0);
        w750(sel(), 0x37, 0);
        w750(sel(), 0x39, 0);
        w750(sel(), 0x3a, 0);
        w750(sel(), 0x20, 0);
        w750(sel(), 0x21, 0);
        w750(sel(), 0x27, 1);
        w750(sel(), 0x28, 1);
        w750(sel(), 0x29, 1);
        w750(sel(), 0x2a, 1);
        w750(sel(), 0x2b, 1);
        t788(sel(), 0x39, D_0041B37A.as_ptr());
        t788(sel(), 0x3a, D_0041B38C.as_ptr());
        w750(sel(), 0x40, 0);
        w750(sel(), 0x41, 0);
        w750(sel(), 0x46, 0);
        t788(sel(), 0x46, D_0041B39E.as_ptr());
        t788(sel(), 0x23, D_0041B3BA.as_ptr());
        if *pc < D_00408660 {
            w750(sel(), 0x22, 0);
        }
        if *pc < D_00408664 {
            w750(sel(), 5, 2);
        }
        if D_00408668 < *pc && *pc < D_00408660 && cab_word(0x1e0) == 0 {
            *p8 |= 0x100000;
            *p40 |= 0x200;
        }
    } else {
        w750(sel(), 0, 0);
        let mut l80 = 1;
        while l80 < 0x22 {
            w750(0xb6, l80, -1);
            w750(0xb7, l80, -1);
            l80 += 1;
        }
        w750(0xb6, 0x22, -1);
        w750(0xb7, 0x22, -1);
    }

    if *pc < D_00408660 || (*p48.add(1) & 2) != 0 {
        for i in [0x3b, 0x3c, 0x3d, 0x3e, 0x3f] {
            w750(sel(), i, -1);
        }
    } else {
        if get_integer(loco, 3, 0) != 0 {
            p17a0(if cab_word(5) == 0 { 199 } else { 0xc6 }, 1);
        }
        GetLocalTime(&mut l20c);
        wfmt(
            &mut l17c,
            &D_0041B3C6,
            &[
                Arg::I(l20c.wDay as i64),
                Arg::I(l20c.wMonth as i64),
                Arg::I(l20c.wYear as i64 - 2000),
            ],
        );
        t788(sel(), 0xe8, l17c.as_ptr());
        let t = get_integer(loco, 1, 0);
        let hh = t / 0xe10;
        let mm = ((t - hh * 0xe10) as u32 / 0x3c) as i32;
        let ss = (t - hh * 0xe10 - mm * 0x3c) as u32 as i32;
        wfmt(
            &mut l17c,
            &D_0041B3E2,
            &[Arg::I(hh as i64), Arg::I(mm as i64), Arg::I(ss as i64)],
        );
        t788(sel(), 0xe9, l17c.as_ptr());
        w750(sel(), 0xe8, 0);
        w750(sel(), 0xe9, 0);
        w750(sel(), 0x35, 0);
        w750(sel(), 0x36, 0);
        if D_0040866C <= (*p10 as f64) {
            if D_00408674 <= (*p10 as f64) {
                w750(sel(), 5, 2);
            } else {
                w750(sel(), 5, 1);
            }
        } else {
            w750(sel(), 5, 0);
        }
        if (*lp.add(0xd) & 9) == 0 || *p14 < D_0040867C {
            w750(sel(), 1, 0);
        } else {
            w750(sel(), 1, 1);
        }
        if (*lp.add(0xd) & 6) == 0 || *p14 < D_0040867C {
            w750(sel(), 2, 0);
        } else {
            w750(sel(), 2, 1);
        }
        if *eng.add(0xd1) == 0 {
            if (*lp.add(0xd) & 0xf) != 0 && D_0040867C <= *p14 {
                w750(sel(), 3, 0);
            }
        } else {
            w750(sel(), 3, 1);
        }
        if D_00408658 < *p28 && (*p2c == 0xb || *p2c == 0x6f) {
            w750(sel(), 3, -1);
        }
        t788(sel(), 0x23, D_0041B400.as_ptr());
        if *p18 < D_00408660 {
            w750(sel(), 0x4c, 0);
            w750(sel(), 0x23, 1);
        } else {
            w750(sel(), 0x4c, 1);
            w750(sel(), 0x23, 2);
        }
        if (*p8 & 0x800000) != 0 {
            p17a0(if cab_word(5) == 0 { 0xa0 } else { 0x3c }, 1);
            if (rd32(eng, 0x80) as i32) == -1 {
                p17a0(if cab_word(5) == 0 { 0xa2 } else { 0x3d }, 1);
            }
            if (rd32(eng, 0x80) as i32) == 1 {
                p17a0(if cab_word(5) == 0 { 0xa1 } else { 0x3e }, 1);
            }
            if cab_word(0x7c) != 0 {
                p17a0(0x3f, 1);
            }
            if cab_word(0x7d) != 0 {
                p17a0(0x40, 1);
            }
            if cab_word(0x7f) != 0 {
                p17a0(0x42, 1);
            }
            if cab_word(0x80) != 0 {
                p17a0(0x43, 1);
            }
            if cab_word(0x81) != 0 {
                p17a0(0x44, 1);
            }
            if cab_word(0x144) != 0 {
                p17a0(0xa3, 1);
            }
            if cab_word(0x145) != 0 {
                p17a0(0xa4, 1);
            }
            if cab_word(0x147) != 0 {
                p17a0(0xa6, 1);
            }
            if cab_word(0x148) != 0 {
                p17a0(0xa7, 1);
            }
            if cab_word(0x149) != 0 {
                p17a0(0xa8, 1);
            }
        }
        if *p40 != 0 && (*p28 <= D_00408658 || (*p2c != 0x10 && *p2c != 0xd8)) {
            w750(sel(), 0xea, 0);
            w750(sel(), 0xeb, 0);
            let mut l94: i32 = 0;
            if (*p40 & 1) != 0 {
                l94 = 1;
                wfmt(&mut l17c, &D_0041B40C, &[Arg::S(D_0041B412.as_ptr())]);
                wfmt(&mut l1fc, &D_0041B45E, &[Arg::S(D_0041B464.as_ptr())]);
                w750(sel(), 0xeb, 1);
            }
            if (*p40 & 2) != 0 {
                l94 += 1;
                wfmt(&mut l17c, &D_0041B466, &[Arg::S(D_0041B46C.as_ptr())]);
                wfmt(&mut l1fc, &D_0041B4CC, &[Arg::S(D_0041B4D2.as_ptr())]);
                w750(sel(), 0xeb, 1);
            }
            if (*p40 & 4) != 0 {
                l94 += 1;
                wfmt(&mut l17c, &D_0041B4D4, &[Arg::S(D_0041B4DA.as_ptr())]);
                wfmt(&mut l1fc, &D_0041B53E, &[Arg::S(D_0041B544.as_ptr())]);
                w750(sel(), 0xeb, 1);
            }
            if (*p40 & 8) != 0 {
                l94 += 1;
                wfmt(&mut l17c, &D_0041B546, &[Arg::S(D_0041B54C.as_ptr())]);
                wfmt(&mut l1fc, &D_0041B590, &[Arg::S(D_0041B596.as_ptr())]);
                w750(sel(), 0xeb, 0);
            }
            if (*p40 & 0x10) != 0 {
                l94 += 1;
                wfmt(&mut l17c, &D_0041B5E8, &[Arg::S(D_0041B5EE.as_ptr())]);
                wfmt(&mut l1fc, &D_0041B632, &[Arg::S(D_0041B638.as_ptr())]);
                w750(sel(), 0xeb, 0);
            }
            if (*p40 & 0x20) != 0 {
                l94 += 1;
                wfmt(&mut l17c, &D_0041B656, &[Arg::S(D_0041B65C.as_ptr())]);
                wfmt(&mut l1fc, &D_0041B6A0, &[Arg::S(D_0041B6A6.as_ptr())]);
                w750(sel(), 0xeb, 0);
            }
            if (*p40 & 0x40) != 0 {
                l94 += 1;
                wfmt(&mut l17c, &D_0041B6DC, &[Arg::S(D_0041B6E2.as_ptr())]);
                wfmt(&mut l1fc, &D_0041B726, &[Arg::S(D_0041B72C.as_ptr())]);
                w750(sel(), 0xeb, 0);
            }
            if (*p40 & 0x80) != 0 {
                l94 += 1;
                wfmt(&mut l17c, &D_0041B750, &[Arg::S(D_0041B756.as_ptr())]);
                wfmt(&mut l1fc, &D_0041B79A, &[Arg::S(D_0041B7A0.as_ptr())]);
                w750(sel(), 0xeb, 0);
            }
            if (*p40 & 0x100) != 0 {
                l94 += 1;
                wfmt(&mut l17c, &D_0041B7C0, &[Arg::S(D_0041B7C6.as_ptr())]);
                wfmt(&mut l1fc, &D_0041B826, &[Arg::S(D_0041B82C.as_ptr())]);
                w750(sel(), 0xeb, 0);
            }
            if (*p40 & 0x200) != 0 {
                l94 += 1;
                wfmt(&mut l17c, &D_0041B840, &[Arg::S(D_0041B846.as_ptr())]);
                wfmt(&mut l1fc, &D_0041B896, &[Arg::S(D_0041B89C.as_ptr())]);
                w750(sel(), 0xeb, 1);
            }
            t788(sel(), 0xeb, l17c.as_ptr());
            t788(sel(), 0xec, l1fc.as_ptr());
            wfmt(&mut l17c, &D_0041B89E, &[Arg::I(l94 as i64)]);
            t788(sel(), 0xed, l17c.as_ptr());
        }
        if (*lp.add(0xd) & 0xf) == 0 || *p14 < D_0040867C || rdf(lp, 0x1fc) != D_00408658 {
            w750(sel(), 4, 0);
        } else {
            w750(sel(), 4, 1);
        }
        for i in 6..0xc {
            w750(sel(), i, 0);
        }
        let f14 = if rdf(lp, 0x60) <= rdf(lp, 0x34) {
            rdf(lp, 0x34)
        } else {
            rdf(lp, 0x60)
        };
        wfmt(&mut l17c, &D_0041B8A4, &[Arg::F(mul_tbyte_f64(f14 as f64, TB_01))]);
        t788(sel(), 0xc, l17c.as_ptr());
        wfmt(&mut l17c, &D_0041B8B0, &[Arg::F(mul_tbyte_f64(rdf(eng, 0x54) as f64, TB_01))]);
        t788(sel(), 0xd, l17c.as_ptr());
        wfmt(&mut l17c, &D_0041B8BC, &[Arg::F(mul_tbyte_f64(rdf(lp, 100) as f64, TB_01))]);
        t788(sel(), 0xe, l17c.as_ptr());
        wfmt(&mut l17c, &D_0041B8C8, &[Arg::F(mul_tbyte_f64(rdf(lp, 0x194) as f64, TB_01))]);
        t788(sel(), 0xf, l17c.as_ptr());
        wfmt(&mut l17c, &D_0041B8D4, &[Arg::F(mul_tbyte_f64(rdf(lp, 0x60) as f64, TB_01))]);
        t788(sel(), 0x10, l17c.as_ptr());
        let d = D_00408698 - mul_tbyte_f64(rdf(eng, 0x48) as f64, TB_00529748);
        wfmt(&mut l17c, &D_0041B8E0, &[Arg::F(mul_tbyte_f64(d.abs(), TB_01))]);
        t788(sel(), 0x11, l17c.as_ptr());
        if D_004086A0 < rdf(eng, 0x48) {
            w750(sel(), 0x11, 1);
        }
        let u4: i32 = if cab_word(5) == 0 { 1 } else { 0 };
        w750(sel(), 0x12, u4);
        let e80 = rd32(eng, 0x80) as i32;
        let v13 = if cab_word(5) == 0 {
            if e80 == 1 { 1 } else if e80 == -1 { 2 } else { 0 }
        } else if e80 == -1 {
            1
        } else if e80 == 1 {
            2
        } else {
            0
        };
        w750(sel(), 0x13, v13);
        let v14 = if (*p8 & 0x800000) == 0 {
            if (*l60 & 0x18) == 0x18 {
                2
            } else if (*p8 & 0x100) == 0 {
                0
            } else {
                1
            }
        } else {
            3
        };
        w750(sel(), 0x14, v14);
        w750(sel(), 0x15, 0);
        w750(sel(), 0x16, 0);
        if (*lp.add(0xd) & 0xf) != 0 && D_004086A4 <= *p14 && D_00408658 < rdf(lp, 0x1f8) {
            let eq0 = (rdf(lp, 0x1fc) == D_00408658) as i32;
            w750(sel(), 0x17, eq0);
            if D_004086A8 <= *p14 {
                let eq0 = (rdf(lp, 0x1fc) == D_00408658) as i32;
                w750(sel(), 0x1f, eq0);
            }
            if D_004086AC <= *p14 {
                w750(sel(), 0x47, 0);
                w750(sel(), 0x48, 0);
                w750(sel(), 0x49, 0);
                let l8v: f64 = if rdf(lp, 0x1fc) == D_00408658 {
                    rdf(lp, 0x1f8) as f64
                } else {
                    mul_tbyte_f64(rdf(lp, 0x1f8) as f64, TB_1_12)
                };
                s1860(sel(), 0x49, l8v as f32);
                wfmt(&mut l17c, &D_0041B8EC, &[Arg::F(mul_tbyte_f64(rdf(lp, 0x1f8) as f64, TB_001))]);
                t788(sel(), 0x18, l17c.as_ptr());
                t788(sel(), 0x48, l17c.as_ptr());
            }
        }
        if rdf(lp, 0x1f8) <= D_00408658
            || *eng.add(0xd1) == 0
            || (rdf(lp, 100) <= D_004086BC
                || ((cab_word(7) == 0 && cab_word(0xcf) == 0)
                    || D_004086A4 <= rdf(eng, 0x48)))
        {
            w750(sel(), 0x20, 0);
            w750(sel(), 0x21, 0);
        } else {
            w750(sel(), 0x21, 1);
            w750(sel(), 0x20, -1);
        }
        wfmt(&mut l17c, &D_0041B8F8, &[Arg::F(*p38 as f64)]);
        w750(sel(), 0x46, 0);
        t788(sel(), 0x46, l17c.as_ptr());
        if rd32(eng, 0x88) == 0 {
            if rdf(eng, 0x4c) != D_00408658 {
                if (*p8 & 0x40000) == 0 {
                    w750(sel(), 0x15, 3);
                } else {
                    w750(sel(), 0x15, 2);
                }
            }
        } else {
            w750(sel(), 0x15, 1);
        }
        if (*p8 & 0x800) != 0 {
            w750(sel(), 0x16, 1);
            let l98: u32 = 0xf;
            let swv = if cab_word(5) == 0 { 200 } else { 0 };
            if cab_word(swv) < 3 {
                w750(sel(), 0x44, 0);
                wfmt(&mut l17c, &D_0041B90C, &[Arg::F(l98 as f64 * D_004086C0)]);
                t788(sel(), 0x40, l17c.as_ptr());
                wfmt(&mut l17c, &D_0041B912, &[Arg::I((0x32 - (l98 >> 1)) as i64)]);
                t788(sel(), 0x41, l17c.as_ptr());
            } else {
                let swv = if cab_word(5) == 0 { 200 } else { 0 };
                if cab_word(swv) < 5 {
                    w750(sel(), 0x43, 0);
                    wfmt(&mut l17c, &D_0041B91C, &[Arg::F(l98 as f64 * D_004086C8)]);
                    t788(sel(), 0x40, l17c.as_ptr());
                    wfmt(&mut l17c, &D_0041B922, &[Arg::I((0x32 - (l98 >> 1)) as i64)]);
                    t788(sel(), 0x41, l17c.as_ptr());
                } else {
                    t788(sel(), 0x40, D_0041B92C.as_ptr());
                    t788(sel(), 0x41, D_0041B934.as_ptr());
                }
            }
            w750(sel(), 0x42, 0);
        }
        if *p44 == D_00408658 {
            wfmt(&mut l17c, &D_0041B93C, &[Arg::I(rd32(eng, 0x88) as i32 as i64)]);
            if rdf(eng, 0x4c) < D_00408658 {
                let f = if D_004086D0 <= rdf(eng, 0x4c) {
                    rdf(eng, 0x4c)
                } else {
                    D_004086D0
                };
                wfmt(&mut l17c, &D_0041B942, &[Arg::F(f as f64)]);
            }
            for id in [0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e] {
                t788(sel(), id, l17c.as_ptr());
            }
        }
        let d = (rdf(lp, 0x44) as f64) * D_004086D4;
        let f14 = d.abs() as f32;
        let l9c = f14;
        r7f4(sel(), 0x22, f14);
        wfmt(&mut l17c, &D_0041B94E, &[Arg::F(l9c as f64)]);
        w750(sel(), 0x37, 0);
        t788(sel(), 0x37, l17c.as_ptr());
        if 0 < *p20 {
            w750(sel(), 0x45, 0);
            r7f4(sel(), 0x45, *p20 as f32);
            w750(sel(), 0x2c, 0);
            wfmt(&mut l17c, &D_0041B95A, &[Arg::I(*p20 as i64)]);
            t788(sel(), 0x2c, l17c.as_ptr());
        }
        {
            let swv = if cab_word(5) == 0 { 200 } else { 0 };
            let u4 = cab_word(swv) as u32;
            if u4 < 3 {
                w750(sel(), 0x24, 3);
            } else if u4.wrapping_sub(3) < 2 {
                w750(sel(), 0x24, 2);
            } else if u4 == 5 {
                w750(sel(), 0x24, 1);
            } else if u4.wrapping_sub(3) == 3 {
                w750(sel(), 0x24, 0);
            }
        }
        if (*p1c & 4) != 0 {
            if (*p8 & 0x20000) == 0 {
                w750(sel(), 0x25, 0);
            } else {
                w750(sel(), 0x26, 0);
            }
            if (*p8 & 0x200) != 0 || rdf(lp, 0x194) < D_004086DC {
                w750(sel(), 0x25, 0);
                w750(sel(), 0x26, 0);
            }
        }
        for &(c, id) in &[
            (D_004086E0, 0x27),
            (D_004086E8, 0x28),
            (D_004086F0, 0x29),
            (D_004086E0, 0x2a),
        ] {
            let v = if c < rdf(lp, 0x34) as f64 || c < rdf(lp, 0x60) as f64 { 0 } else { 1 };
            w750(sel(), id, v);
        }
        if *p44 == D_00408658 {
            s1808(sel(), 0x2d, (*p24).wrapping_neg() as f32);
            let mut fv: f32 = if D_00408658 <= rdf(eng, 0x4c) {
                rd32(eng, 0x88) as u32 as f32
            } else {
                rdf(eng, 0x4c)
            };
            fv = -fv;
            s1808(sel(), 0x31, fv);
            w750(sel(), 0x32, 0);
            w750(sel(), 0x38, 0);
            r7f4(sel(), 0x32, rd32(eng, 0x88).wrapping_add(1) as f32);
            r7f4(sel(), 0x38, (-(rdf(eng, 0x4c) as f64) + D_004086A4 as f64) as f32);
            wfmt(&mut l17c, &D_0041B960, &[Arg::I(*p24 as i64)]);
            t788(sel(), 0x2f, l17c.as_ptr());
            let spd = || -> f64 {
                let d = (rdf(lp, 0x44) as f64) * D_004086D4;
                let a = d.abs();
                if a <= D_004086F8 as f64 {
                    D_004086FC
                } else {
                    a * D_004086A4 as f64
                }
            };
            let limit: i32 = if rd32(lp, 0x1a8) == 1 { 0x1c2 } else { 0x15e };
            let u1 = {
                let diff = limit as f64 - spd();
                let prod = (*p24 as f64) * diff;
                x87_trunc(mul_tbyte_f64(prod, TB_001_704))
            };
            wfmt(&mut l17c, &D_0041B966, &[Arg::I(u1 as i64)]);
            t788(sel(), 0x30, l17c.as_ptr());
            wfmt(&mut l17c, &D_0041B96C, &[Arg::I(rd32(eng, 0x88) as i32 as i64)]);
            if rdf(eng, 0x4c) < D_00408658 {
                let f = if D_004086D0 <= rdf(eng, 0x4c) {
                    rdf(eng, 0x4c)
                } else {
                    D_004086D0
                };
                wfmt(&mut l17c, &D_0041B972, &[Arg::F(f as f64)]);
            }
            t788(sel(), 0x33, l17c.as_ptr());
            let u2 = {
                let diff = limit as f64 - spd();
                let prod = (rd32(eng, 0x88) as u32 as f64) * diff;
                x87_trunc(mul_tbyte_f64(prod, TB_001_704))
            };
            wfmt(&mut l17c, &D_0041B97E, &[Arg::I(u2 as i64)]);
            t788(sel(), 0x34, l17c.as_ptr());
            let u3 = x87_trunc(limit as f64 - spd());
            wfmt(&mut l17c, &D_0041B984, &[Arg::I(u3 as i64)]);
            t788(sel(), 0x36, l17c.as_ptr());
            let u4 = x87_trunc(limit as f64 - spd());
            let iv = u4 / 2;
            wfmt(&mut l17c, &D_0041B98A, &[Arg::I(iv as i64)]);
            t788(sel(), 0x35, l17c.as_ptr());
        }
        if rdf(eng, 0x48) == D_00408658 {
            w750(sel(), 0x2b, 1);
        } else {
            w750(sel(), 0x2b, 0);
        }
        if cab_word(7) == 0 && cab_word(0xcf) == 0 {
            for id in [0x3b, 0x3c, 0x3d, 0x3e, 0x3f] {
                w750(sel(), id, -1);
            }
            w750(sel(), 0x22, 0);
        } else {
            let a0p = match peer_blk_named(loco, D_0041B990.as_ptr()) {
                Some(b) => b.add(0x11c) as *mut f32,
                None => scratch_ptr() as *mut f32,
            };
            let a4p = match peer_blk_named(loco, D_0041B99E.as_ptr()) {
                Some(b) => b.add(0x8c) as *mut f32,
                None => scratch_ptr() as *mut f32,
            };
            let a8p = match peer_blk_named(loco, D_0041B9AC.as_ptr()) {
                Some(b) => b.add(0x74) as *mut f32,
                None => scratch_ptr() as *mut f32,
            };
            let acp = match peer_blk_named(loco, D_0041B9BA.as_ptr()) {
                Some(b) => b.add(0x78) as *mut f32,
                None => scratch_ptr() as *mut f32,
            };
            let b0p = match peer_blk_named(loco, D_0041B9C8.as_ptr()) {
                Some(b) => b.add(0x128) as *mut f32,
                None => scratch_ptr() as *mut f32,
            };
            *b0p = *p20 as f32;
            if *a0p == D_00408658 {
                let f = (D_00408710 as f64 - *a4p as f64) as f32;
                r7f4(sel(), 0x3d, f);
                let f = *a4p;
                r7f4(sel(), 0x3f, f);
                r7f4(sel(), 0x3b, 200.0f32);
                w750(sel(), 0x3b, 0);
                if D_00408710 < *a4p {
                    w750(sel(), 0x3d, -1);
                    w750(sel(), 0x3f, -1);
                } else {
                    w750(sel(), 0x3d, 0);
                }
                w750(sel(), 0x22, 1);
                if *a4p <= *a8p || D_00408714 <= *acp {
                    w750(sel(), 0x3c, -1);
                    w750(sel(), 0x3e, 0);
                    let f = *a4p;
                    r7f4(sel(), 0x3e, f);
                } else {
                    w750(sel(), 0x3c, 0);
                    w750(sel(), 0x3e, 0);
                    w750(sel(), 0x3f, 0);
                    let f = (D_00408710 as f64 - *a8p as f64) as f32;
                    r7f4(sel(), 0x3c, f);
                    let f = *a8p;
                    r7f4(sel(), 0x3e, f);
                    let f = *a4p;
                    r7f4(sel(), 0x3f, f);
                    if *a8p < l9c {
                        w750(sel(), 0x22, 2);
                    }
                }
                if *a4p < l9c {
                    w750(sel(), 0x22, 3);
                }
            }
        }
    if (*p48 & 1) != 0 {
        w750(sel(), 0, 2);
        for i in 1..5 {
            w750(sel(), i, -1);
        }
        for i in 6..0xc {
            w750(sel(), i, -1);
        }
        for i in 0xc..0x12 {
            t788(sel(), i, D_0041B9D6.as_ptr());
        }
        for i in 0x12..0x18 {
            w750(sel(), i, -1);
        }
        for i in 0x18..0x1f {
            t788(sel(), i, D_0041B9D8.as_ptr());
        }
        for i in 0x1f..0x2a {
            w750(sel(), i, -1);
        }
        t788(sel(), 0x2c, D_0041B9DA.as_ptr());
        w750(sel(), 0x2d, -1);
        t788(sel(), 0x2f, D_0041B9DC.as_ptr());
        t788(sel(), 0x30, D_0041B9DE.as_ptr());
        w750(sel(), 0x31, -1);
        w750(sel(), 0x32, -1);
        for i in 0x33..0x38 {
            t788(sel(), i, D_0041B9E0.as_ptr());
        }
        w750(sel(), 0x38, -1);
        for i in 0x39..0x40 {
            w750(sel(), i, -1);
        }
        t788(sel(), 0x40, D_0041B9E2.as_ptr());
        t788(sel(), 0x41, D_0041B9E4.as_ptr());
        for i in 0x42..0x46 {
            w750(sel(), i, -1);
        }
        t788(sel(), 0x46, D_0041B9E6.as_ptr());
        for i in [0x47, 0x48, 0x49, 0x4c] {
            w750(sel(), i, -1);
        }
        w750(sel(), 0x4d, 0);
        let p = f882c(loco, D_0041B9E8.as_ptr(), D_0041B9F0.as_ptr());
        t788(sel(), 0x4e, p);
        w750(sel(), 0x4f, (rd32(lp, 0x1a8) != 1) as i32);
        if (*lp.add(0xd) & 9) == 0 || *p14 < D_0040867C {
            let idx = if (*p8 & 2) == 0 { 0x53 } else { 0x52 };
            w750(sel(), idx, 0);
        } else {
            let idx = if (*p8 & 2) == 0 { 0x53 } else { 0x52 };
            w750(sel(), idx, 1);
        }
        if (*lp.add(0xd) & 6) == 0 || *p14 < D_0040867C {
            let idx = if (*p8 & 2) == 0 { 0x50 } else { 0x51 };
            w750(sel(), idx, 0);
        } else {
            let idx = if (*p8 & 2) == 0 { 0x50 } else { 0x51 };
            w750(sel(), idx, 1);
        }
        if cab_word(5) != 0 && cab_word(0x1e4) != 0 {
            w750(sel(), 0x55, 0);
        }
        if cab_word(5) == 0 && cab_word(0x1e3) != 0 {
            w750(sel(), 0x54, 0);
        }
        let v56 = cab_word(0x1eb);
        w750(sel(), 0x56, v56);
        if *eng.add(0xd1) != 0 && D_00408718 < *p18 {
            w750(sel(), 0x57, 0);
            w750(sel(), 0x58, 0);
            w750(sel(), 0x61, 0);
        }
        if *eng.add(0xd1) != 0 && D_0040867C < *p18 {
            w750(sel(), 0x5f, 0);
        }
        if *eng.add(0xd1) != 0 && D_00408660 < *p18 {
            w750(sel(), 0x60, 0);
        }
        w750(sel(), 0x59, 0);
        w750(sel(), 0x5a, 0);
        w750(sel(), 0x5d, 0);
        w750(sel(), 0x5e, 0);
        if cab_word(0x1e2) != 0 {
            w750(sel(), 0x69, 0);
        }
        if (*p1c & 4) != 0 {
            if (*p8 & 0x20000) == 0 {
                w750(sel(), 0x5b, 0);
            } else {
                w750(sel(), 0x5c, 0);
            }
            if (*p8 & 0x200) != 0 || rdf(lp, 0x194) < D_004086DC {
                w750(sel(), 0x5b, 0);
                w750(sel(), 0x5c, 0);
            }
        }
        if *eng.add(0xd1) != 0 && (*p8 & 2) == 0 {
            w750(sel(), 0x62, 0);
        }
        if (*p1c & 0x80) != 0 {
            w750(sel(), 99, 0);
            w750(sel(), 100, 0);
            w750(sel(), 0x65, 0);
            w750(sel(), 0x66, 0);
            w750(sel(), 0x67, 0);
            w750(sel(), 0x68, 0);
        }
    }
    }
    if D_00408660 <= *pc && (*p48.add(1) & 2) != 0 {
        if get_integer(loco, 3, 0) != 0 {
            p17a0(if cab_word(5) == 0 { 199 } else { 0xc6 }, 1);
        }
        let local_d8 = cab_word(5);
        let bk = if local_d8 == 0 { 0xb7 } else { 0xb6 };
        w750(bk, 0xee, 0);
        let dcp = match peer_blk_named(loco, D_0041B9F8.as_ptr()) {
            Some(b) => b.add(0x128) as *mut f32,
            None => scratch_ptr() as *mut f32,
        };
        *dcp = *p20 as f32;
        let e0p = match peer_blk_named(loco, D_0041BA06.as_ptr()) {
            Some(b) => b.add(0x38) as *mut i32,
            None => scratch_ptr() as *mut i32,
        };
        let mut local_e4 = get_integer(loco, 1, 0) + *e0p;
        if local_e4 < 0 {
            local_e4 += 0x15180;
        } else if 0x1517e < local_e4 {
            local_e4 -= 0x15180;
        }
        let local_e8 = local_e4 / 0xe10;
        let local_ec = ((local_e4 % 0xe10) as u32 / 0x3c) as i32;
        let local_f0 = (local_e4 - local_e8 * 0xe10 - local_ec * 0x3c) as u32 as i32;
        if rd32(eng, 0x88) == 0 {
            if D_00408658 <= rdf(eng, 0x4c) {
                w750(bk, 0xf0, 1);
                w750(bk, 0x102, 1);
                w750(bk, 0x105, 1);
            } else {
                w750(bk, 0xf0, 2);
                w750(bk, 0x102, 2);
                w750(bk, 0x105, 2);
            }
        } else {
            w750(bk, 0xf0, 0);
            w750(bk, 0x102, 0);
            w750(bk, 0x105, 0);
        }
        if (*eng.add(0x68) & 2) == 0 {
            w750(bk, 0xf2, 0);
        } else {
            w750(bk, 0xf2, 1);
        }
        let p7 = if (local_e8 as u32) < 10 { D_0041BA34.as_ptr() } else { D_0041BA32.as_ptr() };
        let p6 = if (local_ec as u32) < 10 { D_0041BA3A.as_ptr() } else { D_0041BA38.as_ptr() };
        let p17 = if (local_f0 as u32) < 10 { D_0041BA40.as_ptr() } else { D_0041BA3E.as_ptr() };
        wfmt(
            &mut l17c,
            &D_0041BA14,
            &[
                Arg::S(p7),
                Arg::I(local_e8 as i64),
                Arg::S(p6),
                Arg::I(local_ec as i64),
                Arg::S(p17),
                Arg::I(local_f0 as i64),
            ],
        );
        t788(bk, 0xf6, l17c.as_ptr());
        let va = ((rdf(lp, 0x44) as f64) * D_004086D4).abs();
        wfmt(&mut l17c, &D_0041BA44, &[Arg::F(va)]);
        t788(bk, 0xfc, l17c.as_ptr());
        let f4p = match peer_blk_named(loco, D_0041BA50.as_ptr()) {
            Some(b) => b.add(0x4c) as *mut f32,
            None => scratch_ptr() as *mut f32,
        };
        wfmt(&mut l17c, &D_0041BA5E, &[Arg::F(*f4p as f64)]);
        t788(bk, 0xfd, l17c.as_ptr());
        t788(bk, 0x101, D_0041BA6A.as_ptr());
        wfmt(&mut l17c, &D_0041BA6E, &[Arg::I(0x140)]);
        t788(bk, 0x104, l17c.as_ptr());
        if *p54 < D_00408658 {
            wfmt(&mut l17c, &D_0041BA82, &[Arg::I(0x140)]);
        } else {
            let d = if rd32(lp, 0x1a8) == 1 {
                D_0040871C
            } else {
                D_00408724
            };
            wfmt(&mut l17c, &D_0041BA78, &[Arg::F(d * (*p54 as f64))]);
        }
        t788(bk, 0x105, l17c.as_ptr());
        w750(bk, 0x10c, -1);
        t788(bk, 0x106, D_0041BA8C.as_ptr());
        if (*l60 & 0x18) != 0 {
            let v = (rdf(lp, 0x48) as f64).abs();
            wfmt(&mut l17c, &D_0041BA8E, &[Arg::F(v)]);
            t788(bk, 0x106, l17c.as_ptr());
            w750(bk, 0x10c, 0);
        }
        wfmt(&mut l17c, &D_0041BA9A, &[Arg::F((rdf(lp, 100) as f64) * (D_004086A0 as f64))]);
        t788(bk, 0x107, l17c.as_ptr());
        wfmt(&mut l17c, &D_0041BAAA, &[Arg::F((rdf(eng, 0x54) as f64) * (D_004086A0 as f64))]);
        t788(bk, 0x108, l17c.as_ptr());
        let f14 = if rdf(lp, 0x60) <= rdf(lp, 0x34) {
            rdf(lp, 0x34)
        } else {
            rdf(lp, 0x60)
        };
        wfmt(&mut l17c, &D_0041BABA, &[Arg::F((f14 as f64) * (D_004086A0 as f64))]);
        t788(bk, 0x109, l17c.as_ptr());
        wfmt(&mut l17c, &D_0041BACA, &[Arg::F((rdf(lp, 0x194) as f64) * (D_004086A0 as f64))]);
        t788(bk, 0x10a, l17c.as_ptr());
        let d = (D_00408698 - mul_tbyte_f64(rdf(eng, 0x48) as f64, TB_00529748)).abs();
        wfmt(&mut l17c, &D_0041BADA, &[Arg::F(d * D_004086A0 as f64)]);
        t788(bk, 0x10b, l17c.as_ptr());
    }

    if (*l60 & 0x18) == 0x18 {
        *p8 |= 0x80;
    } else {
        *p8 &= !0x80;
    }
    p17a0(0xb8, 1);
    let mut lf8 = 0;
    while lf8 < 0xc {
        w750(0xb8, lf8, -1);
        lf8 += 1;
    }
    r7f4(0xb8, 0xc, 0.0);
    r7f4(0xb8, 0xd, 0.0);
    r7f4(0xb8, 0xe, 0.0);
    p17a0(0xb9, 1);
    let mut lfc = 0;
    while lfc < 0xc {
        w750(0xb9, lfc, -1);
        lfc += 1;
    }
    r7f4(0xb9, 0xc, 0.0);
    r7f4(0xb9, 0xd, 0.0);
    r7f4(0xb9, 0xe, 0.0);
    if cab_word(2) == 2 {
        w750(0xb8, 8, 0);
    } else if cab_word(2) == 0 {
        w750(0xb8, 9, 0);
    } else if D_0040872C <= *p10 {
        w750(0xb8, 9, 0);
    } else {
        w750(0xb8, 8, 0);
    }
    if cab_word(0xca) == 2 {
        w750(0xb9, 8, 0);
    } else if cab_word(0xca) == 0 {
        w750(0xb9, 9, 0);
    } else if D_0040872C <= *p10 {
        w750(0xb9, 9, 0);
    } else {
        w750(0xb9, 8, 0);
    }
    if cab_word(2) != 1 && *p30 <= D_00408658 {
        p17a0(0x1a, 2);
    }
    if cab_word(0xca) != 1 && *p30 <= D_00408658 {
        p17a0(0x7e, 2);
    }
    if *p24 < 1 {
        if *p24 < 0 {
            w750(selb(), 0xb, 0);
            w750(selb(), 3, 0);
            w750(selb(), 4, 0);
            let t = (*p24 / 5).wrapping_sub(1).wrapping_neg();
            r7f4(selb(), 0xd, t as f32);
        }
    } else {
        w750(selb(), 10, 0);
        w750(selb(), 2, 0);
        w750(selb(), 5, 0);
        let t = *p24 / 5 + 1;
        r7f4(selb(), 0xc, t as f32);
    }
    if cab_word(2) != 1 {
        w750(0xb8, 0, 0);
        w750(0xb8, 1, 0);
        r7f4(0xb8, 0xe, ((*p20).wrapping_add(9) / 10) as f32);
        if *p24 == 0 {
            w750(0xb8, 6, 0);
        }
    }
    if cab_word(0xca) != 1 {
        w750(0xb9, 0, 0);
        w750(0xb9, 1, 0);
        r7f4(0xb9, 0xe, ((*p20).wrapping_add(9) / 10) as f32);
        if *p24 == 0 {
            w750(0xb9, 6, 0);
        }
    }
    if cab_word(6) == 3
        && cab_word(0x1d8) != 0
        && cab_word(0x1d6) != 0
        && cab_word(0x1d7) != 0
    {
        let v = cab_word(1);
        p17a0(0x1c, v + 1);
    }
    if cab_word(0xce) == 3
        && cab_word(0x1d8) != 0
        && cab_word(0x1d6) != 0
        && cab_word(0x1d7) != 0
    {
        let v = cab_word(0xc9);
        p17a0(0x80, v + 1);
    }
    if (*l60 & 0x18) == 0x18 {
        *p20 = *p50;
        *p24 = (*p54 + D_00408658) as i32;
    }
}
