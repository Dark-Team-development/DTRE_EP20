#![allow(non_snake_case)]

use core::ffi::{c_int, c_void};

use crate::helpers::*;

const NAME_BRAKES: [u16; 7] = [0x42, 0x52, 0x41, 0x4b, 0x45, 0x53, 0];
const NAME_MIRRR: [u16; 6] = [0x4d, 0x49, 0x52, 0x52, 0x52, 0];
const NAME_MIRRL: [u16; 6] = [0x4d, 0x49, 0x52, 0x52, 0x4c, 0];
const NAME_MIRRR1: [u16; 7] = [0x4d, 0x49, 0x52, 0x52, 0x52, 0x31, 0];
const NAME_MIRRL1: [u16; 7] = [0x4d, 0x49, 0x52, 0x52, 0x4c, 0x31, 0];
const NAME_WIPER1: [u16; 7] = [0x57, 0x49, 0x50, 0x45, 0x52, 0x31, 0];
const NAME_WIPER2: [u16; 7] = [0x57, 0x49, 0x50, 0x45, 0x52, 0x32, 0];

#[link(name = "user32")]
extern "system" {
    fn GetAsyncKeyState(vKey: c_int) -> i16;
}

unsafe fn key_preset(id: i32, key_off: usize, expect: i32, value: i32) {
    let obj = cab_obj(G_CABIN, 1, id);
    if obj.is_null() {
        return;
    }
    let vk = *obj.add(key_off) as c_int;
    if GetAsyncKeyState(vk) == 0 && GetAsyncKeyState(1) == 0 && cab_word(id) == expect {
        set_preset(id, value, false);
    }
}

#[inline]
unsafe fn door(cab: *mut c_void, index: i32) -> bool {
    let o = cab_obj(cab, 4, index);
    if o.is_null() {
        return false;
    }
    (rd32(o, 0x2c) as i32) != 0
}

unsafe fn f88e4(eng: *mut u8, loco: *mut c_void, dt: f32) {
    let s = rd32(eng, 0x14) as *mut u8;
    for i in 0x1e..0x34 {
        set_disp_word(G_CABIN, i, 0);
    }
    for i in 0x82..0x98 {
        set_disp_word(G_CABIN, i, 0);
    }

    let g1 = cab_word(0x1d6) == 2 && cab_word(0x1d7) != 0 && cab_word(0x1d8) != 0;
    if !g1 || cab_word(0x1f0) == 0 || cab_word(0x3d) == 0 {
        wrf(s, 0x88, 5.0);
    } else {
        let v = rdf(s, 0x88);
        if v == 5.0 {
            crate::can_switch::sound(loco, 0xa6);
        }
        if v <= 4.0 {
            if (v as f64) <= 3.2f64 {
                if v <= 3.0 {
                    if v <= 2.5 {
                        if v <= 2.0 {
                            if v <= 1.5 {
                                if (v as f64) <= 1.3f64 {
                                    if v <= 1.0 {
                                        if v < 0.5 {
                                            set_disp_word(G_CABIN, 0x31, 1);
                                        }
                                    } else {
                                        set_disp_word(G_CABIN, 0x1e, 1);
                                        set_disp_word(G_CABIN, 0x1f, 1);
                                        set_disp_word(G_CABIN, 0x20, 1);
                                        set_disp_word(G_CABIN, 0x21, 1);
                                    }
                                } else if (v as f64 - dt as f64) <= 1.3f64 {
                                    crate::can_switch::sound(loco, 0xa5);
                                }
                            } else {
                                set_disp_word(G_CABIN, 0x21, 1);
                            }
                        } else {
                            set_disp_word(G_CABIN, 0x20, 1);
                        }
                    } else {
                        set_disp_word(G_CABIN, 0x1f, 1);
                    }
                } else {
                    set_disp_word(G_CABIN, 0x1e, 1);
                }
            }
        } else {
            for i in 0x1e..0x34 {
                set_disp_word(G_CABIN, i, 1);
            }
        }
        if v <= 0.0 {
            if door(G_CABIN, 0) || door(G_CABIN, 2) || door(G_CABIN, 4) {
                set_disp_word(G_CABIN, 0x23, 1);
            }
            set_disp_word(G_CABIN, 0x1e, 1);
            if rdf(s, 0x8c) <= 0.0 {
                if door(G_CABIN, 1) || door(G_CABIN, 3) || door(G_CABIN, 6) {
                    set_disp_word(G_CABIN, 0x29, 1);
                }
                set_disp_word(G_CABIN, 0x24, 1);
            }
        }
        if 0.0 < v {
            wrf(s, 0x88, (v as f64 - dt as f64) as f32);
        }
    }

    let g2 = cab_word(0x1d6) == 2 && cab_word(0x1d7) != 0 && cab_word(0x1d8) != 0;
    if !g2 || cab_word(0x1f0) == 0 || cab_word(0x105) == 0 {
        wrf(s, 0x8c, 5.0);
    } else {
        let v = rdf(s, 0x8c);
        if v == 5.0 {
            crate::can_switch::sound(loco, 0xa8);
        }
        if v <= 4.0 {
            if (v as f64) <= 3.2f64 {
                if v <= 3.0 {
                    if v <= 2.5 {
                        if v <= 2.0 {
                            if v <= 1.5 {
                                if (v as f64) <= 1.3f64 {
                                    if v <= 1.0 {
                                        if v < 0.5 {
                                            set_disp_word(G_CABIN, 0x95, 1);
                                        }
                                    } else {
                                        set_disp_word(G_CABIN, 0x88, 1);
                                        set_disp_word(G_CABIN, 0x89, 1);
                                        set_disp_word(G_CABIN, 0x8a, 1);
                                        set_disp_word(G_CABIN, 0x8b, 1);
                                    }
                                } else if (v as f64 - dt as f64) <= 1.3f64 {
                                    crate::can_switch::sound(loco, 0xa7);
                                }
                            } else {
                                set_disp_word(G_CABIN, 0x8b, 1);
                            }
                        } else {
                            set_disp_word(G_CABIN, 0x8a, 1);
                        }
                    } else {
                        set_disp_word(G_CABIN, 0x89, 1);
                    }
                } else {
                    set_disp_word(G_CABIN, 0x88, 1);
                }
            }
        } else {
            for i in 0x82..0x98 {
                set_disp_word(G_CABIN, i, 1);
            }
        }
        if v <= 0.0 {
            if door(G_CABIN, 1) || door(G_CABIN, 3) || door(G_CABIN, 6) {
                set_disp_word(G_CABIN, 0x8d, 1);
            }
            set_disp_word(G_CABIN, 0x88, 1);
            if rdf(s, 0x88) <= 0.0 {
                if door(G_CABIN, 0) || door(G_CABIN, 2) || door(G_CABIN, 4) {
                    set_disp_word(G_CABIN, 0x87, 1);
                }
                set_disp_word(G_CABIN, 0x82, 1);
            }
        }
        if 0.0 < v {
            wrf(s, 0x8c, (v as f64 - dt as f64) as f32);
        }
    }
}

#[inline]
unsafe fn f1cb0(eng: *mut u8, loco: *mut c_void, dt: f32) {
    crate::instruments::f1cb0(eng, loco, dt);
}

#[inline]
unsafe fn vel36(loco: *mut u8) -> f64 {
    (rdf(loco, 0x44) as f64 * 3.6).abs()
}

#[inline]
unsafe fn light(loco: *mut c_void, idx: i32, on: bool) {
    f454(loco, idx, on);
}

unsafe fn set_bit0(cab: *mut c_void, name: *const u16, on: bool) {
    let o = f4f4(cab, name);
    if o.is_null() {
        return;
    }
    let v = rd32(o, 0x14);
    wr32(o, 0x14, if on { v | 1 } else { v & !1 });
}

unsafe fn mirror_block() {
    if !f4f4(G_CABIN, NAME_MIRRR.as_ptr()).is_null() {
        let clr = cab_word(0x21) == 0
            || cab_word(0x1d6) != 2
            || cab_word(0x1d7) == 0
            || cab_word(0x1d8) == 0;
        if clr {
            set_bit0(G_CABIN, NAME_MIRRR.as_ptr(), false);
            set_bit0(G_CABIN, NAME_MIRRL.as_ptr(), false);
        } else {
            set_bit0(G_CABIN, NAME_MIRRR.as_ptr(), true);
            set_bit0(G_CABIN, NAME_MIRRL.as_ptr(), true);
        }
        let clr2 = cab_word(0xe9) == 0
            || cab_word(0x1d6) != 2
            || cab_word(0x1d7) == 0
            || cab_word(0x1d8) == 0;
        if clr2 {
            set_bit0(G_CABIN, NAME_MIRRR1.as_ptr(), false);
            set_bit0(G_CABIN, NAME_MIRRL1.as_ptr(), false);
        } else {
            set_bit0(G_CABIN, NAME_MIRRR1.as_ptr(), true);
            set_bit0(G_CABIN, NAME_MIRRL1.as_ptr(), true);
        }
    }
}

#[no_mangle]
pub extern "C" fn _Run(eng: *mut c_void, loco: *mut c_void, _state: c_int, dt: f32) {
    unsafe { run_body(eng as *mut u8, loco, dt) }
}

