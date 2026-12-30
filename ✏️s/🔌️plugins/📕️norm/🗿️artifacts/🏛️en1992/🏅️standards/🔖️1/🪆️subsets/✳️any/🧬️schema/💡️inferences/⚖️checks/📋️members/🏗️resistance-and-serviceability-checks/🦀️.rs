//! 🏗️ Resistance and serviceability checks: the ultimate resistances, the crack width, the reinforcement limits, the deflection and the serviceability stress limits of the member evaluation. See [`super`].

use semio_s_artifact_norm_en1992_checks_evidence::{catalogue_registry::evaluate_outcomes, missing_inputs::{member_zero_note, missing_input, missing_punching_input, noted}, area_m2, clause_11, force_n, l, length_m, member_path, member_ref, moment_nm, na_de, ndps, part_11, part_1_1, stress_pa, unsourced};
use semio_s_artifact_norm_en1992_checks_specials::*;
use semio_s_artifact_norm_en1992_model::{En1992Snapshot, MemberKind, RcMember, SupportCondition};
use semio_s_plugin_norm_compliance::{record_ndp_reads, within_limit, AnnexChoice, CheckBuilder, CheckResult, CheckStatus, LocalizedCopy, Quantity, QuantityKind, Remedy, Station, SubjectRef};

#[path = "../📉️effect-profile/🦀️.rs"]
mod effect_profile;
use effect_profile::Profile;

#[path = "../🔩️stud-layout/🦀️.rs"]
mod stud_layout;
use stud_layout::{stud_layout, StudLayout};

#[path = "../🕳️control-perimeter/🦀️.rs"]
mod control_perimeter;
use control_perimeter::{control_perimeter, local_factor};

const STATIONS: usize = 10;

/// 🔝 Whether a layer lies at the top face (top and compression layers, see [`member_section`]).
fn lies_at_top(layer: &semio_s_artifact_norm_en1992_model::BarLayer) -> bool {
    matches!(layer.position, semio_s_artifact_norm_en1992_model::BarPosition::Top | semio_s_artifact_norm_en1992_model::BarPosition::Compression)
}

/// 🌀 Distance (mm) from the concrete edge to the surface of the outermost longitudinal bar for the wall limit of EN 1992-1-1 6.3.2(1): the nominal cover is measured to the links (4.4.1), so the closed link diameter is added to it.
pub fn torsion_cover_mm(member: &RcMember) -> f64 {
    (member.cover + member.stirrups.as_ref().map_or(0.0, |s| s.diameter)) * 1000.0
}

/// 🌀 Lower bound `2 (c + φ_l / 2)` (mm) of the effective wall thickness: twice the distance between the edge and the centre of the longitudinal bar, with the link diameter in the cover. See EN 1992-1-1 6.3.2(1).
pub fn torsion_t_min_mm(member: &RcMember) -> f64 {
    2.0 * torsion_cover_mm(member) + member.longitudinal.iter().map(|l| l.diameter * 1000.0).fold(0.0, f64::max)
}

/// 🌀 The catalogue case of T-02 and T-04 for one member in one combination: the polygon section (with its hollow), cover, bar diameter, web, effective depth and longitudinal area of the face that `effect` bends, its own torsion and shear in N·mm and N, the truss inclination `cot` of its shear and its design situation; the member checks and the torsion diagrams of the scene read the same case. See EN 1992-1-1 6.3.2 and [`Case`].
pub fn torsion_case(member: &RcMember, face: &Face, annex: AnnexChoice, f_ck: f64, f_yk: f64, effect: &DesignEffects, cot: f64) -> Case {
    let ring = |hole: bool| -> (Vec<f64>, Vec<f64>) { face.sec.loops.iter().find(|l| l.hole == hole).map_or((Vec::new(), Vec::new()), |l| l.pts.iter().copied().unzip()) };
    let (outer, hollow, geo) = (ring(false), ring(true), &face.geo);
    let phi_l = member.longitudinal.iter().map(|l| l.diameter * 1000.0).fold(0.0, f64::max);
    let case = Case::new(&member.id, annex).with_n("fck", f_ck / 1e6).with_l("poly_y", &outer.0).with_l("poly_z", &outer.1).with_n("c", torsion_cover_mm(member)).with_n("phi_l", phi_l).with_n("bw", geo.b_w * 1e3).with_n("d", geo.d * 1e3).with_n("asl", geo.a_s * 1e6).with_n("t_ed", effect.t_ed.abs() * 1e3).with_n("v_ed", effect.v_ed.abs().max(1e-6)).with_n("cot_theta", cot).with_n("fyk", f_yk / 1e6).with_s("situation", if effect.is_accidental() { "accidental" } else { "persistent" });
    if hollow.0.is_empty() { case } else { case.with_l("hole_y", &hollow.0).with_l("hole_z", &hollow.1) }
}

/// 🌀 The entered links of a member, `None` without a diameter, a spacing or legs.
fn links_of(member: &RcMember) -> Option<&semio_s_artifact_norm_en1992_model::Stirrups> {
    member.stirrups.as_ref().filter(|s| s.spacing > 0.0 && s.diameter > 0.0 && s.legs > 0)
}

/// 🌀 The torsion ratios of one combination with its own torsion, shear, strut inclination and bending (EN 1992-1-1 6.3.2); a ratio is `None` without the input it needs.
struct TorsionState<'a> {
    effect: &'a DesignEffects,
    cot: f64,
    t_rd: f64,
    crushing: f64,
    links: Option<f64>,
    tension_chord: Option<f64>,
    compression_chord: Option<f64>,
    interaction: Option<f64>,
}

/// 🌀 The [`TorsionState`] of every ultimate and accidental combination with torsion.
fn torsion_states<'a>(member: &RcMember, sections: &Sections, annex: AnnexChoice, f_ck: f64, f_yk: f64, effects: &'a [DesignEffects]) -> Vec<TorsionState<'a>> {
    effects.iter().filter(|e| matches!(e.situation.as_str(), "uls" | "accidental") && e.t_ed != 0.0).map(|effect| {
        let face = sections.at(effect);
        let cot = shear_resistance(member, annex, f_ck, f_yk, &face.geo, effect).cot;
        let t_rd = face.sec.torsion_section(torsion_t_min_mm(member)).map_or(0.0, |t| part_1_1::torsion_t_rd_nm(f_ck, t.a_k * 1.0e-6, t.t_ef * 1.0e-3, annex, effect.is_accidental()));
        let case = torsion_case(member, face, annex, f_ck, f_yk, effect, cot);
        let ratio = |outcomes: &[Outcome], key: &str| outcomes.iter().find(|o| o.key == key).map(|o| o.utilization());
        let reinforced = {
            let (leg_mm2_per_mm, legs) = links_of(member).map_or((0.0, 1), |s| (std::f64::consts::PI * (s.diameter * 500.0).powi(2) / (s.spacing * 1e3), s.legs));
            let (tension_bars, compression_bars, tension_share) = torsion_chords(&face.sec);
            let f_ywd = f_yd(annex, f_yk / 1e6, effect.is_accidental());
            let shear_share = effect.v_ed.abs() / (face.geo.z() * 1e3 * f_ywd * cot) / f64::from(legs);
            let bending = face.flexure_ratio(effect.m_ed, effect.n_ed);
            evaluate_outcomes("T-02", &case.clone().with_n("asw_s_provided", (leg_mm2_per_mm - shear_share).max(1e-9)).with_n("asl_provided", tension_bars.max(1e-3)).with_n("asl_bending", tension_bars * bending).with_n("tension_share", tension_share).with_n("asl_compression_provided", compression_bars.max(1e-3))).ok()
        };
        let of_links = |key: &str| reinforced.as_ref().and_then(|o| ratio(o, key));
        TorsionState { effect, cot, t_rd, crushing: effect.t_ed.abs() / t_rd.max(1.0), links: of_links("util_links"), tension_chord: of_links("util_long"), compression_chord: of_links("util_long_comp"), interaction: evaluate_outcomes("T-04", &case).ok().and_then(|o| ratio(&o, "util_max")) }
    }).collect()
}

/// 🌀 The combination with the highest interaction T_Ed/T_Rd,max + V_Ed/V_Rd,max of its own torsion and shear with its catalogue case, `None` without torsion.
pub fn governing_torsion<'a>(member: &RcMember, sections: &Sections, annex: AnnexChoice, f_ck: f64, f_yk: f64, effects: &'a [DesignEffects]) -> Option<(&'a DesignEffects, Case)> {
    let states = torsion_states(member, sections, annex, f_ck, f_yk, effects);
    let state = states.iter().filter(|s| s.interaction.is_some()).max_by(|a, b| a.interaction.unwrap_or(0.0).total_cmp(&b.interaction.unwrap_or(0.0)))?;
    Some((state.effect, torsion_case(member, sections.at(state.effect), annex, f_ck, f_yk, state.effect, state.cot)))
}

/// 🧭 The chords of a section for the torsion longitudinal steel of EN 1992-1-1 6.3.2(3): the bar area (mm²) below and above the mid-height of the outer outline (tension chord below, as the bars of the flexure model) and the share of the outline perimeter below the mid-height, the part of ΣA_sl the tension chord carries in addition to its bending steel. Returns `(tension area, compression area, tension share)`.
pub fn torsion_chords(sec: &Sec) -> (f64, f64, f64) {
    let outer = sec.loops.iter().find(|l| !l.hole);
    let (lo, hi) = outer.map_or((0.0, 0.0), |l| l.pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |t, p| (t.0.min(p.1), t.1.max(p.1))));
    let mid = 0.5 * (lo + hi);
    let below = |accept: bool| -> f64 { sec.bars.iter().filter(|b| (b.z <= mid) == accept).map(|b| b.a).sum() };
    let share = outer.map_or(0.5, |l| {
        let n = l.pts.len();
        let (total, lower) = (0..n).fold((0.0, 0.0), |t, i| {
            let (p, q) = (l.pts[i], l.pts[(i + 1) % n]);
            let len = (q.0 - p.0).hypot(q.1 - p.1);
            let part = if (p.1 - mid).abs() < f64::EPSILON && (q.1 - mid).abs() < f64::EPSILON { 0.5 } else if (p.1 <= mid) == (q.1 <= mid) { if p.1 <= mid { 1.0 } else { 0.0 } } else { let f = (mid - p.1) / (q.1 - p.1); if p.1 <= mid { f } else { 1.0 - f } };
            (t.0 + len, t.1 + len * part)
        });
        if total > 0.0 { lower / total } else { 0.5 }
    });
    (below(true), below(false), share)
}

