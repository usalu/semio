//! 🔩️ EN 1995 connection catalogue.
use super::*;
use std::f64::consts::PI;
pub use semio_s_artifact_norm_en1995_kernel_primitives::connections::*;
/// 🪵️ The characteristic density of a member in kg/m³: the smaller of the entry `key` and the one of the strength class `class`; one of the two is needed.
fn density(c: &Case, key: &str, class: &str) -> Result<f64, Refusal> {
    match (c.opt(key), c.st(class)) {
        (Some(entered), None) => Ok(entered),
        (None, None) => Err(Refusal::missing_any(&[class, key])),
        _ => strength_row(c.s(class)?).map(|row| c.least(key, row.rho_k)).ok_or_else(|| Refusal::new("value.class-without-density", &[class], "No density is known for the entry under “{label}”{offers}", "Für die Angabe unter „{label}“ ist keine Rohdichte bekannt{offers}")),
    }
}

/// 🌀️ The yield moment of the fastener; screws read the root diameter, 1.1 of it is the effective diameter of a shank that is threaded across the joint (EN 1995-1-1 8.7.1 (3)).
fn case_yield_moment(c: &Case, kind: &str, d: f64) -> Result<f64, Refusal> {
    let root = if kind == "screw" { c.n("d_root")? } else { d };
    Ok(yield_moment(kind, c.n("f_u")?, d, root))
}

/// 🧭 What the embedment diagram of T-70 needs: the fastener, the member material and the load-to-grain angle; [`EmbedmentProbe::at`] gives f_h,k at another angle.
#[derive(Clone, Debug)]
pub struct EmbedmentProbe {
    pub kind: String,
    pub panel: String,
    pub wood: String,
    pub rho_k: f64,
    pub d: f64,
    pub t_panel: f64,
    pub alpha_deg: f64,
}

impl EmbedmentProbe {
    /// 🧭 f_h,α,k in N/mm² at the angle `alpha_deg` between load and grain (EN 1995-1-1 8.31); fasteners without an angle dependence return the same value.
    pub fn at(&self, alpha_deg: f64) -> f64 {
        embedment_fh(&self.kind, &self.panel, self.rho_k, self.d, alpha_deg, &self.wood, self.t_panel)
    }

    /// 🧭 True when the embedment strength depends on the angle to the grain.
    pub fn angle_dependent(&self) -> bool {
        (self.at(0.0) - self.at(90.0)).abs() > 1e-12
    }
}

/// 📐️ The load-to-grain angle under `key` and the kind of wood: required where the embedment strength of the fastener depends on them, otherwise without effect.
fn grain<'a>(c: &'a Case, key: &str, kind: &str, panel: &str, d: f64) -> Result<(f64, &'a str), Refusal> {
    let at = |alpha: f64| embedment_fh(kind, panel, 350.0, d, alpha, "softwood", 1.0);
    if (at(0.0) - at(90.0)).abs() > 1e-12 { Ok((c.n(key)?, c.choice("wood", &["softwood", "hardwood", "lvl"])?)) } else { Ok((c.opt(key).unwrap_or(0.0), "softwood")) }
}

/// 📏️ The panel thickness, required for the wood-based panels whose embedment strength depends on it.
fn panel_thickness(c: &Case, panel: &str) -> Result<f64, Refusal> {
    if matches!(panel, "osb" | "particleboard") { c.n("t_panel") } else { Ok(c.opt("t_panel").unwrap_or(0.0)) }
}

/// 🧭 The [`EmbedmentProbe`] of a T-70 case.
pub fn embedment_probe(c: &Case) -> Result<EmbedmentProbe, Refusal> {
    let (kind, panel, d) = (c.choice("kind", LATERAL_KINDS)?, c.choice("panel", PANELS)?, c.n("d")?);
    let (alpha_deg, wood) = grain(c, "alpha_deg", kind, panel, d)?;
    Ok(EmbedmentProbe { kind: kind.into(), panel: panel.into(), wood: wood.into(), rho_k: density(c, "rho_k1", "class")?, d, t_panel: panel_thickness(c, panel)?, alpha_deg })
}

fn t70(c: &Case) -> R {
    let probe = embedment_probe(c)?;
    let (kind, d, r1) = (probe.kind.as_str(), probe.d, probe.rho_k);
    let fh = probe.at(probe.alpha_deg);
    let my = case_yield_moment(c, kind, d)?;
    let mut out = Vec::new();
    if probe.panel == "plywood" && matches!(kind, "screw" | "bolt" | "dowel") {
        out.push(Outcome::info("plywood_bolt_unverified", "Plywood embedment of bolts and dowels: nail formula applied, unverified", "Lochleibung von Bolzen und Stabdübeln in Sperrholz: Nagelformel angesetzt, ungeprüft", QuantityKind::Dimensionless, 1.0, loc("f_h,k = 0.11 ρ_k d^-0.3 is the nail case; the bolt and dowel formula of EN 1995-1-1 8.5.1.3 (plywood) is not printed in the repo spec", "f_h,k = 0,11 ρ_k d^-0,3 ist der Nagelfall; die Formel für Bolzen und Stabdübel nach EN 1995-1-1 8.5.1.3 (Sperrholz) steht nicht in der Spezifikation dieses Programms")));
    }
    out.extend(vec![
        Outcome::info("f_h_k", "Embedment strength f_h,k", "Lochleibungsfestigkeit f_h,k", QuantityKind::Stress, fh * 1e6, said(|f| format!("f_h,k({}, ρ_k={}, d={}) = {} N/mm²", input_choice_label("kind", kind).en, f(r1), f(d), f(fh)), |f| format!("f_h,k({}; ρ_k={}; d={}) = {} N/mm²", input_choice_label("kind", kind).de, f(r1), f(d), f(fh)))),
        Outcome::info("m_y_rk", "Yield moment M_y,Rk", "Fließmoment M_y,Rk", QuantityKind::Moment, my / 1e3, both(|f| format!("M_y,Rk = {} N·mm", f(my)))),
    ]);
    Ok(out)
}

