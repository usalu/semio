//! 🔥️ Fire, durability and reinforcement phases: the fire, bed joint, reinforced masonry and basement checks of the wall evaluation. See [`super`].

use super::*;

/// 🔖️ Registry ids (`ndp.en1996.*`) the formulas of each check rest on, by data flow; tabulated cells are cited from the kernel read log and the strength factors from `strength_ndps`.
const FIRE_TABLE: &[&str] = &["ndp.en1996.m90.fire"];
const FIRE_LOAD: &[&str] = &["ndp.en1996.m06.e", "ndp.en1996.m07.gamma", "ndp.en1996.m10.rho2", "ndp.en1996.m12.einit", "ndp.en1996.psi"];
const DURABILITY: &[&str] = &["ndp.en1996.durability.mortar", "ndp.en1996.durability.mortar.mx1", "ndp.en1996.durability.mortar.mx2", "ndp.en1996.durability.mortar.mx3", "ndp.en1996.durability.mortar.mx4"];
const REINFORCED: &[&str] = &["ndp.en1996.m40.flexure"];
const SIMPLIFIED_LIMITS: &[&str] = &["ndp.en1996.m11.limit", "ndp.en1996.m80.limits"];
const SIMPLIFIED: &[&str] = &["ndp.en1996.m07.gamma", "ndp.en1996.m10.rho2", "ndp.en1996.m11.limit", "ndp.en1996.m80.limits", "ndp.en1996.m81.phis"];
const SLAB_NA: &[&str] = &["ndp.en1996.m13.phi1"];
const BASEMENT: &[&str] = &["ndp.en1996.m07.gamma", "ndp.en1996.m10.rho2", "ndp.en1996.m34.basement", "ndp.en1996.m81.phis"];
use super::load_case_checks::{flexure, strength_ndps};

fn dimensionless(v: f64) -> Quantity {
    Quantity::new(QuantityKind::Dimensionless, v)
}

/// 🔝️ Why no thickness is proven for a duration above the highest tabulated class, as a sentence to append in English and German.
fn beyond_fire_table(rei: u32) -> (String, String) {
    (
        format!(" The required fire resistance of {rei} min is above the highest tabulated class of {HIGHEST_FIRE_CLASS} min: the table gives no sufficient thickness, only the one of that class as a lower limit."),
        format!(" Der geforderte Feuerwiderstand von {rei} min liegt über der höchsten tabellierten Klasse von {HIGHEST_FIRE_CLASS} min: Die Tabelle gibt keine ausreichende Dicke an, nur die dieser Klasse als untere Grenze."),
    )
}

/// 🔧 The way out of a duration above the highest tabulated class.
fn beyond_fire_remedy(wall: &MasonryWall) -> Remedy {
    Remedy::advisory(
        wall_subject(wall, &wall_path(wall, "fireReiMin")),
        loc(
            &format!("Enter a required fire resistance of at most {HIGHEST_FIRE_CLASS} min, or prove the duration by a test or calculation."),
            &format!("Einen geforderten Feuerwiderstand von höchstens {HIGHEST_FIRE_CLASS} min eingeben oder die Dauer durch Versuch oder Berechnung nachweisen."),
        ),
    )
}