/// 📏 The catalogue case of the crack width (7.3.4) of one member under the quasi-permanent moment `m_qp` (N·m) and normal force `n_ed` (N, tension positive): the polygon section with hollow, the bars, the cover of the longitudinal bars (nominal cover and link), the equivalent diameter and the widest spacing of the tension bars (16 mm without bars), the steel modulus and the long-term action; the member check, its stations and the crack-width diagram of the scene read the same case. See EN 1992-1-1 7.3.4 and [`Case`].
pub fn crack_case(member: &RcMember, face: &Face, annex: AnnexChoice, f_ck: f64, e_s: f64, m_qp: f64, n_ed: f64) -> Case {
    let sec = &face.sec;
    let phi = sec.equivalent_diameter().or(member.longitudinal.first().map(|l| l.diameter * 1e3)).unwrap_or(16.0);
    let ring = |hole: bool| -> (Vec<f64>, Vec<f64>) { sec.loops.iter().find(|l| l.hole == hole).map_or((Vec::new(), Vec::new()), |l| l.pts.iter().copied().unzip()) };
    let (outer, hollow) = (ring(false), ring(true));
    let (bar_y, bar_z, bar_a): (Vec<f64>, Vec<f64>, Vec<f64>) = sec.bars.iter().fold((Vec::new(), Vec::new(), Vec::new()), |mut t, b| {
        t.0.push(b.y);
        t.1.push(b.z);
        t.2.push(b.a);
        t
    });
    let case = Case::new(&member.id, annex)
        .with_n("fck", f_ck / 1e6).with_l("poly_y", &outer.0).with_l("poly_z", &outer.1).with_l("bar_y", &bar_y).with_l("bar_z", &bar_z).with_l("bar_a", &bar_a)
        .with_n("c", torsion_cover_mm(member)).with_n("phi", phi).with_n("m_qp", m_qp.abs() * 1e3).with_n("n_ed", -n_ed).with_n("es", e_s / 1e6)
        .with_s("duration", "long");
    let case = sec.widest_spacing().map_or(case.clone(), |spacing| case.with_n("s", spacing));
    if hollow.0.is_empty() { case } else { case.with_l("hole_y", &hollow.0).with_l("hole_z", &hollow.1) }
}

/// ✂️ The shear resistance of a member in one combination with its own normal force (N, EN 1992-1-1 6.2.2 and 6.2.3).
struct ShearResistance {
    v_rd_c: f64,
    v_rd_s: f64,
    v_rd_max: f64,
    cot: f64,
    limit: f64,
    rank: f64,
}

/// ✂️ The resistance of `effect` with the factors of its situation and its rank |V_Ed| / max(V_Rd,c, V_Rd,cs): a force below V_Rd,c is held against V_Rd,c alone although the links would carry more, so the utilisation cannot order the combinations while the rank can and hides no failure.
fn shear_resistance(member: &RcMember, annex: AnnexChoice, f_ck: f64, f_yk: f64, geo: &Geo, effect: &DesignEffects) -> ShearResistance {
    let (b, d, z, asw_s, v_ed, accidental) = (geo.b_w, geo.d, geo.z(), member.asw_per_s(), effect.v_ed.abs(), effect.is_accidental());
    let params = na_de::AnnexParams::for_situation(annex, &effect.situation);
    let v_rd_c = part_1_1::shear_v_rd_c_n(b, d, geo.area, f_ck, geo.rho_l(), effect.n_ed, annex, accidental);
    let sigma_cp = if geo.area > 0.0 { (-effect.n_ed).max(0.0) / geo.area } else { 0.0 };
    let (v_rd_cs, cot) = part_1_1::shear_capacity_n(b, z, f_ck, f_yk, asw_s, sigma_cp, v_ed, annex, accidental);
    let v_rd_s = if asw_s > 0.0 { part_1_1::shear_v_rd_s_n(asw_s, z, params.f_yd_pa(f_yk), cot) } else { 0.0 };
    let v_rd_max = part_1_1::shear_v_rd_max_n(b, z, f_ck, cot, annex, accidental);
    let (limit, highest) = if asw_s > 0.0 { (if v_ed <= v_rd_c { v_rd_c } else { v_rd_cs }, v_rd_c.max(v_rd_cs)) } else { let plain = v_rd_c.min(0.5 * b * d * 0.6 * (1.0 - f_ck / 250.0e6) * params.f_cd_pa(f_ck)); (plain, plain) };
    ShearResistance { v_rd_c, v_rd_s, v_rd_max, cot, limit, rank: v_ed / highest.max(1.0) }
}

/// ✂️ The ultimate or accidental combination with the highest shear rank |V_Ed| / max(V_Rd,c, V_Rd,cs).
pub fn governing_shear<'a>(member: &RcMember, annex: AnnexChoice, f_ck: f64, f_yk: f64, sections: &Sections, effects: &'a [DesignEffects]) -> Option<&'a DesignEffects> {
    governing_design(effects, |e| shear_resistance(member, annex, f_ck, f_yk, &sections.at(e).geo, e).rank)
}

/// 🧵 What the bending row compares: the moments, the normal forces where the section cannot carry N_Ed at any moment, or the ratio where N_Ed needs a moment, see [`Face::flexure_ratio`].
fn flexure_measure(face: &Face, effect: &DesignEffects, m_rd: f64) -> (Quantity, Quantity) {
    if let Some((n, n_rd)) = face.axial_excess(effect.n_ed) {
        return (force_n(n), force_n(n_rd.max(1.0)));
    }
    if face.needed_moments(effect.n_ed).is_some() {
        return (Quantity::new(QuantityKind::Dimensionless, face.flexure_ratio(effect.m_ed, effect.n_ed)), Quantity::new(QuantityKind::Dimensionless, 1.0));
    }
    (moment_nm(effect.m_ed.abs()), moment_nm(m_rd))
}

/// 🧵 The explanation of a bending row whose normal force is beyond the resistance or needs a moment, `None` otherwise.
fn beyond_axial(face: &Face, effect: &DesignEffects) -> Option<LocalizedCopy> {
    if let Some((least, most)) = face.needed_moments(effect.n_ed) {
        let de = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", value / 1e3));
        return Some(l(
            &format!("The steel lies on one side, so N_Ed={:.1} kN needs a moment of {:.1} to {:.1} kNm; |M_Ed|={:.1} kNm (governing {}).", effect.n_ed / 1e3, least / 1e3, most / 1e3, effect.m_ed.abs() / 1e3, effect.combination_id),
            &format!("Die Bewehrung liegt einseitig, daher braucht N_Ed={} kN ein Moment von {} bis {} kNm; |M_Ed|={} kNm (maßgebend {}).", de(effect.n_ed), de(least), de(most), de(effect.m_ed.abs()), effect.combination_id),
        ));
    }
    let (n, n_rd) = face.axial_excess(effect.n_ed)?;
    let (kind_en, kind_de) = if effect.n_ed > 0.0 { ("tension", "Zugkraft") } else { ("compression", "Druckkraft") };
    let de = |force: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", force / 1e3));
    Some(l(
        &format!("The {kind_en} |N_Ed|={:.1} kN is beyond N_Rd={:.1} kN: the section cannot carry it at any moment (governing {}).", n / 1e3, n_rd / 1e3, effect.combination_id),
        &format!("Die {kind_de} |N_Ed|={} kN übersteigt N_Rd={} kN: Der Querschnitt kann sie bei keinem Moment aufnehmen (maßgebend {}).", de(n), de(n_rd), effect.combination_id),
    ))
}

/// 🏗 Checks the ultimate resistances, each with the combination that governs it and the resistance factors of its situation: bending by |M_Ed| / M_Rd(N_Ed), shear by its rank, every torsion check by its own ratio and punching by the larger utilisation of the two situations.
pub fn check_ultimate_resistances(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, f_ck: f64, f_yk: f64, sections: &Sections, effects: &[DesignEffects]) {
    let Some((uls, m_rd)) = governing_flexure(effects, "uls", sections) else {
        return;
    };
    let params = na_de::AnnexParams::for_situation(annex, &uls.situation);
    let ratio = sections.at(uls).flexure_ratio(uls.m_ed, uls.n_ed);
    let (demand, capacity) = flexure_measure(sections.at(uls), uls, m_rd);
    let mut flex = CheckResult::assess(format!("en1992.6.1.flexure.{}", member.id), part_11(), clause_11("§6.1"), member_ref(doc, member, &member_path(&member.id, "actions")), l("Bending with axial force", "Biegung mit Normalkraft")).remedies_attached_by("attach_minimal_remedies")
        .utilization(demand, capacity)
        .annex(annex)
        .explanation(beyond_axial(sections.at(uls), uls).unwrap_or_else(|| noted(&member_zero_note(member, "mK"), l(
            &format!("|M_Ed|={:.1} kNm ≤ M_Rd={:.1} kNm (α_cc={:.2}, governing {})", uls.m_ed.abs() / 1e3, m_rd / 1e3, params.alpha_cc, uls.combination_id),
            &format!("|M_Ed|={} kNm ≤ M_Rd={} kNm (α_cc={}, maßgebend {})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", uls.m_ed.abs() / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_rd / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", params.alpha_cc)), uls.combination_id),
        ))));
    let excess = sections.at(uls).axial_excess(uls.n_ed).is_some() || sections.at(uls).needed_moments(uls.n_ed).is_some();
    if let Some(profile) = Profile::of(member, uls) {
        let along = |s: f64| uls.m_ed * profile.relative_moment(s, uls.place);
        let stations: Vec<(f64, f64)> = (0..=STATIONS).map(|i| {
            let m = along(i as f64 / STATIONS as f64);
            let there = DesignEffects { m_ed: m, ..uls.clone() };
            (m.abs(), if sections.face(false, there.is_hogging()).is_some() { sections.at(&there).m_rd(there.n_ed) } else { m_rd })
        }).collect();
        flex = flex.sampled(STATIONS, |s| {
            let (m, m_rd) = stations[(s * STATIONS as f64).round() as usize];
            let station = Station::ratio_of(&[s], moment_nm(m), moment_nm(m_rd)).with(force_n(uls.n_ed));
            (if excess { ratio } else { station.utilization }, station.values)
        });
    } else if matches!(member.kind, MemberKind::Column | MemberKind::Wall | MemberKind::TensionMember) {
        flex = flex.stations([0.0, 1.0].map(|s| Station::new(&[s], ratio, vec![moment_nm(uls.m_ed.abs()), moment_nm(m_rd), force_n(uls.n_ed)])).to_vec());
    }
    out.push(ndps(flex.ndps(&uls.reads), &["ndp.en1992.m-01.alpha-cc-persistent", "ndp.en1992.m-01.alpha-ct", "ndp.en1992.m-01.gamma-c-persistent"]).build());
    if let Some((acc, m_rd)) = governing_flexure(effects, "accidental", sections) {
        let params = na_de::AnnexParams::for_situation(annex, &acc.situation);
        let (demand, capacity) = flexure_measure(sections.at(acc), acc, m_rd);
        let flex = CheckResult::assess(format!("en1992.6.1.flexure.acc.{}", member.id), part_11(), clause_11("§6.1"), member_ref(doc, member, &member_path(&member.id, "actions")), l("Accidental bending ACC-6.11", "Außergewöhnliche Biegung ACC-6.11")).remedies_attached_by("attach_minimal_remedies")
            .utilization(demand, capacity)
            .annex(annex)
            .explanation(beyond_axial(sections.at(acc), acc).unwrap_or_else(|| noted(&member_zero_note(member, "mK"), l(
                &format!("ACC-6.11: |M_Ed|={:.1} kNm ≤ M_Rd={:.1} kNm (γ_c={:.2}, γ_s={:.2}, {})", acc.m_ed.abs() / 1e3, m_rd / 1e3, params.gamma_c, params.gamma_s, acc.combination_id),
                &format!("Außergewöhnlich ACC-6.11: |M_Ed|={} kNm ≤ M_Rd={} kNm (γ_c={}; γ_s={}; {})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", acc.m_ed.abs() / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_rd / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", params.gamma_c)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", params.gamma_s)), acc.combination_id),
            ))));
        out.push(ndps(flex.ndps(&acc.reads), concrete_rows(true)).build());
    }

    let uv = record_ndp_reads(|| governing_shear(member, annex, f_ck, f_yk, sections, effects)).0.unwrap_or(uls);
    let ShearResistance { v_rd_c, v_rd_s, v_rd_max, cot, limit: v_limit, .. } = shear_resistance(member, annex, f_ck, f_yk, &sections.at(uv).geo, uv);
    let v_ed = uv.v_ed.abs();
    let mut shear = CheckResult::assess(format!("en1992.6.2.shear.{}", member.id), part_11(), clause_11("§6.2"), member_ref(doc, member, &member_path(&member.id, "actions")), l("Shear resistance", "Querkrafttragfähigkeit")).remedies_attached_by("attach_minimal_remedies")
        .utilization(force_n(v_ed), force_n(v_limit.max(1.0)))
        .annex(annex)
        .explanation(noted(&member_zero_note(member, "vK"), l(
            &format!("V_Ed={:.1} kN; V_Rd,c={:.1}, V_Rd,s={:.1}, V_Rd,max={:.1} kN; cotθ={:.2}; governing {}", v_ed / 1e3, v_rd_c / 1e3, v_rd_s / 1e3, v_rd_max / 1e3, cot, uv.combination_id),
            &format!("V_Ed={} kN; V_Rd,c={}, V_Rd,s={}, V_Rd,max={} kN; cotθ={}; maßgebend {}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_rd_c / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_rd_s / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_rd_max / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", cot)), uv.combination_id),
        )));
    if let Some(profile) = Profile::of(member, uv) {
        shear = shear.sampled(STATIONS, |s| {
            let station = Station::ratio_of(&[s], force_n(v_ed * profile.shear(s)), force_n(v_limit.max(1.0)));
            (station.utilization, station.values)
        });
    }
    out.push(ndps(shear.ndps(&uv.reads).ndps(concrete_rows(uv.is_accidental())), &["ndp.en1992.v-01.1", "ndp.en1992.v-02.1", "ndp.en1992.v-03.1", "ndp.en1992.v-03.2", "ndp.en1992.e-03.1"]).build());

    check_torsion(doc, member, out, annex, f_ck, f_yk, sections, effects);
    if let Some(missing) = missing_punching_input(doc, member, annex, effects.iter().any(|e| matches!(e.situation.as_str(), "uls" | "accidental") && e.v_ed_punch != 0.0)) {
        out.push(missing);
        return;
    }
    let heaviest = |situation: &str| governing_by(effects, situation, |e| e.v_ed_punch.abs());
    out.extend(worst_of_each(["uls", "accidental"].into_iter().filter_map(heaviest).map(|e| punching_checks(doc, member, annex, f_ck, f_yk, sections, e))));
}