fn modes_of(c: &Case, config: &str) -> Result<Modes, Refusal> {
    let (kind, d) = (c.choice("kind", LATERAL_KINDS)?, c.n("d")?);
    let member = |panel: &str, rho: f64, angle: &str| {
        let (alpha, wood) = grain(c, angle, kind, panel, d)?;
        Ok::<f64, Refusal>(embedment_fh(kind, panel, rho, d, alpha, wood, panel_thickness(c, panel)?))
    };
    let timber_sides = config.starts_with("tt_");
    let fh1 = member(c.choice("panel", PANELS)?, density(c, "rho_k1", "class")?, "alpha1_deg")?;
    let fh2 = if timber_sides { member(c.choice("panel_2", PANELS)?, density(c, "rho_k2", "class_2")?, "alpha2_deg")? } else { fh1 };
    let my = case_yield_moment(c, kind, d)?;
    let share = rope_share(kind);
    let fax = if share > 0.0 { c.n("f_ax_rk")? } else { 0.0 };
    let (t1, t2) = (c.n("t1")?, if timber_sides { c.n("t2")? } else { 0.0 });
    Ok(match config {
        "tt_single" => modes_tt_single(t1, t2, d, fh1, fh2, my, fax, share),
        "tt_double" => modes_tt_double(t1, t2, d, fh1, fh2, my, fax, share),
        other => modes_steel_timber(other, t1, c.n("t_steel")?, d, fh1, my, fax, share),
    })
}

/// 🧩️ The arrangement of the steel plate of a T-73 case.
fn steel_config(c: &Case) -> Result<&str, Refusal> {
    c.choice("config", &["single", "double_center", "double_outer"])
}

/// ⏱️ k_mod of a timber connection member; γ_M of connections does not depend on the design situation here, so none is read.
fn timber_kmod(c: &Case, product: TimberProduct) -> Result<f64, Refusal> {
    entered_kmod(c, |duration, sc| c.worse_material("material", product_key(product), |material| k_mod_for(material, sc, duration), f64::min))
}

/// ⏱️ k_mod of a connection (EN 1995-1-1 2.3.2.1 (2)): √(k_mod,1 · k_mod,2) of two wood members, the one of the timber beside a steel plate. The table gives it for a member with a strength class; for a panel, whose grade the case does not know, it is entered.
fn connection_kmod(c: &Case, timber_sides: bool) -> Result<f64, Refusal> {
    let first = match c.st("class") {
        Some(_) if c.s("panel")? == "timber" => timber_kmod(c, Mat::graded(c)?.product)?,
        _ => c.n("kmod")?,
    };
    if !timber_sides {
        return Ok(first);
    }
    let second = match (c.s("panel_2")?, c.st("class_2"), c.opt("sc"), c.st("duration")) {
        ("timber", Some(class), Some(_), Some(duration)) => {
            let sc = c.n("sc")? as u8;
            let row = strength_row(class).ok_or_else(|| Refusal::not_offered("class_2", class))?;
            c.least("kmod_2", k_mod_for(product_key(row.product), sc, parse_load_duration(duration)?).ok_or_else(|| Refusal::new("value.k-mod-not-given", &["sc", "class_2"], "The standard gives no k_mod for the material of member 2 in the entered service class", "Für den Werkstoff von Bauteil 2 gibt die Norm in der angegebenen Nutzungsklasse kein k_mod an"))?)
        }
        _ => c.n("kmod_2")?,
    };
    Ok((first * second).sqrt())
}

/// 🔩 Every failure mode of a T-71, T-72 or T-73 case with its configuration (`tt_single`, `tt_double`, `single`, `double_center`, `double_outer`): the letter of EN 1995-1-1 Figures 8.2 and 8.3 and F_v,Rk per shear plane in N.
pub fn case_modes(entry_id: &str, c: &Case) -> Result<(String, Modes), Refusal> {
    let config = match entry_id {
        "T-71" => "tt_single".to_string(),
        "T-72" => "tt_double".to_string(),
        _ => steel_config(c)?.to_string(),
    };
    let modes = modes_of(c, &config)?;
    Ok((config, modes))
}

/// 🔤️ A failure mode as German text names it: the letter of the figure, or a value between the thin and the thick plate.
pub fn mode_de(mode: &str) -> &str {
    if mode == "interpolated" { "interpoliert" } else { mode }
}

/// 📌️ A nail that ends too early in the member at its point.
pub const SHORT_NAIL: (&str, &str) = (
    "the nail reaches less than 8 d (6 d with a profiled shank) into the member at its point, below the least penetration of EN 1995-1-1 8.3.1.2",
    "der Nagel reicht weniger als 8 d (mit profiliertem Schaft 6 d) in das Bauteil an seiner Spitze, unter der Mindesteindringtiefe nach EN 1995-1-1 8.3.1.2",
);

/// 📌️ Whether a nail of diameter `d` penetrates the member at its point by less than EN 1995-1-1 8.3.1.2 asks for.
pub fn short_nail(kind: &str, d: f64, penetration: f64) -> bool {
    match kind {
        "nail" | "nail_predrilled" | "nail_square" => penetration < 8.0 * d,
        "nail_other" => penetration < 6.0 * d,
        _ => false,
    }
}

