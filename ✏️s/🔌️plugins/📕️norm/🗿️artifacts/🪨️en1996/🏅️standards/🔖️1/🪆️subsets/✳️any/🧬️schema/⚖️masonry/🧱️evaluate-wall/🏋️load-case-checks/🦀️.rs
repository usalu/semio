//! 🏋️ Load case checks: the per load case compression, shear, flexure and concentrated load checks of the wall evaluation. See [`super`].

use super::*;

/// 🔖️ Registry ids (`ndp.en1996.*`) the formulas of each check rest on, by data flow: tabulated cells are cited from the kernel read log ([`record_ndp_reads`] around the state computation), the strength factors from [`strength_ndps`].
const COMPRESSION: &[&str] = &["ndp.en1996.m06.creep", "ndp.en1996.m06.e", "ndp.en1996.m07.gamma", "ndp.en1996.m10.rho2", "ndp.en1996.m12.einit"];
const SLAB_NA: &[&str] = &["ndp.en1996.m13.phi1"];
const ECCENTRICITY: &[&str] = &["ndp.en1996.m12.einit", "ndp.en1996.m12.eccentricity-limit"];
const SHEAR: &[&str] = &["ndp.en1996.m03.friction", "ndp.en1996.m03.fvk0", "ndp.en1996.m07.gamma", "ndp.en1996.m20.stability"];
const FLEXURE: &[&str] = &["ndp.en1996.m04.fxk", "ndp.en1996.m07.gamma", "ndp.en1996.m30.sigma-d-ratio"];
const CONCENTRATED: &[&str] = &["ndp.en1996.m07.gamma", "ndp.en1996.m14.beta", "ndp.en1996.m14.spread-ratio"];
const BEARING_RATIO: &[&str] = &["ndp.en1996.m14.beta", "ndp.en1996.m14.spread-ratio"];

/// 🧱️ Registry ids behind the characteristic compressive strength f_k of the wall: the K, alpha, beta and shape factor cells read, the caps and the K row of the annex, and the shape factor table row.
pub(super) fn strength_ndps(annex: AnnexChoice, wall: &MasonryWall) -> Vec<&'static str> {
    let (_, mut ids) = semio_s_plugin_norm_compliance::record_ndp_reads(|| f_k_pa(annex, wall));
    ids.extend(fk_basis(annex, wall.unit_material, wall.unit_group, wall.mortar_type));
    ids.push("ndp.en1996.m01.delta");
    ids
}

/// 🔖️ Registry id of the shear-strength cap row of the annex.
fn shear_cap_ndp(annex: AnnexChoice) -> &'static str {
    match annex {
        AnnexChoice::En => "ndp.en1996.m03.fvk-cap-en",
        AnnexChoice::De => "ndp.en1996.m03.fvlt-de",
    }
}

/// ⚠️ Text naming the reduction of K for a joint parallel to the face and the stand-in for the strength tables of the German annex.
fn strength_note(annex: AnnexChoice, wall: &MasonryWall, short: bool, german: bool) -> String {
    let joint = match (longitudinal_joint_factor(wall.mortar_type, has_longitudinal_joint(wall)) < 1.0, german) {
        (false, _) => "",
        (true, false) => " The units are narrower than the wall, so K counts with 0.8 for the joint parallel to the face (EN 1996-1-1 3.6.1.2).",
        (true, true) => " Die Steine sind schmaler als die Wand, daher zählt K für die Fuge parallel zur Wandfläche mit 0,8 (EN 1996-1-1 3.6.1.2).",
    };
    let table = match (annex, german) {
        (AnnexChoice::De, false) => " f_k is the smaller of K·f_b^α·f_m^β and the lowest value the tables NA.4 to NA.11 give for this material, group and mortar; {zeta} (DIN EN 1996-1-1/NA).",
        (AnnexChoice::De, true) => " f_k ist der kleinere Wert aus K·f_b^α·f_m^β und dem niedrigsten Wert der Tabellen NA.4 bis NA.11 für Material, Gruppe und Mörtel; {zeta} (DIN EN 1996-1-1/NA).",
        _ => "",
    };
    let zeta = match (short, german) {
        (false, false) => "f_d contains ζ = 0.85, because the combination holds long-term loads",
        (false, true) => "f_d enthält ζ = 0,85, weil die Kombination Dauerlasten enthält",
        (true, false) => "ζ = 1.0, because the accidental or seismic combination is short",
        (true, true) => "ζ = 1,0, weil die außergewöhnliche oder seismische Kombination kurz wirkt",
    };
    format!("{joint}{}", table.replace("{zeta}", zeta))
}

/// 🏋️ Where the vertical force is denser than its average over the wall: on the strip beside the openings and below a concentrated load at mid-height; empty when it is even.
fn density_note(wall: &MasonryWall, c: &Compression, german: bool) -> String {
    let mut out = String::new();
    let (strip, load) = loaded_strip_m(wall);
    let number = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{value:.2}"));
    if !wall.openings.is_empty() && load > strip {
        out += &if german { format!(" Der Wandstreifen von {} m neben den Öffnungen trägt die Last von {} m (Annahme, keine Normregel).", number(strip), number(load)) } else { format!(" The wall strip of {strip:.2} m beside the openings carries the load of {load:.2} m (assumption, no clause).") };
    }
    if c.mid.peak > 1.0 + 1e-9 {
        out += &if german { format!(" Unter der Einzellast ist die Kraft in Wandmitte {}-mal so dicht wie im Mittel der Wand (EN 1996-1-1 6.1.3).", number(c.mid.peak)) } else { format!(" Below the concentrated load the force at mid-height is {:.2} times as dense as the average of the wall (EN 1996-1-1 6.1.3).", c.mid.peak) };
    }
    out
}

/// 📝️ Text naming the vertical variable load that is 0 beside the other one: the entry can be right, so the status stays.
fn lone_vertical_note(lc: &WallLoadCase, german: bool) -> String {
    match (lc.q_k_imposed_pa == 0.0, lc.q_k_snow_pa == 0.0) {
        (true, false) => none_note("qKImposedPa", german),
        (false, true) => none_note("qKSnowPa", german),
        _ => String::new(),
    }
}

/// 📝️ Text naming an earth force of 0 beside a wind load or beside an earth force in another load case of the wall.
fn earth_note(wall: &MasonryWall, lc: &WallLoadCase, german: bool) -> String {
    let beside = wind_pressure_pa(lc) != 0.0 || wall.load_cases.iter().any(|other| other.h_k_earth_n != 0.0);
    if lc.h_k_earth_n == 0.0 && beside { none_note("hKEarthN", german) } else { String::new() }
}

fn none_note(field: &str, german: bool) -> String {
    let (en, de) = field_label("WallLoadCase", field);
    if german { format!(" {de} = 0 neben anderen Werten; 0 gilt als keine Einwirkung.") } else { format!(" {en} = 0 beside other values; 0 is taken as no action.") }
}

fn dimensionless(v: f64) -> Quantity {
    Quantity::new(QuantityKind::Dimensionless, v)
}