/// 📚 The registry rows of the concrete strength in the design situation.
pub fn concrete_rows(accidental: bool) -> &'static [&'static str] {
    if accidental { &["ndp.en1992.m-01.alpha-cc-accidental", "ndp.en1992.m-01.gamma-c-accidental"] } else { &["ndp.en1992.m-01.alpha-cc-persistent", "ndp.en1992.m-01.gamma-c-persistent"] }
}

/// 🥇 Of the same checks for several combinations the governing one per check id, in the order of the first list; the first stays on a tie.
fn worst_of_each(lists: impl Iterator<Item = Vec<CheckResult>>) -> Vec<CheckResult> {
    lists.flatten().fold(Vec::new(), |mut worst: Vec<CheckResult>, check| {
        match worst.iter_mut().find(|w| w.id == check.id) {
            Some(known) if check.verdict_cmp(known).is_gt() => *known = check,
            Some(_) => {}
            None => worst.push(check),
        }
        worst
    })
}

/// 🌀 Checks torsion, its links and longitudinal steel and its interaction with shear, each with the combination of the highest ratio.
fn check_torsion(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, f_ck: f64, f_yk: f64, sections: &Sections, effects: &[DesignEffects]) {
    let states = record_ndp_reads(|| torsion_states(member, sections, annex, f_ck, f_yk, effects)).0;
    let read = |s: &TorsionState| {
        torsion_states(member, sections, annex, f_ck, f_yk, std::slice::from_ref(s.effect));
    };
    let Some(ut) = states.iter().max_by(|a, b| a.crushing.total_cmp(&b.crushing)) else { return };
    let dimensionless = |v: f64| Quantity::new(QuantityKind::Dimensionless, v);
    let (t_ed, t_rd) = (ut.effect.t_ed.abs(), ut.t_rd);
    read(ut);
    let tor = CheckResult::assess(format!("en1992.6.3.torsion.{}", member.id), part_11(), clause_11("§6.3"), member_ref(doc, member, &member_path(&member.id, "actions")), l("Torsion resistance", "Torsionstragfähigkeit")).remedies_attached_by("attach_minimal_remedies")
        .utilization(moment_nm(t_ed), moment_nm(t_rd.max(1.0)))
        .annex(annex)
        .explanation(noted(&member_zero_note(member, "tK"), l(
            &format!("Torsion check: T_Ed={:.2} kNm ≤ T_Rd={:.2} kNm (gov {})", t_ed / 1e3, t_rd / 1e3, ut.effect.combination_id),
            &format!("Torsionsnachweis: T_Ed={} kNm ≤ T_Rd={} kNm (maßgebend {})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", t_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", t_rd / 1e3)), ut.effect.combination_id),
        )));
    out.push(ndps(tor.ndps(&ut.effect.reads).ndps(concrete_rows(ut.effect.is_accidental())), &["ndp.en1992.t-04.1"]).build());
    let rows: [(fn(&TorsionState) -> Option<f64>, &str, &str, &str, &str, &str, &str, &str); 4] = [
        (|s| s.links, "en1992.6.3.torsion-links", "stirrups", "Torsion links (one leg after the shear share)", "Torsionsbügel (ein Schenkel nach Abzug des Querkraftanteils)", "Required over provided", "Erforderlich zu vorhanden", "§6.3.2(3), Eq. 6.28"),
        (|s| s.tension_chord, "en1992.6.3.torsion-longitudinal", "stirrups", "Torsion longitudinal steel in the tension chord (added to the bending steel)", "Torsionslängsbewehrung im Zuggurt (zusätzlich zur Biegebewehrung)", "Required over provided", "Erforderlich zu vorhanden", "§6.3.2(3), Eq. 6.28"),
        (|s| s.compression_chord, "en1992.6.3.torsion-longitudinal-compression", "stirrups", "Torsion longitudinal steel in the compression chord", "Torsionslängsbewehrung im Druckgurt", "Required over provided", "Erforderlich zu vorhanden", "§6.3.2(3), Eq. 6.28"),
        (|s| s.interaction, "en1992.6.3.interaction", "actions", "Combined torsion and shear", "Torsion und Querkraft kombiniert", "T_Ed/T_Rd,max + V_Ed/V_Rd,max", "T_Ed/T_Rd,max + V_Ed/V_Rd,max", "§6.3.2"),
    ];
    for (ratio, id, field, en, de, what_en, what_de, clause) in rows {
        let Some((u, s)) = states.iter().filter_map(|s| Some((ratio(s)?, s))).max_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
        read(s);
        let (t, v, e) = (s.effect.t_ed.abs() / 1e3, s.effect.v_ed.abs() / 1e3, &s.effect.combination_id);
        if id == "en1992.6.3.torsion-links" && links_of(member).is_none() {
            let target = member_ref(doc, member, &member_path(&member.id, field));
            let check = CheckResult::assess(format!("{id}.{}", member.id), part_11(), clause_11(clause), target.clone(), l(en, de)).annex(annex);
            out.push(missing_input(check, CheckStatus::Fail, target, l(&format!("T_Ed={t:.2} kNm ({e}) needs closed links, but no links with a diameter, a spacing and legs are entered."), &format!("T_Ed={} kNm ({e}) braucht geschlossene Bügel, es sind aber keine Bügel mit Durchmesser, Abstand und Schnittigkeit angegeben.", semio_s_plugin_norm_compliance::german_number(format_args!("{t:.2}")))), l("Enter the diameter, the spacing and the legs of the links.", "Durchmesser, Abstand und Schenkelzahl der Bügel angeben.")));
            continue;
        }
        let result = CheckResult::assess(format!("{id}.{}", member.id), part_11(), clause_11(clause), member_ref(doc, member, &member_path(&member.id, field)), l(en, de)).remedies_attached_by("attach_minimal_remedies")
            .utilization(dimensionless(u), dimensionless(1.0))
            .annex(annex)
            .explanation(noted(&member_zero_note(member, "tK"), l(
                &format!("{what_en} = {u:.3} ≤ 1 (T_Ed={t:.2} kNm with V_Ed={v:.1} kN, cot θ={:.2}, governing {e})", s.cot),
                &format!("{what_de} = {} ≤ 1 (T_Ed={} kNm mit V_Ed={} kN, cot θ={}, maßgebend {e})", semio_s_plugin_norm_compliance::german_number(format_args!("{u:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{t:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{v:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", s.cot))),
            )));
        out.push(ndps(result.ndps(&s.effect.reads).ndps(concrete_rows(s.effect.is_accidental())), &["ndp.en1992.t-04.1"]).build());
    }
}

/// 🕳️ Effective depth (m) over the column under the largest column load of the ultimate combinations, the d of the control perimeters, see [`Sections::over_column`].
pub fn punching_depth(sections: &Sections, effects: &[DesignEffects]) -> f64 {
    governing_by(effects, "uls", |e| e.v_ed_punch.abs()).map_or(sections.sagging().geo.d, |e| sections.over_column(e).unwrap_or(sections.at(e)).geo.d)
}

/// 🕳️ The note of a punching row of a slab without top steel over the column.
const TOP_STEEL_MISSING: (&str, &str) = (
    " No top layer is entered: over the column the top steel is in tension, and the bottom steel stands in for it, so a held limit is not verified.",
    " Es ist keine obere Lage eingegeben: Über der Stütze liegt die Zugbewehrung oben, die untere Bewehrung steht stellvertretend, daher ist ein eingehaltener Grenzwert nicht nachgewiesen.",
);

/// 🔖️ The note of a punching row on the numbers of EN 1992-1-1/A1:2014 or of the German annex that are not confirmed in print.
fn punching_unconfirmed(annex: AnnexChoice) -> (&'static str, &'static str) {
    match annex {
        AnnexChoice::En => (
            " Not confirmed in print: 0.4 ν f_cd at the column and at most 1.5 v_Rd,c with reinforcement (EN 1992-1-1/A1:2014).",
            " Nicht am Druck bestätigt: 0,4 ν f_cd an der Stütze und höchstens 1,5 v_Rd,c mit Bewehrung (EN 1992-1-1/A1:2014).",
        ),
        AnnexChoice::De => (
            " Not confirmed in print: factor 2.5 on the reinforcement of the first row (DIN EN 1992-1-1/NA, 6.4.5).",
            " Nicht am Druck bestätigt: Faktor 2,5 auf die Bewehrung der ersten Reihe (DIN EN 1992-1-1/NA, 6.4.5).",
        ),
    }
}

/// 🔩️ The note of a punching row whose reinforcement is entered as an area only.
const STUDS_MISSING: (&str, &str) = (
    ". The reinforcement is entered as an area without stud rows, so the outer perimeter and the layout are not verified",
    ". Die Bewehrung ist als Fläche ohne Dübelreihen eingegeben, daher sind der äußere Rundschnitt und die Anordnung nicht nachgewiesen",
);

/// 🎯 What the entered column moments mean for the β of a punching row: `Read` by the chosen method or not needed, `Beside` the simplified β with the β or refusal they give, `Missing` although the chosen method computes β from them.
#[derive(Clone, Copy)]
enum EnteredMoments {
    Read,
    Beside(Result<BetaOutcome, BetaRefusal>),
    Missing,
}

/// 🎯 Explains a punching row with its β beside the entered column moments; a row that passes only with the simplified β, or whose moments are missing, is `unverifiedBasis` and says what to enter or to show.
fn with_entered_moments(check: CheckBuilder, target: SubjectRef, (en, de): (String, String), beta: f64, moments: EnteredMoments, utilisation: impl Fn(f64) -> f64) -> CheckBuilder {
    let passes = |beta: f64| utilisation(beta) <= 1.0 + 1e-9;
    let conditions = l(
        "Only the simplified value lets this check pass; it holds when the lateral stability does not depend on frame action between slab and columns and the adjacent spans differ by at most 25 % (6.4.3(6)), which is not entered.",
        "Nur der vereinfachte Wert lässt diesen Nachweis bestehen; er gilt, wenn die Aussteifung nicht von der Rahmenwirkung zwischen Platte und Stützen abhängt und sich benachbarte Stützweiten um höchstens 25 % unterscheiden (6.4.3(6)), was nicht angegeben ist.",
    );
    let (note_en, note_de, open, why, action) = match moments {
        EnteredMoments::Read => return check.explanation(l(&en, &de)),
        EnteredMoments::Beside(Ok(outcome)) => {
            let (rule_en, rule_de) = outcome.rule.label();
            (
                format!("The entered column moments give β={:.2} [{rule_en}], the simplified method β={beta:.2}.", outcome.beta),
                format!("Die angegebenen Stützenmomente ergeben β={} [{rule_de}], die vereinfachte Methode β={}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", outcome.beta)), semio_s_plugin_norm_compliance::german_number(format_args!("{beta:.2}"))),
                outcome.beta > beta && !passes(outcome.beta),
                conditions,
                l("Compute β from the column moments or show that the conditions of 6.4.3(6) are met.", "β aus den Stützenmomenten berechnen oder nachweisen, dass die Bedingungen von 6.4.3(6) erfüllt sind."),
            )
        }
        EnteredMoments::Beside(Err(refusal)) => {
            let (why_en, why_de) = refusal.label();
            (
                format!("Column moments are entered beside the simplified β={beta:.2}. {why_en}"),
                format!("Neben dem vereinfachten β={} sind Stützenmomente angegeben. {why_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{beta:.2}"))),
                true,
                conditions,
                l("Show that the conditions of 6.4.3(6) are met for the entered moments.", "Nachweisen, dass die Bedingungen von 6.4.3(6) für die angegebenen Momente erfüllt sind."),
            )
        }
        EnteredMoments::Missing => (
            format!("β is computed from the column moments, but none is entered, so β={beta:.2} is only its lower bound."),
            format!("β wird aus den Stützenmomenten berechnet, es ist aber keines angegeben, daher ist β={} nur seine Untergrenze.", semio_s_plugin_norm_compliance::german_number(format_args!("{beta:.2}"))),
            true,
            l("The check is therefore not verified.", "Der Nachweis ist daher nicht geführt."),
            l("Enter the column moments or choose the simplified method for β.", "Stützenmomente angeben oder die vereinfachte Methode für β wählen."),
        ),
    };
    if !(open && passes(beta)) {
        return check.explanation(l(&format!("{en} {note_en}"), &format!("{de} {note_de}")));
    }
    check.status(CheckStatus::UnverifiedBasis).remedy(Remedy::advisory(target, action)).explanation(l(&format!("{en} {note_en} {}", why.en), &format!("{de} {note_de} {}", why.de)))
}