fn johansen(c: &Case, config: &str) -> R {
    let modes = modes_of(c, config)?;
    let (mode, rk) = governing(&modes);
    let kmod = connection_kmod(c, config.starts_with("tt_"))?;
    let gm = gamma_m_for(c.annex, "connection", false).unwrap_or(f64::NAN);
    let planes = c.least("shear_planes", if config.contains("double") { 2.0 } else { 1.0 });
    let nef = c.n("n_ef")?;
    let rd = kmod * rk / gm;
    let total = rd * planes * nef;
    let listed = |name: fn(&str) -> &str, number: fn(f64) -> String| modes.iter().map(|m| format!("({})={}", name(m.0), number(m.1))).collect::<Vec<_>>().join(" ");
    let mut out = vec![
        Outcome::info("f_v_rk", "Characteristic load per fastener and shear plane F_v,Rk", "Charakteristische Tragfähigkeit je Verbindungsmittel und Scherfuge F_v,Rk", QuantityKind::Force, rk, said(|f| format!("modes {}; governing ({mode}) F_v,Rk = {} N", listed(|mode| mode, f), f(rk)), |f| format!("Versagensformen {}; maßgebend ({}) F_v,Rk = {} N", listed(mode_de, f), mode_de(mode), f(rk)))),
        Outcome::info("f_v_rd", "Design resistance F_v,Rd of the connection", "Bemessungswert F_v,Rd der Verbindung", QuantityKind::Force, total, both(|f| format!("F_v,Rd = k_mod F_v,Rk/γ_M · planes · n_ef = {} N", f(total)))),
    ];
    if let Some(fed) = c.opt("f_ed") {
        let (kind, d) = (c.s("kind")?, c.n("d")?);
        let short = match config {
            "tt_single" => short_nail(kind, d, c.n("t2")?),
            "tt_double" | "single" => short_nail(kind, d, c.n("t1")?),
            _ => false,
        };
        out.push(Outcome::force("lateral", "Lateral resistance", "Querkrafttragfähigkeit", fed, total, both(|f| format!("F_Ed = {} N ≤ F_v,Rd = {} N", f(fed), f(total)))).held(short, SHORT_NAIL));
    }
    Ok(out)
}

fn t71(c: &Case) -> R {
    johansen(c, "tt_single")
}

fn t72(c: &Case) -> R {
    johansen(c, "tt_double")
}

fn t73(c: &Case) -> R {
    johansen(c, steel_config(c)?)
}

/// 📏 Minimum spacings and distances in mm per Tables 8.2, 8.4, 8.5 and 8.6: `(name, value)` for a1, a2, a3t, a3c, a4t, a4c; every factor is a registry row `ndp.en1995.spacing.<fastener>.<factor>`.
pub fn spacing_table(kind: &str, d: f64, alpha_deg: f64, rho_k: f64) -> Vec<(&'static str, f64)> {
    let a = alpha_deg.to_radians();
    let (cos, ca, sa) = (a.cos(), a.cos().abs(), a.sin().abs());
    let row = |group: &str, key: &str| ndp_common(&format!("ndp.en1995.spacing.{group}.{key}"));
    let thin = || d < row("nail", "diameter-step");
    match kind {
        "nail" | "nail_square" | "nail_other" | "staple" | "screw" => {
            let (group, dense) = (if thin() { "nail-small" } else { "nail-large" }, rho_k > row("nail", "density-step"));
            let of = |key: &str| row(group, key) * d * if dense { row("nail", "density-factor") } else { 1.0 };
            vec![("a1", of("a1-base") + of("a1-angle") * ca), ("a2", of("a2")), ("a3t", of("a3t-base") + of("a3t-angle") * cos), ("a3c", of("a3c")), ("a4t", of("a4t-base") + of("a4t-angle") * sa), ("a4c", of("a4c"))]
        }
        "nail_predrilled" => {
            let of = |key: &str| row("nail-predrilled", key) * d;
            vec![("a1", of("a1-base") + of("a1-angle") * ca), ("a2", of("a2")), ("a3t", of("a3t-base") + of("a3t-angle") * cos), ("a3c", of("a3c")), ("a4t", of("a4t-base") + of(if thin() { "a4t-angle-small" } else { "a4t-angle-large" }) * sa), ("a4c", of("a4c"))]
        }
        "screw_axial" => ["a1", "a2", "a1cg", "a2cg", "a3cg", "a4cg"].map(|key| (key, row("screw-axial", key) * d)).to_vec(),
        _ => {
            let group = if kind == "bolt" { "bolt" } else { "dowel" };
            let of = |key: &str| row(group, key) * d;
            let away = (150.0..210.0).contains(&alpha_deg.rem_euclid(360.0));
            let a3c = if away { of("a3c-min") } else { (of("a3c-base") + of("a3c-angle") * sa).max(of("a3c-min")) };
            vec![("a1", of("a1-base") + of("a1-angle") * ca), ("a2", of("a2")), ("a3t", of("a3t").max(row(group, "a3t-min"))), ("a3c", a3c), ("a4t", (of("a4t-base") + of("a4t-angle") * sa).max(of("a4t-min"))), ("a4c", of("a4c"))]
        }
    }
}

/// 🪚️ A nail in dense timber without a predrilled hole.
pub const PREDRILL: (&str, &str) = (
    "timber above 500 kg/m³ is to be predrilled for nails, and Table 8.2 gives no spacings without (EN 1995-1-1 8.3.1.1 (2))",
    "Holz über 500 kg/m³ ist für Nägel vorzubohren, und Tabelle 8.2 nennt ohne Vorbohren keine Abstände (EN 1995-1-1 8.3.1.1 (2))",
);

