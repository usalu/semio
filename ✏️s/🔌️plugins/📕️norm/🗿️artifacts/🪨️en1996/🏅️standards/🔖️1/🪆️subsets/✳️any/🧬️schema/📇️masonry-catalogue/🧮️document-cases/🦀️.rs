//! 🧮️ Document cases of the EN 1996 masonry checks: the catalogue entries that run from the wall model, bound to the wall fields so that every result and remedy resolves in the document. See [`super`].

use super::*;

#[path = "🧰️members/🦀️.rs"]
mod members;
pub use members::{bracing_case, bracing_walls};

fn material_key(m: UnitMaterial) -> &'static str {
    match m {
        UnitMaterial::Clay => "clay",
        UnitMaterial::CalciumSilicate => "calcium_silicate",
        UnitMaterial::Aerated => "aerated",
        UnitMaterial::Concrete => "concrete",
    }
}

fn group_number(g: UnitGroup) -> f64 {
    match g {
        UnitGroup::Group1 => 1.0,
        UnitGroup::Group2 => 2.0,
        UnitGroup::Group3 => 3.0,
        UnitGroup::Group4 => 4.0,
    }
}

fn class_number(c: MasonryClass) -> f64 {
    match c {
        MasonryClass::Class1 => 1.0,
        MasonryClass::Class2 => 2.0,
        MasonryClass::Class3 => 3.0,
        MasonryClass::Class4 => 4.0,
        MasonryClass::Class5 => 5.0,
    }
}

/// 🧾️ Values of catalogue inputs the wall model has no field for; every document case states them, so none is hidden in an evaluator.
const HEAD_JOINTS: &str = "filled";
const EXECUTION_ECCENTRICITY_M: f64 = 0.0;

/// 🔤️ The held edges of a wall as the code of the yield-line check; without a held vertical edge the panel spans from bottom to top.
fn edge_code(wall: &MasonryWall) -> &'static str {
    match wall.support_sides {
        0..=2 => "SSFF",
        3 => "SSSF",
        _ => "SSSS",
    }
}