/// 🕳️ The punching checks of a flat slab under the column load of `up` with the resistance factors of its situation, empty for other members.
fn punching_checks(doc: &En1992Snapshot, member: &RcMember, annex: AnnexChoice, f_ck: f64, f_yk: f64, sections: &Sections, up: &DesignEffects) -> Vec<CheckResult> {
    let mut out = Vec::new();
    let over_column = sections.over_column(up);
    let (geo, accidental, v_punch) = (&over_column.unwrap_or(sections.at(up)).geo, up.is_accidental(), up.v_ed_punch.abs());
    let (d, rho, params) = (geo.d, geo.rho_l(), na_de::AnnexParams::for_situation(annex, &up.situation));
    let stated = |status: CheckStatus, field: &str, (en, de): (&str, &str), action: LocalizedCopy| {
        let target = member_ref(doc, member, &member_path(&member.id, field));
        let check = CheckResult::assess(format!("en1992.6.4.punching.{}", member.id), part_11(), clause_11("§6.4"), target.clone(), l("Punching shear", "Durchstanztragfähigkeit")).annex(annex);
        if v_punch > 0.0 { missing_input(check, status, target, l(en, de), action) } else { check.not_applicable(l(en, de)).build() }
    };
    let refused = |field: &str, reason: (&str, &str), action: LocalizedCopy| stated(CheckStatus::Fail, field, reason, action);
    let blocked = || l("Move or reduce the openings so that a control perimeter remains around the column.", "Öffnungen verschieben oder verkleinern, sodass ein Rundschnitt um die Stütze bleibt.");
    if matches!(member.kind, MemberKind::FlatSlab) {
        if let Some(p) = &member.punching {
            let pos = match p.column_position {
                semio_s_artifact_norm_en1992_model::ColumnPosition::Interior => Position::Interior,
                semio_s_artifact_norm_en1992_model::ColumnPosition::Edge => Position::Edge,
                semio_s_artifact_norm_en1992_model::ColumnPosition::Corner => Position::Corner,
                semio_s_artifact_norm_en1992_model::ColumnPosition::WallEnd => Position::Interior,
            };
            let bound = (p.column_position == semio_s_artifact_norm_en1992_model::ColumnPosition::WallEnd).then_some(WALL_END);
            let kept = |utilisation: f64| bound.is_none() || !within_limit(utilisation);
            let outcome = match if bound.is_some() { Ok(BetaOutcome { beta: 1.0, rule: BetaRule::LowerBound }) } else { part_1_1::punching_beta_of(p, d, v_punch, annex) } {
                Ok(outcome) => outcome,
                Err(refusal) => {
                    out.push(refused("punching.betaMethod", refusal.label(), l("Choose the simplified method for β.", "Vereinfachte Methode für β wählen.")));
                    return out;
                }
            };
            let beta = outcome.beta;
            let moments = match (outcome.rule == BetaRule::Simplified, p.moment_c1 != 0.0 || p.moment_c2 != 0.0) {
                _ if bound.is_some() => EnteredMoments::Read,
                (true, true) if v_punch > 0.0 => EnteredMoments::Beside(part_1_1::punching_beta_of_moments(p, d, v_punch)),
                (false, false) if v_punch > 0.0 => EnteredMoments::Missing,
                _ => EnteredMoments::Read,
            };
            let zero = member_zero_note(member, "vKPunch");
            let proven = bound.map_or(("", ""), |bound| bound.proven);
            let bottom_only = if over_column.is_none() { TOP_STEEL_MISSING } else { ("", "") };
            let with_note = |en: String, de: String| (format!("{en}{}{}{}", proven.0, zero.en, bottom_only.0), format!("{de}{}{}{}", proven.1, zero.de, bottom_only.1));
            let kept_open = |check: CheckBuilder, holds: bool| {
                if over_column.is_some() || !holds { return check; }
                check.status(CheckStatus::UnverifiedBasis).remedy(Remedy::advisory(member_ref(doc, member, &member_path(&member.id, "longitudinal")), l("Enter the top layer over the column.", "Die obere Lage über der Stütze eingeben.")))
            };
            let beta_target = || member_ref(doc, member, &member_path(&member.id, if matches!(moments, EnteredMoments::Missing) { "punching.momentC1" } else { "punching.betaMethod" }));
            let (rule_en, rule_de) = outcome.rule.label();
            let u0_full = u0_rect(pos, p.column_width * 1e3, p.column_depth * 1e3, d * 1e3) / 1e3;
            if u0_full <= 0.0 || d <= 0.0 {
                let field = if d <= 0.0 { "effectiveDepth" } else { "punching.columnWidth" };
                out.push(refused(field, ("The column size (c_1, c_2) or the effective depth d is 0, so no perimeter can carry the punching force.", "Die Stützenabmessungen (c_1, c_2) oder die statische Nutzhöhe d sind 0, daher kann kein Rundschnitt die Durchstanzkraft aufnehmen."), l("Enter the column size and the effective depth.", "Stützenabmessungen und statische Nutzhöhe angeben.")));
                return out;
            }
            let rects: Vec<OpeningRect> = member.openings.iter().map(|o| OpeningRect { x: o.x, y: o.y, width: o.width, depth: o.depth }).collect();
            let wedges = match effective_wedges(p.column_width, p.column_depth, d, &rects) {
                Ok(wedges) => wedges,
                Err(refusal) => {
                    out.push(refused("openings", refusal.label(), blocked()));
                    return out;
                }
            };
            let u1_full = u1_rect(pos, p.column_width * 1e3, p.column_depth * 1e3, d * 1e3, 0.0, 0.0) / 1e3;
            let u1_lost = if wedges.is_empty() { 0.0 } else { perimeter_lengths(pos, p.column_width, p.column_depth, 2.0 * d, &wedges).1 };
            let u1 = u1_full - u1_lost;
            if u1 <= 1e-9 {
                out.push(refused("openings", OpeningRefusal::NoEffectivePerimeter.label(), blocked()));
                return out;
            }
            let u0_over_d = u0_full / d.max(1e-6);
            let u0 = u0_full - if wedges.is_empty() { 0.0 } else { perimeter_lengths(pos, p.column_width, p.column_depth, 0.0, &wedges).1 };
            if u0 <= 1e-9 {
                out.push(refused("openings", OpeningRefusal::NoEffectivePerimeter.label(), blocked()));
                return out;
            }
            let v_rd_c_pa = part_1_1::punching_v_rd_c_pa(f_ck, d, rho, annex, pos, if bound.is_some() { f64::INFINITY } else { u0_over_d }, accidental);
            let v_rd_max_pa = part_1_1::punching_v_rd_max_pa(v_rd_c_pa, f_ck, annex, accidental);
            let v_ed_pa = if u1 * d > 0.0 { beta * v_punch / (u1 * d) } else { 0.0 };
            let v_ed_ref = if matches!(annex, AnnexChoice::De) { v_ed_pa } else { beta * v_punch / (u0 * d) };
            let fywd_ef = (ndp(annex, "ndp.en1992.punch-fywd-ef-base") * 1.0e6 + ndp(annex, "ndp.en1992.punch-fywd-ef-slope") * d * 1.0e3 * 1.0e6).min(params.f_yd_pa(f_yk));
            let asw = member.stud_asw().unwrap_or(p.asw);
            let s_r = member.stud_radial_spacing().unwrap_or(0.75 * d);
            let without_studs = asw > 0.0 && member.stud_reach().is_none() && v_ed_pa > v_rd_c_pa;
            let v_rd_cs_pa = if asw > 0.0 {
                ndp(annex, "ndp.en1992.punch-cs-vrdc-factor") * v_rd_c_pa + ndp(annex, "ndp.en1992.punch-cs-asw-factor") * (d / s_r) * asw / first_row_factor(annex) * fywd_ef / (u1 * d).max(1e-9)
            } else {
                v_rd_c_pa
            }.min(punching_cs_limit(annex) * v_rd_c_pa);
            let punch = CheckResult::assess(format!("en1992.6.4.punching.{}", member.id), part_11(), clause_11("§6.4"), member_ref(doc, member, &member_path(&member.id, "punching")), l("Punching shear", "Durchstanztragfähigkeit")).remedies_attached_by("attach_minimal_remedies")
                .utilization(stress_pa(v_ed_pa), stress_pa(v_rd_cs_pa.max(1.0)))
                .annex(annex);
            let mut punch = with_entered_moments(
                punch,
                beta_target(),
                with_note(
                    format!("Punching: v_Ed={:.2} MPa (β={:.2} [{}], u₁={:.2} m less {:.2} m between the opening tangents, u₀/d={:.2}) ≤ v_Rd,c={:.2} MPa; A_sw per perimeter={:.0} mm², s_r={:.0} mm ({}){}", v_ed_pa / 1e6, beta, rule_en, u1, u1_lost, u0_over_d, v_rd_cs_pa / 1e6, asw * 1e6, s_r * 1e3, up.combination_id, if without_studs { STUDS_MISSING.0 } else { "" }) + if asw > 0.0 { punching_unconfirmed(annex).0 } else { "" },
                    format!("Durchstanzen: v_Ed={} MPa (β={} [{}], u₁={} m abzüglich {} m zwischen den Öffnungstangenten, u₀/d={}) ≤ v_Rd,c={} MPa; A_sw je Rundschnitt={:.0} mm², s_r={:.0} mm ({}){}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", v_ed_pa / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", beta)), rule_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", u1)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", u1_lost)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", u0_over_d)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", v_rd_cs_pa / 1e6)), asw * 1e6, s_r * 1e3, up.combination_id, if without_studs { STUDS_MISSING.1 } else { "" }) + if asw > 0.0 { punching_unconfirmed(annex).1 } else { "" },
                ),
                beta,
                moments,
                |b| v_ed_pa / beta * b / v_rd_cs_pa.max(1.0),
            );
            let punch_holds = within_limit(v_ed_pa / v_rd_cs_pa.max(1.0));
            punch = kept_open(punch, punch_holds);
            if without_studs && punch_holds {
                punch = punch.status(CheckStatus::UnverifiedBasis).remedy(Remedy::advisory(member_ref(doc, member, &member_path(&member.id, "studRows")), l("Enter the stud rows, so that the perimeter outside them is verified.", "Dübelreihen eingeben, damit der Rundschnitt außerhalb nachgewiesen wird.")));
            }
            if bound.is_none() && u1 > 0.0 && d > 0.0 {
                let base = v_punch / (u1 * d);
                let stations = control_perimeter(p.column_position, p.column_width, p.column_depth, d, member.span, &wedges)
                    .into_iter()
                    .map(|q| {
                        let v = base * local_factor(p.column_position, beta, q.lever);
                        Station::ratio_of(&[q.x, q.y], stress_pa(v), stress_pa(v_rd_cs_pa.max(1.0)))
                    })
                    .collect();
                punch = punch.field("punching-perimeter", stations);
            }
            if kept(v_ed_pa / v_rd_cs_pa.max(1.0)) {
                out.push(ndps(punch.ndps(&up.reads).ndps(concrete_rows(accidental)), &["ndp.en1992.p-03.1", "ndp.en1992.p-03.2", "ndp.en1992.p-03.3", "ndp.en1992.p-04.1", "ndp.en1992.punch-small-u0.limit", "ndp.en1992.punch-small-u0.slope", "ndp.en1992.punch-small-u0.offset", "ndp.en1992.punch-small-u0.floor"]).build());
            } else {
                out.push(stated(CheckStatus::UnverifiedBasis, "punching.columnPosition", WALL_END.open, l("Verify the punching of the wall end separately.", "Das Durchstanzen am Wandende gesondert nachweisen.")));
            }
            let pmax = CheckResult::assess(format!("en1992.6.4.punching-max.{}", member.id), part_11(), clause_11("§6.4.5"), member_ref(doc, member, &member_path(&member.id, "punching")), l("Punching crushing limit", "Durchstanzen Druckstrebe")).remedies_attached_by("attach_minimal_remedies")
                .utilization(stress_pa(v_ed_ref), stress_pa(v_rd_max_pa.max(1.0)))
                .annex(annex);
            let pmax = with_entered_moments(pmax, beta_target(), with_note("Punching strut: v_Ed ≤ v_Rd,max (EN 0.4 ν f_cd at u₀, DE-NA 1.4·v_Rd,c at u₁)".to_string() + if annex == AnnexChoice::En { punching_unconfirmed(annex).0 } else { "" }, "Durchstanz-Druckstrebe: v_Ed ≤ v_Rd,max (EN 0,4 ν f_cd an u₀, DE-NA 1,4·v_Rd,c an u₁)".to_string() + if annex == AnnexChoice::En { punching_unconfirmed(annex).1 } else { "" }), beta, moments, |b| v_ed_ref / beta * b / v_rd_max_pa.max(1.0));
            let pmax = kept_open(pmax, within_limit(v_ed_ref / v_rd_max_pa.max(1.0)));
            if kept(v_ed_ref / v_rd_max_pa.max(1.0)) {
                out.push(ndps(pmax.ndps(&up.reads).ndps(concrete_rows(accidental)), &["ndp.en1992.p-03.3", "ndp.en1992.p-04.1", "ndp.en1992.p-05.1"]).build());
            }
            if let Some(outer) = member.stud_reach() {
                let u_of = |beta: f64| beta * v_punch / (v_rd_c_pa.max(1.0) * d);
                let a_of = |u: f64| if wedges.is_empty() { offset_of_perimeter(pos, p.column_width, p.column_depth, u) } else { offset_of_effective_perimeter(pos, p.column_width, p.column_depth, u, &wedges) };
                let (u_out, a_out) = (u_of(beta), a_of(u_of(beta)));
                let reach = outer + k_out(annex) * d;
                let uout = CheckResult::assess(format!("en1992.6.4.uout.{}", member.id), part_11(), clause_11("§6.4.5"), member_ref(doc, member, &member_path(&member.id, "studRows")), l("Outer control perimeter beyond the studs", "Äußerer Rundschnitt außerhalb der Dübel")).remedies_attached_by("attach_minimal_remedies")
                    .utilization(Quantity::new(QuantityKind::Dimensionless, a_out.max(0.0) / reach.max(1e-6)), Quantity::new(QuantityKind::Dimensionless, 1.0))
                    .annex(annex);
                let uout = with_entered_moments(
                    uout,
                    beta_target(),
                    with_note(
                        format!("u_out = β V_Ed/(v_Rd,c d) = {:.2} m reaches {:.0} mm from the column face; the outermost stud at {:.0} mm plus k d = {:.0} mm must cover it", u_out, a_out * 1e3, outer * 1e3, reach * 1e3),
                        format!("u_out = β V_Ed/(v_Rd,c d) = {} m reicht {:.0} mm von der Stützenkante; der äußerste Dübel bei {:.0} mm plus k d = {:.0} mm muss ihn abdecken", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", u_out)), a_out * 1e3, outer * 1e3, reach * 1e3),
                    ),
                    beta,
                    moments,
                    |b| a_of(u_of(b)).max(0.0) / reach.max(1e-6),
                );
                let uout = kept_open(uout, within_limit(a_out.max(0.0) / reach.max(1e-6)));
                if kept(a_out.max(0.0) / reach.max(1e-6)) {
                    out.push(ndps(uout.ndps(&up.reads).ndps(concrete_rows(accidental)), &["ndp.en1992.punch-k-out", "ndp.en1992.p-04.1"]).build());
                }
            }
            if let Some(row) = member.stud_rows.iter().find(|r| r.count > 1 && r.diameter > 0.0 && r.spacing_radial <= 0.0) {
                let target = member_ref(doc, member, &member_path(&member.id, &format!("studRows[id={}].spacingRadial", row.id)));
                let check = CheckResult::assess(format!("en1992.9.4.3.studs.{}", member.id), part_11(), clause_11("§9.4.3"), target.clone(), l("Shear stud layout", "Dübelanordnung")).annex(annex);
                out.push(missing_input(check, CheckStatus::Fail, target, l(&format!("Stud row {} has several studs but no radial spacing (s_r = 0).", row.id), &format!("Dübelreihe {} hat mehrere Dübel, aber keinen radialen Abstand (s_r = 0).", row.id)), l("Enter the radial spacing of the studs.", "Radialen Abstand der Dübel angeben.")));
            } else if let Some(layout) = stud_layout(member, pos, p.column_width, p.column_depth, d) {
                let judged = if bound.is_some() { StudLayout { s_t: 0.0, outside: false, ..layout.clone() } } else { layout.clone() };
                let (utilisation, worst) = (judged.utilisation(d), judged.governing(d));
                let worst_de = if worst == "slab edge" { "Plattenrand" } else { worst };
                let (beside_en, beside_de) = if bound.is_some() { (" [s_t is not judged at a wall end.]", " [s_t wird am Wandende nicht beurteilt.]") } else { ("", "") };
                let studs = CheckResult::assess(format!("en1992.9.4.3.studs.{}", member.id), part_11(), clause_11("§9.4.3"), member_ref(doc, member, &member_path(&member.id, "studRows")), l("Shear stud layout", "Dübelanordnung")).remedies_attached_by("attach_minimal_remedies")
                    .utilization(Quantity::new(QuantityKind::Dimensionless, utilisation), Quantity::new(QuantityKind::Dimensionless, 1.0))
                    .annex(annex)
                    .explanation(l(
                        &format!("Studs: {} rows x up to {} studs, s_0={:.0} mm (0.3 d … 0.5 d), s_r={:.0} mm (≤ 0.75 d), s_t={:.0} mm (≤ {:.1} d at r={:.0} mm); governing {}{beside_en}", layout.rows, layout.studs_per_row, layout.s0 * 1e3, layout.s_r * 1e3, layout.s_t * 1e3, layout.st_limit_factor, layout.s_t_radius * 1e3, worst),
                        &format!("Dübel: {} Reihen x bis zu {} Dübel, s_0={:.0} mm (0,3 d … 0,5 d), s_r={:.0} mm (≤ 0,75 d), s_t={:.0} mm (≤ {} d bei r={:.0} mm); maßgebend {}{beside_de}", layout.rows, layout.studs_per_row, layout.s0 * 1e3, layout.s_r * 1e3, layout.s_t * 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", layout.st_limit_factor)), layout.s_t_radius * 1e3, worst_de),
                    ));
                if kept(utilisation) {
                    out.push(ndps(studs, &["ndp.en1992.p-04.1"]).build());
                }
            }
        }
    }
    out
}

/// 🎯 The combinations of a serviceability situation that can govern a stress or a width of the section: all of them for a section with tendons, whose response does not grow with the moment, else the [`undominated`] ones.
fn service<'a>(effects: &'a [DesignEffects], sit: &str, sections: &Sections) -> Vec<&'a DesignEffects> {
    if sections.sagging().sec.tendons.is_empty() { undominated(effects, sit) } else { effects.iter().filter(|e| e.situation == sit).collect() }
}