/// 🪚️ Whether nails of `kind` need a predrilled hole in timber of the characteristic density `rho_k` in kg/m³.
pub fn needs_predrilling(kind: &str, rho_k: f64) -> bool {
    matches!(kind, "nail" | "nail_square" | "nail_other") && rho_k > 500.0
}

fn t74(c: &Case) -> R {
    let kind = c.choice("kind", FASTENER_KINDS)?;
    let d = c.n("d")?;
    let alpha = c.n("alpha_deg")?;
    let rho = if spacing_table(kind, d, alpha, 0.0) == spacing_table(kind, d, alpha, f64::INFINITY) { 0.0 } else { c.n("rho_k")? };
    let table = spacing_table(kind, d, alpha, rho);
    let mut out = Vec::new();
    for (name, req) in table {
        if let Some(prov) = c.opt(name) {
            let (en, de) = input_row("T-74", name).map_or((name, name), |row| (row.en, row.de));
            out.push(Outcome::length(name, en, de, req, prov, said(|f| format!("required {} mm ≤ provided {} mm ({}, α={}°)", f(req), f(prov), input_choice_label("kind", kind).en, f(alpha)), |f| format!("erforderlich {} mm ≤ vorhanden {} mm ({}, α={}°)", f(req), f(prov), input_choice_label("kind", kind).de, f(alpha)))).held(needs_predrilling(kind, rho), PREDRILL));
        }
    }
    if out.is_empty() {
        return Err(Refusal::missing_any(&["a1", "a2", "a3t", "a3c", "a4t", "a4c"]));
    }
    Ok(out)
}

/// 🔩️ Whether the effective number of fasteners in a row follows the rule of bolts: bolts, dowels and screws above 6 mm (EN 1995-1-1 8.7.1 (4)).
pub fn rows_like_bolts(kind: &str, d: f64) -> bool {
    matches!(kind, "bolt" | "dowel") || kind == "screw" && d > 6.0
}

/// 🧮 Effective number n_ef: nails n^k_ef with the k_ef of Table 8.1, the same with and without predrilling (8.3.1.1), bolts, dowels and screws above 6 mm min(n, n^0.9·(a1/13d)^0.25) interpolated for the angle between load and grain (8.5.1.1), axial screws n^0.9.
pub fn n_ef_value(kind: &str, n: f64, a1: f64, d: f64, alpha_deg: f64) -> f64 {
    match kind {
        "nail" | "nail_predrilled" | "nail_square" | "nail_other" | "staple" | "screw" if !rows_like_bolts(kind, d) => {
            let r = a1 / d;
            let kef = if r >= 14.0 { 1.0 } else if r >= 10.0 { 0.85 + 0.15 * (r - 10.0) / 4.0 } else if r >= 7.0 { 0.7 + 0.15 * (r - 7.0) / 3.0 } else if r >= 4.0 { 0.5 + 0.2 * (r - 4.0) / 3.0 } else { 0.5 };
            n.powf(kef)
        }
        "screw_axial" => n.powf(0.9),
        _ => {
            let par = n.min(n.powf(0.9) * (a1 / (13.0 * d)).powf(0.25));
            let t = alpha_deg.to_radians().sin().abs().min(1.0).asin().to_degrees() / 90.0;
            par + t * (n - par)
        }
    }
}

fn t75(c: &Case) -> R {
    let kind = c.choice("kind", FASTENER_KINDS)?;
    let (n, d, a1) = (c.n("n")?, c.n("d")?, c.n("a1")?);
    let alpha = if rows_like_bolts(kind, d) { c.n("alpha_deg")? } else { 0.0 };
    let predrilled = matches!(kind, "nail" | "nail_square" | "nail_other" | "staple" | "screw") && c.n("predrilled")? > 0.5;
    let nef = n_ef_value(kind, n, a1, d, alpha);
    let blank = !predrilled && a1 < 7.0 * d && matches!(kind, "nail" | "nail_square" | "nail_other") || kind == "screw" && d <= 6.0 && !predrilled && a1 < 7.0 * d;
    let gap = if blank { loc("; Table 8.1 has no value below 7 d without predrilling, that of predrilled nails is taken", "; Tabelle 8.1 nennt unter 7 d ohne Vorbohren keinen Wert, angesetzt ist der vorgebohrter Nägel") } else { loc("", "") };
    let mut out = vec![Outcome::info("n_ef", "Effective number n_ef per row", "Wirksame Anzahl n_ef je Reihe", QuantityKind::Dimensionless, nef, said(|f| format!("n_ef({}, n={}, {}) = {}{}", input_choice_label("kind", kind).en, f(n), if predrilled { "predrilled" } else { "not predrilled" }, f(nef), gap.en), |f| format!("n_ef({}; n={}; {}) = {}{}", input_choice_label("kind", kind).de, f(n), if predrilled { "vorgebohrt" } else { "nicht vorgebohrt" }, f(nef), gap.de)))];
    if let Some(fv) = c.opt("f_v_rk") {
        out.push(Outcome::info("f_v_ef_rk", "F_v,ef,Rk = n_ef·F_v,Rk", "F_v,ef,Rk = n_ef·F_v,Rk", QuantityKind::Force, nef * fv, both(|f| format!("{} N", f(nef * fv)))));
    }
    Ok(out)
}

/// 🪢 Rope-effect share for a table kind (see [`rope_share`]).
pub fn rope_share_of(kind: &str) -> f64 {
    rope_share(kind)
}