/// 🏋 Checks every load case of the wall: compression, shear, lateral flexure and concentrated load.
pub(super) fn check_load_cases(annex: AnnexChoice, masonry_class: MasonryClass, default_situation: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, wall: &MasonryWall, out: &mut Vec<CheckResult>) {
    for lc in &wall.load_cases {
        let params = AnnexParams::for_load_case(annex, masonry_class, default_situation, lc);
        let (gamma_m, gamma_ndp) = (params.gamma_m(), params.gamma_m_ndp());
        check_wall_compression(annex, gamma_m, gamma_ndp, default_situation, reliability_class, wall, lc, out);
        check_wall_planned_eccentricity(annex, wall, lc, out);
        check_wall_shear(annex, gamma_m, gamma_ndp, default_situation, reliability_class, wall, lc, out);
        check_wall_flexure(annex, gamma_m, gamma_ndp, default_situation, reliability_class, wall, lc, out);
        check_wall_concentrated_load(annex, gamma_m, gamma_ndp, default_situation, reliability_class, wall, lc, out);
    }
}

/// 🧱️ Mid-height state of the combination that governs there: demand and resistance [N], Φ_m, the eccentricities [m] and the combination labels.
struct Middle {
    n_ed: f64,
    n_rd: f64,
    phi: f64,
    peak: f64,
    e_mk: f64,
    e_k: f64,
    combo_en: String,
    combo_de: String,
}

/// 🧱️ Compression state of the wall under one load case: demands, resistances and eccentricities per station.
struct Compression {
    ge: DesignEffects,
    station: (&'static str, &'static str),
    n_ed: f64,
    n_rd: f64,
    phi: f64,
    phi2: f64,
    mid: Middle,
    e_top: f64,
    e_theta: f64,
    e_bot: f64,
    e_hm: f64,
    e_mk: f64,
    e_k: f64,
    e_slab: f64,
    sections: [(f64, f64); 3],
    capacity: f64,
}

impl Compression {
    fn utilization(&self) -> f64 {
        self.n_ed / self.n_rd.max(1e-9)
    }
    fn utilization_mid(&self) -> f64 {
        self.mid.n_ed / self.mid.n_rd.max(1e-9)
    }
}

fn compression(annex: AnnexChoice, gamma_m: f64, default_situation: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, wall: &MasonryWall, lc: &WallLoadCase) -> Compression {
    let f_d = f_d_pa(annex, wall, gamma_m, exceptional_situation(lc, default_situation));
    let a = bearing_area_m2(annex, wall);
    let effects = design_effects(annex, wall, lc, default_situation, reliability_class);
    let ge = governing_compression(annex, wall, lc, &effects).clone();
    let CompressionStations { phi: [phi_top, _, phi_bot], phi2, e_top, e_bottom: e_bot, e_theta, e_hm, e_mk, e_k, e_slab, .. } = compression_stations(annex, wall, lc, &ge);
    let against = |n: f64, phi: f64| if n < 0.0 { (-n, 0.0) } else { (n, phi) };
    let middle = governing_middle(annex, wall, lc, &effects);
    let at_middle = compression_stations(annex, wall, lc, middle);
    let (n_mid, phi_middle) = against(if middle.n_mid < 0.0 { middle.n_mid } else { middle.n_peak }, at_middle.phi[1]);
    let sections = [against(ge.n_bot, phi_bot), (n_mid, phi_middle), against(ge.n_top, phi_top)];
    let stations = [(("top", "Kopf"), sections[2].0, sections[2].1), (("mid", "Mitte"), sections[1].0, sections[1].1), (("bottom", "Fuß"), sections[0].0, sections[0].1)];
    let (station, n_ed, phi) = stations.iter().copied().max_by(|a, b| (a.1 / a.2.max(1e-9)).total_cmp(&(b.1 / b.2.max(1e-9)))).unwrap_or(stations[0]);
    let mid = Middle { n_ed: n_mid, n_rd: phi_middle * f_d * a, phi: at_middle.phi[1], peak: n_mid / middle.n_mid.abs().max(1.0), e_mk: at_middle.e_mk, e_k: at_middle.e_k, combo_en: middle.combo_en.clone(), combo_de: middle.combo_de.clone() };
    Compression { n_rd: phi * f_d * a, sections, capacity: f_d * a, ge, station, n_ed, phi, phi2, mid, e_top, e_theta, e_bot, e_hm, e_mk, e_k, e_slab }
}