/// 🥇 The combination with the largest `value` and that value; ties go to the last.
fn worst<'a>(effects: Vec<&'a DesignEffects>, value: impl Fn(&DesignEffects) -> f64) -> Option<(&'a DesignEffects, f64)> {
    effects.into_iter().map(|e| (e, value(e))).max_by(|a, b| a.1.total_cmp(&b.1))
}

/// 🪓 Whether a characteristic combination cracks the section at `s = x / L` on the face in tension of a hogging or sagging moment, each with its own normal force: |M| > M_cr(N); `None` when no characteristic effect is entered. Cracks do not close again, so the quasi-permanent crack width counts on it.
pub fn cracked_before(member: &RcMember, sections: &Sections, effects: &[DesignEffects], s: f64, hogging: bool) -> Option<bool> {
    let entered: Vec<&DesignEffects> = effects.iter().filter(|e| e.situation == "sls_char" && (e.m_ed != 0.0 || e.n_ed != 0.0)).collect();
    let face = sections.face(false, hogging).filter(|_| !entered.is_empty())?;
    let cracking = face.sec.cracking_moments();
    Some(entered.iter().any(|e| {
        let share = Profile::of(member, e).map_or(if at_support(member.support, e.place) == at_support(member.support, s) { 1.0 } else { 0.0 }, |p| p.relative_moment(s, e.place));
        let there = DesignEffects { m_ed: e.m_ed * share, ..(*e).clone() };
        there.is_hogging() == hogging && there.m_ed.abs() * 1.0e3 > cracking(-there.n_ed).0
    }))
}