/// 🧮 Withdrawal resistance in N of a screw threaded over `l_ef` mm perpendicular to the grain.
pub fn screw_withdrawal_n(d: f64, l_ef: f64, rho_k: f64) -> f64 {
    screw_withdrawal(d, l_ef, rho_k, 90.0, 1.0)
}

/// 🧮 Screw axial resistance F_ax,α,Rk per EN 1995-1-1 8.38 with f_ax,k = 0.52·d^−0.5·l_ef^−0.1·ρ_a^0.8, k_d = min(d/8, 1) and the (ρ_k/ρ_a)^0.8 correction.
pub fn screw_withdrawal(d: f64, l_ef: f64, rho_k: f64, alpha_deg: f64, n_ef: f64) -> f64 {
    let rho_a: f64 = 350.0;
    let fax = 0.52 * d.powf(-0.5) * l_ef.powf(-0.1) * rho_a.powf(0.8);
    let a = alpha_deg.to_radians();
    n_ef * fax * d * l_ef * (d / 8.0).min(1.0) / (1.2 * a.cos().powi(2) + a.sin().powi(2)) * (rho_k / rho_a).powf(0.8)
}

/// 📌️ The share of the withdrawal strength of a nail that counts at the penetration `t_pen` (EN 1995-1-1 8.3.2 (7)): smooth nails need 12 d and hold nothing at 8 d, profiled ones need 8 d and hold nothing at 6 d.
pub fn withdrawal_share(kind: &str, d: f64, t_pen: f64) -> f64 {
    let share = if kind == "nail_other" { t_pen / (2.0 * d) - 3.0 } else { t_pen / (4.0 * d) - 2.0 };
    share.clamp(0.0, 1.0)
}

/// 🪛️ A screw outside the range of the withdrawal formula.
const SCREW_RANGE: (&str, &str) = (
    "the withdrawal formula of EN 1995-1-1 8.7.2 holds for diameters from 6 to 12 mm, at least 30° between screw and grain and a thread of at least 6 d in the member",
    "die Formel für das Herausziehen nach EN 1995-1-1 8.7.2 gilt für Durchmesser von 6 bis 12 mm, mindestens 30° zwischen Schraube und Faser und mindestens 6 d Gewinde im Bauteil",
);

fn t76(c: &Case) -> R {
    let kind = c.choice("kind", &["nail", "nail_predrilled", "nail_square", "nail_other", "screw", "screw_axial", "bolt"])?;
    let (d, rho) = (c.n("d")?, c.n("rho_k")?);
    let kmod = c.n("kmod")?;
    let gm = gamma_m_for(c.annex, "connection", false).unwrap_or(f64::NAN);
    let mut outside = false;
    let (name, rk, note) = match kind {
        "nail" | "nail_predrilled" | "nail_square" | "nail_other" => {
            let (fax, fhead) = (20e-6 * rho * rho, 70e-6 * rho * rho);
            let (tpen, dh, t) = (c.n("t_pen")?, c.n("d_head")?, c.n("t_head_side")?);
            let share = withdrawal_share(kind, d, tpen);
            let r = (share * fax * d * tpen).min(fax * d * t + fhead * dh * dh);
            ("nail", r, said(|f| format!("f_ax,k={} f_head,k={} → min({}·f_ax d t_pen, f_ax d t + f_head d_h²) = {} N, the first factor for t_pen = {} d (8.3.2 (7))", f(fax), f(fhead), f(share), f(r), f(tpen / d)), |f| format!("f_ax,k={} f_head,k={} → min({}·f_ax d t_pen; f_ax d t + f_head d_h²) = {} N, der erste Beiwert für t_pen = {} d (8.3.2 (7))", f(fax), f(fhead), f(share), f(r), f(tpen / d))))
        }
        "bolt" => {
            let (dw, fc90) = (c.n("d_washer")?, c.n("f_c_90_k")?);
            let r = (3.0 * fc90 * PI / 4.0 * (dw * dw - (d + 1.0).powi(2))).min(c.n("f_tens_k")?);
            ("bolt", r, said(|f| format!("min(3 f_c,90,k A_washer, f_tens) = {} N", f(r)), |f| format!("min(3 f_c,90,k A_Scheibe, f_tens) = {} N", f(r))))
        }
        _ => {
            let n_ef = c.n("n_ef")?;
            let (l_ef, alpha) = (c.n("l_ef")?, c.n("alpha_deg")?);
            outside = !(6.0..=12.0).contains(&d) || l_ef < 6.0 * d || alpha.to_radians().sin().abs() < 0.5 - 1e-9;
            let r_thread = screw_withdrawal(d, l_ef, rho, alpha, n_ef);
            let r_head = n_ef * c.n("f_head_k")? * c.n("d_head")?.powi(2) * (rho / 350.0).powf(0.8);
            let r = r_thread.min(r_head).min(c.n("f_tens_k")?);
            ("screw", r, said(|f| format!("withdrawal {} N, head pull-through {} N → {} N", f(r_thread), f(r_head), f(r)), |f| format!("Herausziehen {} N, Kopfdurchziehen {} N → {} N", f(r_thread), f(r_head), f(r))))
        }
    };
    let rd = kmod * rk / gm;
    let mut out = vec![Outcome::info("f_ax_rk", &format!("Axial resistance F_ax,Rk ({})", input_choice_label("kind", name).en), &format!("Axiale Tragfähigkeit F_ax,Rk ({})", input_choice_label("kind", name).de), QuantityKind::Force, rk, note)];
    if let Some(fed) = c.opt("f_ax_ed") {
        out.push(Outcome::force("axial", "Axial resistance", "Axiale Tragfähigkeit", fed, rd, both(|f| format!("F_ax,Ed = {} ≤ F_ax,Rd = {}", f(fed), f(rd)))).held(outside, SCREW_RANGE));
    }
    Ok(out)
}

