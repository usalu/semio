//! 🔩️ Connections of EN 1995-1-1 chapter 8 as catalogue entries T-70 … T-83: embedment and yield moment, Johansen European Yield Model, spacings, effective number, axial resistance, combined loading, splitting, block shear, connectors and stiffness. Units: N, mm, N/mm². See [`super`].




/// 🔩 Fastener kinds with rules for lateral loads.
pub const LATERAL_KINDS: &[&str] = &["nail", "nail_predrilled", "nail_square", "nail_other", "staple", "screw", "bolt", "dowel"];

/// 🔩 Fastener kinds of the spacings, of the effective number and of the combined loading.
pub const FASTENER_KINDS: &[&str] = &["nail", "nail_predrilled", "nail_square", "nail_other", "staple", "screw", "screw_axial", "bolt", "dowel"];

/// 🧱️ Member materials with an embedment formula; hardboard has another one (EN 1995-1-1 8.3.1.3) for which no source is recorded.
pub const PANELS: &[&str] = &["timber", "plywood", "osb", "particleboard"];

/// 🧮 Embedment strength f_h,k in N/mm² (EN 1995-1-1 8.15 – 8.33): nails, staples, bolts/dowels/screws, plywood and OSB/particleboard.
pub fn embedment_fh(kind: &str, material: &str, rho_k: f64, d: f64, alpha_deg: f64, wood: &str, t_panel: f64) -> f64 {
    match (material, kind) {
        ("plywood", _) => 0.11 * rho_k * d.powf(-0.3),
        ("osb" | "particleboard", "nail" | "nail_predrilled" | "nail_square" | "nail_other" | "staple") => 65.0 * d.powf(-0.7) * t_panel.powf(0.1),
        ("osb" | "particleboard", "screw") if d <= 6.0 => 65.0 * d.powf(-0.7) * t_panel.powf(0.1),
        ("osb" | "particleboard", _) => 50.0 * d.powf(-0.6) * t_panel.powf(0.2),
        (_, "nail" | "nail_square" | "nail_other" | "staple") if d <= 8.0 => 0.082 * rho_k * d.powf(-0.3),
        (_, "nail_predrilled") if d <= 8.0 => 0.082 * (1.0 - 0.01 * d) * rho_k,
        (_, "screw") if d <= 6.0 => 0.082 * rho_k * d.powf(-0.3),
        _ => {
            let f0 = 0.082 * (1.0 - 0.01 * d) * rho_k;
            let k90 = match wood {
                "lvl" => 1.30 + 0.015 * d,
                "hardwood" => 0.90 + 0.015 * d,
                _ => 1.35 + 0.015 * d,
            };
            let a = alpha_deg.to_radians();
            f0 / (k90 * a.sin().powi(2) + a.cos().powi(2))
        }
    }
}

/// 🧮 Characteristic yield moment M_y,Rk in N·mm (EN 1995-1-1 8.14, 8.30, 8.34, 8.7).
pub fn yield_moment(kind: &str, f_u: f64, d: f64, d_root: f64) -> f64 {
    match kind {
        "nail_square" => 0.45 * f_u * d.powf(2.6),
        "staple" => 240.0 * d.powf(2.6),
        "screw" if d <= 6.0 => 0.15 * f_u * (1.1 * d_root).powf(2.6),
        "screw" => 0.3 * f_u * d.min(1.1 * d_root).powf(2.6),
        _ => 0.3 * f_u * d.powf(2.6),
    }
}

/// 🪢 Share of the Johansen part that the rope effect F_ax,Rk/4 may add (EN 1995-1-1 8.2.2 (2)).
pub fn rope_share(kind: &str) -> f64 {
    match kind {
        "nail" | "nail_predrilled" => 0.15,
        "nail_square" => 0.25,
        "nail_other" => 0.5,
        "screw" => 1.0,
        "bolt" => 0.25,
        _ => 0.0,
    }
}

fn rope(j: f64, fax: f64, share: f64) -> f64 {
    j + (fax / 4.0).min(share * j)
}