/// 📏 Crack width w_k (m) of `face` under the moment `m` (N·m) and normal force `n_ed` (N, tension positive) and why it is cracked, with `cracked` from [`cracked_before`]: 0 for an uncracked section, infinite where the entry refuses the case.
fn crack_width_m(member: &RcMember, face: &Face, annex: AnnexChoice, f_ck: f64, e_s: f64, m: f64, n_ed: f64, cracked: Option<bool>) -> (f64, Option<Cracking>) {
    match crack_width_after(&crack_case(member, face, annex, f_ck, e_s, m, n_ed), |_| cracked) {
        Ok(k) => (k.wk / 1e3, Some(k.cracking)),
        Err(e) if e.code == UNCRACKED => (0.0, None),
        Err(_) => (f64::INFINITY, None),
    }
}

/// 📏 The quasi-permanent combination with the largest crack width and that width (m).
pub fn governing_crack<'a>(member: &RcMember, sections: &Sections, annex: AnnexChoice, f_ck: f64, e_s: f64, effects: &'a [DesignEffects]) -> Option<(&'a DesignEffects, f64)> {
    worst(service(effects, "sls_qp", sections), |e| crack_width_m(member, sections.at(e), annex, f_ck, e_s, e.m_ed, e.n_ed, cracked_before(member, sections, effects, e.place, e.is_hogging())).0)
}