unsafe fn run_body(eng: *mut u8, loco: *mut c_void, dt: f32) {
    G_CABIN = refresh_cabin(loco);

    let s = rd32(eng, 0x14) as *mut u8;

    let vel = rdf(loco as *mut u8, 0x44) as f64 * 3.6;
    if vel.abs() > 0.5 && rdf(eng, 0x34) > 3.0 {
        wrf(eng, 0x34, 3.0);
    }

    let lp = loco as *mut u8;
    let peer_blk = crate::can_switch::peer_block(loco);
    let peer_word = match peer_blk {
        Some(blk) => blk.add(0x3c),
        None => core::ptr::null_mut(),
    };

    key_preset(3, 0x4a, 0, 1);
    key_preset(3, 0x48, 2, 1);
    key_preset(4, 0x4a, 0, 1);
    key_preset(4, 0x48, 2, 1);
    key_preset(0xcb, 0x4a, 0, 1);
    key_preset(0xcb, 0x48, 2, 1);
    key_preset(0xcc, 0x4a, 0, 1);
    key_preset(0xcc, 0x48, 2, 1);
    key_preset(0, 0x48, 6, 5);
    key_preset(200, 0x48, 6, 5);

    for i in 10..0x1b {
        set_disp_word(G_CABIN, i, 0);
    }
    for i in 0x6e..0x7f {
        set_disp_word(G_CABIN, i, 0);
    }

    wr32(s, 0, rd32(s, 0) & !1);
    *eng.add(0xd0) = 0;
    *eng.add(0xd1) = 0;
    wr32(eng, 0xd4, 0);
    wr32(eng, 0x38, 0);
    wr32(eng, 0x40, 0);
    wr32(eng, 0x20, 0);
    wr32(eng, 0x24, 0);
    let force = rd32(eng, 0x30) as *mut u8;
    for k in 0..6 {
        wr32(force, k * 4, 0);
    }
    let clock = rdf(s, 0x0c);
    if clock >= 1.0 {
        wrf(s, 0x0c, 0.0);
    } else {
        wrf(s, 0x0c, clock + dt);
    }

    for &id in &[0xb6, 0xb8, 0xb7, 0xb9, 0xba, 0xbb, 0xbe, 0xbf, 0xc4, 0xc5, 0xc6, 199] {
        set_disp_word(G_CABIN, id, 0);
    }

    if cab_word(0x73) != 0 || cab_word(0x13b) != 0 {
        wr32(s, 0x20, rd32(s, 0x20) | 0x100);
    }
    if cab_word(0x72) != 0 || cab_word(0x13a) != 0 {
        wr32(s, 0x20, rd32(s, 0x20) & !0x100);
    }

    if cab_word(0x1d6) == 2 && cab_word(0x1d7) != 0 {
        f152c(G_CABIN, 0xab, 110.0, 1000, 20, dt);
    } else {
        f152c(G_CABIN, 0xab, 0.0, 1000, 20, dt);
    }

    if cab_word(0x1d6) == 2 && cab_word(0x1d7) != 0 && cab_word(0x1d8) != 0 {
        let t: f32 = if rd32(s, 0) & 0x10 != 0 { 2.0 } else { -2.0 };
        f152c(G_CABIN, 0xaa, t + 15.0, 500, 10, dt);
    } else {
        f152c(G_CABIN, 0xaa, 15.0, 500, 10, dt);
    }

    f88e4(eng, loco, dt);

    if *s.add(0x21) & 1 == 0 {
        if rdf(eng, 0x48) < 100.0 {
            wrf(eng, 0x48, (rdf(eng, 0x48) as f64 + 20.0f64 * dt as f64) as f32);
        }
    } else if rdf(eng, 0x48) > 0.0 && rdf(loco as *mut u8, 0x194) > 5.0 {
        wrf(eng, 0x48, (rdf(eng, 0x48) as f64 - 20.0f64 * dt as f64) as f32);
    }

    let a = cab_word(6);
    let not_ready = (a != 3 || cab_word(5) < 2)
        && {
            let b = cab_word(0xce);
            b != 3 || cab_word(0xcd) < 2
        };
    if not_ready {
        let t = rdf(s, 4);
        if t <= 0.0 {
            wrf(s, 4, 0.0);
        } else {
            wrf(s, 4, t - dt);
            for i in 10..0x1a {
                set_disp_word(G_CABIN, i, 2);
            }
            for i in 0x6e..0x7e {
                set_disp_word(G_CABIN, i, 2);
            }
        }
        wrf(s, 8, 0.0);
        wrf(s, 0x1c, 0.0);
        wr32(s, 0, 0);
    }

    let brakes_blk = peer_blk_named(loco, NAME_BRAKES.as_ptr());
    let peer_bit7 = match brakes_blk {
        Some(blk) => (*blk.add(7) & 1) != 0,
        None => false,
    };
    let gate_a = cab_word(6) == 3
        && cab_word(5) > 1
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
        && rdf(s, 0x58) == 0.0
        && peer_bit7;
    let mut f_a = rd32(s, 0);
    if gate_a {
        set_disp_word(G_CABIN, 0xba, 1);
        set_disp_word(G_CABIN, 0xbb, 1);
        set_disp_word(G_CABIN, 0xc4, 1);
        set_disp_word(G_CABIN, 0xc5, 1);
        if rdf(s, 4) < 6.0 {
            wrf(s, 4, dt + rdf(s, 4));
        }
        if rdf(s, 4) >= 2.0 {
            if rdf(s, 4) >= 4.0 {
                if rdf(s, 4) >= 6.0 {
                    for i in 10..0x1a {
                        set_disp_word(G_CABIN, i, 2);
                    }
                    if rdf(s, 0x40) > 0.0 {
                        wrf(s, 0x40, rdf(s, 0x40) - dt);
                    }
                    if cab_word(5) == 3 {
                        set_disp_word(G_CABIN, 0xb6, 1);
                        if rdf(s, 8) < 30.0 {
                            wrf(s, 8, dt + rdf(s, 8));
                        }
                        if rdf(s, 8) < 30.0 {
                            if rdf(s, 8) > 20.0 && rdf(s, 8) < 24.0 {
                                set_disp_word(G_CABIN, 10, 0);
                                set_disp_word(G_CABIN, 0xb, 0);
                            }
                        } else {
                            f_a |= 1;
                        }

                        if (*lp.add(0xd) & 0x0f) == 0 {
                            wrf(s, 0x10, 0.0);
                            if f_a & 0x10 != 0 {
                                f_a &= !0x10;
                                wr32(s, 0x60, rd32(s, 0x60) | 2);
                                f_a |= 0x100000;
                            }
                        } else if rdf(s, 0x10) < 5.0 {
                            wrf(s, 0x10, dt + rdf(s, 0x10));
                        }
                        if (*lp.add(0xd) & 0x0f) != 0
                            && rdf(s, 0x10) >= 5.0
                            && rdf(lp, 0x1f8) > 0.0
                            && rdf(lp, 0x1fc) == 0.0
                        {
                            *eng.add(0xd0) |= 0x10;
                        }

                        if f_a & 4 == 0 {
                            if f_a & 1 != 0 && rdf(s, 0x14) > -5.0 {
                                wrf(s, 0x14, rdf(s, 0x14) - dt);
                                let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 2 };
                                set_disp_word(G_CABIN, 10, v);
                            }
                        } else {
                            if rdf(s, 0x14) < 0.0 {
                                wrf(s, 0x14, 0.0);
                            }
                            if rdf(s, 0x14) > 0.0 {
                                wrf(s, 0x14, rdf(s, 0x14) - dt);
                            }
                            if (f_a & 2) == 0 || rdf(s, 0x14) > 0.0 {
                                if rdf(s, 0x14) > 0.0 {
                                    let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 1 };
                                    set_disp_word(G_CABIN, 10, v);
                                } else {
                                    *eng.add(0xd0) |= 1;
                                    if (*lp.add(0xd) & 1) != 0
                                        && rdf(s, 0x10) > 4.0
                                        && rdf(lp, 0x1fc) == 0.0
                                        && rdf(lp, 0x1f8) > 0.0
                                    {
                                        f_a |= 2;
                                        wrf(s, 0x14, 5.0);
                                    }
                                    if (*lp.add(0xd) & 1) == 0 || rdf(s, 0x10) < 5.0 {
                                        let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 1 };
                                        set_disp_word(G_CABIN, 10, v);
                                    } else {
                                        set_disp_word(G_CABIN, 10, 1);
                                    }
                                }
                            } else {
                                *eng.add(0xd0) |= 8;
                                if (*lp.add(0xd) & 8) != 0
                                    && rdf(s, 0x10) > 4.0
                                    && rdf(lp, 0x1fc) != 0.0
                                    && rdf(lp, 0x1f8) > 0.0
                                {
                                    f_a &= !2;
                                    wrf(s, 0x14, 5.0);
                                }
                                if (*lp.add(0xd) & 8) == 0 || rdf(s, 0x10) < 5.0 {
                                    let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 1 };
                                    set_disp_word(G_CABIN, 10, v);
                                } else {
                                    set_disp_word(G_CABIN, 10, 1);
                                }
                            }
                        }

                        if f_a & 8 == 0 {
                            if f_a & 1 != 0 && rdf(s, 0x18) > -5.0 {
                                wrf(s, 0x18, rdf(s, 0x18) - dt);
                                let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 2 };
                                set_disp_word(G_CABIN, 0xb, v);
                            }
                        } else {
                            if rdf(s, 0x18) < 0.0 {
                                wrf(s, 0x18, 0.0);
                            }
                            if rdf(s, 0x18) > 0.0 {
                                wrf(s, 0x18, rdf(s, 0x18) - dt);
                            }
                            if (f_a & 2) == 0 || rdf(s, 0x18) > 0.0 {
                                if rdf(s, 0x18) > 0.0 {
                                    let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 1 };
                                    set_disp_word(G_CABIN, 0xb, v);
                                } else {
                                    *eng.add(0xd0) |= 2;
                                    if (*lp.add(0xd) & 2) != 0
                                        && rdf(s, 0x10) > 4.0
                                        && rdf(lp, 0x1fc) == 0.0
                                        && rdf(lp, 0x1f8) > 0.0
                                    {
                                        f_a |= 2;
                                        wrf(s, 0x18, 5.0);
                                    }
                                    if (*lp.add(0xd) & 2) == 0 || rdf(s, 0x10) < 5.0 {
                                        let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 1 };
                                        set_disp_word(G_CABIN, 0xb, v);
                                    } else {
                                        set_disp_word(G_CABIN, 0xb, 1);
                                    }
                                }
                            } else {
                                *eng.add(0xd0) |= 4;
                                if (*lp.add(0xd) & 4) != 0
                                    && rdf(s, 0x10) > 4.0
                                    && rdf(lp, 0x1fc) != 0.0
                                    && rdf(lp, 0x1f8) > 0.0
                                {
                                    f_a &= !2;
                                    wrf(s, 0x18, 5.0);
                                }
                                if (*lp.add(0xd) & 4) == 0 || rdf(s, 0x10) < 5.0 {
                                    let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 1 };
                                    set_disp_word(G_CABIN, 0xb, v);
                                } else {
                                    set_disp_word(G_CABIN, 0xb, 1);
                                }
                            }
                        }

                        if (f_a & 0x10) == 0 {
                            if (f_a & 0x200000) == 0 {
                                wrf(s, 0x1c, 0.0);
                            } else if rdf(s, 0x1c) < 30.0 {
                                wrf(s, 0x1c, dt + rdf(s, 0x1c));
                            }
                        } else {
                            *eng.add(0xd1) = 1;
                            set_disp_word(G_CABIN, 0xc, 1);
                            if rdf(s, 0x1c) < 30.0 {
                                wrf(s, 0x1c, dt + rdf(s, 0x1c));
                            }
                        }
                        if (rd32(s, 0x60) & 2) != 0 {
                            set_disp_word(G_CABIN, 0xc, 3);
                        }
                        if (f_a & 0x20) != 0 {
                            set_disp_word(G_CABIN, 0xd, 1);
                            if (rd32(s, 0x60) & 1) != 0 {
                                set_disp_word(G_CABIN, 0xd, 3);
                            }
                        }
                        if (f_a & 0x40) != 0 {
                            set_disp_word(G_CABIN, 0xe, 1);
                        }
                        if (f_a & 0x80) != 0 {
                            set_disp_word(G_CABIN, 0xf, 1);
                        }
                        if (f_a & 0x100) != 0 {
                            set_disp_word(G_CABIN, 0x10, 1);
                        }
                        if (f_a & 0x200) != 0 && (rd32(s, 0x20) & 4) != 0 {
                            set_disp_word(G_CABIN, 0x14, 1);
                        }
                        if (f_a & 0x800) != 0 {
                            set_disp_word(G_CABIN, 0x12, 1);
                        }
                        if (f_a & 0x1000) != 0 {
                            set_disp_word(G_CABIN, 0x13, 1);
                        }
                        if (f_a & 0x2000) != 0 {
                            set_disp_word(G_CABIN, 0x15, 1);
                        }
                        if (f_a & 0x4000) != 0 {
                            set_disp_word(G_CABIN, 0x16, 1);
                        }
                        if (f_a & 0x8000) != 0 {
                            set_disp_word(G_CABIN, 0x17, 1);
                        }
                        if (f_a & 0x10000) != 0 {
                            set_disp_word(G_CABIN, 0x19, 1);
                        }
                        if (f_a & 0x100000) != 0 {
                            let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 3 };
                            set_disp_word(G_CABIN, 0x11, v);
                        }

                        if cab_word(4) == 1 && cab_word(3) == 1 {
                            wrf(s, 0x30, 1.0);
                            wrf(s, 0x34, 0.4);
                            if rd32(s, 0x2c) as i32 == 0 {
                                f_a |= 0x1000000;
                            }
                        } else if rdf(s, 0x30) < 30.0 {
                            let v = (dt as f64) * 5.0f64 + rdf(s, 0x30) as f64;
                            wrf(s, 0x30, v as f32);
                        }
                        if rd32(s, 0x2c) as i32 != 0 {
                            f_a &= !0x1000000;
                        }
                        if (rdf(s, 0x34) as f64)
                            < (1.0f64 / rdf(s, 0x30) as f64) * 0.5f64
                        {
                            wrf(s, 0x34, ((dt as f64) + rdf(s, 0x34) as f64) as f32);
                        } else {
                            wrf(s, 0x34, 0.0);
                            if cab_word(3) != 1 && cab_word(2) != 1 {
                                if rdf(lp, 0x1f8) == 0.0 {
                                    f_a |= 0x100000;
                                    wr32(s, 0x60, rd32(s, 0x60) | 8);
                                } else if *eng.add(0xd1) == 0
                                    && cab_word(3) == 2
                                    && rd32(s, 0x2c) as i32 >= 0
                                {
                                    f_a |= 0x100000;
                                    wr32(s, 0x60, rd32(s, 0x60) | 0x10);
                                } else if rdf(lp, 100) > 4.0 {
                                    if cab_word(7) == 0 && cab_word(0xcf) == 0 {
                                        f_a |= 0x100000;
                                        wr32(s, 0x60, rd32(s, 0x60) | 0x40);
                                    } else if rdf(eng, 0x48) <= 1.0 {
                                        if cab_word(0x1e0) == 0 {
                                            f_a |= 0x100000;
                                            wr32(s, 0x60, rd32(s, 0x60) | 0x200);
                                        } else {
                                            if cab_word(3) == 0 && cab_word(2) != 1 {
                                                if rd32(s, 0x2c) as i32 != 0 || f_a & 0x1000000 != 0 {
                                                    let v = rd32(s, 0x2c) as i32 - 1;
                                                    wr32(s, 0x2c, v as u32);
                                                }
                                                if (rd32(s, 0x2c) as i32) < -100 {
                                                    wr32(s, 0x2c, (-100i32) as u32);
                                                }
                                            }
                                            if cab_word(3) == 2 && cab_word(2) != 1 {
                                                if rd32(s, 0x2c) as i32 != 0 || f_a & 0x1000000 != 0 {
                                                    let v = rd32(s, 0x2c) as i32 + 1;
                                                    wr32(s, 0x2c, v as u32);
                                                }
                                                if (rd32(s, 0x2c) as i32) > 100 {
                                                    wr32(s, 0x2c, 100);
                                                }
                                            }
                                        }
                                    } else {
                                        f_a |= 0x100000;
                                        wr32(s, 0x60, rd32(s, 0x60) | 0x80);
                                    }
                                } else {
                                    f_a |= 0x100000;
                                    wr32(s, 0x60, rd32(s, 0x60) | 0x20);
                                }
                            }
                            if cab_word(4) == 0 {
                                let v = rd32(s, 0x28) as i32 - 1;
                                wr32(s, 0x28, v as u32);
                                if (rd32(s, 0x28) as i32) < 0 {
                                    wr32(s, 0x28, 0);
                                }
                            }
                            if cab_word(4) == 2 {
                                wr32(s, 0x28, (rd32(s, 0x28) as i32 + 1) as u32);
                                let cap: i32 = if rd32(lp, 0x1a8) == 0 { 200 } else { 0xa0 };
                                if (rd32(s, 0x28) as i32) > cap {
                                    let cap: i32 = if rd32(lp, 0x1a8) == 0 { 200 } else { 0xa0 };
                                    wr32(s, 0x28, cap as u32);
                                }
                            }
                        }

                        if (f_a & 0x100) != 0
                            || (!peer_word.is_null() && (rd32(peer_word, 0) & 0x18) == 0x18)
                        {
                            let n28 = rd32(s, 0x28) as i32 as f64;
                            let d = (n28 - vel36(lp)).abs();
                            if d >= 10.0 {
                                let m = (rd32(s, 0x2c) as i32 as f64).abs();
                                let sign = if n28 >= vel36(lp) { 1.0f64 } else { -1.0 };
                                wr32(s, 0x48, x87_trunc(m * sign) as u32);
                            } else {
                                let t1 = mul_tbyte_f64(
                                    (rd32(s, 0x2c) as i32 as f64).abs(),
                                    TB_0434216,
                                );
                                let d2 = (n28 - vel36(lp)).abs();
                                let t = t1 * (d2 + 1.0f64).ln();
                                let sign = if n28 >= vel36(lp) { 1.0f64 } else { -1.0 };
                                wr32(s, 0x48, x87_trunc(t * sign) as u32);
                                if (n28 - vel36(lp)).abs() < 2.0 {
                                    wr32(s, 0x48, 0);
                                }
                                if (rd32(s, 0x2c) as i32) < 0 && (rd32(s, 0x48) as i32) > 0 {
                                    wr32(s, 0x48, 0);
                                }
                            }
                        }

                        if cab_word(8) != 0
                            || ((f_a & 0x800000) != 0 && cab_word(0x80) != 0)
                        {
                            wr32(s, 0x2c, 0);
                            wr32(s, 0x28, 0);
                            wr32(s, 0x48, 0);
                            wrf(s, 0x98, 0.5);
                        }

                        if rdf(s, 0x98) <= 0.0 && rdf(s, 0x98) > -1.0 {
                            wrf(s, 0x98, -1.0);
                            wr32(eng, 0x88, 0);
                            wrf(eng, 0x4c, 0.0);
                        }
                        if rdf(s, 0x98) > 0.0 {
                            wrf(s, 0x98, rdf(s, 0x98) - dt);
                        }
                        if ((f_a & 0x100) == 0
                            && (peer_word.is_null() || (rd32(peer_word, 0) & 0x18) != 0x18))
                            || (f_a & 0x800000) != 0
                        {
                            wr32(s, 0x48, rd32(s, 0x2c));
                        }

                        if rdf(s, 0x40) > 0.0 {
                            match rd32(s, 0x44) {
                                0xb => set_disp_word(G_CABIN, 0xc, 0),
                                0xc => set_disp_word(G_CABIN, 0xd, 0),
                                0xd => set_disp_word(G_CABIN, 0xe, 0),
                                0xe => set_disp_word(G_CABIN, 0xf, 0),
                                0xf => set_disp_word(G_CABIN, 0x10, 0),
                                _ => {}
                            }
                        }

                        wr32(s, 0, f_a);
                        f1cb0(eng, loco, dt);
                        f_a = rd32(s, 0);
                    } else {
                        wrf(s, 8, 0.0);
                    }

                    if rdf(s, 0x38) <= 0.0 {
                        if (f_a & 0x80000) != 0 {
                            set_disp_word(G_CABIN, 0x1a, 1);
                        }
                    } else {
                        wrf(s, 0x38, rdf(s, 0x38) - dt);
                        let clock = rdf(s, 0x0c);
                        if clock < 0.25 || (clock < 0.75 && clock > 0.5) {
                            set_disp_word(G_CABIN, 0x1a, 1);
                        } else {
                            set_disp_word(G_CABIN, 0x1a, 0);
                        }
                    }

                    if (f_a & 0x400) == 0 {
                        if (f_a & 0x800) != 0 {
                            f_a &= !0x800;
                            let p = eng.add(0x68) as *mut u16;
                            core::ptr::write_unaligned(
                                p,
                                core::ptr::read_unaligned(p) & !2,
                            );
                        }
                    } else if (f_a & 0x800) == 0 {
                        f_a |= 0x800;
                        let p = eng.add(0x68) as *mut u16;
                        core::ptr::write_unaligned(p, core::ptr::read_unaligned(p) | 2);
                    }
                    wr32(s, 0, f_a);
                } else {
                    for i in 10..0x1a {
                        set_disp_word(G_CABIN, i, 2);
                    }
                }
            } else {
                for i in 10..0x1a {
                    set_disp_word(G_CABIN, i, 1);
                }
            }
        } else {
            for i in 10..0x1a {
                set_disp_word(G_CABIN, i, 3);
            }
        }
    }

    let gate_b = cab_word(0xce) == 3
        && cab_word(0xcd) > 1
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
        && rdf(s, 0x58) == 0.0
        && peer_bit7;
    let mut f_b = rd32(s, 0);
    if gate_b {
        set_disp_word(G_CABIN, 0xba, 1);
        set_disp_word(G_CABIN, 0xbb, 1);
        set_disp_word(G_CABIN, 0xc4, 1);
        set_disp_word(G_CABIN, 0xc5, 1);
        if rdf(s, 4) < 6.0 {
            wrf(s, 4, dt + rdf(s, 4));
        }
        if rdf(s, 4) >= 2.0 {
            if rdf(s, 4) >= 4.0 {
                if rdf(s, 4) >= 6.0 {
                    for i in 0x6e..0x7e {
                        set_disp_word(G_CABIN, i, 2);
                    }
                    if rdf(s, 0x40) > 0.0 {
                        wrf(s, 0x40, rdf(s, 0x40) - dt);
                    }
                    if cab_word(0xcd) == 3 {
                        set_disp_word(G_CABIN, 0xb7, 1);
                        if rdf(s, 8) < 30.0 {
                            wrf(s, 8, dt + rdf(s, 8));
                        }
                        if rdf(s, 8) < 30.0 {
                            if rdf(s, 8) > 20.0 && rdf(s, 8) < 24.0 {
                                set_disp_word(G_CABIN, 0x6e, 0);
                                set_disp_word(G_CABIN, 0x6f, 0);
                            }
                        } else {
                            f_b |= 1;
                        }

                        if (*lp.add(0xd) & 0x0f) == 0 {
                            wrf(s, 0x10, 0.0);
                            if f_b & 0x10 != 0 {
                                f_b &= !0x10;
                                wr32(s, 0x60, rd32(s, 0x60) | 2);
                                f_b |= 0x100000;
                            }
                        } else if rdf(s, 0x10) < 5.0 {
                            wrf(s, 0x10, dt + rdf(s, 0x10));
                        }
                        if (*lp.add(0xd) & 0x0f) != 0
                            && rdf(s, 0x10) >= 5.0
                            && rdf(lp, 0x1f8) > 0.0
                            && rdf(lp, 0x1fc) == 0.0
                        {
                            *eng.add(0xd0) |= 0x10;
                        }

                        if f_b & 4 == 0 {
                            if f_b & 1 != 0 && rdf(s, 0x14) > -5.0 {
                                wrf(s, 0x14, rdf(s, 0x14) - dt);
                                let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 2 };
                                set_disp_word(G_CABIN, 0x6e, v);
                            }
                        } else {
                            if rdf(s, 0x14) < 0.0 {
                                wrf(s, 0x14, 0.0);
                            }
                            if rdf(s, 0x14) > 0.0 {
                                wrf(s, 0x14, rdf(s, 0x14) - dt);
                            }
                            if (f_b & 2) == 0 || rdf(s, 0x14) > 0.0 {
                                if rdf(s, 0x14) > 0.0 {
                                    let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 1 };
                                    set_disp_word(G_CABIN, 0x6e, v);
                                } else {
                                    *eng.add(0xd0) |= 2;
                                    if (*lp.add(0xd) & 2) != 0
                                        && rdf(s, 0x10) > 4.0
                                        && rdf(lp, 0x1fc) == 0.0
                                        && rdf(lp, 0x1f8) > 0.0
                                    {
                                        f_b |= 2;
                                        wrf(s, 0x14, 5.0);
                                    }
                                    if (*lp.add(0xd) & 2) == 0 || rdf(s, 0x10) < 5.0 {
                                        let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 1 };
                                        set_disp_word(G_CABIN, 0x6e, v);
                                    } else {
                                        set_disp_word(G_CABIN, 0x6e, 1);
                                    }
                                }
                            } else {
                                *eng.add(0xd0) |= 4;
                                if (*lp.add(0xd) & 4) != 0
                                    && rdf(s, 0x10) > 4.0
                                    && rdf(lp, 0x1fc) != 0.0
                                    && rdf(lp, 0x1f8) > 0.0
                                {
                                    f_b &= !2;
                                    wrf(s, 0x14, 5.0);
                                }
                                if (*lp.add(0xd) & 4) == 0 || rdf(s, 0x10) < 5.0 {
                                    let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 1 };
                                    set_disp_word(G_CABIN, 0x6e, v);
                                } else {
                                    set_disp_word(G_CABIN, 0x6e, 1);
                                }
                            }
                        }

                        if f_b & 8 == 0 {
                            if f_b & 1 != 0 && rdf(s, 0x18) > -5.0 {
                                wrf(s, 0x18, rdf(s, 0x18) - dt);
                                let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 2 };
                                set_disp_word(G_CABIN, 0x6f, v);
                            }
                        } else {
                            if rdf(s, 0x18) < 0.0 {
                                wrf(s, 0x18, 0.0);
                            }
                            if rdf(s, 0x18) > 0.0 {
                                wrf(s, 0x18, rdf(s, 0x18) - dt);
                            }
                            if (f_b & 2) == 0 || rdf(s, 0x18) > 0.0 {
                                if rdf(s, 0x18) > 0.0 {
                                    let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 1 };
                                    set_disp_word(G_CABIN, 0x6f, v);
                                } else {
                                    *eng.add(0xd0) |= 1;
                                    if (*lp.add(0xd) & 1) != 0
                                        && rdf(s, 0x10) > 4.0
                                        && rdf(lp, 0x1fc) == 0.0
                                        && rdf(lp, 0x1f8) > 0.0
                                    {
                                        f_b |= 2;
                                        wrf(s, 0x18, 5.0);
                                    }
                                    if (*lp.add(0xd) & 1) == 0 || rdf(s, 0x10) < 5.0 {
                                        let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 1 };
                                        set_disp_word(G_CABIN, 0x6f, v);
                                    } else {
                                        set_disp_word(G_CABIN, 0x6f, 1);
                                    }
                                }
                            } else {
                                *eng.add(0xd0) |= 8;
                                if (*lp.add(0xd) & 8) != 0
                                    && rdf(s, 0x10) > 4.0
                                    && rdf(lp, 0x1fc) != 0.0
                                    && rdf(lp, 0x1f8) > 0.0
                                {
                                    f_b &= !2;
                                    wrf(s, 0x18, 5.0);
                                }
                                if (*lp.add(0xd) & 8) == 0 || rdf(s, 0x10) < 5.0 {
                                    let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 1 };
                                    set_disp_word(G_CABIN, 0x6f, v);
                                } else {
                                    set_disp_word(G_CABIN, 0x6f, 1);
                                }
                            }
                        }

                        if (f_b & 0x10) == 0 {
                            if (f_b & 0x200000) == 0 {
                                wrf(s, 0x1c, 0.0);
                            } else if rdf(s, 0x1c) < 30.0 {
                                wrf(s, 0x1c, dt + rdf(s, 0x1c));
                            }
                        } else {
                            *eng.add(0xd1) = 1;
                            set_disp_word(G_CABIN, 0x70, 1);
                            if rdf(s, 0x1c) < 30.0 {
                                wrf(s, 0x1c, dt + rdf(s, 0x1c));
                            }
                        }
                        if (rd32(s, 0x60) & 2) != 0 {
                            set_disp_word(G_CABIN, 0x70, 3);
                        }
                        if (f_b & 0x20) != 0 {
                            set_disp_word(G_CABIN, 0x71, 1);
                            if (rd32(s, 0x60) & 1) != 0 {
                                set_disp_word(G_CABIN, 0x71, 3);
                            }
                        }
                        if (f_b & 0x40) != 0 {
                            set_disp_word(G_CABIN, 0x72, 1);
                        }
                        if (f_b & 0x80) != 0 {
                            set_disp_word(G_CABIN, 0x73, 1);
                        }
                        if (f_b & 0x100) != 0 {
                            set_disp_word(G_CABIN, 0x74, 1);
                        }
                        if (f_b & 0x200) != 0 && (rd32(s, 0x20) & 4) != 0 {
                            set_disp_word(G_CABIN, 0x78, 1);
                        }
                        if (f_b & 0x800) != 0 {
                            set_disp_word(G_CABIN, 0x76, 1);
                        }
                        if (f_b & 0x1000) != 0 {
                            set_disp_word(G_CABIN, 0x77, 1);
                        }
                        if (f_b & 0x2000) != 0 {
                            set_disp_word(G_CABIN, 0x79, 1);
                        }
                        if (f_b & 0x4000) != 0 {
                            set_disp_word(G_CABIN, 0x7a, 1);
                        }
                        if (f_b & 0x8000) != 0 {
                            set_disp_word(G_CABIN, 0x7b, 1);
                        }
                        if (f_b & 0x10000) != 0 {
                            set_disp_word(G_CABIN, 0x7d, 1);
                        }
                        if (f_b & 0x100000) != 0 {
                            let v = if rdf(s, 0x0c) >= 0.5 { 0 } else { 3 };
                            set_disp_word(G_CABIN, 0x75, v);
                        }

                        if cab_word(0xcc) == 1 && cab_word(0xcb) == 1 {
                            wrf(s, 0x30, 1.0);
                            wrf(s, 0x34, 0.4);
                            if rd32(s, 0x2c) as i32 == 0 {
                                f_b |= 0x1000000;
                            }
                        } else if rdf(s, 0x30) < 30.0 {
                            let v = (dt as f64) * 5.0f64 + rdf(s, 0x30) as f64;
                            wrf(s, 0x30, v as f32);
                        }
                        if rd32(s, 0x2c) as i32 != 0 {
                            f_b &= !0x1000000;
                        }
                        if (rdf(s, 0x34) as f64)
                            < (1.0f64 / rdf(s, 0x30) as f64) * 0.5f64
                        {
                            wrf(s, 0x34, ((dt as f64) + rdf(s, 0x34) as f64) as f32);
                        } else {
                            wrf(s, 0x34, 0.0);
                            if cab_word(0xcb) != 1 && cab_word(0xca) != 1 {
                                if rdf(lp, 0x1f8) == 0.0 {
                                    f_b |= 0x100000;
                                    wr32(s, 0x60, rd32(s, 0x60) | 8);
                                } else if *eng.add(0xd1) == 0
                                    && cab_word(0xcb) == 2
                                    && rd32(s, 0x2c) as i32 >= 0
                                {
                                    f_b |= 0x100000;
                                    wr32(s, 0x60, rd32(s, 0x60) | 0x10);
                                } else if rdf(lp, 100) > 4.0 {
                                    if cab_word(7) == 0 && cab_word(0xcf) == 0 {
                                        f_b |= 0x100000;
                                        wr32(s, 0x60, rd32(s, 0x60) | 0x40);
                                    } else if rdf(eng, 0x48) <= 1.0 {
                                        if cab_word(0xcb) == 0 && cab_word(0xca) != 1 {
                                            if rd32(s, 0x2c) as i32 != 0 || f_b & 0x1000000 != 0 {
                                                let v = rd32(s, 0x2c) as i32 - 1;
                                                wr32(s, 0x2c, v as u32);
                                            }
                                            if (rd32(s, 0x2c) as i32) < -100 {
                                                wr32(s, 0x2c, (-100i32) as u32);
                                            }
                                        }
                                        if cab_word(0xcb) == 2 && cab_word(0xca) != 1 {
                                            if rd32(s, 0x2c) as i32 != 0 || f_b & 0x1000000 != 0 {
                                                let v = rd32(s, 0x2c) as i32 + 1;
                                                wr32(s, 0x2c, v as u32);
                                            }
                                            if (rd32(s, 0x2c) as i32) > 100 {
                                                wr32(s, 0x2c, 100);
                                            }
                                        }
                                    } else {
                                        f_b |= 0x100000;
                                        wr32(s, 0x60, rd32(s, 0x60) | 0x80);
                                    }
                                } else {
                                    f_b |= 0x100000;
                                    wr32(s, 0x60, rd32(s, 0x60) | 0x20);
                                }
                            }
                            if cab_word(0xcc) == 0 {
                                let v = rd32(s, 0x28) as i32 - 1;
                                wr32(s, 0x28, v as u32);
                                if (rd32(s, 0x28) as i32) < 0 {
                                    wr32(s, 0x28, 0);
                                }
                            }
                            if cab_word(0xcc) == 2 {
                                wr32(s, 0x28, (rd32(s, 0x28) as i32 + 1) as u32);
                                if (rd32(s, 0x28) as i32) > 200 {
                                    wr32(s, 0x28, 200);
                                }
                            }
                        }

                        if (f_b & 0x100) != 0
                            || (!peer_word.is_null() && (rd32(peer_word, 0) & 0x18) == 0x18)
                        {
                            let n28 = rd32(s, 0x28) as i32 as f64;
                            let d = (n28 - vel36(lp)).abs();
                            if d >= 10.0 {
                                let m = (rd32(s, 0x2c) as i32 as f64).abs();
                                let sign = if n28 >= vel36(lp) { 1.0f64 } else { -1.0 };
                                wr32(s, 0x48, x87_trunc(m * sign) as u32);
                            } else {
                                let l10 = ((n28 - vel36(lp)).abs() + 1.0f64).log10() as f32;
                                let t = (rd32(s, 0x2c) as i32 as f64).abs() * l10 as f64;
                                let sign = if n28 >= vel36(lp) { 1.0f64 } else { -1.0 };
                                wr32(s, 0x48, x87_trunc(t * sign) as u32);
                                if n28 > vel36(lp) && (rd32(s, 0x48) as i32) < 1 {
                                    wr32(s, 0x48, 1);
                                }
                                if n28 < vel36(lp) && (rd32(s, 0x48) as i32) > -1 {
                                    wr32(s, 0x48, (-1i32) as u32);
                                }
                                if (rd32(s, 0x2c) as i32) < 0 && (rd32(s, 0x48) as i32) > 0 {
                                    wr32(s, 0x48, 0);
                                }
                            }
                        }

                        if cab_word(0xd0) != 0
                            || ((f_b & 0x800000) != 0 && cab_word(0x148) != 0)
                        {
                            wr32(s, 0x2c, 0);
                            wr32(s, 0x28, 0);
                            wr32(s, 0x48, 0);
                            wrf(s, 0x98, 0.5);
                        }

                        if rdf(s, 0x98) <= 0.0 && rdf(s, 0x98) > -1.0 {
                            wrf(s, 0x98, -1.0);
                            wr32(eng, 0x88, 0);
                            wrf(eng, 0x4c, 0.0);
                        }
                        if rdf(s, 0x98) > 0.0 {
                            wrf(s, 0x98, rdf(s, 0x98) - dt);
                        }
                        if ((f_b & 0x100) == 0
                            && (peer_word.is_null() || (rd32(peer_word, 0) & 0x18) != 0x18))
                            || (f_b & 0x800000) != 0
                        {
                            wr32(s, 0x48, rd32(s, 0x2c));
                        }

                        if rdf(s, 0x40) > 0.0 {
                            match rd32(s, 0x44) {
                                0xd3 => set_disp_word(G_CABIN, 0x70, 0),
                                0xd4 => set_disp_word(G_CABIN, 0x71, 0),
                                0xd5 => set_disp_word(G_CABIN, 0x72, 0),
                                0xd6 => set_disp_word(G_CABIN, 0x73, 0),
                                0xd7 => set_disp_word(G_CABIN, 0x74, 0),
                                _ => {}
                            }
                        }

                        wr32(s, 0, f_b);
                        f1cb0(eng, loco, dt);
                        f_b = rd32(s, 0);
                    } else {
                        wrf(s, 8, 0.0);
                    }

                    if rdf(s, 0x38) <= 0.0 {
                        if (f_b & 0x80000) != 0 {
                            set_disp_word(G_CABIN, 0x7e, 1);
                        }
                    } else {
                        wrf(s, 0x38, rdf(s, 0x38) - dt);
                        let clock = rdf(s, 0x0c);
                        if clock < 0.25 || (clock < 0.75 && clock > 0.5) {
                            set_disp_word(G_CABIN, 0x7e, 1);
                        } else {
                            set_disp_word(G_CABIN, 0x7e, 0);
                        }
                    }

                    if (f_b & 0x400) == 0 {
                        if (f_b & 0x800) != 0 {
                            f_b &= !0x800;
                            let p = eng.add(0x68) as *mut u16;
                            core::ptr::write_unaligned(p, core::ptr::read_unaligned(p) & !2);
                        }
                    } else if (f_b & 0x800) == 0 {
                        f_b |= 0x800;
                        let p = eng.add(0x68) as *mut u16;
                        core::ptr::write_unaligned(p, core::ptr::read_unaligned(p) | 2);
                    }
                    wr32(s, 0, f_b);
                } else {
                    for i in 0x6e..0x7e {
                        set_disp_word(G_CABIN, i, 2);
                    }
                }
            } else {
                for i in 0x6e..0x7e {
                    set_disp_word(G_CABIN, i, 1);
                }
            }
        } else {
            for i in 0x6e..0x7e {
                set_disp_word(G_CABIN, i, 3);
            }
        }
    }

    let mut ft = rd32(s, 0);

    if *eng.add(0xd1) == 0 && (ft & 0x20) != 0 {
        ft |= 0x100000;
        wr32(s, 0x60, rd32(s, 0x60) | 1);
    }
    if (1.2f64 < rdf(lp, 0x60) as f64 || 1.2f64 < rdf(lp, 0x34) as f64) && rd32(s, 0x2c) as i32 != 0 {
        ft |= 0x100000;
        wr32(s, 0x60, rd32(s, 0x60) | 0x100);
    }
    if rd32(eng, 0x88) == 0 && rdf(eng, 0x4c) == 0.0 {
        wrf(s, 0x5c, 1.0);
    } else if rdf(s, 0x5c) > 0.0 {
        wrf(s, 0x5c, rdf(s, 0x5c) - dt);
    }
    if cab_word(0x2b) != 0 || cab_word(0xf3) != 0 {
        ft &= !0x10;
        ft |= 0x100000;
        wr32(s, 0x60, rd32(s, 0x60) | 2);
    }

    if rdf(s, 0x1c) < 5.0 || rdf(lp, 0x1f8) <= 0.0 {
        if (rd32(s, 0x20) & 1) != 0 {
            wr32(s, 0x20, rd32(s, 0x20) & !1);
            crate::can_switch::gate(loco, 0x69);
        }
    } else if (rd32(s, 0x20) & 1) == 0 {
        wr32(s, 0x20, rd32(s, 0x20) | 1);
        crate::can_switch::gate(loco, 0x68);
    }
    if *eng.add(0xd1) == 0 || rdf(lp, 0x1f8) <= 0.0 {
        if (rd32(s, 0x20) & 2) != 0 {
            wr32(s, 0x20, rd32(s, 0x20) & !2);
            if rdf(lp, 0x1fc) == 0.0 {
                crate::can_switch::gate(loco, 0x6d);
            } else {
                crate::can_switch::gate(loco, 0x6c);
            }
        }
    } else if (rd32(s, 0x20) & 2) == 0 {
        wr32(s, 0x20, rd32(s, 0x20) | 2);
        if rdf(lp, 0x1fc) == 0.0 {
            crate::can_switch::gate(loco, 0x6d);
        } else {
            crate::can_switch::gate(loco, 0x6b);
        }
    }
    if rdf(s, 0x1c) < 5.0 || rdf(lp, 0x1f8) <= 0.0 {
        if (rd32(s, 0x20) & 4) != 0 {
            wr32(s, 0x20, rd32(s, 0x20) & !4);
            crate::can_switch::gate(loco, 0x66);
        }
    } else {
        if (rdf(lp, 0x194) < 7.5 || (ft & 0x200) != 0) && (rd32(s, 0x20) & 4) == 0 {
            wr32(s, 0x20, rd32(s, 0x20) | 4);
            crate::can_switch::gate(loco, 0x65);
            if (ft & 0x20000) == 0 {
                ft |= 0x20000;
            } else {
                ft &= !0x20000;
            }
        }
        if 9.0 < rdf(lp, 0x194) && (rd32(s, 0x20) & 4) != 0 {
            wr32(s, 0x20, rd32(s, 0x20) & !4);
            crate::can_switch::gate(loco, 0x66);
            ft &= !0x200;
        }
        if (rd32(s, 0x20) & 4) != 0 {
            let k: f64 = if (ft & 0x200) != 0 || rdf(lp, 0x194) < 7.5 {
                2.0
            } else {
                1.0
            };
            let x = 11.0f64 - rdf(lp, 0x194) as f64;
            wrf(eng, 0x40, ((x * 0.01f64) * k) as f32);
        }
        wrf(eng, 0xd4, 5.0);
    }

    let brakes_blk9 = peer_blk_named(loco, NAME_BRAKES.as_ptr());
    if rdf(s, 0x3c) as f64 >= 0.1f64 {
        wrf(s, 0x3c, 0.0);
    } else {
        wrf(s, 0x3c, dt + rdf(s, 0x3c));
    }
    let reset_e88 = (ft & 1) == 0
        || rdf(eng, 0x48) >= 5.0
        || {
            let x = rdf(lp, 0x1f8);
            let fc = rdf(lp, 0x1fc);
            let q1 = x <= 2000.0 || 4100.0 <= x || fc != 0.0;
            let q2 = x <= 20000.0 || 30000.0 <= x || fc <= 0.0;
            (q1 && q2) || rdf(lp, 100) <= 3.5
        }
        || ((cab_word(6) == 0 || cab_word(7) == 0)
            && (cab_word(0xce) == 0 || cab_word(0xcf) == 0));
    if reset_e88 {
        wr32(eng, 0x88, 0);
        wrf(eng, 0x4c, 0.0);
    } else if rdf(s, 0x3c) == 0.0
        && rdf(eng, 0x4c) == 0.0
        && ((rd32(s, 0x48) as i32) > 0 || rd32(eng, 0x88) != 0)
    {
        let s48 = rd32(s, 0x48) as i32 as i64;
        let e88 = rd32(eng, 0x88) as u64;
        if s48 <= e88 as i64 {
            if s48 < e88 as i64 {
                if (rd32(eng, 0x88) as u32) < 2 {
                    wr32(eng, 0x88, 0);
                } else {
                    wr32(eng, 0x88, rd32(eng, 0x88).wrapping_sub(1));
                }
            }
        } else {
            wr32(eng, 0x88, rd32(eng, 0x88).wrapping_add(1));
        }
        if (rd32(eng, 0x88) as u32) > 1 && rdf(s, 0x5c) > 0.0 && rdf(eng, 0x4c) == 0.0 {
            wr32(eng, 0x88, 1);
        }
    } else if rdf(s, 0x3c) == 0.0
        && ((rd32(s, 0x48) as i32) < 0
            || (rdf(eng, 0x4c) < 0.0 && rd32(eng, 0x88) == 0))
    {
        let s48i = rd32(s, 0x48) as i32;
        let s48f = s48i as f32;
        let e4c = rdf(eng, 0x4c);
        if s48f <= e4c {
            if s48f < e4c && rd32(eng, 0x88) == 0 {
                wrf(eng, 0x4c, e4c - 1.0);
            }
        } else if e4c >= -1.0 {
            wrf(eng, 0x4c, 0.0);
        } else {
            wrf(eng, 0x4c, 1.0 + e4c);
        }
        if rdf(eng, 0x4c) > -10.0 && rd32(eng, 0x88) == 0 && s48i < 0 {
            wrf(eng, 0x4c, rdf(eng, 0x4c) - 1.0);
        }
        if rdf(eng, 0x4c) < -1.0 && rdf(s, 0x5c) > 0.0 {
            wr32(eng, 0x4c, 0xbf80_0000);
        }
    }
    if (ft & 0x80000) != 0 && rd32(eng, 0x88) == 0 && rdf(eng, 0x4c) == 0.0 {
        ft &= !0x80000;
    }

    let cond_outer = (ft & 1) == 0
        || rdf(s, 0x5c) > 0.0
        || rd32(eng, 0x88) == 0
        || *eng.add(0xd1) == 0
        || rdf(eng, 0x48) >= 5.0
        || {
            let x = rdf(lp, 0x1f8);
            let fc = rdf(lp, 0x1fc);
            let q1 = x <= 2000.0 || 4100.0 <= x || fc != 0.0;
            let q2 = x <= 20000.0 || 30000.0 <= x || fc <= 0.0;
            q1 && q2
        }
        || rdf(lp, 100) <= 3.5
        || ((cab_word(6) == 0 || cab_word(7) == 0)
            && (cab_word(0xce) == 0 || cab_word(0xcf) == 0))
        || brakes_blk9.map_or(false, |b| (rd32(b, 0x20) & 9) != 0)
        || 3.0 <= rdf(lp, 0x60)
        || 3.0 <= rdf(lp, 0x34);
    if cond_outer {
        let cond_inner = (ft & 1) == 0
            || rdf(s, 0x5c) > 0.0
            || rdf(eng, 0x4c) >= 0.0
            || rdf(eng, 0x48) >= 5.0
            || {
                let x = rdf(lp, 0x1f8);
                let fc = rdf(lp, 0x1fc);
                let q1 = x <= 2000.0 || 4100.0 <= x || fc != 0.0;
                let q2 = x <= 20000.0 || 30000.0 <= x || fc <= 0.0;
                (q1 && q2)
                    || (rdf(lp, 100) <= 3.5
                        || ((cab_word(6) == 0 || cab_word(7) == 0)
                            && (cab_word(0xce) == 0 || cab_word(0xcf) == 0)))
            }
            || 1.5 <= rdf(lp, 0x34);
        if cond_inner {
            let o = f414(loco);
            if !o.is_null() {
                let o = f414(loco);
                wr32(o, 0xdc, 0);
            }
            let o = f434(loco);
            if !o.is_null() {
                let o = f434(loco);
                wr32(o, 0xdc, 0);
            }
            ft &= !0x200000;
        } else {
            if vel36(lp) < 26.0 || (ft & 0x40) != 0 || *eng.add(0xd1) == 0 {
                ft |= 0x40000;
                ft |= 0x200000;
                if vel36(lp) < 10.0 {
                    wrf(s, 0x54, 10.0);
                }
            } else {
                ft &= !0x40000;
            }
            let a = vel36(lp) * 0.00965f64;
            let coef: f64 = if (ft & 0x40000) != 0 { 4.0 } else { 3.0 };
            let b = coef * rdf(eng, 0x4c) as f64;
            let f1 = (a * b) as f32;
            wrf(eng, 0x24, (-(f1 as f64) * 1000.0f64) as f32);
            ft |= 0x200000;
            let e24 = rdf(eng, 0x24);
            let slot = mul_tbyte_f64(e24 as f64, TB_1_6) as f32;
            let force = rd32(eng, 0x30) as *mut u8;
            for k in 0..6 {
                wrf(force, k * 4, slot);
            }
            let abs_e4c = rdf(eng, 0x4c).abs();
            let o = f414(loco);
            if !o.is_null() {
                let o = f414(loco);
                wrf(o, 0xdc, abs_e4c);
            }
            let o = f434(loco);
            if !o.is_null() {
                let o = f434(loco);
                wrf(o, 0xdc, abs_e4c);
            }
            let add: f32 = if (ft & 0x40000) != 0 { 10.0 } else { f1 };
            wrf(eng, 0xd4, rdf(eng, 0xd4) + add);
            wrf(s, 0x54, 300.0);
            let pb = peer_blk_named(loco, NAME_BRAKES.as_ptr());
            if let Some(blk) = pb {
                wr32(blk, 0x20, rd32(blk, 0x20) | 0x400);
            }
        }
    } else {
        let sp = vel36(lp);
        let speed_term: f64 = if sp > 50.0 { vel36(lp) * 1.0 } else { 0.0 };
        let limit: i32 = if rd32(lp, 0x1a8) == 1 { 450 } else { 350 };
        let prod = (limit as f64 - speed_term) * (rd32(eng, 0x88) as u32 as f64);
        let f1 = mul_tbyte_f64(prod, TB_001_704) as f32;
        let e20 = ((rd32(eng, 0x80) as i32 as f64) * (f1 as f64) * 1000.0f64) as f32;
        wrf(eng, 0x20, e20);
        let slot = mul_tbyte_f64(e20 as f64, TB_1_6) as f32;
        let force = rd32(eng, 0x30) as *mut u8;
        for k in 0..6 {
            wrf(force, k * 4, slot);
        }
        let e88f = rd32(eng, 0x88) as u32 as f32;
        let o = f414(loco);
        if !o.is_null() {
            let o = f414(loco);
            wrf(o, 0xdc, e88f);
        }
        let o = f434(loco);
        if !o.is_null() {
            let o = f434(loco);
            wrf(o, 0xdc, e88f);
        }
        wrf(eng, 0xd4, rdf(eng, 0xd4) + f1);
        ft &= !0x200000;
        let pb = peer_blk_named(loco, NAME_BRAKES.as_ptr());
        if let Some(blk) = pb {
            wr32(blk, 0x20, rd32(blk, 0x20) | 0x400);
        }
    }

    if crate::physics::enabled() {
        crate::physics::apply(eng, lp, s, ft, dt);
    }

    {
        let v = cab_word(0x19) == 2
            && cab_word(0x1d6) == 2
            && cab_word(0x1d7) != 0
            && cab_word(0x1d8) != 0;
        if v {
            light(loco, 0xd, true);
            light(loco, 0x13, true);
            light(loco, 0xc, true);
            light(loco, 0x12, true);
            light(loco, 0x24, true);
            light(loco, 0x25, true);
        } else if cab_word(0x19) == 1
            && cab_word(0x1d6) == 2
            && cab_word(0x1d7) != 0
            && cab_word(0x1d8) != 0
        {
            light(loco, 0xc, true);
            light(loco, 0x12, true);
            light(loco, 0xd, false);
            light(loco, 0x13, false);
            light(loco, 0x24, true);
            light(loco, 0x25, false);
        } else {
            light(loco, 0xd, false);
            light(loco, 0x13, false);
            light(loco, 0xc, false);
            light(loco, 0x12, false);
            light(loco, 0x24, false);
            light(loco, 0x25, false);
        }
    }
    {
        let cond = ((cab_word(0x1b) == 0 || cab_word(5) == 0)
            && (cab_word(0xe3) == 0 || cab_word(0xcd) == 0))
            || (cab_word(0x1d6) != 2 || cab_word(0x1d7) == 0 || cab_word(0x1d8) == 0);
        for i in [0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d] {
            light(loco, i, !cond);
        }
    }
    if cab_word(0x26) == 0
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
    {
        light(loco, 0xe, true);
        light(loco, 0xf, false);
        light(loco, 0x14, true);
        light(loco, 0x15, false);
    } else if cab_word(0x26) == 2
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
    {
        light(loco, 0xf, true);
        light(loco, 0xe, false);
        light(loco, 0x15, true);
        light(loco, 0x14, false);
    } else {
        light(loco, 0xe, false);
        light(loco, 0xf, false);
        light(loco, 0x14, false);
        light(loco, 0x15, false);
    }
    if cab_word(0x25) == 0
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
    {
        light(loco, 0x10, true);
        light(loco, 0x11, false);
        light(loco, 0x16, true);
        light(loco, 0x17, false);
    } else if cab_word(0x25) == 2
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
    {
        light(loco, 0x11, true);
        light(loco, 0x10, false);
        light(loco, 0x17, true);
        light(loco, 0x16, false);
    } else {
        light(loco, 0x10, false);
        light(loco, 0x11, false);
        light(loco, 0x16, false);
        light(loco, 0x17, false);
    }
    if cab_word(0xe1) == 2
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
    {
        light(loco, 1, true);
        light(loco, 7, true);
        light(loco, 0, true);
        light(loco, 6, true);
        light(loco, 0x22, true);
        light(loco, 0x23, true);
    } else if cab_word(0xe1) == 1
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
    {
        light(loco, 0, true);
        light(loco, 6, true);
        light(loco, 1, false);
        light(loco, 7, false);
        light(loco, 0x22, true);
        light(loco, 0x23, false);
    } else {
        light(loco, 1, false);
        light(loco, 7, false);
        light(loco, 0, false);
        light(loco, 6, false);
        light(loco, 0x22, false);
        light(loco, 0x23, false);
    }
    if cab_word(0xee) == 0
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
    {
        light(loco, 2, true);
        light(loco, 3, false);
        light(loco, 8, true);
        light(loco, 9, false);
    } else if cab_word(0xee) == 2
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
    {
        light(loco, 3, true);
        light(loco, 2, false);
        light(loco, 9, true);
        light(loco, 8, false);
    } else {
        light(loco, 2, false);
        light(loco, 3, false);
        light(loco, 8, false);
        light(loco, 9, false);
    }
    if cab_word(0xed) == 0
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
    {
        light(loco, 4, true);
        light(loco, 5, false);
        light(loco, 10, true);
        light(loco, 0xb, false);
    } else if cab_word(0xed) == 2
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
    {
        light(loco, 5, true);
        light(loco, 4, false);
        light(loco, 0xb, true);
        light(loco, 10, false);
    } else {
        light(loco, 4, false);
        light(loco, 5, false);
        light(loco, 10, false);
        light(loco, 0xb, false);
    }

    {
        let cond = cab_word(0x1a) == 0
            || cab_word(0x1d6) != 2
            || cab_word(0x1d7) == 0
            || cab_word(0x1d8) == 0
            || (*s.add(0x21) & 8) != 0
            || cab_word(5) == 0;
        set_disp_word(G_CABIN, 0x1b, if cond { 0 } else { 1 });
    }
    {
        let c = cab_word(0x6f) == cab_word(0x137)
            || cab_word(0x1d6) != 2
            || cab_word(0x1d7) == 0
            || cab_word(0x1d8) == 0;
        for i in [0x11, 0x12, 0x13, 0x14, 0x15] {
            f4c0(G_CABIN, i, if c { 0 } else { 1 });
        }
    }
    {
        let c = cab_word(0xe2) == 0
            || cab_word(0x1d6) != 2
            || cab_word(0x1d7) == 0
            || cab_word(0x1d8) == 0
            || (*s.add(0x21) & 0x10) != 0
            || cab_word(0xcd) == 0;
        set_disp_word(G_CABIN, 0x7f, if c { 0 } else { 1 });
    }
    {
        let c = cab_word(0x1a) == 0
            || cab_word(0x1d6) != 2
            || cab_word(0x1d7) == 0
            || cab_word(0x1d8) == 0
            || (*s.add(0x21) & 0x20) == 0
            || cab_word(5) == 0;
        for i in [0xb, 0xd, 0x16, 0x17, 0x1c, 0x1d, 0x1e, 0x1f] {
            f4c0(G_CABIN, i, if c { 0 } else { 1 });
        }
    }
    {
        let c = cab_word(0x1a) == 0
            || cab_word(0x1d6) != 2
            || cab_word(0x1d7) == 0
            || cab_word(0x1d8) == 0
            || (*s.add(0x21) & 0x80) == 0
            || cab_word(5) == 0;
        for i in [0xf, 0x18, 0x20, 0x21] {
            f4c0(G_CABIN, i, if c { 0 } else { 1 });
        }
    }
    {
        let c = cab_word(0xe2) == 0
            || cab_word(0x1d6) != 2
            || cab_word(0x1d7) == 0
            || cab_word(0x1d8) == 0
            || (*s.add(0x21) & 0x40) == 0
            || cab_word(0xcd) == 0;
        for i in [0xc, 0xe, 0x19, 0x1a, 0x22, 0x23, 0x24, 0x25] {
            f4c0(G_CABIN, i, if c { 0 } else { 1 });
        }
    }
    {
        let c = cab_word(0xe2) == 0
            || cab_word(0x1d6) != 2
            || cab_word(0x1d7) == 0
            || cab_word(0x1d8) == 0
            || (*s.add(0x22) & 1) == 0
            || cab_word(0xcd) == 0;
        for i in [0x10, 0x1b, 0x26, 0x27] {
            f4c0(G_CABIN, i, if c { 0 } else { 1 });
        }
    }
    f4c0(G_CABIN, 3, 0);
    f4c0(G_CABIN, 4, 0);
    f4c0(G_CABIN, 5, 0);
    if cab_word(0x1c) != 1
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
    {
        if cab_word(0x1c) == 0 {
            f4c0(G_CABIN, 5, 1);
        } else if cab_word(0x1c) == 2 {
            f4c0(G_CABIN, 3, 1);
        } else if cab_word(0x1c) == 3 {
            f4c0(G_CABIN, 4, 1);
        }
    }
    f4c0(G_CABIN, 0, 0);
    f4c0(G_CABIN, 1, 0);
    f4c0(G_CABIN, 2, 0);
    if cab_word(0xe4) != 1
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
    {
        if cab_word(0xe4) == 0 {
            f4c0(G_CABIN, 2, 1);
        } else if cab_word(0xe4) == 2 {
            f4c0(G_CABIN, 0, 1);
        } else if cab_word(0xe4) == 3 {
            f4c0(G_CABIN, 1, 1);
        }
    }
    mirror_block();
    mirror_block();

    if cab_word(0x20) == 1 {
        if rdf(s, 0x90) <= 16.0 {
            wrf(s, 0x90, dt + rdf(s, 0x90));
        } else {
            wrf(s, 0x90, 0.0);
        }
    }
    {
        let off = cab_word(0x1d6) != 2
            || cab_word(0x1d7) == 0
            || cab_word(0x1d8) == 0
            || cab_word(0x20) == 0
            || f4f4(G_CABIN, NAME_WIPER1.as_ptr()).is_null()
            || (cab_word(0x20) != 2 && rdf(s, 0x90) as f64 >= 0.8f64);
        if off {
            if !f4f4(G_CABIN, NAME_WIPER1.as_ptr()).is_null() {
                let o = f4f4(G_CABIN, NAME_WIPER1.as_ptr());
                if !o.is_null() && (rd32(o, 0x14) & 1) != 0 {
                    crate::can_switch::sound(loco, 0x8d);
                }
                let o = f4f4(G_CABIN, NAME_WIPER1.as_ptr());
                if !o.is_null() {
                    wr32(o, 0x14, rd32(o, 0x14) & !1);
                }
            }
        } else {
            let o = f4f4(G_CABIN, NAME_WIPER1.as_ptr());
            if !o.is_null() && (rd32(o, 0x14) & 1) == 0 {
                crate::can_switch::sound(loco, 0x8c);
            }
            let o = f4f4(G_CABIN, NAME_WIPER1.as_ptr());
            if !o.is_null() {
                wr32(o, 0x14, rd32(o, 0x14) | 1);
            }
        }
    }
    if cab_word(0xe8) == 1 {
        if rdf(s, 0x94) <= 16.0 {
            wrf(s, 0x94, dt + rdf(s, 0x94));
        } else {
            wrf(s, 0x94, 0.0);
        }
    }
    {
        let off = cab_word(0x1d6) != 2
            || cab_word(0x1d7) == 0
            || cab_word(0x1d8) == 0
            || cab_word(0xe8) == 0
            || f4f4(G_CABIN, NAME_WIPER2.as_ptr()).is_null()
            || (cab_word(0xe8) != 2 && rdf(s, 0x94) as f64 >= 0.8f64);
        if off {
            if !f4f4(G_CABIN, NAME_WIPER2.as_ptr()).is_null() {
                let o = f4f4(G_CABIN, NAME_WIPER2.as_ptr());
                if !o.is_null() && (rd32(o, 0x14) & 1) != 0 {
                    crate::can_switch::sound(loco, 0x8f);
                }
                let o = f4f4(G_CABIN, NAME_WIPER2.as_ptr());
                if !o.is_null() {
                    wr32(o, 0x14, rd32(o, 0x14) & !1);
                }
            }
        } else {
            let o = f4f4(G_CABIN, NAME_WIPER2.as_ptr());
            if !o.is_null() && (rd32(o, 0x14) & 1) == 0 {
                crate::can_switch::sound(loco, 0x8e);
            }
            let o = f4f4(G_CABIN, NAME_WIPER2.as_ptr());
            if !o.is_null() {
                wr32(o, 0x14, rd32(o, 0x14) | 1);
            }
        }
    }

    {
        let off = (cab_word(0x22) == 0
            && cab_word(0x28) == 0
            && cab_word(0xea) == 0
            && (cab_word(0xf0) == 0
                && ((ft & 0x800000) == 0
                    || (cab_word(0x7c) == 0 && cab_word(0x144) == 0))))
            || rdf(lp, 0x194) <= 1.0
            || cab_word(0x1d6) != 2
            || cab_word(0x1d7) == 0
            || cab_word(0x1d8) == 0;
        if off {
            if (rd32(s, 0x20) & 8) != 0 {
                wr32(s, 0x20, rd32(s, 0x20) & !8);
                crate::can_switch::gate(loco, 0xb);
            }
        } else if (rd32(s, 0x20) & 8) == 0 {
            wr32(s, 0x20, rd32(s, 0x20) | 8);
            crate::can_switch::gate(loco, 10);
            wrf(eng, 0x40, (rdf(eng, 0x40) as f64 - 0.02f64) as f32);
        }
    }
    {
        let off = (cab_word(0x23) == 0
            && cab_word(0x27) == 0
            && cab_word(0xeb) == 0
            && cab_word(0xef) == 0
            && ((ft & 0x800000) == 0
                || (cab_word(0x7d) == 0 && cab_word(0x145) == 0)))
            || rdf(lp, 0x194) <= 1.0
            || cab_word(0x1d6) != 2
            || cab_word(0x1d7) == 0
            || cab_word(0x1d8) == 0;
        if off {
            if (rd32(s, 0x20) & 0x10) != 0 {
                wr32(s, 0x20, rd32(s, 0x20) & !0x10);
                crate::can_switch::gate(loco, 9);
            }
        } else if (rd32(s, 0x20) & 0x10) == 0 {
            wr32(s, 0x20, rd32(s, 0x20) | 0x10);
            crate::can_switch::gate(loco, 8);
            wrf(eng, 0x40, (rdf(eng, 0x40) as f64 - 0.1f64) as f32);
        }
    }
    {
        let off = (ft & 0x4000) == 0
            || rdf(lp, 0x194) <= 1.0
            || rdf(lp, 0x198) <= 1.0
            || cab_word(0x1d6) != 2
            || cab_word(0x1d7) == 0
            || cab_word(0x1d8) == 0;
        if off {
            if (rd32(s, 0x20) & 0x20) != 0 {
                wr32(s, 0x20, rd32(s, 0x20) & !0x20);
                crate::can_switch::gate(loco, 5);
                core::ptr::write_unaligned(eng.add(0x6c) as *mut u16, 0);
            }
        } else if (rd32(s, 0x20) & 0x20) == 0 {
            wr32(s, 0x20, rd32(s, 0x20) | 0x20);
            crate::can_switch::gate(loco, 4);
            wrf(eng, 0x40, (rdf(eng, 0x40) as f64 - 0.05f64) as f32);
            core::ptr::write_unaligned(eng.add(0x6c) as *mut u16, 1);
        }
    }

    wr32(eng, 0x74, 0);
    if (ft & 0x8000) == 0 || (rdf(lp, 0x60) as f64) <= 0.1f64 {
        if (ft & 0x8000) != 0 {
            ft &= !0x8000;
            wrf(s, 0x40, 0.5);
            wr32(s, 0x44, 0x16);
        }
    } else {
        wr32(eng, 0x74, 3);
    }
    if (ft & 0x10000) == 0 || rdf(s, 0x4c) >= 1.5f32 {
        if (ft & 0x10000) != 0 {
            ft &= !0x10000;
            wrf(s, 0x40, 0.5);
            wr32(s, 0x44, 0x16);
            wrf(s, 0x4c, 0.0);
        }
    } else {
        wrf(s, 0x4c, dt + rdf(s, 0x4c));
        wrf(eng, 0x40, (rdf(eng, 0x40) as f64 - 0.3f64) as f32);
    }

    let d6 = vel36(lp);
    if d6 >= 5.0 || d6 <= 0.2f64 || (rdf(lp, 0x60) <= 0.5 && rdf(lp, 0x34) <= 0.5) {
        if (rd32(s, 0x20) & 0x40) != 0 {
            wr32(s, 0x20, rd32(s, 0x20) & !0x40);
            crate::can_switch::gate(loco, 0x35);
        }
    } else if (rd32(s, 0x20) & 0x40) == 0 {
        wr32(s, 0x20, rd32(s, 0x20) | 0x40);
        crate::can_switch::gate(loco, 0x34);
    }
    if vel36(lp) < 10.0 && rdf(s, 0x54) > 1.0 {
        wrf(s, 0x54, 1.0);
    }

    let engaged = rdf(s, 0x54) > 0.0
        && cab_word(0x1d6) == 2
        && cab_word(0x1d7) != 0
        && cab_word(0x1d8) != 0
        && rdf(s, 0x1c) >= 8.0
        && (*eng.add(0xd1) == 1 || (ft & 0x200000) != 0);
    if !engaged {
        if (rd32(s, 0x20) & 0x80) != 0 {
            wr32(s, 0x20, rd32(s, 0x20) & !0x80);
            crate::can_switch::gate(loco, 0x73);
        }
    } else {
        wrf(s, 0x54, rdf(s, 0x54) - dt);
        if (rd32(s, 0x20) & 0x80) == 0 {
            wr32(s, 0x20, rd32(s, 0x20) | 0x80);
            crate::can_switch::gate(loco, 0x72);
        }
    }

    set_disp_word(G_CABIN, 0xbe, 0);
    if cab_word(6) == 0
        || cab_word(0x1e0) == 0
        || cab_word(0x1d6) != 2
        || cab_word(0x1d7) == 0
        || cab_word(0x1d8) == 0
    {
        wr32(s, 0x20, rd32(s, 0x20) & !0x200);
    } else if (*s.add(0x21) & 2) != 0 {
        set_disp_word(G_CABIN, 0xbe, 1);
    }
    set_disp_word(G_CABIN, 0xbf, 0);
    if cab_word(0xce) == 0
        || cab_word(0x1e0) == 0
        || cab_word(0x1d6) != 2
        || cab_word(0x1d7) == 0
        || cab_word(0x1d8) == 0
    {
        wr32(s, 0x20, rd32(s, 0x20) & !0x400);
    } else if (*s.add(0x21) & 4) != 0 {
        set_disp_word(G_CABIN, 0xbf, 1);
    }
    set_disp_word(G_CABIN, 0x1d, 0);
    set_disp_word(G_CABIN, 0x81, 0);
    if cab_word(0x204) == 0
        || cab_word(0x1d6) != 2
        || cab_word(0x1d7) == 0
        || cab_word(0x1d8) == 0
        || (cab_word(0x1d) == 0 && cab_word(0xe5) == 0)
    {
        f514(G_CABIN, 0, 0);
    } else {
        f514(G_CABIN, 0, 1);
        set_disp_word(G_CABIN, 0x1d, 1);
        set_disp_word(G_CABIN, 0x81, 1);
    }

    if crate::physics::enabled() {
        ft = crate::physics::finish(s, ft);
    }
    wr32(s, 0, ft);
}