/// 🔥 Checks the fire resistance of the wall: the load ratio μ_fi and the tabulated minimum thickness.
pub(super) fn check_fire(annex: AnnexChoice, masonry_class: MasonryClass, default_situation: DesignSituation, wall: &MasonryWall, out: &mut Vec<CheckResult>) {
    let path_t = wall_path(wall, "thicknessM");
    let t = wall.thickness_m;
    if wall.fire_rei_min == 0 {
        out.push(
            CheckResult::assess(format!("en1996.1-2.fire.{}", wall.id), "EN 1996-1-2", clause("EN 1996-1-2", "§4", "4"), wall_subject(wall, &wall_path(wall, "fireReiMin")), loc("Fire resistance tabulated", "Feuerwiderstand tabellarisch"))
                .not_applicable(loc("No fire resistance class required.", "Keine Feuerwiderstandsklasse gefordert."))
                .annex(annex)
                .build(),
        );
        return;
    }
    let (mu, load_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| fire_load_ratio(annex, masonry_class, default_situation, wall));
    let (t_min, table_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| fire_min_thickness_m(wall.fire_rei_min, wall.unit_material));
    let gamma_ndp = AnnexParams::for_document(annex, masonry_class, default_situation).gamma_m_ndp();
    let beyond = wall.fire_rei_min > HIGHEST_FIRE_CLASS;
    let (beyond_en, beyond_de) = if beyond { beyond_fire_table(wall.fire_rei_min) } else { Default::default() };
    let text_en = format!("REI {}; μ_fi=N_Ed,fi/N_Rd={mu:.3}; t={t:.3} m; t_min={t_min:.3} m (tabular). Only the base rows of the table are used, not the load-ratio columns of Annex B.{beyond_en}", wall.fire_rei_min);
    let text_de = format!("REI {}; μ_fi=N_Ed,fi/N_Rd={}; t={} m; t_min={} m (tabellarisch). Nur die Grundzeilen der Tabelle sind verwendet, nicht die Spalten des Lastverhältnisses aus Anhang B.{beyond_de}", wall.fire_rei_min, semio_s_plugin_norm_compliance::german_number(format_args!("{mu:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{t:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{t_min:.3}")));
    let mut b = CheckResult::assess(
        format!("en1996.1-2.fire.{}", wall.id),
        "EN 1996-1-2",
        clause("EN 1996-1-2", "§4", "4"),
        wall_subject(wall, &path_t),
        loc("Fire resistance tabulated thickness", "Feuerwiderstand tabellarische Dicke"),
    )
    .annex(annex)
    .explanation(loc(&text_en, &text_de));
    b = if beyond && t_min <= t { b.evidence_only(CheckStatus::UnverifiedBasis).remedy(beyond_fire_remedy(wall)) } else { b.utilization(Quantity::length_m(t_min), Quantity::length_m(t)) };
    if t_min > t {
        let ok = |x: f64| {
            fire_min_thickness_m(wall.fire_rei_min, wall.unit_material) <= x
        };
        if let Some(x) = solve_threshold(t, 3.0, 5e-3, ok) {
            b = b.remedy(Remedy::at_least(wall_subject(wall, &path_t), Quantity::length_m(t), Quantity::length_m(x), loc("Increase thickness to the tabulated fire value.", "Dicke auf den tabellarischen Brandwert erhöhen.")));
        }
    }
    out.push(b.ndps(FIRE_TABLE).ndps(&table_reads).build());

    if wall.load_cases.is_empty() {
        return;
    }
    let mut bl = CheckResult::assess(
        format!("en1996.1-2.fire.load.{}", wall.id),
        "EN 1996-1-2",
        clause("EN 1996-1-2", "§4", "4"),
        wall_subject(wall, &path_t),
        loc("Fire load ratio μ_fi ≤ 1", "Brandlastverhältnis μ_fi ≤ 1"),
    )
    .utilization(dimensionless(mu), dimensionless(1.0))
    .annex(annex)
    .explanation(loc(&text_en, &text_de));
    if mu > 1.0 {
        let ok = |thickness_m: f64, slab_bearing_depth_m: f64| fire_load_ratio(annex, masonry_class, default_situation, &MasonryWall { thickness_m, slab_bearing_depth_m, ..wall.clone() }) <= 1.0;
        bl = bl.remedy(if let Some(x) = solve_threshold(t, MOST_THICKNESS_M, 5e-3, |x| ok(x, wall.slab_bearing_depth_m)) {
            Remedy::at_least(wall_subject(wall, &path_t), Quantity::length_m(t), Quantity::length_m(x), loc("Increase thickness so that μ_fi ≤ 1.", "Dicke erhöhen, damit μ_fi ≤ 1."))
        } else if let Some(x) = solve_threshold(t, MOST_THICKNESS_M, 5e-3, |x| ok(x, wall.slab_bearing_depth_m.max(x))) {
            Remedy::advisory(
                wall_subject(wall, &path_t),
                loc(
                    &format!("Increase the thickness to {x:.3} m together with the slab bearing depth to the same value, so that μ_fi ≤ 1; a thicker wall alone raises the slab eccentricity."),
                    &format!("Dicke zusammen mit der Deckenauflagertiefe auf {} m erhöhen, damit μ_fi ≤ 1; eine dickere Wand allein vergrößert die Deckenausmitte.", semio_s_plugin_norm_compliance::german_number(format_args!("{x:.3}"))),
                ),
            )
        } else {
            Remedy::advisory(wall_subject(wall, &path_t), loc("No thickness alone is enough: reduce the load or its eccentricity, or use stronger units.", "Keine Dicke allein reicht aus: Last oder Ausmitte verringern oder festere Steine wählen."))
        });
    }
    out.push(bl.ndps(FIRE_LOAD).ndps(&load_reads).ndps(&strength_ndps(annex, wall)).ndp(gamma_ndp).build());
}