/// 🧱️ Checks the compression, the eccentricities and the slenderness of the wall under one load case.
fn check_wall_compression(annex: AnnexChoice, gamma_m: f64, gamma_ndp: &'static str, default_situation: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, wall: &MasonryWall, lc: &WallLoadCase, out: &mut Vec<CheckResult>) {
    let t = wall.thickness_m;
    let path_t = wall_path(wall, "thicknessM");
    let path_fb = wall_path(wall, "fBPa");
    let path_bearing = wall_path(wall, "slabBearingDepthM");
    let path_density = wall_path(wall, "densityKgM3");
    let path_phi_inf = wall_path(wall, "phiInfinity");
    let path_span = load_case_path(wall, lc, "slabSpanM");
    let (c, reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| compression(annex, gamma_m, default_situation, reliability_class, wall, lc));
    let basis: Vec<&'static str> = [reads, strength_ndps(annex, wall), COMPRESSION.to_vec(), if annex == AnnexChoice::De { SLAB_NA.to_vec() } else { Vec::new() }, vec![gamma_ndp]].concat();
    let passes = |modify: &dyn Fn(&mut MasonryWall, &mut WallLoadCase, f64), x: f64, mid: bool| {
        let (mut w, mut l) = (wall.clone(), lc.clone());
        modify(&mut w, &mut l, x);
        let s = compression(annex, gamma_m, default_situation, reliability_class, &w, &l);
        (if mid { s.utilization_mid() } else { s.utilization() }) <= 1.0
    };
    let remedies = |mid: bool| -> Vec<Remedy> {
        let mut r = Vec::new();
        if let Some(x) = solve_threshold(t, 3.0, 1e-3, |x| passes(&|w, _, v| w.thickness_m = v, x, mid)) {
            r.push(Remedy::at_least(wall_subject(wall, &path_t), Quantity::length_m(t), Quantity::length_m(x), loc("Increase thickness.", "Dicke erhöhen.")));
        } else if let Some(x) = solve_threshold(t, 3.0, 1e-3, |x| passes(&|w, _, v| { w.thickness_m = v; w.slab_bearing_depth_m = w.slab_bearing_depth_m.max(v) }, x, mid)) {
            r.push(Remedy::advisory(wall_subject(wall, &path_t), loc(&format!("Increase the thickness to {:.3} m together with the slab bearing depth to the same value (a thicker wall under a fixed bearing raises the slab eccentricity).", x), &format!("Dicke zusammen mit der Deckenauflagertiefe auf {} m erhöhen (eine dickere Wand unter festem Auflager erhöht die Deckenexzentrizität).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", x))))));
        }
        if !mid {
            if let Some(x) = solve_threshold(wall.f_b_pa, 1000e6, 1e5, |x| passes(&|w, _, v| w.f_b_pa = v, x, false)) {
                r.push(Remedy::at_least(wall_subject(wall, &path_fb), Quantity::new(QuantityKind::Stress, wall.f_b_pa), Quantity::new(QuantityKind::Stress, x), loc("Increase f_b.", "f_b erhöhen.")));
            }
            if let Some(x) = solve_threshold(wall.slab_bearing_depth_m, t, 1e-3, |x| passes(&|w, _, v| w.slab_bearing_depth_m = v, x, false)) {
                r.push(Remedy::at_least(wall_subject(wall, &path_bearing), Quantity::length_m(wall.slab_bearing_depth_m), Quantity::length_m(x), loc("Increase slab bearing depth to reduce eccentricity.", "Deckenauflager vertiefen, Exzentrizität reduzieren.")));
            }
            if let Some(x) = solve_threshold(lc.slab_span_m, 0.0, 1e-2, |x| passes(&|_, l, v| l.slab_span_m = v, x, false)) {
                r.push(Remedy::at_most(wall_subject(wall, &path_span), Quantity::length_m(lc.slab_span_m), Quantity::length_m(x), loc("Reduce slab span to raise Φ₂ / cut e_θ (NA 6.1.2.2).", "Deckenspannweite reduzieren (Φ₂/e_θ, NA 6.1.2.2).")));
            }
            if let Some(x) = solve_threshold(wall.density_kg_m3, 0.0, 1.0, |x| passes(&|w, _, v| w.density_kg_m3 = v, x, false)) {
                r.push(Remedy::at_most(wall_subject(wall, &path_density), Quantity::new(QuantityKind::Mass, wall.density_kg_m3), Quantity::new(QuantityKind::Mass, x), loc("Reduce masonry density (self-weight in N_Ed).", "Rohdichte senken (Eigengewicht in N_Ed).")));
            }
        }
        if let Some(x) = solve_threshold(wall.phi_infinity, 0.0, 1e-2, |x| passes(&|w, _, v| w.phi_infinity = v, x, mid)) {
            r.push(Remedy::at_most(wall_subject(wall, &path_phi_inf), dimensionless(wall.phi_infinity), dimensionless(x), loc("Reduce φ∞ to cut creep eccentricity e_k.", "φ∞ senken, Kriechexzentrizität e_k reduzieren.")));
        }
        r
    };
    let numbers = format!(
        "Φ={:.3} (Φ₂={:.3}); e_top={:.4}; e_θ={:.4} (ℓ_f={:.2} m); e_bot={:.4}; e_hm={:.4}; e_mk={:.4} m (e_k={:.4}, φ∞={:.2}); N_Ed={:.0} N; N_Rd={:.0} N; e_bearing={:.4} m",
        c.phi, c.phi2, c.e_top, c.e_theta, lc.slab_span_m, c.e_bot, c.e_hm, c.e_mk, c.e_k, governing_phi_infinity(wall), c.n_ed, c.n_rd, c.e_slab
    );
    let text = |station: &str, ge: &str, numbers: &str| format!("{ge}; {station}; {numbers}.");
    let mut b = CheckResult::assess(
        format!("en1996.6.1.2.compression.{}.{}", wall.id, lc.id),
        "EN 1996-1-1",
        clause("EN 1996-1-1", "§6.1.2", "6.1.2"),
        wall_subject(wall, &path_t),
        loc("Compression N_Ed ≤ Φ·Φ₂·f_d·A", "Druck N_Ed ≤ Φ·Φ₂·f_d·A"),
    )
    .utilization(Quantity::new(QuantityKind::Force, c.n_ed), Quantity::new(QuantityKind::Force, c.n_rd.max(1e-9)))
    .annex(annex)
    .explanation(loc(&format!("{}{}{}{}", text(c.station.0, &c.ge.combo_en, &numbers), strength_note(annex, wall, exceptional_situation(lc, default_situation), false), density_note(wall, &c, false), lone_vertical_note(lc, false)), &format!("{}{}{}{}", text(c.station.1, &c.ge.combo_de, &semio_s_plugin_norm_compliance::german_number(&numbers)), strength_note(annex, wall, exceptional_situation(lc, default_situation), true), density_note(wall, &c, true), lone_vertical_note(lc, true))));
    if c.ge.n_top < 0.0 {
        b = b.remedy(Remedy::advisory(wall_subject(wall, &path_t), loc("The wall head lifts off: anchor it into the wall below or balance the lifting force with permanent load.", "Der Wandkopf hebt ab: in der Wand darunter verankern oder die abhebende Kraft durch ständige Last überdrücken.")));
    }
    if c.utilization() > 1.0 {
        for r in remedies(false) {
            b = b.remedy(r);
        }
    }
    let sections = c.sections.iter().zip([0.0, 0.5, 1.0]).map(|(&(n, phi), s)| {
        Station::ratio_of(&[s], Quantity::new(QuantityKind::Force, n), Quantity::new(QuantityKind::Force, (phi * c.capacity).max(1e-9))).with(dimensionless(phi))
    });
    out.push(b.field("wall-phi", sections.collect()).ndps(&basis).build());

    let mut bm = CheckResult::assess(
        format!("en1996.6.1.2.compression.mid.{}.{}", wall.id, lc.id),
        "EN 1996-1-1",
        clause("EN 1996-1-1", "§6.1.2", "6.1.2"),
        wall_subject(wall, &path_phi_inf),
        loc("Mid-height compression N_Ed ≤ Φ_m·f_d·A", "Druck Wandmitte N_Ed ≤ Φ_m·f_d·A"),
    )
    .utilization(Quantity::new(QuantityKind::Force, c.mid.n_ed), Quantity::new(QuantityKind::Force, c.mid.n_rd.max(1e-9)))
    .annex(annex)
    .explanation(loc(
        &format!("{}; mid; Φ_m={:.3}; e_mk={:.4} m; e_k={:.4} m (φ∞={:.2}); N_Ed={:.0} N; N_Rd={:.0} N.{}{}", c.mid.combo_en, c.mid.phi, c.mid.e_mk, c.mid.e_k, governing_phi_infinity(wall), c.mid.n_ed, c.mid.n_rd, density_note(wall, &c, false), lone_vertical_note(lc, false)),
        &format!("{}; Mitte; Φ_m={}; e_mk={} m; e_k={} m (φ∞={}); N_Ed={:.0} N; N_Rd={:.0} N.{}{}", c.mid.combo_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", c.mid.phi)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", c.mid.e_mk)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", c.mid.e_k)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", governing_phi_infinity(wall))), c.mid.n_ed, c.mid.n_rd, density_note(wall, &c, true), lone_vertical_note(lc, true)),
    ));
    if c.utilization_mid() > 1.0 {
        for r in remedies(true) {
            bm = bm.remedy(r);
        }
    }
    out.push(bm.ndps(&basis).build());

    let (limit_ratio, _) = semio_s_plugin_norm_compliance::record_ndp_reads(|| semio_s_plugin_norm_compliance::ndp_common("ndp.en1996.m12.eccentricity-limit"));
    let e_lim = limit_ratio * t;
    let e_decl = wall.eccentricity_bottom_m.abs().max(wall.eccentricity_top_m.abs());
    let mut be = CheckResult::assess(
        format!("en1996.6.1.2.eccentricity.{}.{}", wall.id, lc.id),
        "EN 1996-1-1",
        clause("EN 1996-1-1", "§6.1.2.2", "6.1.2.2"),
        wall_subject(wall, &wall_path(wall, "eccentricityBottomM")),
        loc(&format!("Declared eccentricity e ≤ {limit_ratio} t"), &format!("Angegebene Exzentrizität e ≤ {} t", semio_s_plugin_norm_compliance::german_number(limit_ratio))),
    )
    .utilization(Quantity::length_m(e_decl), Quantity::length_m(e_lim.max(1e-9)))
    .annex(annex)
    .explanation(loc(
        &format!("e_top,decl={:.4} m; e_bot={:.4} m; limit {limit_ratio}t={e_lim:.4} m.", wall.eccentricity_top_m.abs(), wall.eccentricity_bottom_m.abs()),
        &format!("e_oben,ang={} m; e_unten={} m; Grenze {}t={} m.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", wall.eccentricity_top_m.abs())), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", wall.eccentricity_bottom_m.abs())), semio_s_plugin_norm_compliance::german_number(limit_ratio), semio_s_plugin_norm_compliance::german_number(format_args!("{e_lim:.4}"))),
    ));
    if e_decl > e_lim {
        let (bottom, top) = (wall.eccentricity_bottom_m.abs(), wall.eccentricity_top_m.abs());
        let over: Vec<_> = [("eccentricityTopM", top, "Reduce top eccentricity.", "Exzentrizität oben reduzieren."), ("eccentricityBottomM", bottom, "Reduce bottom eccentricity.", "Exzentrizität unten reduzieren.")].into_iter().filter(|(_, e, _, _)| *e > e_lim).collect();
        let joint: Vec<String> = if over.len() > 1 { over.iter().map(|(field, ..)| wall_path(wall, field)).collect() } else { Vec::new() };
        for (field, e, en, de) in over {
            let mut remedy = Remedy::at_most(wall_subject(wall, &wall_path(wall, field)), Quantity::length_m(e), Quantity::length_m(e_lim), loc(en, de));
            remedy.options = joint.clone();
            be = be.remedy(remedy);
        }
    }
    out.push(be.ndps(ECCENTRICITY).build());
}