fn t77(c: &Case) -> R {
    let (fa, fv) = (c.n("f_ax_ed")? / c.n("f_ax_rd")?, c.n("f_v_ed")? / c.n("f_v_rd")?);
    let (u, tag) = match c.choice("kind", FASTENER_KINDS)? {
        "screw" => (fa * fa + fv * fv, ("quadratic (8.28)", "quadratisch (8.28)")),
        _ => (fa + fv, ("linear (8.27)", "linear (8.27)")),
    };
    Ok(vec![Outcome::ratio("combined", "Combined lateral and axial loading", "Kombinierte Quer- und Axialbeanspruchung", u, 1.0, said(|f| format!("{}: F_ax/F_ax,Rd = {}, F_v/F_v,Rd = {} → {}", tag.0, f(fa), f(fv), f(u)), |f| format!("{}: F_ax/F_ax,Rd = {}; F_v/F_v,Rd = {} → {}", tag.1, f(fa), f(fv), f(u))))])
}

/// 🧮 Splitting capacity F_90,Rk = 14·b·w·√(h_e/(1 − h_e/h)) in N (EN 1995-1-1 8.4), w = 1 for non-plate fasteners.
pub fn splitting_f90_rk(b: f64, w: f64, he: f64, h: f64) -> f64 {
    14.0 * b * w * (he / (1.0 - he / h)).sqrt()
}

fn t78(c: &Case) -> R {
    let mut out = Vec::new();
    if let Some(fed) = c.opt("f_90_ed") {
        let kmod = timber_kmod(c, Mat::graded(c)?.product)?;
        let rk = splitting_f90_rk(c.n("b")?, c.n("w")?, c.n("he")?, c.n("h")?);
        let rd = kmod * rk / gamma_m_for(c.annex, "connection", false).unwrap_or(f64::NAN);
        out.push(Outcome::force("splitting", "Splitting F_90,Ed ≤ F_90,Rd (8.4)", "Aufspalten F_90,Ed ≤ F_90,Rd (8.4)", fed, rd, both(|f| format!("F_90,Rk = {} N", f(rk)))));
    }
    if let Some([at, av, fed]) = c.together(["a_net_t", "a_net_v", "f_ed"])? {
        let row = Mat::graded(c)?;
        let rk = (1.5 * at * row.f_t_0_k).max(0.7 * av * row.f_v_k);
        let rd = timber_kmod(c, row.product)? * rk / gamma_m_for(c.annex, "connection", false).unwrap_or(f64::NAN);
        out.push(Outcome::force("block_shear", "Block shear (A.1)", "Blockscherversagen (A.1)", fed, rd, said(|f| format!("F_bs,Rk = max(1.5 A_net,t f_t,0,k, 0.7 A_net,v f_v,k) = {} N", f(rk)), |f| format!("F_bs,Rk = max(1,5 A_net,t f_t,0,k; 0,7 A_net,v f_v,k) = {} N", f(rk)))));
    }
    if out.is_empty() {
        return Err(Refusal::new("input.missing-any", &["f_90_ed", "a_net_t", "a_net_v", "f_ed"], "Enter the force perpendicular to the grain for splitting, or both net areas and the design force for block shear", "Für das Aufspalten die Kraft quer zur Faser angeben oder für das Blockscherversagen beide Nettoflächen und die Bemessungskraft"));
    }
    Ok(out)
}

/// 🪛️ Several bolts in a steel plate without their spacings.
const BOLT_SPACING: (&str, &str) = (
    "the spacings p₁ and p₂ of the bolts are not entered, and an inner bolt carries less than one at the end where they are small (EN 1993-1-8 Table 3.4)",
    "die Abstände p₁ und p₂ der Schrauben sind nicht eingegeben, und eine innere Schraube trägt bei kleinen Abständen weniger als eine am Rand (EN 1993-1-8 Tabelle 3.4)",
);

fn t79(c: &Case) -> R {
    let (t, d0, fu) = (c.n("t_plate")?, c.n("d0")?, c.n("f_u_plate")?);
    let (e1, e2) = (c.n("e1")?, c.n("e2")?);
    let anet = c.n("a_net")?;
    let gamma_m2 = ndp_number("ndp.en1993.gamma-m2", c.annex);
    let nu = 0.9 * anet * fu / gamma_m2;
    let k1 = (2.8 * e2 / d0 - 1.7).min(2.5);
    let ab = (e1 / (3.0 * d0)).min(c.n("f_u_bolt")? / fu).min(1.0);
    let fb = k1 * ab * fu * c.n("d")? * t / gamma_m2;
    Ok(vec![
        Outcome::force("plate_net", "Steel plate net section", "Stahllasche Nettoquerschnitt", c.n("f_ed")?, nu, said(|f| format!("N_u,Rd = 0.9 A_net f_u/γ_M2 = {} N", f(nu)), |f| format!("N_u,Rd = 0,9 A_net f_u/γ_M2 = {} N", f(nu)))),
        Outcome::force("plate_bearing", "Steel plate bearing", "Stahllasche Lochleibung", c.n("f_ed")? / c.n("n_bolts")?, fb, both(|f| format!("F_b,Rd = k₁ α_b f_u d t/γ_M2 = {} N", f(fb)))).held(c.n("n_bolts")? > 1.0, BOLT_SPACING),
    ])
}

fn connector_k(c: &Case) -> Result<(f64, f64, f64, f64), Refusal> {
    Ok((c.n("k1")?, c.n("k2")?, c.n("k3")?, c.n("k4")?))
}