/// ⚙️ Mode result: label and characteristic load per shear plane in N.
pub type Modes = Vec<(&'static str, f64)>;

/// 🔩 Timber-to-timber single shear modes (a) – (f) of EN 1995-1-1 8.6.
pub fn modes_tt_single(t1: f64, t2: f64, d: f64, fh1: f64, fh2: f64, my: f64, fax: f64, share: f64) -> Modes {
    let beta = fh2 / fh1;
    let r = t2 / t1;
    let c = fh1 * t1 * d / (1.0 + beta) * ((beta + 2.0 * beta * beta * (1.0 + r + r * r) + beta.powi(3) * r * r).sqrt() - beta * (1.0 + r));
    let dm = 1.05 * fh1 * t1 * d / (2.0 + beta) * ((2.0 * beta * (1.0 + beta) + 4.0 * beta * (2.0 + beta) * my / (fh1 * d * t1 * t1)).sqrt() - beta);
    let e = 1.05 * fh1 * t2 * d / (1.0 + 2.0 * beta) * ((2.0 * beta * beta * (1.0 + beta) + 4.0 * beta * (1.0 + 2.0 * beta) * my / (fh1 * d * t2 * t2)).sqrt() - beta);
    let fm = 1.15 * (2.0 * beta / (1.0 + beta)).sqrt() * (2.0 * my * fh1 * d).sqrt();
    vec![("a", fh1 * t1 * d), ("b", fh2 * t2 * d), ("c", rope(c, fax, share)), ("d", rope(dm, fax, share)), ("e", rope(e, fax, share)), ("f", rope(fm, fax, share))]
}

/// 🔩 Timber-to-timber double shear modes (g) – (k) of EN 1995-1-1 8.6, per shear plane.
pub fn modes_tt_double(t1: f64, t2: f64, d: f64, fh1: f64, fh2: f64, my: f64, fax: f64, share: f64) -> Modes {
    let beta = fh2 / fh1;
    let j = 1.05 * fh1 * t1 * d / (2.0 + beta) * ((2.0 * beta * (1.0 + beta) + 4.0 * beta * (2.0 + beta) * my / (fh1 * d * t1 * t1)).sqrt() - beta);
    let k = 1.15 * (2.0 * beta / (1.0 + beta)).sqrt() * (2.0 * my * fh1 * d).sqrt();
    vec![("g", fh1 * t1 * d), ("h", 0.5 * fh2 * t2 * d), ("j", rope(j, fax, share)), ("k", rope(k, fax, share))]
}

fn thick_plate_modes(t: f64, d: f64, fh: f64, my: f64, fax: f64, share: f64, names: [&'static str; 3]) -> Modes {
    let one = fh * t * d * ((2.0 + 4.0 * my / (fh * d * t * t)).sqrt() - 1.0);
    let two = 2.3 * (my * fh * d).sqrt();
    vec![(names[0], fh * t * d), (names[1], rope(one, fax, share)), (names[2], rope(two, fax, share))]
}

/// 🔩 Steel-to-timber modes of EN 1995-1-1 8.2.3: `config` is `single`, `double_center` (steel in the middle) or `double_outer` (steel outside); intermediate plate thickness interpolates between thin and thick.
pub fn modes_steel_timber(config: &str, t_timber: f64, t_steel: f64, d: f64, fh: f64, my: f64, fax: f64, share: f64) -> Modes {
    let ratio = ((t_steel / d - 0.5) / 0.5).clamp(0.0, 1.0);
    let between = |thin: Modes, thick: Modes| -> Modes {
        if ratio <= 0.0 {
            return thin;
        }
        if ratio >= 1.0 {
            return thick;
        }
        let (low, high) = (governing(&thin).1, governing(&thick).1);
        vec![("interpolated", low + ratio * (high - low))]
    };
    match config {
        "double_center" => thick_plate_modes(t_timber, d, fh, my, fax, share, ["f", "g", "h"]),
        "double_outer" => {
            let thin: Modes = vec![("j", 0.5 * fh * t_timber * d), ("k", rope(1.15 * (2.0 * my * fh * d).sqrt(), fax, share))];
            let thick: Modes = vec![("l", 0.5 * fh * t_timber * d), ("m", rope(2.3 * (my * fh * d).sqrt(), fax, share))];
            between(thin, thick)
        }
        _ => {
            let thin: Modes = vec![("a", 0.4 * fh * t_timber * d), ("b", rope(1.15 * (2.0 * my * fh * d).sqrt(), fax, share))];
            let thick = thick_plate_modes(t_timber, d, fh, my, fax, share, ["c", "d", "e"]);
            between(thin, thick)
        }
    }
}

pub fn governing(modes: &Modes) -> (&'static str, f64) {
    modes.iter().copied().fold(("", f64::INFINITY), |a, m| if m.1 < a.1 { m } else { a })
}