/// 📍️ The section of the wall a shear check looks at.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ShearSection {
    Head,
    Middle,
    Foot,
}

/// 🪵️ Shear state: governing combination and section, vertical force, demand and the masonry and friction resistances [N].
struct Shear {
    ge: DesignEffects,
    at: ShearSection,
    n: f64,
    v_ed: f64,
    v_masonry: f64,
    v_slide: f64,
    f_vk: f64,
}

impl Shear {
    fn v_rd(&self) -> f64 {
        self.v_masonry.min(self.v_slide)
    }
}

/// 📏️ Thickness [m] of a section that stays compressed under the eccentricity of its vertical force, 1.5 (1 − 2 e/t) t ≤ t (DIN EN 1996-1-1/NA:2019-12, NA.25), at least a thousandth of the wall.
fn compressed_thickness_m(annex: AnnexChoice, wall: &MasonryWall, lc: &WallLoadCase, ge: &DesignEffects, at: ShearSection) -> f64 {
    let stations = compression_stations(annex, wall, lc, ge);
    let e = match at {
        ShearSection::Head => stations.e_top,
        ShearSection::Middle => 0.5 * (stations.e_top + stations.e_bottom) + stations.e_hm,
        ShearSection::Foot => stations.e_bottom,
    };
    (1.5 * (1.0 - 2.0 * e / wall.thickness_m)).clamp(1e-3, 1.0) * wall.thickness_m
}

/// 🪵️ The section and combination with the largest shear utilisation: the head with the reactions of wind and a third of the earth force, mid-height with the twelfth of the earth force a strip pinned at both ends has there, and the foot with all of both; the in-plane shear acts in each, its overturning grows from the head.
fn shear(annex: AnnexChoice, gamma_m: f64, default_situation: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, wall: &MasonryWall, lc: &WallLoadCase) -> Shear {
    let anchored = wall.ties.iter().any(|tie| tie.kind == TieKind::Anchor && tie.capacity_n > 0.0);
    let shortest = wall_strips_m(wall).into_iter().map(|(strip, _)| strip).fold(wall.length_m, f64::min);
    let section = |ge: DesignEffects, at: ShearSection, n: f64, v_ed: f64, l_c: f64| {
        let across = v_ed > wall.in_plane_shear_n.abs();
        let t_c = if annex == AnnexChoice::De && across { compressed_thickness_m(annex, wall, lc, &ge, at) } else { wall.thickness_m };
        let f_vk = f_vk_pa(annex, wall, n.max(0.0) / (l_c * t_c).max(1e-9));
        Shear { at, n, v_ed, v_masonry: f_vk / gamma_m * l_c * t_c / shear_spread_factor(annex, across, wall.height_m, shortest), v_slide: (wall.mu * n / gamma_m).max(1e-9), f_vk, ge }
    };
    design_effects(annex, wall, lc, default_situation, reliability_class)
        .into_iter()
        .flat_map(|ge| {
            let in_plane = wall.in_plane_shear_n.abs();
            let (head, middle, foot) = (in_plane + if anchored { ge.earth_n / 3.0 } else { ge.v_head }, in_plane + ge.earth_n / 12.0, in_plane + ge.v);
            let compressed = |v: f64, arm: f64, n: f64| compressed_length_m(wall, (v * arm + wall.in_plane_moment_nm.abs()) / n.max(1.0));
            [
                section(ge.clone(), ShearSection::Head, ge.n_top, head, effective_length_m(wall)),
                section(ge.clone(), ShearSection::Middle, ge.n_mid, middle, compressed(middle, 0.5 * wall.height_m, ge.n_mid)),
                section(ge.clone(), ShearSection::Foot, ge.n_bot, foot, compressed(foot, wall.height_m, ge.n_bot)),
            ]
        })
        .max_by(|a, b| (a.v_ed / a.v_rd()).total_cmp(&(b.v_ed / b.v_rd())))
        .expect("a load case has at least one combination")
}

/// ↔️ Checks the planned eccentricity of a load-bearing wall in the characteristic combinations against a third of the thickness (DIN EN 1996-1-1/NA:2019-12, NCI 7.2 (NA.7)): declared entry and floor bearing at the head, the declared entry at the foot, their mean with wind and earth pressure at mid-height. The rotation of the floor is left out, because (NA.8) lets it count as this third. The base text has no such rule.
fn check_wall_planned_eccentricity(annex: AnnexChoice, wall: &MasonryWall, lc: &WallLoadCase, out: &mut Vec<CheckResult>) {
    if annex != AnnexChoice::De || matches!(wall.wall_type, WallType::NonLoadBearing) {
        return;
    }
    let (t, limit) = (wall.thickness_m, wall.thickness_m / 3.0);
    let head = governing_eccentricity_m(wall.eccentricity_top_m, eccentricity_from_slab_bearing_m(wall));
    let foot = wall.eccentricity_bottom_m.abs();
    let middle = characteristic_effects(annex, wall, lc).iter().filter(|e| e.n_mid > 0.0).map(|e| 0.5 * (head + foot) + compression_stations(annex, wall, lc, e).e_hm).fold(0.0, f64::max);
    let ((at_en, at_de), e) = [(("wall head", "Wandkopf"), head), (("mid-height", "Wandmitte"), middle), (("wall foot", "Wandfuß"), foot)].into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).expect("three sections");
    let number = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{value:.4}"));
    let mut b = CheckResult::assess(format!("en1996.7.2.eccentricity.{}.{}", wall.id, lc.id), "DIN EN 1996-1-1/NA", clause("DIN EN 1996-1-1/NA", "§7.2", "7.2"), wall_subject(wall, &wall_path(wall, "slabBearingDepthM")), loc("Planned eccentricity e ≤ t/3 in the characteristic combination", "Planmäßige Ausmitte e ≤ t/3 in der charakteristischen Kombination"))
        .utilization(Quantity::length_m(e), Quantity::length_m(limit))
        .annex(annex)
        .explanation(loc(
            &format!("Governing section: {at_en}. e at the head {head:.4} m (floor bearing {:.3} m on {t:.3} m and the declared entry), at mid-height {middle:.4} m, at the foot {foot:.4} m; t/3={limit:.4} m.", wall.slab_bearing_depth_m),
            &format!("Maßgebender Schnitt: {at_de}. e am Kopf {} m (Deckenauflager {} m auf {} m und die Angabe), in Wandmitte {} m, am Fuß {} m; t/3={} m.", number(head), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", wall.slab_bearing_depth_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{t:.3}")), number(middle), number(foot), number(limit)),
        ));
    if e > limit {
        b = b.remedy(Remedy::advisory(wall_subject(wall, &wall_path(wall, "slabBearingDepthM")), loc("Let the floor bear deeper on the wall, reduce the declared eccentricity or centre the load.", "Die Decke tiefer auflagern, die angegebene Ausmitte verringern oder die Last zentrieren.")));
    }
    out.push(b.ndps(ECCENTRICITY).build());
}