fn t80(c: &Case) -> R {
    let (dc, he) = (c.n("d_c")?, c.n("h_e")?);
    let rho = c.n("rho_k")?;
    let (a3t, ta1, ta2) = (c.n("a3t")?, c.n("t_a1")?, c.n("t_a2")?);
    let k1 = (ta1 / (3.0 * he)).min(ta2 / (5.0 * he)).min(1.0);
    let k2 = (a3t / (1.5 * dc)).min(1.0);
    let k3 = (rho / 350.0).min(1.75);
    let k4 = if c.choice("members", &["timber", "steel"])? == "steel" { 1.1 } else { 1.0 };
    let f0 = (k1 * k2 * k3 * k4 * 35.0 * dc.powf(1.5)).min(k1 * k3 * he * 31.5 * dc);
    let a = c.n("alpha_deg")?.to_radians();
    let k90 = 1.3 + 0.001 * dc;
    let fa = f0 / (k90 * a.sin().powi(2) + a.cos().powi(2));
    let kmod = c.n("kmod")?;
    let rd = kmod * fa / gamma_m_for(c.annex, "connection", false).unwrap_or(f64::NAN);
    let mut out = vec![Outcome::info("f_v_alpha_rk", "Connector resistance F_v,α,Rk", "Verbinderfestigkeit F_v,α,Rk", QuantityKind::Force, fa, both(|f| format!("k1={} k2={} k3={} k4={} F_v,0,Rk={} N", f(k1), f(k2), f(k3), f(k4), f(f0))))];
    if let Some(fed) = c.opt("f_ed") {
        out.push(Outcome::force("connector", "Split ring/shear plate resistance", "Tragfähigkeit Ring-/Scheibendübel", fed, rd, both(|f| format!("F_v,Rd = {} N", f(rd)))));
    }
    Ok(out)
}

fn t81(c: &Case) -> R {
    let dc = c.n("d_c")?;
    let (k1, k2, k3, kt) = connector_k(c)?;
    let f0 = 18.0 * k1 * k2 * k3 * kt * dc.powf(1.5);
    let rd = c.n("kmod")? * f0 / gamma_m_for(c.annex, "connection", false).unwrap_or(f64::NAN);
    let mut out = vec![Outcome::info("f_v_0_rk", "Toothed-plate resistance F_v,0,Rk", "Tragfähigkeit Einpressdübel F_v,0,Rk", QuantityKind::Force, f0, said(|f| format!("18 k1 k2 k3 k_t d_c^1.5 = {} N", f(f0)), |f| format!("18 k1 k2 k3 k_t d_c^1,5 = {} N", f(f0))))];
    if let Some(fed) = c.opt("f_ed") {
        out.push(Outcome::force("toothed_plate", "Toothed-plate connection", "Einpressdübelverbindung", fed, rd, both(|f| format!("F_v,Rd = {} N", f(rd)))));
    }
    Ok(out)
}

fn t82(c: &Case) -> R {
    let fa = c.n("f_a_k")? * c.n("a_ef")?;
    let kmod = c.n("kmod")?;
    let gm = gamma_m_for(c.annex, "punched-plate", false).unwrap_or(f64::NAN);
    let steel = c.n("f_t_k_plate")? * c.n("l_plate")?;
    let r = (kmod * fa / gm).min(steel / gm);
    Ok(vec![Outcome::force("nail_plate", "Punched metal plate anchorage and steel", "Nagelplatte Verankerung und Stahl", c.n("f_ed")?, r, said(|f| format!("anchorage {} N, plate {} N", f(kmod * fa / gm), f(steel / gm)), |f| format!("Verankerung {} N, Platte {} N", f(kmod * fa / gm), f(steel / gm))))])
}

/// 🧮 Slip modulus K_ser per fastener and shear plane in N/mm (EN 1995-1-1 Table 7.1), timber-to-timber with ρ_m = √(ρ_m1·ρ_m2); steel-to-timber doubles it.
pub fn kser_value(kind: &str, rho_m: f64, d: f64, steel_to_timber: bool) -> f64 {
    let base = match kind {
        "nail" | "nail_square" | "nail_other" => rho_m.powf(1.5) * d.powf(0.8) / 30.0,
        "staple" => rho_m.powf(1.5) * d.powf(0.8) / 80.0,
        "split_ring" | "shear_plate" => rho_m.powf(1.5) * d / 2.0,
        "toothed_plate" => 1.5 * rho_m.powf(1.5) * d / 4.0,
        _ => rho_m.powf(1.5) * d / 23.0,
    };
    if steel_to_timber { 2.0 * base } else { base }
}

/// 🔩 Fastener kinds of EN 1995-1-1 Table 7.1.
const STIFFNESS_KINDS: &[&str] = &["nail", "nail_predrilled", "nail_square", "nail_other", "staple", "screw", "bolt", "dowel", "split_ring", "shear_plate", "toothed_plate"];

fn t83(c: &Case) -> R {
    let rho = match (c.opt("rho_m1"), c.opt("rho_m2")) {
        (Some(a), Some(b)) => (a * b).sqrt(),
        (Some(a), None) => a,
        _ => return Err(Refusal::missing("rho_m1")),
    };
    let k = kser_value(c.choice("kind", STIFFNESS_KINDS)?, rho, c.n("d")?, c.o("steel_to_timber", 0.0) > 0.5);
    Ok(vec![
        Outcome::info("k_ser", "Slip modulus K_ser", "Verschiebungsmodul K_ser", QuantityKind::Dimensionless, k, both(|f| format!("K_ser = {} N/mm", f(k)))),
        Outcome::info("k_u", "Ultimate slip modulus K_u = 2/3 K_ser", "Verschiebungsmodul im GZT K_u = 2/3 K_ser", QuantityKind::Dimensionless, 2.0 / 3.0 * k, both(|f| format!("K_u = {} N/mm", f(2.0 / 3.0 * k)))),
    ])
}