/// 💧 Checks the mortar class required by the exposure and the bed joint.
pub(super) fn check_durability(annex: AnnexChoice, wall: &MasonryWall, out: &mut Vec<CheckResult>, path_mortar: &str) {
    let need = required_mortar_mpa(wall.exposure, wall.unit_material);
    let have = wall.mortar_class.f_m_mpa();
    let exposure = choice_label("M-60", "exposure", exposure_key(wall.exposure));
    let mortar = choice_label("M-02", "mortar", mortar_key(wall.mortar_type));
    let mut b = CheckResult::assess(
        format!("en1996.2.durability.{}", wall.id),
        "EN 1996-2",
        clause("EN 1996-2", "Annex B", "B"),
        wall_subject(wall, path_mortar),
        loc("Exposure / mortar durability", "Exposition / Mörtelbeständigkeit"),
    )
    .annex(annex);
    if !need.is_finite() {
        let admissible = [ExposureClass::Mx1, ExposureClass::Mx2, ExposureClass::Mx3, ExposureClass::Mx4]
            .into_iter()
            .filter(|e| required_mortar_mpa(*e, wall.unit_material) <= have)
            .map(|e| format!("{e:?}"))
            .collect::<Vec<_>>();
        let target = wall_subject(wall, &wall_path(wall, "exposure"));
        b = b
            .status(CheckStatus::Fail)
            .explanation(loc("Material/exposure combination inadmissible.", "Material/Exposition unzulässig."))
            .remedy(if admissible.is_empty() {
                Remedy::advisory(target, loc("No exposure class is admissible for this unit material and mortar class: change the unit material or upgrade the mortar class.", "Keine Expositionsklasse ist für dieses Steinmaterial und diese Mörtelklasse zulässig: Steinmaterial ändern oder Mörtelklasse erhöhen."))
            } else {
                Remedy::one_of(target, admissible, loc("Select an exposure class the mortar class suffices for.", "Eine Expositionsklasse wählen, für die die Mörtelklasse ausreicht."))
            });
    } else {
        b = b
            .utilization(Quantity::new(QuantityKind::Stress, need * 1e6), Quantity::new(QuantityKind::Stress, have * 1e6))
            .explanation(loc(
                &format!("Required mortar ≥ {need:.1} MPa for {}; have {have:.1} MPa.", exposure.en),
                &format!("Erforderlicher Mörtel ≥ {} MPa für {}; vorhanden {} MPa.", semio_s_plugin_norm_compliance::german_number(format_args!("{need:.1}")), exposure.de, semio_s_plugin_norm_compliance::german_number(format_args!("{have:.1}"))),
            ));
        if need > have {
            let options = [MortarClass::M1, MortarClass::M2_5, MortarClass::M5, MortarClass::M10, MortarClass::M15, MortarClass::M20]
                .into_iter()
                .filter(|m| m.f_m_mpa() >= need)
                .map(|m| format!("{m:?}"))
                .collect::<Vec<_>>();
            b = b.remedy(Remedy::one_of(wall_subject(wall, path_mortar), options, loc("Upgrade mortar class.", "Mörtelklasse erhöhen.")));
        }
    }
    out.push(b.ndps(DURABILITY).build());

    let (c, reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| material_conformance(wall));
    let path_joint = wall_path(wall, "bedJointThicknessM");
    let t_joint = wall.bed_joint_thickness_m;
    let mut bj = CheckResult::assess(
        format!("en1996.2.bedjoint.{}", wall.id),
        "EN 1996-2",
        clause("EN 1996-2", "§8", "8"),
        wall_subject(wall, &path_joint),
        loc("Bed-joint thickness", "Lagerfugendicke"),
    )
    .utilization(dimensionless(c.joint), dimensionless(1.0))
    .annex(annex)
    .explanation(loc(
        &format!("t_bed={t_joint:.4} m; admissible {:.4}…{:.4} m for {}.", c.joint_range.0, c.joint_range.1, mortar.en),
        &format!("t_Lager={} m; zulässig {}…{} m für {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{t_joint:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", c.joint_range.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", c.joint_range.1)), mortar.de),
    ));
    if c.joint > 1.0 {
        bj = bj.remedy(if t_joint > c.joint_range.1 {
            Remedy::at_most(wall_subject(wall, &path_joint), Quantity::length_m(t_joint), Quantity::length_m(c.joint_range.1), loc("Reduce the bed joint to the admissible maximum.", "Lagerfuge auf das zulässige Maximum verringern."))
        } else {
            Remedy::at_least(wall_subject(wall, &path_joint), Quantity::length_m(t_joint), Quantity::length_m(c.joint_range.0), loc("Increase the bed joint to the admissible minimum.", "Lagerfuge auf das zulässige Minimum vergrößern."))
        });
    }
    out.push(bj.ndps(&reads).build());
}

/// 🪢 Checks the reinforced masonry rules: declaration, design strength and the reinforcement ratio limits.
pub(super) fn check_reinforced_masonry(annex: AnnexChoice, wall: &MasonryWall, out: &mut Vec<CheckResult>, path_as_h: &str, a: f64) {
    let ((as_min, as_max), reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (normative_limit(&["reinforcement", "min-ratio"]) * a, normative_limit(&["reinforcement", "max-ratio"]) * a));
    let as_have = wall.as_vertical_m2.max(0.0) + wall.as_horizontal_m2.max(0.0);
    let path_reinforced = wall_path(wall, "reinforced");
    let mut b = CheckResult::assess(
        format!("en1996.6.6.reinforced.{}", wall.id),
        "EN 1996-1-1",
        clause("EN 1996-1-1", "§6.6", "6.6"),
        wall_subject(wall, &wall_path(wall, "asVerticalM2")),
        loc("Reinforced masonry As / f_yd", "Bewehrtes Mauerwerk As / f_yd"),
    )
    .annex(annex)
    .explanation(loc(
        &format!("reinforced={}; As={as_have:.6} m² within [{as_min:.6}, {as_max:.6}]; f_yd={:.0} Pa.", wall.reinforced, wall.f_yd_pa),
        &format!("bewehrt={}; As={} m² in [{}; {}]; f_yd={:.0} Pa.", wall.reinforced, semio_s_plugin_norm_compliance::german_number(format_args!("{as_have:.6}")), semio_s_plugin_norm_compliance::german_number(format_args!("{as_min:.6}")), semio_s_plugin_norm_compliance::german_number(format_args!("{as_max:.6}")), wall.f_yd_pa),
    ));
    let anchored = !wall.bars.is_empty() && wall.bars.iter().all(|bar| bar.kind == BarKind::Anchorage);
    if !wall.reinforced {
        if as_have == 0.0 && anchored {
            b = b.not_applicable(loc("Unreinforced masonry: the anchorage bars are verified by their bond length (M-45), f_yd is their design strength.", "Unbewehrtes Mauerwerk: Die Verankerungsstäbe werden über ihre Verbundlänge nachgewiesen (M-45), f_yd ist ihr Bemessungswert."));
        } else if as_have > 0.0 || wall.f_yd_pa > 0.0 {
            b = b.status(CheckStatus::Fail).remedy(Remedy::exactly(
                wall_subject(wall, &path_reinforced),
                dimensionless(0.0),
                dimensionless(1.0),
                loc("Set reinforced=true when As or f_yd is provided.", "reinforced=true setzen, wenn As oder f_yd angegeben."),
            ));
        } else {
            b = b.not_applicable(loc("Unreinforced masonry.", "Unbewehrtes Mauerwerk."));
        }
    } else if wall.f_yd_pa <= 0.0 {
        b = b.status(CheckStatus::Fail).remedy(Remedy::at_least(
            wall_subject(wall, &wall_path(wall, "fYdPa")),
            Quantity::new(QuantityKind::Stress, wall.f_yd_pa),
            Quantity::new(QuantityKind::Stress, f_yd_b500_pa(annex)),
            loc("Declare f_yd = f_yk/γ_S of the reinforcement.", "f_yd = f_yk/γ_S der Bewehrung angeben."),
        ));
    } else {
        let u = (as_min / as_have.max(1e-12)).max(as_have / as_max.max(1e-12));
        b = b.utilization(dimensionless(u), dimensionless(1.0));
        if as_have < as_min {
            b = b.remedy(Remedy::at_least(wall_subject(wall, path_as_h), Quantity::new(QuantityKind::Area, wall.as_horizontal_m2), Quantity::new(QuantityKind::Area, ceil_to(wall.as_horizontal_m2 + as_min - as_have, 1e-6)), loc("Provide minimum reinforcement.", "Mindestbewehrung vorsehen.")));
        } else if as_have > as_max {
            b = b.remedy(Remedy::at_most(wall_subject(wall, path_as_h), Quantity::new(QuantityKind::Area, wall.as_horizontal_m2), Quantity::new(QuantityKind::Area, (wall.as_horizontal_m2 - (as_have - as_max)).max(0.0)), loc("Reduce reinforcement to the maximum ratio.", "Bewehrung auf den Höchstgrad reduzieren.")));
        }
    }
    out.push(b.ndps(REINFORCED).ndps(&reads).build());
}

/// 📐️ Slenderness of the simplified method: with ρ₂ = 1 in EN 1996-3 4.2.2.4, which asks it of every wall that ends a floor, and with ρ₂ by thickness and bearing in the German annex (DIN EN 1996-3/NA:2019-12, NA.8 and NA.9).
fn simplified_slenderness(annex: AnnexChoice, wall: &MasonryWall) -> f64 {
    match annex {
        AnnexChoice::De => {
            let (sides, length) = governing_restraint(annex, wall);
            let t = wall.thickness_m;
            let bears = wall.slab_bearing_depth_m >= if t >= 0.24 { 0.175 } else { t };
            let rho2 = match t {
                _ if !bears => 1.0,
                t if t <= 0.175 => 0.75,
                t if t <= 0.25 => 0.9,
                _ => 1.0,
            };
            rho_n(sides, rho2, wall.height_m, length) * wall.height_m / t_ef_m(wall).max(1e-6)
        }
        AnnexChoice::En => {
            let (sides, length) = governing_restraint(annex, wall);
            rho_n(sides, 1.0, wall.height_m, length) * wall.height_m / t_ef_m(wall).max(1e-6)
        }
    }
}

/// 🧱️ Loaded area of the simplified method: [`bearing_area_m2`], in the German annex with 0.8 for every strip below 0.1 m² (DIN EN 1996-3/NA:2019-12, NCI 4.2.2.2).
fn simplified_area_m2(annex: AnnexChoice, wall: &MasonryWall) -> f64 {
    bearing_area_m2(annex, &MasonryWall { unit_group: if annex == AnnexChoice::De { UnitGroup::Group2 } else { wall.unit_group }, ..wall.clone() })
}

/// 🚧️ The applicability limits of the simplified method (EN 1996-3 4.2) the wall exceeds, as English and German reasons; empty when the method applies.
fn simplified_exclusions(annex: AnnexChoice, storeys: u32, wall: &MasonryWall) -> Vec<(String, String)> {
    let t = wall.thickness_m;
    let lambda = simplified_slenderness(annex, wall);
    let mut reasons: Vec<(String, String)> = Vec::new();
    let mut reason = |en: String, de: String| reasons.push((en, de));
    let building_h = storeys as f64 * wall.height_m;
    let limit = |key: &str| normative_limit(&["simplified", key]);
    if storeys == 0 {
        reason("number of storeys not entered (storeys = 0)".into(), "Geschosszahl nicht angegeben (storeys = 0)".into());
    }
    if building_h > limit("building-height") {
        reason(format!("building height≈{building_h:.1} m > {:.0} m", limit("building-height")), format!("Gebäudehöhe≈{} m > {:.0} m", semio_s_plugin_norm_compliance::german_number(format_args!("{building_h:.1}")), limit("building-height")));
    }
    if lambda > limit("slenderness") {
        reason(format!("h_ef/t={lambda:.1}>{:.0}", limit("slenderness")), format!("h_ef/t={}>{:.0}", semio_s_plugin_norm_compliance::german_number(format_args!("{lambda:.1}")), limit("slenderness")));
    }
    if !matches!(wall.wall_type, WallType::LoadBearing) {
        reason("wall not load-bearing".into(), "Wand nicht tragend".into());
    }
    let q_k_max = wall.load_cases.iter().map(|lc| lc.q_k_imposed_pa).fold(0.0, f64::max);
    if q_k_max > limit("imposed-load") {
        reason(format!("q_k={q_k_max:.0} Pa > {:.0} kN/m²", limit("imposed-load") / 1000.0), format!("q_k={q_k_max:.0} Pa > {:.0} kN/m²", limit("imposed-load") / 1000.0));
    }
    let span_max = wall.load_cases.iter().map(|lc| lc.slab_span_m).fold(0.0, f64::max);
    if span_max > limit("floor-span") {
        reason(format!("slab span={span_max:.2} m > {:.0} m", limit("floor-span")), format!("Deckenstützweite={} m > {:.0} m", semio_s_plugin_norm_compliance::german_number(format_args!("{span_max:.2}")), limit("floor-span")));
    }
    let t_min = if storeys as f64 > limit("storey-threshold") { limit("min-thickness-tall") } else { limit("min-thickness") };
    if t < t_min {
        reason(format!("t={t:.3} m < {:.0} mm", t_min * 1000.0), format!("t={} m < {:.0} mm", semio_s_plugin_norm_compliance::german_number(format_args!("{t:.3}")), t_min * 1000.0));
    }
    let h_max = if t >= limit("thick-wall") { limit("height-ratio") * t } else { limit("height-thin") };
    if wall.height_m > h_max {
        reason(format!("clear height {:.2} m > {h_max:.2} m", wall.height_m), format!("lichte Höhe {} m > {} m", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", wall.height_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{h_max:.2}"))));
    }
    if wall.length_m < limit("min-length") || wall.length_m * t < limit("min-area") {
        reason(format!("wall length < {} m or area < {} m²", limit("min-length"), limit("min-area")), format!("Wandlänge < {} m oder Fläche < {} m²", limit("min-length").to_string().replace('.', ","), limit("min-area").to_string().replace('.', ",")));
    }
    if annex == AnnexChoice::De {
        let least = if (t - 0.365).abs() < 5e-4 { 0.45 * t } else { 0.5 * t };
        if wall.slab_bearing_depth_m < least || wall.slab_bearing_depth_m <= 0.1 {
            let bearing = least.max(0.1);
            reason(format!("floor bearing {:.3} m < {bearing:.3} m", wall.slab_bearing_depth_m), format!("Deckenauflager {} m < {} m", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", wall.slab_bearing_depth_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{bearing:.3}"))));
        }
    }
    if annex == AnnexChoice::En {
        let bearing = (0.4 * t).max(0.075);
        if wall.slab_bearing_depth_m < bearing {
            reason(format!("floor bearing {:.3} m < {bearing:.3} m", wall.slab_bearing_depth_m), format!("Deckenauflager {} m < {} m", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", wall.slab_bearing_depth_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{bearing:.3}"))));
        }
        let creep = governing_phi_infinity(wall);
        if creep > 2.0 {
            reason(format!("final creep coefficient {creep:.2} > 2"), format!("Endkriechzahl {} > 2", semio_s_plugin_norm_compliance::german_number(format_args!("{creep:.2}"))));
        }
        let span_thin = 4.5 + 10.0 * t;
        if span_max > span_thin {
            reason(format!("slab span={span_max:.2} m > 4.5 m + 10 t = {span_thin:.2} m"), format!("Deckenstützweite={} m > 4,5 m + 10 t = {} m", semio_s_plugin_norm_compliance::german_number(format_args!("{span_max:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{span_thin:.2}"))));
        }
    }
    reasons
}