/// 🪵️ Checks the shear resistance of the wall under one load case.
fn check_wall_shear(annex: AnnexChoice, gamma_m: f64, gamma_ndp: &'static str, default_situation: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, wall: &MasonryWall, lc: &WallLoadCase, out: &mut Vec<CheckResult>) {
    let t = wall.thickness_m;
    let path_t = wall_path(wall, "thicknessM");
    let path_mu = wall_path(wall, "mu");
    let (s, reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| shear(annex, gamma_m, default_situation, reliability_class, wall, lc));
    let (at_en, at_de) = match s.at {
        ShearSection::Head => ("wall head", "Wandkopf"),
        ShearSection::Middle => ("mid-height", "Wandmitte"),
        ShearSection::Foot => ("wall foot", "Wandfuß"),
    };
    let spread = if annex == AnnexChoice::De { "/c" } else { "" };
    let numbers = format!("V_Ed={:.0} N; N_Ed={:.0} N; V_Rd,masonry=f_vd·t·l_c{spread}={:.0} N; V_Rd,slide=μ·N/γ_M={:.0} N (μ={:.2}); f_vk={:.3} MPa", s.v_ed, s.n, s.v_masonry, s.v_slide, wall.mu, s.f_vk / 1e6);
    let mut b = CheckResult::assess(
        format!("en1996.6.2.shear.{}.{}", wall.id, lc.id),
        "EN 1996-1-1",
        clause("EN 1996-1-1", "§6.2", "6.2"),
        wall_subject(wall, &path_t),
        loc("Shear / sliding V_Ed ≤ V_Rd", "Schub / Gleiten V_Ed ≤ V_Rd"),
    )
    .utilization(Quantity::new(QuantityKind::Force, s.v_ed), Quantity::new(QuantityKind::Force, s.v_rd().max(1e-9)))
    .annex(annex)
    .explanation(loc(&format!("{}; {at_en}; {numbers}. Head joints are taken as filled; unfilled ones halve f_vk0 (EN 1996-1-1 3.6.2).{}", s.ge.combo_en, earth_note(wall, lc, false)), &format!("{}; {at_de}; {}. Die Stoßfugen gelten als vermörtelt; unvermörtelte halbieren f_vk0 (EN 1996-1-1 3.6.2).{}", s.ge.combo_de, semio_s_plugin_norm_compliance::german_number(&numbers), earth_note(wall, lc, true))));
    if s.v_ed > s.v_rd() {
        if s.at == ShearSection::Head {
            b = b.remedy(Remedy::advisory(wall_subject(wall, &wall_path(wall, "ties")), loc("Friction under the floor does not hold the wall head: anchor it to the floor and enter the anchors as ties of kind Anchor; their check then carries the wind.", "Die Reibung unter der Decke hält den Wandkopf nicht: An der Decke verankern und die Anker als Anker der Art Wand-Decken-Anker eingeben; ihr Nachweis trägt dann den Wind.")));
        }
        let ok = |w: &MasonryWall| {
            let n = shear(annex, gamma_m, default_situation, reliability_class, w, lc);
            n.v_ed <= n.v_rd()
        };
        if let Some(x) = solve_threshold(t, 3.0, 1e-3, |x| ok(&MasonryWall { thickness_m: x, ..wall.clone() })) {
            b = b.remedy(Remedy::at_least(wall_subject(wall, &path_t), Quantity::length_m(t), Quantity::length_m(x), loc("Increase thickness for shear/sliding.", "Dicke für Schub/Gleiten erhöhen.")));
        }
        if let Some(x) = solve_threshold(wall.mu, 1.0, 1e-2, |x| ok(&MasonryWall { mu: x, ..wall.clone() })) {
            b = b.remedy(Remedy::at_least(wall_subject(wall, &path_mu), dimensionless(wall.mu), dimensionless(x), loc("Increase friction coefficient μ.", "Reibungsbeiwert μ erhöhen.")));
        }
    }
    out.push(b.ndps(SHEAR).ndps(&reads).ndps(&["ndp.en1996.m01.delta", shear_cap_ndp(annex), gamma_ndp]).build());
}

/// 🔩️ Lateral flexure state of the wall: demand and resistance moments [N·m].
pub(super) struct Flexure {
    ge: DesignEffects,
    w_ed: f64,
    pub(super) m_ed: f64,
    m_masonry: f64,
    m_uncracked: f64,
    m_cracked: Option<f64>,
    m_steel: f64,
    sigma_d: f64,
    depth: Option<f64>,
}

impl Flexure {
    /// 🪢️ The larger of the uncracked masonry and the cracked reinforced section: masonry in tension and yielding steel do not act together.
    pub(super) fn m_rd(&self) -> f64 {
        self.m_masonry.max(self.m_steel)
    }
}

/// 🌬️ Lateral flexure of the wall with the effective depth its standing bars state.
pub(super) fn flexure(annex: AnnexChoice, gamma_m: f64, default_situation: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, wall: &MasonryWall, lc: &WallLoadCase) -> Flexure {
    flexure_at(annex, gamma_m, default_situation, reliability_class, wall, lc, effective_depth_m(wall))
}

/// 🌬️ Which strip beside the openings the moment stands for and that its load width is an assumption; empty for a wall without openings.
fn strip_note(wall: &MasonryWall, german: bool) -> String {
    let (strip, load) = loaded_strip_m(wall);
    if wall.openings.is_empty() || load <= strip {
        String::new()
    } else if german {
        let number = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{value:.2}"));
        format!(" Maßgebend ist der Wandstreifen von {} m neben den Öffnungen: Er trägt die Horizontallast von {} m, seine Breite und die Hälfte jeder angrenzenden Öffnung, am Wandende die ganze (Annahme, keine Normregel).", number(strip), number(load))
    } else {
        format!(" The wall strip of {strip:.2} m beside the openings governs: it carries the lateral load of {load:.2} m, its own width and half of each adjacent opening, all of it at the wall end (assumption, no clause).")
    }
}

/// 🏞️ That tension in the masonry does not carry earth pressure; empty where tension counts.
fn cracked_note(annex: AnnexChoice, wall: &MasonryWall, f: &Flexure, german: bool) -> String {
    let annex_rule = !bed_joint_tension_counts(annex, wall);
    match f.m_cracked {
        Some(m) if annex_rule && german => return format!(" In tragenden Wänden zählt kein Zug im Mauerwerk (DIN EN 1996-1-1/NA, 3.6.4): Statt (f_xd1+σ_d)·Z gilt N·((t − N/(f_d·ℓ))/2 − e)={m:.0} N·m mit den übrigen Ausmitten e."),
        Some(m) if annex_rule => return format!(" In load-bearing walls no tension in the masonry counts (DIN EN 1996-1-1/NA, 3.6.4): N·((t − N/(f_d·ℓ))/2 − e)={m:.0} N·m with the other eccentricities e replaces (f_xd1+σ_d)·Z."),
        _ => {}
    }
    match f.m_cracked {
        None => String::new(),
        Some(m) if german => format!(" Erddruck wirkt ständig, daher zählt kein Zug im Mauerwerk: Statt (f_xd1+σ_d)·Z gilt N·((t − N/(f_d·ℓ))/2 − e)={m:.0} N·m mit den übrigen Ausmitten e (EN 1996-1-1 6.3.4)."),
        Some(m) => format!(" Earth pressure acts permanently, so no tension in the masonry counts: N·((t − N/(f_d·ℓ))/2 − e)={m:.0} N·m with the other eccentricities e replaces (f_xd1+σ_d)·Z (EN 1996-1-1 6.3.4)."),
    }
}

