#![allow(non_snake_case)]

use crate::helpers::{cab_word, rd32, rdf, wr32, wrf};
use crate::physics_curves::{
    BRAKE_200_RECUP, BRAKE_200_RHEO_AC, BRAKE_200_RHEO_DC, TRACTION_200_CONT, TRACTION_200_HOURLY,
};

static mut LEGACY: Option<bool> = None;

#[derive(Clone, Copy)]
pub(crate) enum BrakeKind {
    Recup,
    RheoDc,
    RheoAc,
}

pub(crate) fn enabled() -> bool {
    unsafe {
        if let Some(v) = LEGACY {
            return !v;
        }
        let legacy = std::env::var_os("EP20_LEGACY_PHYSICS")
            .map(|v| {
                let s = v.to_string_lossy().to_ascii_lowercase();
                matches!(s.as_str(), "1" | "true" | "yes" | "on" | "legacy" | "orig" | "original")
            })
            .unwrap_or(false);
        LEGACY = Some(legacy);
        !legacy
    }
}

fn sample(table: &[f32; 201], v_kmh: f32) -> f32 {
    let v = if v_kmh.is_finite() {
        v_kmh.abs().clamp(0.0, 200.0)
    } else {
        0.0
    };
    let i = v.floor() as usize;
    if i >= 200 {
        return table[200];
    }
    let f = v - i as f32;
    table[i] + (table[i + 1] - table[i]) * f
}

pub(crate) fn traction_curve(v_kmh: f32, cont_blend: f32) -> f32 {
    let h = sample(&TRACTION_200_HOURLY, v_kmh);
    let c = sample(&TRACTION_200_CONT, v_kmh);
    h + (c - h) * cont_blend.clamp(0.0, 1.0)
}

pub(crate) fn brake_curve(v_kmh: f32, kind: BrakeKind) -> f32 {
    let table = match kind {
        BrakeKind::Recup => &BRAKE_200_RECUP,
        BrakeKind::RheoDc => &BRAKE_200_RHEO_DC,
        BrakeKind::RheoAc => &BRAKE_200_RHEO_AC,
    };
    sample(table, v_kmh)
}

pub(crate) fn traction_force_kn(v_kmh: f32, notch: i32, cont_blend: f32) -> f32 {
    let frac = (notch as f32 / 100.0).clamp(0.0, 1.0);
    traction_curve(v_kmh, cont_blend) * frac
}

pub(crate) fn brake_force_kn(v_kmh: f32, notch: f32, kind: BrakeKind) -> f32 {
    let mag = if notch.is_finite() {
        (-notch / 100.0).clamp(0.0, 1.0)
    } else {
        0.0
    };
    brake_curve(v_kmh, kind) * mag
}

pub(crate) unsafe fn finish(s: *mut u8, ft: u32) -> u32 {
    if rd32(s, 0xa4) != 0 {
        ft & !0x10
    } else {
        ft
    }
}