/// 🪓 Checks the crack width of the quasi-permanent combination that opens the widest crack, in a section cracked by it or by a characteristic combination; without any characteristic effect the check says so and warns.
pub fn check_crack_width(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, f_ck: f64, e_s: f64, sections: &Sections, effects: &[DesignEffects]) {
    let Some((sls, w_k)) = governing_crack(member, sections, annex, f_ck, e_s, effects) else { return };
    let w_max = part_1_1::w_max_m(annex, member.exposure);
    let before = cracked_before(member, sections, effects, sls.place, sls.is_hogging());
    let cracking = if before.is_none() { Some(Cracking::NotEntered) } else { crack_width_m(member, sections.at(sls), annex, f_ck, e_s, sls.m_ed, sls.n_ed, before).1 };
    let (why, warum) = match cracking.filter(|c| *c != Cracking::Loaded).map(Cracking::reason) {
        Some((en, de)) => (format!("; {en}"), format!("; {de}")),
        None => Default::default(),
    };
    let mut crack = CheckResult::assess(format!("en1992.7.3.crack.{}", member.id), part_11(), clause_11("§7.3.4"), member_ref(doc, member, &member_path(&member.id, "actions")), l("Crack width", "Rissbreite")).remedies_attached_by("attach_minimal_remedies")
        .utilization(length_m(w_k), length_m(w_max))
        .annex(annex)
        .explanation(l(
            &format!("Crack width w_k={:.3} mm ≤ w_max={:.2} mm (SLS {}){why}", w_k * 1000.0, w_max * 1000.0, sls.combination_id),
            &format!("Rissbreite w_k={} mm ≤ w_max={} mm (GZG {}){warum}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", w_k * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", w_max * 1000.0)), sls.combination_id),
        ));
    if before.is_none() {
        crack = crack.status(CheckStatus::Warning);
    }
    if let Some(profile) = Profile::of(member, sls) {
        crack = crack.sampled(STATIONS, |s| {
            let there = DesignEffects { m_ed: sls.m_ed * profile.relative_moment(s, sls.place), ..sls.clone() };
            let w = sections.face(false, there.is_hogging()).map_or(0.0, |face| crack_width_m(member, face, annex, f_ck, e_s, there.m_ed, there.n_ed, cracked_before(member, sections, effects, s, there.is_hogging())).0);
            (w / w_max.max(1e-9), vec![length_m(w), length_m(w_max)])
        });
    }
    out.push(ndps(crack.ndps(&sls.reads), &["ndp.en1992.sl-06.1"]).build());
}

/// 🕸️ The statically determinate truss of a deep beam in the member plane: nodes `(x along the span, z up from the centroid)`, members `(from, to)` (tie first, then the two struts), their axial forces in N (tension positive), the point load in N, the required tie area in m², whether the load is accidental and the registry rows of the load combination. See EN 1992-1-1 6.5.
#[derive(Clone, Debug, PartialEq)]
pub struct DeepTruss {
    pub nodes: [(f64, f64); 3],
    pub members: [(usize, usize); 3],
    pub forces: Vec<f64>,
    pub load: f64,
    pub tie_area: f64,
    pub accidental: bool,
    pub reads: Vec<&'static str>,
}

/// 📐 Largest span-to-height ratio of a deep beam whose D-region is verified by the truss (6.5, 5.3.1(3)).
pub const DEEP_BEAM_RATIO: f64 = 3.0;

/// 🧮 The truss of a deep beam that asks for the largest tie area, see [`deep_beam_truss_under`].
pub fn deep_beam_truss(doc: &En1992Snapshot, m: &RcMember) -> Option<DeepTruss> {
    deep_beam_trusses(doc, m).into_iter().max_by(|a, b| a.tie_area.total_cmp(&b.tie_area))
}

/// 🧮 The trusses of a deep beam under the largest |V_Ed| of the ultimate and of the accidental combinations.
fn deep_beam_trusses(doc: &En1992Snapshot, m: &RcMember) -> Vec<DeepTruss> {
    let effects = combine_member_actions(m, &record_ndp_reads(|| doc.action_factors()).0);
    ["accidental", "uls"].into_iter().filter_map(|situation| deep_beam_truss_under(doc, m, governing_by(&effects, situation, |e| e.v_ed.abs())?)).collect()
}

/// 🧮 The truss of a deep beam (span not above [`DEEP_BEAM_RATIO`] times the height): the support nodes 0,15 h from the ends, the tie at the effective depth (0,1 h above the bottom without one), the top node at mid-span 0,1 h below the top; the point load is twice the |V_Ed| of `shear` and the tie area is its force over the f_yd of its situation. `None` for other members, without shear or reinforcement grade, or without a tie in tension.
fn deep_beam_truss_under(doc: &En1992Snapshot, m: &RcMember, shear: &DesignEffects) -> Option<DeepTruss> {
    if m.kind != MemberKind::Beam || m.span <= 0.0 || m.height <= 0.0 || m.span / m.height > DEEP_BEAM_RATIO {
        return None;
    }
    let load = 2.0 * shear.v_ed.abs();
    let steel = doc.reinforcement(&m.reinforcement_grade_id)?;
    if load <= 0.0 {
        return None;
    }
    let (l, h) = (m.span, m.height);
    let f_ck = doc.concrete(&m.concrete_grade_id)?.f_ck;
    let d = member_section(m, f_ck, steel.f_yk, steel.e_s, doc.annex, shear.is_accidental()).effective_depth().map_or(m.effective_depth, |d| d * 1e-3);
    let z_tie = if d > 0.0 && d < h { h / 2.0 - d } else { -h / 2.0 + 0.1 * h };
    let nodes = [(0.15 * h, z_tie), (l - 0.15 * h, z_tie), (l / 2.0, h / 2.0 - 0.1 * h)];
    let members = [(0usize, 1usize), (0, 2), (1, 2)];
    let (x, z): (Vec<f64>, Vec<f64>) = nodes.iter().copied().unzip();
    let forces = solve_truss(&x, &z, &members.map(|p| p.0), &members.map(|p| p.1), &[0.0, 0.0, 0.0], &[0.0, 0.0, -load], &[(0, 0), (0, 1), (1, 1)])?;
    let tie = forces.first().copied().filter(|f| *f > 0.0)?;
    Some(DeepTruss { nodes, members, forces: forces.clone(), load, tie_area: tie / (f_yd(doc.annex, steel.f_yk / 1.0e6, shear.is_accidental()) * 1.0e6), accidental: shear.is_accidental(), reads: shear.reads.clone() })
}

/// 🕸 Checks the strut-and-tie model of a deep beam, every element with the worse of the ultimate and the accidental truss.
pub fn check_strut_and_tie(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, f_ck: f64, geo: &Geo) {
    let mut trusses = deep_beam_trusses(doc, member);
    trusses.reverse();
    out.extend(worst_of_each(trusses.iter().map(|truss| truss_checks(doc, member, annex, f_ck, geo, truss))));
}

/// 🕸️ Why no truss row is a compliant verdict: the program sets the geometry, not the document.
fn own_truss() -> LocalizedCopy {
    l("The truss is a model of the program (supports 0.15 h from the ends, upper node 0.1 h below the top), not one of the document: no compliant verdict.", "Das Stabwerk ist ein Modell des Programms (Auflager 0,15 h von den Enden, oberer Knoten 0,1 h unter der Oberkante), nicht eines aus dem Dokument: kein Konformitätsnachweis.")
}

/// 🕸 The checks of one truss of a deep beam: the required tie area `F_td/f_yd` against the provided tension reinforcement (6.5.3, ST-02), the strut and the two nodes, all with the resistance factors of its situation.
fn truss_checks(doc: &En1992Snapshot, member: &RcMember, annex: AnnexChoice, f_ck: f64, geo: &Geo, truss: &DeepTruss) -> Vec<CheckResult> {
    let mut out = Vec::new();
    let tie = CheckResult::assess(format!("en1992.6.5.tie.{}", member.id), part_11(), clause_11("§6.5.3"), member_ref(doc, member, &member_path(&member.id, "longitudinal")), l("Strut-and-tie: tie reinforcement", "Stabwerkmodell: Zugband")).remedies_attached_by("attach_minimal_remedies")
        .utilization(area_m2(truss.tie_area), area_m2(geo.a_s.max(1e-9)))
        .annex(annex);
    let tie = unsourced(tie, within_limit(truss.tie_area / geo.a_s.max(1e-9)), l(
            &format!("Deep beam (L/h ≤ {:.0}): F = {:.1} kN, tie force {:.1} kN needs A_s,req = {:.0} mm² ≤ A_s,prov = {:.0} mm².", DEEP_BEAM_RATIO, truss.load / 1e3, truss.forces[0] / 1e3, truss.tie_area * 1e6, geo.a_s * 1e6),
            &format!("Wandartiger Träger (L/h ≤ {:.0}): F = {} kN, Zugbandkraft {} kN braucht A_s,erf = {:.0} mm² ≤ A_s,vorh = {:.0} mm².", DEEP_BEAM_RATIO, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", truss.load / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", truss.forces[0] / 1e3)), truss.tie_area * 1e6, geo.a_s * 1e6),
        ), own_truss());
    out.push(ndps(tie.ndps(&truss.reads), &[]).build().citing(&[]));
    let subject = || member_ref(doc, member, &member_path(&member.id, "bearingWidth"));
    let a_mm = member.bearing_width * 1.0e3;
    if a_mm <= 0.0 {
        for (id, clause, en, de) in [("en1992.6.5.strut", "§6.5.2", "Strut-and-tie: concrete strut", "Stabwerkmodell: Betondruckstrebe"), ("en1992.6.5.node-cct", "§6.5.4", "Strut-and-tie: support node CCT", "Stabwerkmodell: Auflagerknoten CCT"), ("en1992.6.5.node-ccc", "§6.5.4", "Strut-and-tie: load node CCC", "Stabwerkmodell: Lastknoten CCC")] {
            let check = CheckResult::assess(format!("{id}.{}", member.id), part_11(), clause_11(clause), subject(), l(en, de)).annex(annex);
            out.push(missing_input(check, CheckStatus::UnverifiedBasis, subject(), l("The bearing plate width a is not given; no strut width is assumed and the concrete is not verified.", "Die Auflagerplattenbreite a ist nicht angegeben; es wird keine Strebenbreite angenommen und der Beton ist nicht nachgewiesen."), l("Enter the bearing plate width.", "Auflagerplattenbreite angeben.")));
        }
        return out;
    }
    let ((x0, z0), (xa, za)) = (truss.nodes[0], truss.nodes[2]);
    let theta = (za - z0).atan2(xa - x0);
    let width_mm = a_mm * theta.sin();
    let b_mm = member.width * 1.0e3;
    let f_c = truss.forces[1].abs().max(truss.forces[2].abs());
    let base = Case::new(&member.id, annex).with_n("fck", f_ck / 1.0e6).with_s("situation", if truss.accidental { "accidental" } else { "persistent" });
    let strut_case = base.clone().with_s("kind", "cracked").with_n("strut_force", f_c).with_n("b", b_mm).with_n("w", width_mm);
    let reaction = truss.load / 2.0;
    let cct_case = base.clone().with_s("node", "CCT").with_n("sigma_c", reaction / (b_mm * a_mm));
    let ccc_case = base.with_s("node", "CCC").with_n("sigma_c", truss.load / (b_mm * a_mm));
    let ndp_strut = ["ndp.en1992.strut-cracked"];
    let ndp_node = ["ndp.en1992.node-k1", "ndp.en1992.node-k2"];
    for (id, clause, en, de, entry, case, ndp_ids, what_en, what_de) in [
        ("en1992.6.5.strut", "§6.5.2", "Strut-and-tie: concrete strut", "Stabwerkmodell: Betondruckstrebe", "ST-01", strut_case, &ndp_strut[..], format!("σ_c = F_c/(b w) with F_c = {:.1} kN, w = a sin θ = {:.0} mm, transverse tension assumed (0.6 ν' f_cd)", f_c / 1.0e3, width_mm), format!("σ_c = F_c/(b w) mit F_c = {} kN, w = a sin θ = {:.0} mm, Querzug angenommen (0,6 ν' f_cd)", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", f_c / 1.0e3)), width_mm)),
        ("en1992.6.5.node-cct", "§6.5.4", "Strut-and-tie: support node CCT", "Stabwerkmodell: Auflagerknoten CCT", "ST-03", cct_case, &ndp_node[..], format!("σ_c = R/(b a) with R = {:.1} kN under the support plate a = {:.0} mm (strut, tie and reaction meet)", reaction / 1.0e3, a_mm), format!("σ_c = R/(b a) mit R = {} kN unter der Auflagerplatte a = {:.0} mm (Strebe, Zugband und Auflagerkraft treffen sich)", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", reaction / 1.0e3)), a_mm)),
        ("en1992.6.5.node-ccc", "§6.5.4", "Strut-and-tie: load node CCC", "Stabwerkmodell: Lastknoten CCC", "ST-03", ccc_case, &ndp_node[..], format!("σ_c = F/(b a) with F = {:.1} kN under the load plate a = {:.0} mm (two struts and the load meet)", truss.load / 1.0e3, a_mm), format!("σ_c = F/(b a) mit F = {} kN unter der Lastplatte a = {:.0} mm (zwei Streben und die Last treffen sich)", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", truss.load / 1.0e3)), a_mm)),
    ] {
        let Ok(outcomes) = evaluate_outcomes(entry, &case) else { continue };
        let (Some(u), Some(lim)) = (outcomes.iter().find(|o| o.key == "util"), outcomes.iter().find(|o| o.key == "sigma_rd_max")) else { continue };
        let result = CheckResult::assess(format!("{id}.{}", member.id), part_11(), clause_11(clause), subject(), l(en, de)).remedies_attached_by("attach_minimal_remedies")
            .utilization(Quantity::new(QuantityKind::Dimensionless, u.utilization()), Quantity::new(QuantityKind::Dimensionless, 1.0))
            .annex(annex);
        let result = unsourced(result, within_limit(u.utilization()), l(&format!("{what_en}; σ_Rd,max = {:.2} N/mm².", lim.capacity / 1.0e6), &format!("{what_de}; σ_Rd,max = {} N/mm².", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", lim.capacity / 1.0e6)))), own_truss());
        out.push(ndps(result.ndps(&truss.reads).ndps(concrete_rows(truss.accidental)), ndp_ids).build().citing(&[]));
    }
    out
}

/// 🔩 Checks the minimum and maximum reinforcement: the whole longitudinal steel of columns (9.5.2) and walls (9.6.2), otherwise the tension steel (9.2.1) of the face with the least and with the most steel for what it needs, among the faces the ultimate combinations bend.
pub fn check_reinforcement_limits(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, f_ck: f64, f_yk: f64, sections: &Sections, effects: &[DesignEffects]) {
    let clause = match member.kind {
        MemberKind::Column => "§9.5.2",
        MemberKind::Wall => "§9.6.2",
        MemberKind::Beam | MemberKind::Slab | MemberKind::FlatSlab | MemberKind::RibbedSlab | MemberKind::TensionMember | MemberKind::Bridge | MemberKind::LiquidRetaining => "§9.2.1",
    };
    let pressed = governing_by(effects, "uls", |e| -e.n_ed).filter(|e| member.kind == MemberKind::Column && e.n_ed < 0.0);
    let steel: Vec<(f64, f64, f64, f64)> = sections
        .bent(effects)
        .into_iter()
        .map(|face| {
            let whole = face.sec.bars.iter().map(|bar| bar.a).sum::<f64>() * 1.0e-6;
            (if matches!(member.kind, MemberKind::Column | MemberKind::Wall) { whole } else { face.geo.a_s }, face.geo.area, face.geo.b_t, face.geo.d)
        })
        .collect();
    let needed = |area: f64, b_t: f64, d: f64| match member.kind {
        MemberKind::Column => part_1_1::column_a_s_min_m2(annex, pressed.map_or(0.0, |e| -e.n_ed), f_yk, area),
        MemberKind::Wall => part_1_1::wall_a_s_min_m2(annex, area),
        MemberKind::Beam | MemberKind::Slab | MemberKind::FlatSlab | MemberKind::RibbedSlab | MemberKind::TensionMember | MemberKind::Bridge | MemberKind::LiquidRetaining => part_1_1::a_s_min_m2(annex, f_ck, f_yk, b_t, d),
    };
    let row = |id: &str, en: &str, de: &str| CheckResult::assess(format!("{id}.{}", member.id), part_11(), clause_11(clause), member_ref(doc, member, &member_path(&member.id, "longitudinal")), l(en, de)).remedies_attached_by("attach_minimal_remedies").annex(annex);
    let explained = |check: CheckBuilder, holds: bool, text: LocalizedCopy| {
        if member.kind == MemberKind::TensionMember {
            unsourced(check, holds, text, l("The rule of beams stands in for the tension member.", "Die Regel für Balken steht stellvertretend für das Zugglied."))
        } else {
            check.explanation(text)
        }
    };
    if let Some((a_s, a_min)) = steel.iter().map(|&(a_s, area, b_t, d)| (a_s, needed(area, b_t, d))).min_by(|a, b| (a.0 / a.1).total_cmp(&(b.0 / b.1))) {
        let amin = explained(row("en1992.9.minas", "Minimum reinforcement", "Mindestbewehrung").minimum(area_m2(a_s), area_m2(a_min)), a_s > 0.0 && within_limit(a_min / a_s), l(
            &format!("Minimum steel: A_s={:.0} mm² ≥ A_s,min={:.0} mm².", a_s * 1e6, a_min * 1e6),
            &format!("Mindestbewehrung: A_s={:.0} mm² ≥ A_s,min={:.0} mm².", a_s * 1e6, a_min * 1e6),
        ));
        out.push(ndps(amin.ndps(pressed.map_or(&[][..], |e| e.reads.as_slice())), &[]).build().citing(&[]));
    }
    if let Some((a_s, a_max)) = steel.iter().map(|&(a_s, area, ..)| (a_s, part_1_1::a_s_max_m2(annex, member.kind, area).max(1e-9))).max_by(|a, b| (a.0 / a.1).total_cmp(&(b.0 / b.1))) {
        let amax = explained(row("en1992.9.maxas", "Maximum reinforcement", "Höchstbewehrung").utilization(area_m2(a_s), area_m2(a_max)), within_limit(a_s / a_max), l(
            &format!("Maximum steel: A_s={:.0} mm² ≤ A_s,max={:.0} mm².", a_s * 1e6, a_max * 1e6),
            &format!("Höchstbewehrung: A_s={:.0} mm² ≤ A_s,max={:.0} mm².", a_s * 1e6, a_max * 1e6),
        ));
        out.push(ndps(amax, &[]).build().citing(&[]));
    }
}

/// 📉 Checks the span to depth deflection limit: ρ of the provided tension steel (safe side), no compression steel, since Eq. 7.16b asks for the required one, which bending seldom needs, and σ_s = 310 MPa f_yk/500 for a stronger steel (7.4.2(2)).
pub fn check_deflection(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, f_ck: f64, f_yk: f64, face: &Face) {
    let geo = &face.geo;
    let (d, b_ref) = (geo.d, geo.b_c.max(geo.b_w));
    let rho = if b_ref * d > 0.0 { geo.a_s / (b_ref * d) } else { 0.0 };
    if member.span > 0.0 && matches!(member.kind, MemberKind::Beam | MemberKind::Slab | MemberKind::FlatSlab) {
        let flange = if geo.b_w > 0.0 && geo.b_c / geo.b_w > ndp(annex, "ndp.en1992.ld-flange-ratio") { ndp(annex, "ndp.en1992.ld-flange-factor") } else { 1.0 };
        let k = part_1_1::member_k(member.kind, member.support);
        let reach = part_1_1::long_span_factor(member.kind, member.span, member.deflection_sensitive);
        let lim_table = flange * reach * (500.0e6 / f_yk).min(1.0) * part_1_1::basic_ld_limit(k, f_ck, rho.max(1e-4), annex);
        let lim_de = part_1_1::de_ld_caps(k, member.span, member.deflection_sensitive);
        let lim = lim_table.min(lim_de);
        let ld = member.span / d.max(1e-6);
        let defl = CheckResult::assess(format!("en1992.7.4.ld.{}", member.id), part_11(), clause_11("§7.4.2"), member_ref(doc, member, &member_path(&member.id, "effectiveDepth")), l("Span-to-depth limit", "Biegeschlankheit l/d")).remedies_attached_by("attach_minimal_remedies")
            .utilization(Quantity::new(QuantityKind::Dimensionless, ld), Quantity::new(QuantityKind::Dimensionless, lim.max(1.0)))
            .annex(annex)
            .explanation(l(
                &format!("l/d={:.1} ≤ {:.1} (Table 7.4N={:.1}; DE K·35 / K²·150/l={:.1}; K={:.2}; sensitive={}; flange factor {:.1})", ld, lim, lim_table, lim_de, k, if member.deflection_sensitive { "yes" } else { "no" }, flange),
                &format!("l/d={} ≤ {} (Tab. 7.4N={}; DE K·35 / K²·150/l={}; K={}; empfindlich={}; Gurtfaktor {})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", ld)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", lim)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", lim_table)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", lim_de)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", k)), if member.deflection_sensitive { "ja" } else { "nein" }, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", flange))),
            ));
        out.push(ndps(defl, &["ndp.en1992.sl-07.1"]).build());
    }
}

/// 📅️ Age (d) at which drying begins for the shrinkage of the deflection: three days of curing.
const SHRINKAGE_START: f64 = 3.0;

/// 🌊️ The deflection of one quasi-permanent combination: the elastic line of its loads, the shrinkage curvature (1/m, Eq. 7.21), the bending stiffness (N m²), the creep coefficient, the cracked share ζ and the largest |w| (m) at the stations.
struct Deflection<'a> {
    effect: &'a DesignEffects,
    profile: Profile,
    phi: f64,
    zeta: f64,
    kappa_cs: f64,
    ei: f64,
    w_max: f64,
}

fn deflection_of<'a>(doc: &En1992Snapshot, member: &RcMember, concrete: &semio_s_artifact_norm_en1992_model::ConcreteGrade, e_s: f64, sections: &Sections, effects: &[DesignEffects], effect: &'a DesignEffects) -> Option<Deflection<'a>> {
    let face = sections.at(effect);
    let (profile, geo, m) = (Profile::of(member, effect)?, &face.geo, effect.m_ed.abs());
    let h0 = 2.0e3 * geo.area / geo.u.max(1e-9);
    let (humidity, cement) = (100.0 * member.relative_humidity.clamp(0.2, 1.0), format!("{:?}", doc.cement_type));
    let phi = creep_phi(concrete.f_ck / 1.0e6 + 8.0, humidity, h0, 28.0, 18_250.0, &cement);
    let e_eff = face.sec.c.ecm * 1.0e6 / (1.0 + phi);
    let mut cracked = face.sec.clone();
    cracked.c.ecm = e_eff / 1.0e6;
    cracked.es = e_s / 1.0e6;
    let state = cracked.elastic(m * 1.0e3, -effect.n_ed, false).filter(|e| e.x < geo.h * 1.0e3 - 1e-6);
    let i_2 = state.map_or(geo.i_y, |e| e.i_sec * 1.0e-12);
    let m_cr = face.sec.cracking(-effect.n_ed).0 / 1.0e3;
    let opened = m > m_cr || cracked_before(member, sections, effects, effect.place, effect.is_hogging()) == Some(true);
    let zeta = if opened { (1.0 - 0.5 * (m_cr / m.max(1e-9)).powi(2)).max(0.0) } else { 0.0 };
    let eps_cs = shrinkage(concrete.f_ck / 1.0e6, humidity, h0, 18_250.0, SHRINKAGE_START, &cement).2;
    let gross = cracked.gross_props();
    let steel_moment = |axis: f64| cracked.bars.iter().map(|b| b.a * (axis - b.z)).sum::<f64>() * 1.0e-9;
    let curvature = |axis: f64, inertia: f64| (eps_cs * e_s / e_eff * steel_moment(axis) / inertia.max(1e-18)).max(0.0);
    let kappa_cs = zeta * curvature(gross.z_top - state.map_or(gross.z_top - gross.zc, |e| e.x), i_2) + (1.0 - zeta) * curvature(gross.zc, geo.i_y);
    let ei = e_eff / ((1.0 - zeta) / geo.i_y + zeta / i_2.max(1e-18));
    let w_max = (0..=STATIONS).map(|i| profile.deflection(i as f64 / STATIONS as f64, ei, kappa_cs)).fold(0.0, f64::max);
    Some(Deflection { effect, profile, phi, zeta, kappa_cs, ei, w_max })
}

/// 🌊️ Checks the largest quasi-permanent deflection along the span, downwards or upwards, against `L/250` (7.4.1 (4), registry row `ndp.en1992.defl-limit-qp`): the elastic line of the loads of each combination and the support with creep (Annex B.1, 28 d, 50 years) the cracking interpolation of 7.4.3 (Eq. 7.18, `β = 0.5`), also for a section that only a characteristic combination has cracked, and the shrinkage curvature (7.4.3(6)).
pub fn check_deflection_profile(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, concrete: &semio_s_artifact_norm_en1992_model::ConcreteGrade, e_s: f64, sections: &Sections, effects: &[DesignEffects]) {
    let Some(Deflection { effect: sls, profile, phi, zeta, kappa_cs, ei, w_max }) = service(effects, "sls_qp", sections).into_iter().filter_map(|e| deflection_of(doc, member, concrete, e_s, sections, effects, e)).max_by(|a, b| a.w_max.total_cmp(&b.w_max)) else { return };
    let divisor = ndp(annex, "ndp.en1992.defl-limit-qp");
    let limit = (if matches!(member.support, SupportCondition::Cantilever) { 2.0 * member.span } else { member.span }) / divisor;
    let check = CheckResult::assess(format!("en1992.7.4.deflection.{}", member.id), part_11(), clause_11("§7.4.3"), member_ref(doc, member, &member_path(&member.id, "height")), l("Deflection along the span", "Durchbiegung entlang der Spannweite")).remedies_attached_by("attach_minimal_remedies")
        .utilization(length_m(w_max), length_m(limit.max(1e-9)))
        .annex(annex)
        .explanation(l(
            &format!("w_max={:.1} mm ≤ L/{divisor:.0}={:.1} mm (φ={:.2}, ζ={:.2}, EI={:.1} MNm², shrinkage curvature {:.2} 1/km, {})", w_max * 1e3, limit * 1e3, phi, zeta, ei / 1e6, kappa_cs * 1e3, sls.combination_id),
            &format!("w_max={} mm ≤ L/{divisor:.0}={} mm (φ={}, ζ={}, EI={} MNm², Schwindkrümmung {} 1/km, {})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", w_max * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", limit * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", phi)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", zeta)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", ei / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", kappa_cs * 1e3)), sls.combination_id),
        ))
        .sampled(STATIONS, |s| {
            let w = profile.deflection(s, ei, kappa_cs);
            (w / limit.max(1e-9), vec![length_m(w), length_m(limit)])
        });
    out.push(ndps(check.ndps(&sls.reads), &["ndp.en1992.defl-limit-qp"]).build());
}

/// ⚖ Checks the serviceability stress limits, each with the characteristic or quasi-permanent combination of the highest stress.
pub fn check_sls_stress_limits(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, f_ck: f64, f_yk: f64, sections: &Sections, effects: &[DesignEffects]) {
    let stresses = |e: &DesignEffects| -> (f64, f64) {
        let (Face { sec, geo, .. }, m, n) = (sections.at(e), e.m_ed.abs() * 1.0e3, -e.n_ed);
        sec.elastic(m, n, false).filter(|s| s.x < geo.h * 1.0e3 - 1e-6).or_else(|| sec.elastic(m, n, true)).map_or((f64::INFINITY, f64::INFINITY), |s| (s.sigma_s * 1.0e6, s.sigma_c * 1.0e6))
    };
    let characteristic: Vec<(&DesignEffects, (f64, f64))> = service(effects, "sls_char", sections).into_iter().map(|e| (e, stresses(e))).collect();
    if let Some((sc, (sig_s, _))) = characteristic.iter().copied().max_by(|a, b| a.1.0.total_cmp(&b.1.0)) {
        let lim_s = ndp(annex, "ndp.en1992.sigma-s-char") * f_yk;
        let ss = CheckResult::assess(format!("en1992.7.2.sigma-s.{}", member.id), part_11(), clause_11("§7.2"), member_ref(doc, member, &member_path(&member.id, "longitudinal")), l("SLS steel stress", "GZG Stahlspannung")).remedies_attached_by("attach_minimal_remedies")
            .utilization(stress_pa(sig_s), stress_pa(lim_s.max(1.0)))
            .annex(annex)
            .explanation(l(
                &format!("σ_s={:.0} MPa ≤ 0.8 f_yk={:.0} MPa (characteristic {})", sig_s / 1e6, lim_s / 1e6, sc.combination_id),
                &format!("σ_s={:.0} MPa ≤ 0,8 f_yk={:.0} MPa (charakteristisch {})", sig_s / 1e6, lim_s / 1e6, sc.combination_id),
            ));
        out.push(ndps(ss.ndps(&sc.reads), &["ndp.en1992.sl-02.1"]).build());
    }
    if let Some((sc, (_, sig_c))) = characteristic.iter().copied().max_by(|a, b| a.1.1.total_cmp(&b.1.1)) {
        let lim_c = c_char_factor(annex) * f_ck;
        let mut scc = CheckResult::assess(format!("en1992.7.2.sigma-c.{}", member.id), part_11(), clause_11("§7.2"), member_ref(doc, member, &member_path(&member.id, "concreteGradeId")), l("SLS concrete stress", "GZG Betondruckspannung")).remedies_attached_by("attach_minimal_remedies")
            .utilization(stress_pa(sig_c), stress_pa(lim_c.max(1.0)))
            .annex(annex)
            .explanation(l(
                &format!("σ_c={:.1} MPa ≤ {:.0}% f_ck={:.1} MPa (char {})", sig_c / 1e6, 60, lim_c / 1e6, sc.combination_id),
                &format!("σ_c={} MPa ≤ {:.0}% f_ck={} MPa (char {})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sig_c / 1e6)), 60, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", lim_c / 1e6)), sc.combination_id),
            ));
        scc = scc.explanation(l(
            &format!("Concrete stress σ_c={:.1} MPa ≤ 0.60 f_ck under characteristic SLS ({})", sig_c / 1e6, sc.combination_id),
            &format!("Betondruckspannung σ_c={} MPa ≤ 0,60 f_ck unter charakteristischer GZG ({})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sig_c / 1e6)), sc.combination_id),
        ));
        out.push(ndps(scc.ndps(&sc.reads), &["ndp.en1992.sl-02.1"]).build());
    }
    if let Some((qp, sig_c)) = worst(service(effects, "sls_qp", sections), |e| stresses(e).1) {
        let lim = ndp(annex, "ndp.en1992.sigma-c-qp") * f_ck;
        let qp_c = CheckResult::assess(format!("en1992.7.2.creep.{}", member.id), part_11(), clause_11("§7.2"), member_ref(doc, member, &member_path(&member.id, "concreteGradeId")), l("Quasi-permanent concrete stress", "Quasi-ständige Betondruckspannung")).remedies_attached_by("attach_minimal_remedies")
            .utilization(stress_pa(sig_c), stress_pa(lim.max(1.0)))
            .annex(annex)
            .explanation(l(
                &format!("σ_c={:.1} MPa ≤ 0.45 f_ck={:.1} MPa for linear creep ({})", sig_c / 1e6, lim / 1e6, qp.combination_id),
                &format!("σ_c={} MPa ≤ 0,45 f_ck={} MPa für lineares Kriechen ({})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sig_c / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", lim / 1e6)), qp.combination_id),
            ));
        out.push(ndps(qp_c.ndps(&qp.reads), &["ndp.en1992.sl-02.1"]).build());
    }
}

fn c_char_factor(annex: AnnexChoice) -> f64 {
    ndp(annex, "ndp.en1992.sigma-c-char")
}