/// 📏️ Lateral flexure of the wall for a given effective depth; without one the vertical reinforcement does not count.
fn flexure_at(annex: AnnexChoice, gamma_m: f64, default_situation: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, wall: &MasonryWall, lc: &WallLoadCase, depth: Option<f64>) -> Flexure {
    let l_ef = effective_length_m(wall);
    let m_earth = gamma_q(annex, reliability_class, exceptional_situation(lc, default_situation)) * earth_moment_nm(lc.h_k_earth_n, wall.height_m);
    let f_d = f_d_pa(annex, wall, gamma_m, exceptional_situation(lc, default_situation));
    let f_xd1 = f_xk_pa(annex, 1, wall) / gamma_m;
    let m_steel = depth.map_or(0.0, |d| reinforced_moment_nm(l_ef, d, wall.as_vertical_m2, wall.f_yd_pa, f_d));
    design_effects(annex, wall, lc, default_situation, reliability_class)
        .into_iter()
        .map(|ge| {
            let sigma_d = (ge.n_mid / area_m2(wall).max(1e-9)).min(0.2 * f_d).max(0.0);
            let m_cracked = (!tension_counts(annex, wall, m_earth)).then(|| {
                let stations = compression_stations(annex, wall, lc, &ge);
                (cracked_moment_nm(ge.n_mid, l_ef, wall.thickness_m, f_d) - ge.n_mid.max(0.0) * (stations.e_mk - stations.e_hm).max(0.0)).max(0.0)
            });
            let m_uncracked = (f_xd1 + sigma_d) * section_modulus_m3(wall);
            Flexure { w_ed: ge.w_pa, m_ed: lateral_moment_nm(wall, ge.w_pa, m_earth), m_masonry: m_cracked.unwrap_or(m_uncracked), m_uncracked, m_cracked, m_steel, sigma_d, depth, ge }
        })
        .max_by(|a, b| (a.m_ed / a.m_rd().max(1e-9)).total_cmp(&(b.m_ed / b.m_rd().max(1e-9))))
        .expect("a load case has at least one combination")
}

/// 🔩️ Checks the lateral flexure of the wall under one load case.
fn check_wall_flexure(annex: AnnexChoice, gamma_m: f64, gamma_ndp: &'static str, default_situation: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, wall: &MasonryWall, lc: &WallLoadCase, out: &mut Vec<CheckResult>) {
    let t = wall.thickness_m;
    let path_t = wall_path(wall, "thicknessM");
    let path_as_v = wall_path(wall, "asVerticalM2");
    let path_fyd = wall_path(wall, "fYdPa");
    let steel = wall.as_vertical_m2 > 0.0 && wall.f_yd_pa > 0.0;
    let bounded = steel && effective_depth_m(wall).is_none();
    let ((plain, most), reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        let stated = flexure(annex, gamma_m, default_situation, reliability_class, wall, lc);
        let most = (bounded && stated.m_ed > stated.m_rd()).then(|| flexure_at(annex, gamma_m, default_situation, reliability_class, wall, lc, Some(t - wall.cover_m)));
        (stated, most)
    });
    if let Some(most) = most.as_ref().filter(|most| most.m_ed <= most.m_rd()) {
        out.push(
            CheckResult::assess(format!("en1996.6.3.flexure.{}.{}", wall.id, lc.id), "EN 1996-1-1", clause("EN 1996-1-1", "§6.3", "6.3"), wall_subject(wall, &path_t), loc("Lateral flexure M_Ed ≤ M_Rd", "Plattenbiegung M_Ed ≤ M_Rd"))
                .evidence_only(CheckStatus::UnverifiedBasis)
                .annex(annex)
                .explanation(loc(
                    &format!("The masonry alone carries {:.0} of {:.0} N·m, so the wall needs its vertical reinforcement. Its effective depth d = t − c − Ø/2 is open, because no bar of kind Anchorage states a diameter; even without the diameter M_Rd is at most {:.0} N·m.", plain.m_masonry, plain.m_ed, most.m_rd()),
                    &format!("Das Mauerwerk allein trägt {:.0} von {:.0} N·m, die Wand braucht also ihre Vertikalbewehrung. Deren statische Nutzhöhe d = t − c − Ø/2 ist offen, weil kein Stab der Art Verankerungsstab einen Durchmesser angibt; auch ohne den Durchmesser beträgt M_Rd höchstens {:.0} N·m.", plain.m_masonry, plain.m_ed, most.m_rd()),
                ))
                .remedy(Remedy::advisory(wall_subject(wall, &wall_path(wall, "bars")), loc("Enter the vertical bars as bars of kind Anchorage with their diameter.", "Die vertikalen Stäbe als Stäbe der Art Verankerungsstab mit ihrem Durchmesser eingeben.")))
                .build(),
        );
        return;
    }
    let f = most.unwrap_or(plain);
    if f.m_ed <= 0.0 {
        out.push(
            CheckResult::assess(
                format!("en1996.6.3.flexure.{}.{}", wall.id, lc.id),
                "EN 1996-1-1",
                clause("EN 1996-1-1", "§6.3", "6.3"),
                wall_subject(wall, &load_case_path(wall, lc, "qPWindPa")),
                loc("Lateral flexure", "Biegung aus der Ebene"),
            )
            .not_applicable(loc("No wind/earth lateral action.", "Keine Wind-/Erddruck-Einwirkung."))
            .annex(annex)
            .build(),
        );
        return;
    }
    let depth = |none: &str, exact: &str, most: &str, number: fn(std::fmt::Arguments<'_>) -> String| match f.depth {
        _ if !steel => "–".to_owned(),
        None => none.to_owned(),
        Some(d) if bounded => format!("d ≤ t − c = {} m, {most}", number(format_args!("{d:.3}"))),
        Some(d) => format!("d = t − c − Ø/2 = {} m, {exact}", number(format_args!("{d:.3}"))),
    };
    let text = |combo: &str, larger: &str, steel: &str, number: fn(std::fmt::Arguments<'_>) -> String| {
        format!(
            "{combo}; w_Ed={:.0} Pa; M_Ed={:.0} N·m; M_Rd={:.0} N·m, {larger} (f_xd1+σ_d)·Z={:.0} N·m (σ_d={:.0} Pa), M_Rd,s={:.0} N·m (As,v={} m², f_yd={:.0} Pa, {steel}).",
            f.w_ed, f.m_ed, f.m_rd(), f.m_uncracked, f.sigma_d, f.m_steel, number(format_args!("{:.6}", wall.as_vertical_m2)), wall.f_yd_pa
        )
    };
    let text_en = text(&f.ge.combo_en, "the larger of", &depth("no bar diameter, steel not counted", "masonry in tension not counted", "the diameter is not entered", std::fmt::format), std::fmt::format);
    let text_de = text(&f.ge.combo_de, "der größere Wert aus", &depth("kein Stabdurchmesser, Stahl nicht angesetzt", "Zug im Mauerwerk nicht angesetzt", "der Durchmesser fehlt", |number| semio_s_plugin_norm_compliance::german_number(number)), |number| semio_s_plugin_norm_compliance::german_number(number));
    let mut b = CheckResult::assess(
        format!("en1996.6.3.flexure.{}.{}", wall.id, lc.id),
        "EN 1996-1-1",
        clause("EN 1996-1-1", "§6.3", "6.3"),
        wall_subject(wall, &path_t),
        loc("Lateral flexure M_Ed ≤ M_Rd", "Plattenbiegung M_Ed ≤ M_Rd"),
    )
    .utilization(Quantity::new(QuantityKind::Moment, f.m_ed), Quantity::new(QuantityKind::Moment, f.m_rd().max(1e-9)))
    .annex(annex)
    .explanation(loc(&format!("{text_en}{}{}{}", cracked_note(annex, wall, &f, false), strip_note(wall, false), earth_note(wall, lc, false)), &format!("{text_de}{}{}{}", cracked_note(annex, wall, &f, true), strip_note(wall, true), earth_note(wall, lc, true))));
    if wall.as_vertical_m2 > 0.0 && wall.f_yd_pa <= 0.0 {
        b = b.status(CheckStatus::Fail).remedy(Remedy::at_least(
            wall_subject(wall, &path_fyd),
            Quantity::new(QuantityKind::Stress, wall.f_yd_pa),
            Quantity::new(QuantityKind::Stress, f_yd_b500_pa(annex)),
            loc("Declare f_yd = f_yk/γ_S for the bed-joint reinforcement.", "f_yd = f_yk/γ_S für die Lagerfugenbewehrung angeben."),
        ));
    } else if f.m_ed > f.m_rd() {
        let ok = |w: &MasonryWall| {
            let n = flexure(annex, gamma_m, default_situation, reliability_class, w, lc);
            n.m_ed <= n.m_rd()
        };
        if let Some(x) = solve_threshold(t, 3.0, 1e-3, |x| ok(&MasonryWall { thickness_m: x, ..wall.clone() })) {
            b = b.remedy(Remedy::at_least(wall_subject(wall, &path_t), Quantity::length_m(t), Quantity::length_m(x), loc("Increase thickness for lateral flexure.", "Dicke für Plattenbiegung erhöhen.")));
        }
        if steel && !bounded {
            let most = 0.04 * area_m2(wall);
            if let Some(x) = (most > wall.as_vertical_m2).then(|| solve_threshold(wall.as_vertical_m2, most, 1e-6, |x| ok(&MasonryWall { as_vertical_m2: x, ..wall.clone() }))).flatten() {
                b = b.remedy(Remedy::at_least(wall_subject(wall, &path_as_v), Quantity::new(QuantityKind::Area, wall.as_vertical_m2), Quantity::new(QuantityKind::Area, x), loc("Add vertical reinforcement As,v for the vertical span.", "Vertikalbewehrung As,v für die vertikale Spannrichtung ergänzen.")));
            }
        } else {
            let f_yd = if wall.f_yd_pa > 0.0 { wall.f_yd_pa } else { f_yd_b500_pa(annex) };
            let least = f.m_ed / (f_yd * 0.95 * (t - wall.cover_m).max(1e-3));
            b = b.remedy(Remedy::advisory(
                wall_subject(wall, &path_as_v),
                loc(
                    &format!("Add vertical reinforcement of more than {least:.6} m² with f_yd = {f_yd:.0} Pa and enter its bars of kind Anchorage with their diameter."),
                    &format!("Vertikalbewehrung von mehr als {} m² mit f_yd = {f_yd:.0} Pa ergänzen und ihre Stäbe der Art Verankerungsstab mit Durchmesser eingeben.", semio_s_plugin_norm_compliance::german_number(format_args!("{least:.6}"))),
                ),
            ));
        }
    }
    let m_rd = f.m_rd().max(1e-9);
    let profile = (0..=10).map(|i| {
        let z = f64::from(i) / 10.0;
        let m = f.m_ed * 4.0 * z * (1.0 - z);
        Station::ratio_of(&[z], Quantity::new(QuantityKind::Moment, m), Quantity::new(QuantityKind::Moment, m_rd))
    });
    let reinforced: &[&str] = if f.m_steel <= 0.0 {
        &[]
    } else if bounded || f.m_steel <= f.m_masonry {
        &["ndp.en1996.m40.flexure"]
    } else {
        &["ndp.en1996.m40.flexure", "ndp.en1996.m40.tension-side"]
    };
    out.push(b.field("wall-lateral", profile.collect()).ndps(FLEXURE).ndps(&reads).ndps(&strength_ndps(annex, wall)).ndp(gamma_ndp).ndps(reinforced).build());
}