pub(crate) unsafe fn apply(eng: *mut u8, lp: *mut u8, s: *mut u8, ft: u32, dt: f32) {
    let v_kmh = (rdf(lp, 0x44) as f64 * 3.6).abs() as f32;
    let line_v = rdf(lp, 0x1f8);
    let line_f = rdf(lp, 0x1fc);
    let line_i = rdf(lp, 0x200);
    let ac = line_f > 0.0 || line_v > 10000.0;
    let slots = rd32(eng, 0x30) as *mut u8;
    let step = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
    let mut theta = rdf(s, 0x9c);
    if !theta.is_finite() || theta < 0.0 {
        theta = 0.0;
    }
    let mut cut_brake = if rd32(s, 0xa0) != 0 { 1u32 } else { 0 };
    let cyl = rdf(lp, 0x60).max(rdf(lp, 0x34));
    if cyl.is_finite() {
        if cyl > 1.5 {
            cut_brake = 1;
        } else if cyl < 1.3 {
            cut_brake = 0;
        }
    }
    wr32(s, 0xa0, cut_brake);
    let mut prot = rd32(s, 0xa4);
    if prot > 1 {
        prot = 0;
    }
    let mut oc_timer = rdf(s, 0xa8);
    if !oc_timer.is_finite() || oc_timer < 0.0 {
        oc_timer = 0.0;
    }
    if cab_word(0x10) > 0 || cab_word(0xd8) > 0 {
        prot = 0;
        oc_timer = 0.0;
    }
    if prot == 0 {
        let overvolt = if ac {
            line_v.is_finite() && line_v > 30500.0
        } else {
            line_v.is_finite() && line_v > 4300.0
        };
        let overcur = if ac {
            line_i.is_finite() && line_i > 636.4
        } else {
            line_i.is_finite() && line_i > 2800.0
        };
        if overcur {
            oc_timer += step;
        } else {
            oc_timer = 0.0;
        }
        if overvolt || oc_timer >= 0.5 {
            prot = 1;
            oc_timer = 0.0;
        }
    }
    wr32(s, 0xa4, prot);
    wrf(s, 0xa8, oc_timer);
    if prot != 0 {
        wr32(s, 0, rd32(s, 0) & !0x10);
        wrf(eng, 0x20, 0.0);
        wrf(eng, 0x24, 0.0);
        for k in 0..6 {
            wrf(slots, k * 4, 0.0);
        }
        wrf(eng, 0xd4, 0.0);
        wr32(eng, 0x88, 0);
        wrf(eng, 0x4c, 0.0);
        *eng.add(0xd1) = 0;
        if theta > 0.0 {
            theta = (theta - theta * step / 1200.0).max(0.0);
        }
        wrf(s, 0x9c, theta);
        return;
    }
    if (ft & 0x200000) != 0 {
        wrf(eng, 0x20, 0.0);
        for k in 0..6 {
            wrf(slots, k * 4, 0.0);
        }
        let notch = rdf(eng, 0x4c);
        let regen_ok = !(ac && line_v > 29000.0) && !(!ac && line_v > 4000.0);
        let kind = if (ft & 0x40) == 0 && regen_ok {
            BrakeKind::Recup
        } else if ac {
            BrakeKind::RheoAc
        } else {
            BrakeKind::RheoDc
        };
        let b_kn = if cut_brake != 0 {
            0.0
        } else {
            brake_force_kn(v_kmh, notch, kind)
        };
        wrf(eng, 0x24, b_kn * 1000.0);
        wrf(eng, 0xd4, 0.0);
        if theta > 0.0 {
            theta = (theta - theta * step / 1200.0).max(0.0);
        }
        wrf(s, 0x9c, theta);
        return;
    }
    let orig_force = rdf(eng, 0x20);
    let notch = rd32(eng, 0x88) as i32;
    if orig_force != 0.0 && notch > 0 {
        let blend = ((theta - 0.90) / 0.10).clamp(0.0, 1.0);
        let f_kn = traction_force_kn(v_kmh, notch, blend);
        let sign = if orig_force < 0.0 { -1.0 } else { 1.0 };
        let f_n = f_kn * sign * 1000.0;
        let p_kw = f_kn * (v_kmh / 3.6);
        let target = ((p_kw - 6600.0) / 600.0).clamp(-1.0, 1.0);
        theta = (theta + (target - theta) * step / 1200.0).clamp(0.0, 1.2);
        wrf(s, 0x9c, theta);
        wrf(eng, 0x20, f_n);
        for k in 0..6 {
            wrf(slots, k * 4, f_n / 6.0);
        }
        let eta = if line_f > 0.0 || line_v > 10000.0 { 0.86 } else { 0.875 };
        let p_elec = if v_kmh > 0.0 {
            f_kn * 1000.0 * (v_kmh / 3.6) / eta
        } else {
            0.0
        };
        wrf(eng, 0xd4, p_elec);
    } else {
        wrf(eng, 0x20, 0.0);
        wrf(eng, 0x24, 0.0);
        for k in 0..6 {
            wrf(slots, k * 4, 0.0);
        }
        wrf(eng, 0xd4, 0.0);
        if theta > 0.0 {
            theta = (theta - theta * step / 1200.0).max(0.0);
        }
        wrf(s, 0x9c, theta);
    }
}

#[cfg(test)]
#[path = "physics_tests.rs"]
mod tests;