/// 🏚 Checks the simplified EN 1996-3 rules and the basement earth pressure.
pub(super) fn check_simplified_and_basement(annex: AnnexChoice, masonry_class: MasonryClass, default_situation: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, storeys: u32, wall: &MasonryWall, out: &mut Vec<CheckResult>) {
    let part = "DIN EN 1996-3";
    let path_t = wall_path(wall, "thicknessM");
    let path_basement = wall_path(wall, "isBasement");
    let t = wall.thickness_m;
    let a = simplified_area_m2(annex, wall);
    let params = AnnexParams::for_document(annex, masonry_class, default_situation);
    let (gamma_m, gamma_ndp) = (params.gamma_m(), params.gamma_m_ndp());
    let f_d = f_d_pa(annex, wall, gamma_m, default_situation == DesignSituation::Accidental);
    let span_max = wall.load_cases.iter().map(|lc| lc.slab_span_m).fold(0.0, f64::max);
    let (reasons, limit_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| simplified_exclusions(annex, storeys, wall));
    let open = |id: &str, title: LocalizedCopy, clause_id: (&str, &str)| {
        let subject = wall_subject(wall, &wall_path(wall, "loadCases"));
        CheckResult::assess(format!("en1996.3.{id}.{}", wall.id), part, clause("EN 1996-3", clause_id.0, clause_id.1), subject.clone(), title)
            .evidence_only(CheckStatus::UnverifiedBasis)
            .annex(annex)
            .explanation(loc("No load case is entered: the load of this check is unknown, so it is not verified.", "Kein Lastfall ist eingegeben: Die Last dieses Nachweises ist unbekannt, er ist daher nicht geführt."))
            .remedy(Remedy::advisory(subject, loc("Enter at least one load case; enter 0 for a load that does not act.", "Mindestens einen Lastfall eingeben; für eine Last, die nicht wirkt, 0 eingeben.")))
            .build()
    };
    if !reasons.is_empty() {
        let en = reasons.iter().map(|r| r.0.clone()).collect::<Vec<_>>().join("; ");
        let de = reasons.iter().map(|r| r.1.clone()).collect::<Vec<_>>().join("; ");
        out.push(
            CheckResult::assess(format!("en1996.3.simplified.{}", wall.id), part, clause("EN 1996-3", "§4.2", "4.2"), wall_subject(wall, &path_t), loc("Simplified method applicability", "Anwendbarkeit vereinfachtes Verfahren"))
                .not_applicable(loc(&format!("Outside the EN 1996-3 applicability limits: {en}."), &format!("Außerhalb der Anwendungsgrenzen EN 1996-3: {de}.")))
                .annex(annex)
                .ndps(SIMPLIFIED_LIMITS)
                .ndps(&limit_reads)
                .build(),
        );
    } else if wall.load_cases.is_empty() {
        out.push(open("simplified", loc("Simplified compression N_Rd", "Vereinfachte Drucktragfähigkeit N_Rd"), ("§4.2", "4.2")));
    } else {
        let simplified = |w: &MasonryWall| -> (f64, f64, String, String) {
            let (n_ed, en, de) = w.load_cases.iter().fold((0.0_f64, String::new(), String::new()), |acc, lc| {
                design_effects(annex, w, lc, default_situation, reliability_class).into_iter().fold(acc, |acc, e| if e.n_bot > acc.0 { (e.n_bot, e.combo_en, e.combo_de) } else { acc })
            });
            let phi = phi_s_buckling(annex, simplified_slenderness(annex, w), w.slab_bearing_depth_m, w.thickness_m).min(phi_end_support(annex, span_max, w.slab_bearing_depth_m, w.thickness_m, f_k_pa(annex, w)));
            (n_ed, phi * f_d_pa(annex, w, gamma_m, default_situation == DesignSituation::Accidental) * simplified_area_m2(annex, w), en, de)
        };
        let ((n_ed, n_rd, combo_en, combo_de), simplified_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| simplified(wall));
        let mut b = CheckResult::assess(format!("en1996.3.simplified.{}", wall.id), part, clause("EN 1996-3", "§4.2", "4.2"), wall_subject(wall, &path_t), loc("Simplified compression N_Rd", "Vereinfachte Drucktragfähigkeit N_Rd"))
            .utilization(Quantity::new(QuantityKind::Force, n_ed), Quantity::new(QuantityKind::Force, n_rd.max(1e-9)))
            .annex(annex)
            .explanation(loc(
                &format!("{combo_en}; Φ_s=min(Φ₁,Φ₂)={:.3}; N_Rd={n_rd:.0} N; N_Ed={n_ed:.0} N.", n_rd / (f_d * a).max(1e-9)),
                &format!("{combo_de}; Φ_s=min(Φ₁,Φ₂)={}; N_Rd={n_rd:.0} N; N_Ed={n_ed:.0} N (vereinfacht).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", n_rd / (f_d * a).max(1e-9)))),
            ));
        if n_ed > n_rd {
            let ok = |x: f64| {
                let (e, r, _, _) = simplified(&MasonryWall { thickness_m: x, ..wall.clone() });
                e <= r
            };
            if let Some(x) = solve_threshold(t, 3.0, 1e-3, ok) {
                b = b.remedy(Remedy::at_least(wall_subject(wall, &path_t), Quantity::length_m(t), Quantity::length_m(x), loc("Increase thickness (simplified N_Rd).", "Dicke erhöhen (vereinfachtes N_Rd).")));
            }
        }
        out.push(b.ndps(SIMPLIFIED).ndps(&limit_reads).ndps(&simplified_reads).ndps(&strength_ndps(annex, wall)).ndps(if annex == AnnexChoice::De { SLAB_NA } else { &[] }).ndp(gamma_ndp).build());
    }

    if wall.is_basement && wall.load_cases.is_empty() && wall.soil_height_m > 0.0 {
        out.push(open("basement", loc("Basement wall earth pressure", "Kellerwand Erddruck"), ("§4.5", "4.5")));
    } else if wall.is_basement {
        let basement = |w: &MasonryWall| -> (f64, f64, f64, f64, f64) {
            let mut n_min = f64::INFINITY;
            let mut n_max = 0.0_f64;
            let mut n_mid_max = 0.0_f64;
            let mut m_ed = 0.0_f64;
            for lc in &w.load_cases {
                let f = flexure(annex, gamma_m, default_situation, reliability_class, w, lc);
                m_ed = m_ed.max(f.m_ed);
                for e in design_effects(annex, w, lc, default_situation, reliability_class) {
                    n_min = n_min.min(e.n_mid);
                    n_max = n_max.max(e.n_bot);
                    n_mid_max = n_mid_max.max(e.n_mid);
                }
            }
            let n_min = if n_min.is_finite() { n_min } else { 0.0 };
            let f_d = f_d_pa(annex, w, gamma_m, default_situation == DesignSituation::Accidental);
            let l_ef = effective_length_m(w);
            let [least, largest] = [n_min, n_mid_max].map(|n| cracked_moment_nm(n, l_ef, w.thickness_m, f_d));
            let m_rd = least.min(largest);
            let n_rd = phi_s(slenderness(annex, w)) * f_d * bearing_area_m2(annex, w);
            ((m_ed / m_rd.max(1e-9)).max(n_max / n_rd.max(1e-9)), m_ed, m_rd, n_min, n_max)
        };
        let ((u, m_ed, m_rd, n_min, n_max), basement_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| basement(wall));
        let mut b = CheckResult::assess(format!("en1996.3.basement.{}", wall.id), part, clause("EN 1996-3", "§4.5", "4.5"), wall_subject(wall, &path_basement), loc("Basement wall earth pressure", "Kellerwand Erddruck"))
            .utilization(dimensionless(u), dimensionless(1.0))
            .annex(annex)
            .explanation(loc(
                &format!("M_Ed={m_ed:.0} N·m ≤ M_Rd=min N·(t − N/(f_d ℓ))/2={m_rd:.0} N·m over N from N_min={n_min:.0} N to the largest N; N_Ed,max={n_max:.0} N."),
                &format!("M_Ed={m_ed:.0} N·m ≤ M_Rd=min N·(t − N/(f_d ℓ))/2={m_rd:.0} N·m über N von N_min={n_min:.0} N bis zum größten N; N_Ed,max={n_max:.0} N (Kellerwand §4.5)."),
            ));
        let earth_force = wall.load_cases.iter().any(|lc| lc.h_k_earth_n != 0.0);
        if !earth_force && wall.soil_height_m <= 0.0 {
            let path_soil = wall_path(wall, "soilHeightM");
            b = b
                .status(CheckStatus::Fail)
                .explanation(loc(
                    "Basement wall without earth pressure: the retained soil height is 0 and the earth pressure resultant H_k is 0 in every load case, so the earth pressure is not verified.",
                    "Kellerwand ohne Erddruck: Die Höhe der Anschüttung ist 0 und die Erddruckresultierende H_k in allen Lastfällen 0, der Erddruck ist also nicht nachgewiesen.",
                ))
                .remedy(Remedy::advisory(
                    wall_subject(wall, &path_soil),
                    loc("Enter the retained soil height or the earth pressure resultant H_k, or do not mark the wall as a basement wall.", "Höhe der Anschüttung oder Erddruckresultierende H_k eingeben oder die Wand nicht als Kellerwand kennzeichnen."),
                ));
        } else if !earth_force {
            b = b.explanation(loc(
                &format!("No earth pressure resultant H_k is entered; the soil of height {:.2} m is verified by the simplified basement method (M-34). Without earth M_Ed={m_ed:.0} N·m ≤ M_Rd={m_rd:.0} N·m; N_Ed,max={n_max:.0} N.", wall.soil_height_m),
                &format!("Keine Erddruckresultierende H_k angegeben; die Anschüttung von {} m wird mit dem vereinfachten Kellerwandverfahren (M-34) nachgewiesen. Ohne Erddruck M_Ed={m_ed:.0} N·m ≤ M_Rd={m_rd:.0} N·m; N_Ed,max={n_max:.0} N.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", wall.soil_height_m))),
            ));
        }
        if u > 1.0 {
            let ok = |x: f64| basement(&MasonryWall { thickness_m: x, ..wall.clone() }).0 <= 1.0;
            if let Some(x) = solve_threshold(t, 3.0, 1e-3, ok) {
                b = b.remedy(Remedy::at_least(wall_subject(wall, &path_t), Quantity::length_m(t), Quantity::length_m(x), loc("Thicken the basement wall.", "Kellerwand verdicken.")));
            }
        }
        out.push(b.ndps(BASEMENT).ndps(&basement_reads.into_iter().filter(|id| !id.starts_with("ndp.en1996.fxk")).collect::<Vec<_>>()).ndps(&strength_ndps(annex, wall)).ndp(gamma_ndp).build());
    } else if wall.load_cases.iter().any(|lc| lc.h_k_earth_n != 0.0) {
        out.push(
            CheckResult::assess(format!("en1996.3.basement.{}", wall.id), part, clause("EN 1996-3", "§4.5", "4.5"), wall_subject(wall, &path_basement), loc("Basement wall earth pressure", "Kellerwand Erddruck"))
                .not_applicable(loc("Earth pressure is entered, but the wall is not marked as a basement wall: mark it as one or remove the earth pressure resultant H_k.", "Erddruck ist angegeben, aber die Wand ist nicht als Kellerwand gekennzeichnet: als Kellerwand kennzeichnen oder die Erddruckresultierende H_k löschen."))
                .annex(annex)
                .build(),
        );
    }
}