/// ⚙️ Concentrated load state: factor β, bearing and effective areas, demand and resistance [N].
struct Concentrated {
    beta: f64,
    f_ed: f64,
    n_rdc: f64,
    ab: f64,
    a_ef: f64,
    a1: f64,
}

/// ⚙️ Concentrated load state under the design factor of its action; the wall has no resistance against a lifting force.
fn concentrated(gamma_m: f64, annex: AnnexChoice, short: bool, factor: f64, wall: &MasonryWall, c: &ConcentratedLoad) -> Concentrated {
    let ab = bearing_contact_m2(wall, c);
    let (a_ef, a1) = (effective_bearing_length_m(wall, c) * wall.thickness_m, end_distance_m(wall, c));
    let beta = concentrated_beta(wall.unit_group, a1, wall.height_m, ab, a_ef);
    Concentrated { beta, f_ed: factor * c.force_n.abs(), n_rdc: if c.force_n < 0.0 { 0.0 } else { beta * f_d_pa(annex, wall, gamma_m, short) * ab }, ab, a_ef, a1 }
}

/// ⚙️ Checks the concentrated loads on the wall under one load case.
fn check_wall_concentrated_load(annex: AnnexChoice, gamma_m: f64, gamma_ndp: &'static str, default_situation: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, wall: &MasonryWall, lc: &WallLoadCase, out: &mut Vec<CheckResult>) {
    let t = wall.thickness_m;
    let path_t = wall_path(wall, "thicknessM");
    let short = exceptional_situation(lc, default_situation);
    let ge = governing_compression(annex, wall, lc, &design_effects(annex, wall, lc, default_situation, reliability_class)).clone();
    for c in &lc.concentrated {
        let ((k, factor), reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
            let factor = concentrated_factor(annex, reliability_class, default_situation, lc, c.action);
            (concentrated(gamma_m, annex, short, factor, wall, c), factor)
        });
        let basis: Vec<&'static str> = [reads, strength_ndps(annex, wall), CONCENTRATED.to_vec(), vec![gamma_ndp]].concat();
        let path_area = concentrated_path(wall, lc, &c.id, "bearingAreaM2");
        let path_len = concentrated_path(wall, lc, &c.id, "bearingLengthM");
        let (contact_en, contact_de) = if k.ab < c.bearing_area_m2 {
            (
                format!(" The entered area of {:.4} m² is larger than the bearing length times the wall thickness; only {:.4} m² count.", c.bearing_area_m2, k.ab),
                format!(" Die eingegebene Fläche von {} m² ist größer als Auflagerlänge mal Wanddicke; nur {} m² zählen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", c.bearing_area_m2)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", k.ab))),
            )
        } else {
            Default::default()
        };
        let numbers = format!("β={:.3} (a1={:.2} m); A_b={:.4} m²; A_ef={:.4} m²; F_Ed={factor:.3}·F_k={:.0} N; N_Rdc={:.0} N", k.beta, k.a1, k.ab, k.a_ef, k.f_ed, k.n_rdc);
        let mut b = CheckResult::assess(
            format!("en1996.6.1.3.concentrated.{}.{}.{}", wall.id, lc.id, c.id),
            "EN 1996-1-1",
            clause("EN 1996-1-1", "§6.1.3", "6.1.3"),
            wall_subject(wall, &path_len),
            loc("Concentrated load bearing", "Teilflächenpressung"),
        )
        .utilization(Quantity::new(QuantityKind::Force, k.f_ed), Quantity::new(QuantityKind::Force, k.n_rdc.max(1e-9)))
        .annex(annex)
        .explanation(loc(&format!("{}; {numbers}.{contact_en}", ge.combo_en), &format!("{}; {}.{contact_de}", ge.combo_de, semio_s_plugin_norm_compliance::german_number(&numbers))));
        if c.force_n < 0.0 {
            b = b.remedy(Remedy::advisory(wall_subject(wall, &concentrated_path(wall, lc, &c.id, "forceN")), loc("The load lifts off its bearing: anchor it into the wall below or balance it with permanent load.", "Die Last hebt vom Auflager ab: in der Wand darunter verankern oder durch ständige Last überdrücken.")));
        } else if k.f_ed > k.n_rdc {
            let mut remedied = false;
            let ok_area = |x: f64| {
                let n = concentrated(gamma_m, annex, short, factor, wall, &ConcentratedLoad { bearing_area_m2: x, ..c.clone() });
                n.f_ed <= n.n_rdc
            };
            if let Some(x) = solve_threshold(c.bearing_area_m2, area_m2(wall), 1e-4, ok_area) {
                remedied = true;
                b = b.remedy(Remedy::at_least(wall_subject(wall, &path_area), Quantity::new(QuantityKind::Area, c.bearing_area_m2), Quantity::new(QuantityKind::Area, x), loc("Increase bearing area for concentrated load.", "Auflagerfläche für Einzellast erhöhen.")));
            }
            let ok_t = |x: f64| {
                let n = concentrated(gamma_m, annex, short, factor, &MasonryWall { thickness_m: x, ..wall.clone() }, c);
                n.f_ed <= n.n_rdc
            };
            if let Some(x) = solve_threshold(t, 3.0, 1e-3, ok_t) {
                remedied = true;
                b = b.remedy(Remedy::at_least(wall_subject(wall, &path_t), Quantity::length_m(t), Quantity::length_m(x), loc("Increase wall thickness for concentrated bearing.", "Wanddicke für Teilflächenpressung erhöhen.")));
            }
            if !remedied {
                let ok_len = |x: f64| {
                    let n = concentrated(gamma_m, annex, short, factor, wall, &ConcentratedLoad { bearing_length_m: x, ..c.clone() });
                    n.f_ed <= n.n_rdc
                };
                let whole_width = |x: f64| {
                    let n = concentrated(gamma_m, annex, short, factor, wall, &ConcentratedLoad { bearing_length_m: x, bearing_area_m2: x * t, ..c.clone() });
                    n.f_ed <= n.n_rdc
                };
                if let Some(x) = solve_threshold(c.bearing_length_m, wall.length_m, 1e-3, whole_width) {
                    b = b.remedy(Remedy::advisory(
                        wall_subject(wall, &path_len),
                        loc(&format!("Let the load bear on {x:.3} m of the wall over its whole thickness, {:.4} m² in all, or use stronger units.", x * t), &format!("Die Last auf {} m Wandlänge über die ganze Wanddicke auflagern, zusammen {} m², oder festere Steine wählen.", semio_s_plugin_norm_compliance::german_number(format_args!("{x:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", x * t)))),
                    ));
                }
                if let Some(x) = solve_threshold(c.bearing_length_m, wall.length_m, 1e-3, ok_len) {
                    b = b.remedy(Remedy::at_least(wall_subject(wall, &path_len), Quantity::length_m(c.bearing_length_m), Quantity::length_m(x), loc("Increase bearing length (spreading length).", "Auflagerlänge erhöhen (Lastausbreitung).")));
                }
                let bearable = floor_to(c.force_n * k.n_rdc / k.f_ed, 1.0);
                if bearable > 0.0 {
                    b = b.remedy(Remedy::at_most(wall_subject(wall, &concentrated_path(wall, lc, &c.id, "forceN")), Quantity::new(QuantityKind::Force, c.force_n), Quantity::new(QuantityKind::Force, bearable), loc("Reduce the load on this bearing, for example by sharing it between several bearings.", "Die Last auf diesem Auflager verringern, zum Beispiel auf mehrere Auflager verteilen.")));
                }
            }
        }
        out.push(b.ndps(&basis).build());

        let (ratio, ratio_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| normative_limit(&["concentrated", "area-ratio"]));
        let mut ba = CheckResult::assess(
            format!("en1996.6.1.3.area.{}.{}.{}", wall.id, lc.id, c.id),
            "EN 1996-1-1",
            clause("EN 1996-1-1", "§6.1.3", "6.1.3"),
            wall_subject(wall, &path_area),
            loc(&format!("Bearing area A_b ≤ {ratio} A_ef"), &format!("Auflagerfläche A_b ≤ {} A_ef", ratio.to_string().replace('.', ","))),
        )
        .utilization(Quantity::new(QuantityKind::Area, c.bearing_area_m2), Quantity::new(QuantityKind::Area, (ratio * k.a_ef).max(1e-9)))
        .annex(annex)
        .status(CheckStatus::Pass)
        .warn_above(1.0)
        .explanation(loc(&format!("A_b={:.4} m²; A_ef={:.4} m²; above {ratio} A_ef the enhancement β is dropped (β = 1, EN 1996-1-1 6.1.3): advisory, the resistance N_Edc ≤ N_Rdc is verified by the concentrated-load check, so this check warns and never fails.", c.bearing_area_m2, k.a_ef), &format!("A_b={} m²; A_ef={} m²; über {} A_ef entfällt die Erhöhung β (β = 1, EN 1996-1-1 6.1.3): hinweisend, der Nachweis N_Edc ≤ N_Rdc erfolgt in der Einzellastprüfung, daher nur Warnung, nie Nichtbestanden.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", c.bearing_area_m2)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", k.a_ef)), ratio.to_string().replace('.', ","))));
        if c.bearing_area_m2 > ratio * k.a_ef {
            ba = ba.remedy(Remedy::at_most(wall_subject(wall, &path_area), Quantity::new(QuantityKind::Area, c.bearing_area_m2), Quantity::new(QuantityKind::Area, floor_to(ratio * k.a_ef, 1e-5)), loc(&format!("Reduce the bearing area to {:.0} % of the effective area.", ratio * 100.0), &format!("Auflagerfläche auf {:.0} % der wirksamen Fläche verringern.", ratio * 100.0))));
            let ok_len = |x: f64| {
                let n = concentrated(gamma_m, annex, short, factor, wall, &ConcentratedLoad { bearing_length_m: x, ..c.clone() });
                c.bearing_area_m2 <= ratio * n.a_ef
            };
            if let Some(x) = solve_threshold(c.bearing_length_m, wall.length_m, 1e-3, ok_len) {
                ba = ba.remedy(Remedy::at_least(wall_subject(wall, &path_len), Quantity::length_m(c.bearing_length_m), Quantity::length_m(x), loc("Increase bearing length to widen the effective area.", "Auflagerlänge erhöhen, wirksame Fläche vergrößern.")));
            }
        }
        out.push(ba.ndps(BEARING_RATIO).ndps(&ratio_reads).build());
    }
}