/// 🗂 Catalogue rows of the connection group.
pub const ENTRIES: &[Entry] = &[
    Entry { id: "T-70", part: "EN 1995-1-1", clause: "8.5.1", en: "Embedment strength and yield moment", de: "Lochleibungsfestigkeit und Fließmoment", inputs: &["kind", "d", "rho_k1", "class", "f_u", "alpha_deg", "wood", "panel", "t_panel", "d_root"], eval: t70 },
    Entry { id: "T-71", part: "EN 1995-1-1", clause: "8.2.2", en: "Timber-to-timber single shear (EYM)", de: "Holz-Holz einschnittig (Johansen)", inputs: &["kind", "d", "t1", "t2", "class", "class_2", "f_u", "f_ax_rk", "sc", "duration", "f_ed", "alpha1_deg", "alpha2_deg", "panel", "panel_2", "t_panel", "wood", "rho_k1", "rho_k2", "d_root", "n_ef", "kmod", "kmod_2"], eval: t71 },
    Entry { id: "T-72", part: "EN 1995-1-1", clause: "8.2.2", en: "Timber-to-timber double shear (EYM)", de: "Holz-Holz zweischnittig (Johansen)", inputs: &["kind", "d", "t1", "t2", "class", "class_2", "f_u", "f_ax_rk", "sc", "duration", "f_ed", "alpha1_deg", "alpha2_deg", "panel", "panel_2", "t_panel", "wood", "rho_k1", "rho_k2", "d_root", "n_ef", "kmod", "kmod_2"], eval: t72 },
    Entry { id: "T-73", part: "EN 1995-1-1", clause: "8.2.3", en: "Steel-to-timber (EYM)", de: "Stahl-Holz (Johansen)", inputs: &["config", "kind", "d", "t1", "t_steel", "class", "f_u", "f_ax_rk", "sc", "duration", "f_ed", "alpha1_deg", "panel", "t_panel", "wood", "rho_k1", "d_root", "n_ef", "kmod"], eval: t73 },
    Entry { id: "T-74", part: "EN 1995-1-1", clause: "8.3", en: "Spacing, edge and end distances", de: "Abstände, Rand- und Hirnholzabstände", inputs: &["kind", "d", "alpha_deg", "rho_k", "a1", "a2", "a3t", "a3c", "a4t", "a4c"], eval: t74 },
    Entry { id: "T-75", part: "EN 1995-1-1", clause: "8.1.2", en: "Effective number of fasteners", de: "Wirksame Anzahl der Verbindungsmittel", inputs: &["kind", "n", "a1", "d", "alpha_deg", "predrilled", "f_v_rk"], eval: t75 },
    Entry { id: "T-76", part: "EN 1995-1-1", clause: "8.3.2", en: "Axial resistance of nails, screws, bolts", de: "Axiale Tragfähigkeit von Nägeln, Schrauben, Bolzen", inputs: &["kind", "d", "rho_k", "t_pen", "l_ef", "alpha_deg", "n_ef", "f_ax_ed", "kmod", "d_head", "t_head_side", "f_tens_k", "f_head_k", "d_washer", "f_c_90_k"], eval: t76 },
    Entry { id: "T-77", part: "EN 1995-1-1", clause: "8.7.3", en: "Combined lateral and axial loading", de: "Kombinierte Quer- und Axialbeanspruchung", inputs: &["kind", "f_ax_ed", "f_ax_rd", "f_v_ed", "f_v_rd"], eval: t77 },
    Entry { id: "T-78", part: "EN 1995-1-1", clause: "8.1.4", en: "Splitting and block shear", de: "Aufspalten und Blockscheren", inputs: &["class", "f_90_ed", "b", "h", "he", "w", "a_net_t", "a_net_v", "f_ed", "sc", "duration"], eval: t78 },
    Entry { id: "T-79", part: "EN 1995-1-1", clause: "8", en: "Steel details inside timber connections", de: "Stahlteile in Holzverbindungen", inputs: &["f_ed", "t_plate", "d0", "d", "e1", "e2", "a_net", "f_u_plate", "f_u_bolt", "n_bolts"], eval: t79 },
    Entry { id: "T-80", part: "EN 1995-1-1", clause: "8.9", en: "Split rings and shear plates", de: "Ring- und Scheibendübel", inputs: &["d_c", "h_e", "rho_k", "alpha_deg", "f_ed", "kmod", "a3t", "t_a1", "t_a2", "members"], eval: t80 },
    Entry { id: "T-81", part: "EN 1995-1-1", clause: "8.10", en: "Toothed-plate connectors", de: "Einpressdübel", inputs: &["d_c", "k1", "k2", "k3", "k4", "f_ed", "kmod"], eval: t81 },
    Entry { id: "T-82", part: "EN 1995-1-1", clause: "8.8", en: "Punched metal plate fasteners", de: "Nagelplatten", inputs: &["f_a_k", "a_ef", "f_t_k_plate", "l_plate", "f_ed", "kmod"], eval: t82 },
    Entry { id: "T-83", part: "EN 1995-1-1", clause: "7.1", en: "Connection stiffness K_ser and K_u", de: "Verbindungssteifigkeit K_ser und K_u", inputs: &["kind", "rho_m1", "rho_m2", "d", "steel_to_timber"], eval: t83 },
];