/// 🧱️ The catalogue entries evaluated for one wall: strength chain, restraint and slenderness, alternative lateral resistance (two-way yield lines, arching), reinforced bending, movement joints and minimum thickness.
pub fn document_cases(annex: AnnexChoice, masonry_class: MasonryClass, default_situation: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, storeys: u32, wall: &MasonryWall) -> Vec<(&'static str, Case)> {
    let gamma_m = AnnexParams::for_document(annex, masonry_class, default_situation).gamma_m();
    let t_path = wall_path(wall, "thicknessM");
    let bound = |suffix: &str| Case::new(&format!("{}{suffix}", wall.id), annex).bound(&wall.id, &t_path, loc(&wall.label_en, &wall.label_de)).with_path("t_m", &t_path);
    let strength = |c: Case| {
        c.with_n("fb_pa", f_b_normalised_pa(wall))
            .with_n("fm_pa", f_m_mpa(wall) * 1e6)
            .with_s("material", material_key(wall.unit_material))
            .with_s("mortar", mortar_key(wall.mortar_type))
            .with_n("group", group_number(wall.unit_group))
            .with_n("gamma_m", gamma_m)
    };
    let (f_k, strength_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| f_k_pa(annex, wall));
    let resistance_reads: Vec<&'static str> = strength_reads.into_iter().chain([AnnexParams::for_document(annex, masonry_class, default_situation).gamma_m_ndp()]).collect();
    let restraint = governing_restraint(annex, wall);
    let mut out: Vec<(&'static str, Case)> = vec![
        ("M-01", bound("").with_n("fb_decl_pa", wall.f_b_pa).with_n("unit_h_m", wall.unit_height_m).with_n("unit_w_m", wall.unit_width_m.min(wall.unit_length_m))),
        ("M-02", strength(bound("")).with_n("unit_w_m", wall.unit_width_m).with_n("t_m", wall.thickness_m)),
        ("M-04", bound("").with_n("fm_pa", f_m_mpa(wall) * 1e6).with_s("material", material_key(wall.unit_material)).with_n("sigma_pa", 0.0).with_n("gamma_m", gamma_m)),
        ("M-06", bound("").with_n("fk_pa", f_k).with_s("material", material_key(wall.unit_material))),
        ("M-10", bound("").with_n("h_m", wall.height_m).with_n("t_m", wall.thickness_m).with_n("sides", f64::from(restraint.0)).with_n("l_m", restraint.1).with_n("bearing_m", wall.slab_bearing_depth_m).with_n("n_top_n", 1.0).with_n("m_top_nm", governing_eccentricity_m(wall.eccentricity_top_m, eccentricity_from_slab_bearing_m(wall)))),
        ("M-52", bound("").with_n("spacing_m", wall.length_m).with_s("material", material_key(wall.unit_material)).with_path("spacing_m", &wall_path(wall, "lengthM"))),
    ];
    if matches!(wall.wall_type, WallType::LoadBearing) {
        let mut execution = bound("")
            .with_path("bed_joint_m", &wall_path(wall, "bedJointThicknessM"))
            .with_n("t_m", wall.thickness_m)
            .with_n("bed_joint_m", wall.bed_joint_thickness_m)
            .with_n("unit_h_m", wall.unit_height_m)
            .with_s("mortar", mortar_key(wall.mortar_type));
        if wall.reinforced {
            if let Some(d) = wall.bars.iter().filter(|b| matches!(b.kind, BarKind::Shear)).map(|b| b.diameter_m).reduce(f64::max) {
                execution = execution.with_n("diameter_m", d);
            }
        }
        out.push(("M-70", execution));
    }
    for lc in &wall.load_cases {
        let w_k = wind_pressure_pa(lc);
        let exceptional = exceptional_situation(lc, default_situation);
        let (w_ed, wind_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| gamma_q(annex, reliability_class, exceptional) * w_k);
        let (n_min, effect_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| design_effects(annex, wall, lc, default_situation, reliability_class).iter().map(|e| e.n_mid).fold(f64::INFINITY, f64::min));
        let sigma_d = (n_min / area_m2(wall).max(1e-9)).max(0.0);
        let f_d = long_term_factor(annex, exceptional) * f_k / gamma_m;
        if w_ed > 0.0 {
            let lateral = |suffix: &str| {
                bound(&format!(".{}{suffix}", lc.id))
                    .advisory()
                    .cites(&wind_reads)
                    .cites(&effect_reads)
                    .cites(&resistance_reads)
                    .with_n("t_m", wall.thickness_m)
                    .with_n("h_m", wall.height_m)
                    .with_n("l_m", wall.length_m)
                    .with_n("w_ed_pa", w_ed * strip_load_factor(wall))
                    .with_n("gamma_m", gamma_m)
                    .with_n("sigma_d_pa", sigma_d.min(0.2 * f_d))
            };
            out.push(("M-31", lateral("").with_n("fxk1_pa", f_xk_pa(annex, 1, wall)).with_n("fxk2_pa", f_xk_pa(annex, 2, wall)).with_s("edges", edge_code(wall))));
            out.push(("M-32", lateral(".arch").with_n("la_m", wall.height_m).with_n("fd_pa", f_d)));
            out.push(("M-33", bound(&format!(".{}.load", lc.id)).with_n("qp_pa", lc.q_p_wind_pa).with_n("cpe", lc.c_pe)));
            out.push(("M-83", lateral(".simple").with_n("fxk1_pa", f_xk_pa(annex, 1, wall)).with_n("basement", 0.0)));
        }
    }
    let span_max = wall.load_cases.iter().map(|lc| lc.slab_span_m).fold(0.0, f64::max);
    let q_max = wall.load_cases.iter().map(|lc| lc.q_k_imposed_pa).fold(0.0, f64::max);
    let simplified = bound(".simplified")
            .advisory()
            .with_path("h_m", &wall_path(wall, "heightM"))
            .with_path("l_m", &wall_path(wall, "lengthM"))
            .with_n("t_m", wall.thickness_m)
            .with_n("h_m", wall.height_m)
            .with_n("l_m", wall.length_m)
            .with_n("storeys", f64::from(storeys))
            .with_n("height_total_m", f64::from(storeys) * wall.height_m);
    out.push(("M-80", if wall.load_cases.is_empty() && matches!(wall.wall_type, WallType::NonLoadBearing) { simplified } else { simplified.with_n("span_m", span_max).with_n("qk_pa", q_max).until_loaded(wall) }));
    let (n_bot, effect_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| wall.load_cases.iter().flat_map(|lc| design_effects(annex, wall, lc, default_situation, reliability_class)).map(|e| e.n_bot).fold(0.0, f64::max));
    let n_min = wall.load_cases.iter().flat_map(|lc| design_effects(annex, wall, lc, default_situation, reliability_class)).map(|e| e.n_mid).fold(f64::INFINITY, f64::min);
    let sigma_min = if n_min.is_finite() { (n_min / area_m2(wall).max(1e-9)).max(0.0) } else { 0.0 };
    if matches!(wall.wall_type, WallType::Shear) && n_bot > 0.0 {
        out.push((
            "M-81",
            bound(".simplified-vertical")
                .advisory()
                .cites(&effect_reads)
                .cites(&resistance_reads)
                .with_n("t_m", wall.thickness_m)
                .with_n("hef_m", h_ef_m(annex, wall))
                .with_n("span_m", span_max)
                .with_n("bearing_m", wall.slab_bearing_depth_m)
                .with_n("fk_pa", f_k)
                .with_n("gamma_m", gamma_m)
                .with_n("n_ed_n", n_bot * wall.thickness_m / bearing_area_m2(annex, wall).max(1e-9)),
        ));
    }
    if matches!(wall.wall_type, WallType::Shear) && wall.in_plane_shear_n != 0.0 {
        let pressing = sigma_min * area_m2(wall);
        let compressed = compressed_length_m(wall, (wall.in_plane_shear_n.abs() * wall.height_m + wall.in_plane_moment_nm.abs()) / pressing.max(1.0));
        out.push((
            "M-82",
            bound(".simplified-shear")
                .advisory()
                .cites(&effect_reads)
                .cites(&[AnnexParams::for_document(annex, masonry_class, default_situation).gamma_m_ndp()])
                .with_path("v_ed_n", &wall_path(wall, "inPlaneShearN"))
                .with_n("lc_m", compressed)
                .with_n("t_m", wall.thickness_m)
                .with_n("sigma_d_pa", pressing / (compressed * wall.thickness_m).max(1e-9))
                .with_n("fvk0_pa", f_vk0_mpa(annex, wall.unit_material, wall.mortar_type, wall.mortar_class) * 1e6)
                .with_n("gamma_m", gamma_m)
                .with_n("v_ed_n", wall.in_plane_shear_n.abs()).until_loaded(wall),
        ));
    }
    let steel = wall.reinforced && wall.as_vertical_m2 > 0.0 && wall.f_yd_pa > 0.0;
    let bar_radius = 0.5 * standing_bar_diameter_m(wall).unwrap_or(0.0);
    if steel && wall.thickness_m <= wall.cover_m + bar_radius {
        let cover = wall_path(wall, "coverM");
        out.push((
            "M-40",
            bound("").missing(
                &cover,
                loc(&format!("The cover of {:.3} m and half a bar diameter of {bar_radius:.3} m reach through the wall of {:.3} m: no effective depth is left for the vertical reinforcement.", wall.cover_m, wall.thickness_m), &format!("Die Überdeckung von {} m und der halbe Stabdurchmesser von {} m reichen durch die Wand von {} m: Für die vertikale Bewehrung bleibt keine statische Höhe.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", wall.cover_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{bar_radius:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", wall.thickness_m)))),
                loc("Enter a cover smaller than the wall thickness.", "Eine Überdeckung kleiner als die Wanddicke eingeben."),
            ),
        ));
    } else if steel && effective_depth_m(wall).is_none() {
        out.push((
            "M-40",
            bound("").open(
                &wall_path(wall, "bars"),
                loc("The effective depth d = t − c − Ø/2 of the vertical reinforcement is open: no bar of kind Anchorage states its diameter.", "Die statische Nutzhöhe d = t − c − Ø/2 der Vertikalbewehrung ist offen: Kein Stab der Art Verankerungsstab gibt seinen Durchmesser an."),
                loc("Enter the vertical bars as bars of kind Anchorage with their diameter.", "Die vertikalen Stäbe als Stäbe der Art Verankerungsstab mit ihrem Durchmesser eingeben."),
            ),
        ));
    } else if let Some(depth) = effective_depth_m(wall).filter(|_| steel) {
        let l_ef = effective_length_m(wall);
        let (m_ed, lateral_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
            wall.load_cases
                .iter()
                .map(|lc| {
                    let lateral = lateral_moment_nm(wall, wind_pressure_pa(lc), earth_moment_nm(lc.h_k_earth_n, wall.height_m));
                    gamma_q(annex, reliability_class, exceptional_situation(lc, default_situation)) * lateral / l_ef
                })
                .fold(0.0, f64::max)
        });
        out.push((
            "M-40",
            bound("")
                .cites(&lateral_reads)
                .cites(&resistance_reads)
                .cites(&["ndp.en1996.m40.tension-side"])
                .with_n("b_m", 1.0)
                .with_n("d_m", depth)
                .with_n("as_m2", wall.as_vertical_m2 / l_ef)
                .with_n("fyd_pa", wall.f_yd_pa)
                .with_n("fd_pa", long_term_factor(annex, default_situation == DesignSituation::Accidental) * f_k / gamma_m)
                .with_n("m_ed_nm", m_ed).until_loaded(wall),
        ));
    }
    out.extend(members::member_cases(annex, default_situation, reliability_class, wall, gamma_m, f_k, &resistance_reads));
    out.extend(cross_checks(annex, masonry_class, default_situation, reliability_class, wall, gamma_m, f_k, sigma_min, &effect_reads, &resistance_reads));
    out
}

/// 🔁️ The catalogue derivations that restate a built-in wall check from the wall (shear strength, partial factors, slenderness, Φ at top, mid-height and bottom, wind with vertical load, concentrated loads, one-way span, tabulated fire): advisory, so they trace the clause without double-reporting a failure.
fn cross_checks(annex: AnnexChoice, masonry_class: MasonryClass, default_situation: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, wall: &MasonryWall, gamma_m: f64, f_k: f64, sigma_min: f64, effect_reads: &[&'static str], resistance_reads: &[&'static str]) -> Vec<(&'static str, Case)> {
    let t_path = wall_path(wall, "thicknessM");
    let bound = |suffix: &str| Case::new(&format!("{}{suffix}", wall.id), annex).bound(&wall.id, &t_path, loc(&wall.label_en, &wall.label_de)).with_path("t_m", &t_path).advisory();
    let (f_d, hef, l_net) = (long_term_factor(annex, default_situation == DesignSituation::Accidental) * f_k / gamma_m, h_ef_m(annex, wall), bearing_length_m(wall));
    let f_d = f_d * bearing_area_m2(annex, wall) / (l_net * wall.thickness_m).max(1e-9);
    let situation = match default_situation {
        DesignSituation::Persistent => "persistent",
        DesignSituation::Transient => "transient",
        DesignSituation::Accidental => "accidental",
        DesignSituation::Seismic => "seismic",
    };
    let mut out: Vec<(&'static str, Case)> = vec![
        ("M-03", bound(".shear-strength").cites(effect_reads).with_n("fb_pa", f_b_normalised_pa(wall)).with_n("fm_pa", f_m_mpa(wall) * 1e6).with_n("sigma_pa", sigma_min).with_s("head_joint", HEAD_JOINTS).with_s("material", material_key(wall.unit_material)).with_s("mortar", mortar_key(wall.mortar_type)).with_n("group", group_number(wall.unit_group))),
        ("M-07", bound(".partial-factors").with_n("class", class_number(masonry_class)).with_s("situation", situation)),
        ("M-11", bound(".slenderness").with_n("hef_m", hef).with_n("t_m", t_ef_m(wall)).with_n("simplified", 0.0)),
    ];
    let foot = |lc: &WallLoadCase| design_effects(annex, wall, lc, default_situation, reliability_class).iter().map(|e| e.n_bot).fold(0.0, f64::max);
    if let Some(lc) = wall.load_cases.iter().max_by(|a, b| foot(a).total_cmp(&foot(b))) {
        let f_d = f_d * long_term_factor(annex, exceptional_situation(lc, default_situation)) / long_term_factor(annex, default_situation == DesignSituation::Accidental);
        let effects = design_effects(annex, wall, lc, default_situation, reliability_class);
        let (ends, middle) = (governing_compression(annex, wall, lc, &effects), governing_middle(annex, wall, lc, &effects));
        let sections = |c: Case, e: &DesignEffects| {
            let CompressionStations { e_top, e_bottom: e_bot, .. } = compression_stations(annex, wall, lc, e);
            c.with_n("t_m", wall.thickness_m).with_n("hef_m", hef).with_n("fd_pa", f_d).with_n("n_top_n", e.n_top / l_net).with_n("n_bot_n", e.n_bot / l_net).with_n("m_top_nm", e.n_top / l_net * e_top).with_n("m_bot_nm", e.n_bot / l_net * e_bot).with_n("ehe_m", EXECUTION_ECCENTRICITY_M)
        };
        let beside = strip_load_factor(wall);
        let m_hm = compression_stations(annex, wall, lc, middle).e_hm * middle.n_peak / l_net;
        let (n_mid, w, w_max) = (middle.n_peak / l_net, middle.w_pa * beside, governing_lateral(&effects).w_pa * beside);
        if ends.n_top >= 0.0 {
            out.push(("M-12", sections(bound(&format!(".{}.sections", lc.id)).cites(effect_reads).cites(resistance_reads), ends).with_n("fd_pa", f_d * phi_2_slab_span(annex, lc.slab_span_m, f_k))));
            out.push(("M-13", sections(bound(&format!(".{}.mid", lc.id)).cites(effect_reads).cites(resistance_reads), middle).with_n("n_mid_n", n_mid).with_n("m_mid_nm", 0.0).with_n("m_hm_nm", m_hm).with_n("phi_inf", governing_phi_infinity(wall))));
            if w > 0.0 {
                out.push(("M-16", sections(bound(&format!(".{}.wind", lc.id)).cites(effect_reads).cites(resistance_reads), middle).with_n("n_mid_n", n_mid).with_n("m_mid_nm", (m_hm - w * wall.height_m.powi(2) / 8.0).max(0.0)).with_n("w_ed_pa", w).with_n("h_m", wall.height_m).with_n("phi_inf", governing_phi_infinity(wall))));
                out.push(("M-30", bound(&format!(".{}.oneway", lc.id)).cites(effect_reads).cites(resistance_reads).with_n("t_m", wall.thickness_m).with_n("h_m", wall.height_m).with_n("w_ed_pa", w_max).with_s("support", "pinned").with_n("gamma_m", gamma_m).with_n("fxk1_pa", f_xk_pa(annex, 1, wall)).with_n("sigma_d_pa", sigma_min.min(0.2 * f_d))));
            }
        }
        for c in lc.concentrated.iter().filter(|c| c.bearing_area_m2 > 0.0 && c.force_n > 0.0) {
            let (factor, factor_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| concentrated_factor(annex, reliability_class, default_situation, lc, c.action));
            out.push((
                "M-14",
                bound(&format!(".{}.{}.concentrated", lc.id, c.id))
                    .cites(&factor_reads)
                    .cites(resistance_reads)
                    .with_path("ab_m2", &concentrated_path(wall, lc, &c.id, "bearingAreaM2"))
                    .with_n("ab_m2", bearing_contact_m2(wall, c))
                    .with_n("group", group_number(wall.unit_group))
                    .with_n("a1_m", end_distance_m(wall, c))
                    .with_n("hc_m", wall.height_m)
                    .with_n("lefm_m", effective_bearing_length_m(wall, c))
                    .with_n("fd_pa", f_d)
                    .with_n("ned_c_n", factor * c.force_n),
            ));
        }
    }
    if wall.fire_rei_min > 0 {
        let beyond = wall.fire_rei_min > HIGHEST_FIRE_CLASS && fire_min_thickness_m(wall.fire_rei_min, wall.unit_material) <= wall.thickness_m;
        let case = bound(".tabulated-fire").with_n("rei", f64::from(wall.fire_rei_min)).with_n("plaster_m", 0.0).with_s("material", material_key(wall.unit_material)).with_n("t_m", wall.thickness_m);
        let case = if wall.load_cases.is_empty() { case } else { case.cites(resistance_reads).with_n("mu_fi", fire_load_ratio(annex, masonry_class, default_situation, wall)) };
        let case = if beyond {
            case.open(
                &wall_path(wall, "fireReiMin"),
                loc(
                    &format!("The required fire resistance of {} min is above the highest tabulated class of {HIGHEST_FIRE_CLASS} min; the table gives no sufficient thickness.", wall.fire_rei_min),
                    &format!("Der geforderte Feuerwiderstand von {} min liegt über der höchsten tabellierten Klasse von {HIGHEST_FIRE_CLASS} min; die Tabelle gibt keine ausreichende Dicke an.", wall.fire_rei_min),
                ),
                loc("Enter a tabulated class, or prove the duration by a test or calculation.", "Eine tabellierte Klasse eingeben oder die Dauer durch Versuch oder Berechnung nachweisen."),
            )
        } else {
            case
        };
        out.push(("M-90", case));
    }
    out
}

/// 🧮️ Results of the document cases of one wall, as ordinary check results.
pub fn document_case_results(annex: AnnexChoice, masonry_class: MasonryClass, default_situation: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, storeys: u32, wall: &MasonryWall) -> Vec<CheckResult> {
    document_cases(annex, masonry_class, default_situation, reliability_class, storeys, wall).into_iter().flat_map(|(id, case)| evaluate_case(id, &case)).collect()
}
