use super::*;

const TOL: f32 = 1.2;

const REF_HOURLY: &[(f32, f32)] = &[(0.0, 350.00), (10.0, 350.00), (20.0, 350.00), (30.0, 350.00), (40.0, 350.00), (50.0, 350.00), (60.0, 350.00), (68.0, 350.00), (69.0, 350.00), (70.0, 350.00), (74.0, 350.00), (75.0, 345.71), (80.0, 323.68), (90.0, 288.08), (100.0, 259.20), (110.0, 235.76), (120.0, 215.88), (130.0, 199.66), (140.0, 185.54), (150.0, 173.90), (160.0, 163.16), (170.0, 153.78), (180.0, 145.01), (190.0, 133.10), (200.0, 121.46)];

const REF_CONT: &[(f32, f32)] = &[(0.0, 350.00), (10.0, 350.00), (20.0, 350.00), (30.0, 350.00), (40.0, 350.00), (50.0, 350.00), (60.0, 350.00), (68.0, 350.00), (69.0, 344.64), (70.0, 339.44), (74.0, 319.67), (75.0, 315.03), (80.0, 293.56), (90.0, 263.33), (100.0, 237.12), (110.0, 215.99), (120.0, 197.79), (130.0, 182.77), (140.0, 169.83), (150.0, 159.15), (160.0, 149.38), (170.0, 140.62), (180.0, 132.65), (190.0, 120.56), (200.0, 108.75)];

const REF_RECUP: &[(f32, f32)] = &[(0.0, 350.00), (10.0, 350.00), (20.0, 328.87), (30.0, 314.79), (40.0, 304.08), (50.0, 294.98), (60.0, 286.93), (68.0, 280.68), (69.0, 279.89), (70.0, 279.11), (74.0, 275.98), (75.0, 275.19), (80.0, 270.47), (90.0, 240.36), (100.0, 216.11), (110.0, 196.38), (120.0, 179.95), (130.0, 166.15), (140.0, 154.61), (150.0, 144.52), (160.0, 134.82), (170.0, 125.46), (180.0, 117.81), (190.0, 111.72), (200.0, 105.15)];

const REF_RHEO_DC: &[(f32, f32)] = &[(0.0, 350.00), (10.0, 348.88), (20.0, 335.44), (30.0, 320.53), (40.0, 309.41), (50.0, 299.99), (60.0, 278.01), (68.0, 245.08), (69.0, 241.50), (70.0, 237.95), (74.0, 224.77), (75.0, 221.71), (80.0, 207.61), (90.0, 184.34), (100.0, 165.73), (110.0, 150.60), (120.0, 138.08), (130.0, 127.41), (140.0, 118.22), (150.0, 110.32), (160.0, 103.34), (170.0, 96.66), (180.0, 89.97), (190.0, 83.50), (200.0, 76.94)];

const REF_RHEO_AC: &[(f32, f32)] = &[(0.0, 350.00), (10.0, 348.88), (20.0, 335.44), (30.0, 320.53), (40.0, 300.60), (50.0, 238.95), (60.0, 197.94), (68.0, 174.36), (69.0, 171.85), (70.0, 169.49), (74.0, 160.73), (75.0, 158.69), (80.0, 149.07), (90.0, 131.47), (100.0, 117.95), (110.0, 107.11), (120.0, 98.10), (130.0, 90.31), (140.0, 84.06), (150.0, 78.65), (160.0, 73.51), (170.0, 68.39), (180.0, 63.25), (190.0, 58.06), (200.0, 52.90)];


fn check_curve(name: &str, reference: &[(f32, f32)], got: impl Fn(f32) -> f32) {
    let mut worst = 0.0f32;
    let mut at = 0.0f32;
    for &(v, expected) in reference {
        let actual = got(v);
        let err = (actual - expected).abs();
        if err > worst {
            worst = err;
            at = v;
        }
    }
    assert!(worst <= TOL, "{}: max deviation {:.3} kN at V={} km/h", name, worst, at);
}

#[test]
fn traction_hourly_matches_rel1_fig2() {
    check_curve("traction hourly 7200", REF_HOURLY, |v| traction_curve(v, 0.0));
}

#[test]
fn traction_cont_matches_rel1_fig2() {
    check_curve("traction continuous 6600", REF_CONT, |v| traction_curve(v, 1.0));
}

#[test]
fn brake_recup_matches_rel1_fig4() {
    check_curve("braking recuperative 6000", REF_RECUP, |v| brake_curve(v, BrakeKind::Recup));
}

#[test]
fn brake_rheo_dc_matches_rel1_fig6() {
    check_curve("braking rheostatic DC 4500", REF_RHEO_DC, |v| brake_curve(v, BrakeKind::RheoDc));
}

#[test]
fn brake_rheo_ac_matches_rel1_fig6() {
    check_curve("braking rheostatic AC 3200", REF_RHEO_AC, |v| brake_curve(v, BrakeKind::RheoAc));
}

#[test]
fn notch_scales_traction_and_braking() {
    let full = traction_force_kn(60.0, 100, 0.0);
    assert!((traction_force_kn(60.0, 50, 0.0) - full * 0.5).abs() < 1e-3);
    assert!((traction_force_kn(60.0, 150, 0.0) - full).abs() < 1e-3);
    assert_eq!(traction_force_kn(60.0, 0, 0.0), 0.0);
    assert_eq!(traction_force_kn(60.0, -10, 0.0), 0.0);
    let brake = brake_force_kn(100.0, -100.0, BrakeKind::Recup);
    assert!((brake_force_kn(100.0, -50.0, BrakeKind::Recup) - brake * 0.5).abs() < 1e-3);
    assert!((brake_force_kn(100.0, -150.0, BrakeKind::Recup) - brake).abs() < 1e-3);
    assert_eq!(brake_force_kn(100.0, 0.0, BrakeKind::Recup), 0.0);
    assert_eq!(brake_force_kn(100.0, 10.0, BrakeKind::Recup), 0.0);
    assert_eq!(brake_force_kn(100.0, f32::NAN, BrakeKind::Recup), 0.0);
}

#[test]
fn thermal_blend_and_speed_bounds() {
    let h = traction_curve(100.0, 0.0);
    let c = traction_curve(100.0, 1.0);
    let mid = traction_curve(100.0, 0.5);
    assert!((mid - 0.5 * (h + c)).abs() < 1e-3);
    assert_eq!(traction_curve(-50.0, 0.0), traction_curve(50.0, 0.0));
    assert_eq!(traction_curve(250.0, 0.0), traction_curve(200.0, 0.0));
    assert_eq!(brake_curve(f32::NAN, BrakeKind::Recup), 350.0);
    assert_eq!(traction_curve(0.0, 0.0), 350.0);
    assert_eq!(traction_curve(0.0, 1.0), 350.0);
}

#[test]
fn curves_are_non_increasing_and_finite() {
    for kind in [BrakeKind::Recup, BrakeKind::RheoDc, BrakeKind::RheoAc] {
        let mut prev = brake_curve(0.0, kind);
        for i in 1..=2000 {
            let v = i as f32 * 0.1;
            let cur = brake_curve(v, kind);
            assert!(cur.is_finite() && cur >= 0.0);
            assert!(cur <= prev + 1e-4, "brake curve grows at V={} km/h", v);
            prev = cur;
        }
    }
    for blend in [0.0f32, 1.0] {
        let mut prev = traction_curve(0.0, blend);
        for i in 1..=2000 {
            let v = i as f32 * 0.1;
            let cur = traction_curve(v, blend);
            assert!(cur.is_finite() && cur >= 0.0);
            assert!(cur <= prev + 1e-4, "traction curve grows at V={} km/h", v);
            prev = cur;
        }
    }
}
