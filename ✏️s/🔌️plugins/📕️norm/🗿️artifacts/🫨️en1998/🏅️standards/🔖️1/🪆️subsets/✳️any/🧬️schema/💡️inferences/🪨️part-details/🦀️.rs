//! 🪨️ Part details: the liquefaction, pier, chord rotation, tower period and timber and masonry member checks whose constants are unverified NDPs of the registry. See [`super`].

use super::*;
use semio_s_plugin_norm_compliance::{ndp_number, record_ndp_reads};

type Member = semio_s_artifact_norm_en1998_model::En1998Member;

fn status_of(ok: bool) -> semio_s_plugin_norm_compliance::CheckStatus {
    if ok { semio_s_plugin_norm_compliance::CheckStatus::Pass } else { semio_s_plugin_norm_compliance::CheckStatus::Fail }
}

/// 🗼 Reports the fundamental period of a tower with a given stiffness EI and returns the period the design spectrum is read at.
pub fn tower_period(report: &mut CheckReport, annex: AnnexChoice, t: &semio_s_artifact_norm_en1998_model::En1998Tower, mass_kg: f64, plateau_period: f64) -> f64 {
    let fixed = part_6::uniform_cantilever_period_s(mass_kg, t.height_m, t.ei_nm2);
    let period = if t.base_rotational_stiffness_nm > 0.0 && fixed.is_finite() {
        semio_s_artifact_norm_en1998_schema::tower::modes(mass_kg, t.height_m, t.ei_nm2, t.base_rotational_stiffness_nm).and_then(|m| m.modes.first().map(|mode| mode.period_s)).unwrap_or(fixed)
    } else {
        fixed
    };
    if !period.is_finite() {
        return plateau_period;
    }
    report.push(
        CheckResult::assess(
            format!("en1998.6.{}.period", t.id),
            "DIN EN 1998-6",
            ClauseId::new("EN 1998-6", "6", "4.3"),
            SubjectRef::new(&t.id, format!("{}.eiNm2", id_sel("towers", &t.id)), lc(&t.id, &t.id)),
            lc("Fundamental period of the cantilever tower", "Grundperiode des Kragturms"),
        )
        .informative(Quantity::new(QuantityKind::Time, period))
        .annex(annex)
        .explanation(lc(
            &format!("T1 = 2π/(3.516·√(EI/(μ·H⁴))) = {period:.3} s with EI = {:.3e} N·m², M = {mass_kg:.0} kg, H = {:.1} m; the design spectrum is read at T1", t.ei_nm2, t.height_m),
            &format!("T1 = 2π/(3,516·√(EI/(μ·H⁴))) = {} s mit EI = {} N·m², M = {mass_kg:.0} kg, H = {} m; das Bemessungsspektrum wird bei T1 abgelesen", semio_s_plugin_norm_compliance::german_number(format_args!("{period:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3e}", t.ei_nm2)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", t.height_m))),
        ))
        .build(),
    );
    period
}

/// 🔧 Design chord rotation capacities of an assessment, the one after a retrofit with a source or the smaller of the entered and the derived value each (`part_3::design_capacities`), with the coefficients and the confidence factor they rest on.
pub struct ChordCapacity {
    pub yield_rad: f64,
    pub ultimate_rad: f64,
    pub yield_entered: bool,
    pub ultimate_entered: bool,
    pub yield_retrofit: bool,
    pub ultimate_retrofit: bool,
    pub member: Option<part_3::RcMember>,
    pub coefficients: part_3::AnnexA,
    pub cf: f64,
}

impl ChordCapacity {
    /// 🔧 Whether the capacity of the limit state is the one after the retrofit.
    fn retrofitted(&self, ls: &str) -> bool {
        if limits_damage(ls) { self.yield_retrofit } else { self.ultimate_retrofit }
    }

    /// 📉 The reason why θ_y of the section lies outside its model, `None` while the fibre section or the linear section within its range supplies it.
    pub fn beyond_model(&self) -> Option<LocalizedCopy> {
        self.member.filter(|m| part_3::beyond_linear_section(m, &self.coefficients)).map(|_| {
            lc(
                "the fibre section has no solution and the linear cracked section that replaces it exceeds f_c at yield, so θ_y of the section is not reliable.",
                "der Faserquerschnitt hat keine Lösung, und der ersatzweise lineare gerissene Querschnitt überschreitet beim Fließen f_c, daher ist θ_y des Querschnitts nicht belastbar.",
            )
        })
    }

    /// 📐️ The capacity of the limit state from the section alone, which an entered value cannot raise; `None` without a section.
    fn of_section(&self, ls: &str, gamma_el: f64, sd_factor: f64) -> Option<f64> {
        self.member.and_then(|m| part_3::chord_rotation_capacity_rad(ls, part_3::chord_rotation_yield_rad(&m, &self.coefficients), part_3::chord_rotation_ultimate_rad(&m, gamma_el, &self.coefficients), sd_factor))
    }
}

/// 🟢 Whether the limit state is damage limitation, whose capacity is the yield chord rotation.
fn limits_damage(ls: &str) -> bool {
    ls.starts_with("dl") || ls.starts_with("damage")
}

/// 🔧 The entry after the retrofit that the limit state needs: its field and its value.
fn retrofit_entry(a: &semio_s_artifact_norm_en1998_model::En1998Assessment, ls: &str) -> (&'static str, f64) {
    if limits_damage(ls) { ("retrofitChordRotationYieldRad", a.retrofit_chord_rotation_yield_rad) } else { ("retrofitChordRotationUltimateRad", a.retrofit_chord_rotation_ultimate_rad) }
}

/// 🧾 The retrofit remedy: the source while a value after the retrofit has none, else the value itself.
fn retrofit_remedy(a: &semio_s_artifact_norm_en1998_model::En1998Assessment, path: &str, ls: &str) -> Remedy {
    let (field, value) = retrofit_entry(a, ls);
    if value > 0.0 && a.retrofit_capacity_source.trim().is_empty() {
        Remedy::advisory(SubjectRef::new(&a.id, format!("{path}.retrofitCapacitySource"), lc("Source of the capacity after the retrofit", "Quelle der Tragfähigkeit nach der Ertüchtigung")), lc("Name the source of the chord rotation after the retrofit (test report, approval or calculation); without it the value does not count.", "Quelle des Sehnendrehwinkels nach der Ertüchtigung angeben (Prüfbericht, Zulassung oder Berechnung); ohne sie zählt der Wert nicht."))
    } else {
        Remedy::advisory(SubjectRef::new(&a.id, format!("{path}.{field}"), lc("Chord rotation capacity after the retrofit", "Sehnendrehwinkel-Kapazität nach der Ertüchtigung")), lc("Retrofit the member (jacket, FRP) and enter its chord rotation capacity after the retrofit together with the source.", "Bauteil ertüchtigen (Mantel, FRP) und seine Sehnendrehwinkel-Kapazität nach der Ertüchtigung mit der Quelle eingeben."))
    }
}

pub fn chord_capacity(annex: AnnexChoice, a: &semio_s_artifact_norm_en1998_model::En1998Assessment) -> ChordCapacity {
    let ls = a.limit_state.token();
    let cf = if part_3::limit_state_applies_cf(&ls) { part_3::confidence_factor(a.knowledge_level) } else { 1.0 };
    let coefficients = part_3::AnnexA::from_registry(annex);
    let part_3::DesignCapacities { yield_rad, ultimate_rad, yield_entered, ultimate_entered, yield_retrofit, ultimate_retrofit, member } = part_3::design_capacities(a, &coefficients, cf);
    ChordCapacity { yield_rad, ultimate_rad, yield_entered, ultimate_entered, yield_retrofit, ultimate_retrofit, member, coefficients, cf }
}

/// 🔧 Checks the chord rotation demand of an assessment against the capacity of the limit state: the one after a retrofit with a source, which is never verified beyond an unverified basis, else the smaller of the entered one and the one derived from the member section by EN 1998-3 Annex A.
pub fn check_chord_rotation(report: &mut CheckReport, annex: AnnexChoice, a: &semio_s_artifact_norm_en1998_model::En1998Assessment) {
    let (capacity, capacity_ndps) = record_ndp_reads(|| chord_capacity(annex, a));
    let section_entered = [a.section_depth_m, a.section_width_m, a.effective_depth_m, a.shear_span_m, a.tension_steel_area_m2].iter().any(|v| *v > 0.0);
    if a.chord_rotation_demand_rad == 0.0 && !section_entered && [a.chord_rotation_yield_rad, a.chord_rotation_ultimate_rad, a.retrofit_chord_rotation_yield_rad, a.retrofit_chord_rotation_ultimate_rad].iter().all(|rad| *rad <= 0.0) {
        report.push(
            CheckResult::assess(format!("en1998.3.{}.chordRotation", a.id), "DIN EN 1998-3", ClauseId::new("EN 1998-3", "3", "2.3"), SubjectRef::new(&a.id, format!("{}.chordRotationDemandRad", id_sel("assessments", &a.id)), lc(&a.id, &a.id)), lc("Chord rotation demand against the capacity of the limit state", "Sehnendrehwinkel-Einwirkung gegen die Kapazität des Grenzzustands"))
                .not_applicable(lc("Neither a chord rotation demand nor a member section or capacity is entered: the ductile mechanism is not verified.", "Weder eine Sehnendrehwinkel-Einwirkung noch ein Bauteilquerschnitt oder eine Kapazität ist eingegeben: der duktile Mechanismus ist nicht nachgewiesen."))
                .annex(annex)
                .build(),
        );
        return;
    }
    let ls = a.limit_state.token();
    let sd_factor = ndp_number("ndp.en1998.en3.chord-rotation.sd-factor", annex);
    let Some(design) = part_3::chord_rotation_capacity_rad(&ls, capacity.yield_rad, capacity.ultimate_rad, sd_factor) else { return };
    let path = id_sel("assessments", &a.id);
    let (dl, retrofitted) = (limits_damage(&ls), capacity.retrofitted(&ls));
    let direct = if dl { capacity.yield_entered } else { capacity.ultimate_entered };
    let entered = if dl { a.chord_rotation_yield_rad > 0.0 } else { a.chord_rotation_ultimate_rad > 0.0 };
    let (basis_en, basis_de) = match (capacity.member.is_some(), direct, entered) {
        _ if retrofitted => (format!("value after the retrofit, source “{}”, which the program cannot check", a.retrofit_capacity_source.trim()), format!("Wert nach der Ertüchtigung, Quelle „{}“, die das Programm nicht prüfen kann", a.retrofit_capacity_source.trim())),
        (true, true, _) => ("entered value, smaller than the one derived from the section".to_owned(), "eingegebener Wert, kleiner als der aus dem Querschnitt abgeleitete".to_owned()),
        (true, false, true) => ("derived from the section by Annex A, smaller than the entered value".to_owned(), "aus dem Querschnitt nach Anhang A abgeleitet, kleiner als der eingegebene Wert".to_owned()),
        (true, false, false) => ("derived from the section by Annex A".to_owned(), "aus dem Querschnitt nach Anhang A abgeleitet".to_owned()),
        _ => ("direct input".to_owned(), "direkte Eingabe".to_owned()),
    };
    let (basis_en, basis_de) = if !retrofitted && retrofit_entry(a, &ls).1 > 0.0 { (format!("{basis_en}; the value after the retrofit has no source and does not count"), format!("{basis_de}; der Wert nach der Ertüchtigung hat keine Quelle und zählt nicht")) } else { (basis_en, basis_de) };
    let field = if retrofitted { retrofit_entry(a, &ls).0 } else if direct { if dl { "chordRotationYieldRad" } else { "chordRotationUltimateRad" } } else { "chordRotationDemandRad" };
    let demand = a.chord_rotation_demand_rad.abs();
    let base = CheckResult::assess(
        format!("en1998.3.{}.chordRotation", a.id),
        "DIN EN 1998-3",
        ClauseId::new("EN 1998-3", "3", "2.3"),
        SubjectRef::new(&a.id, format!("{path}.{field}"), lc(&a.id, &a.id)),
        lc("Chord rotation demand against the capacity of the limit state", "Sehnendrehwinkel-Einwirkung gegen die Kapazität des Grenzzustands"),
    )
    .annex(annex);
    let mut check = if demand == 0.0 {
        confirm(base, &[Need::new(&a.id, &path, "chordRotationDemandRad", "chord rotation demand θ_Ed (without it the cyclic shear capacity carries no degradation by plastic rotation either)", "Sehnendrehwinkel-Einwirkung θ_Ed (ohne sie enthält auch die zyklische Querkrafttragfähigkeit keine Abminderung aus plastischer Verdrehung)", demand)])
    } else {
        base.utilization(q_dim(demand), floor_limit(q_dim(design)))
        .explanation(lc(
        &format!("θ_Ed = {:.5} rad against the design capacity {design:.5} rad (limit state {}, θ_y {:.5} rad, θ_um {:.5} rad, CF {:.2}, γ_el {:.2}, {})", demand, a.limit_state.token().to_uppercase(), capacity.yield_rad, capacity.ultimate_rad, capacity.cf, a.gamma_el, basis_en),
        &format!("θ_Ed = {} rad gegen die Bemessungskapazität {} rad (Grenzzustand {}, θ_y {} rad, θ_um {} rad, CF {}, γ_el {}, {})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", demand)), semio_s_plugin_norm_compliance::german_number(format_args!("{design:.5}")), a.limit_state.token().to_uppercase(), semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", capacity.yield_rad)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", capacity.ultimate_rad)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", capacity.cf)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", a.gamma_el)), basis_de),
        ))
    };
    if demand > design {
        check = chord_rotation_remedies(check, a, &capacity, &path, &ls, sd_factor);
        if !retrofitted {
            check = check.remedy(retrofit_remedy(a, &path, &ls));
        }
    } else if retrofitted {
        check = check.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);
    } else if let Some(reason) = capacity.beyond_model().filter(|_| dl && !direct && demand > 0.0) {
        check = outside_model(check, reason);
    }
    report.push(check.ndp("ndp.en1998.en3.chord-rotation.sd-factor").ndps(&capacity_ndps).build());
    if let Some(member) = capacity.member {
        chord_rotation_derivation(report, annex, a, &capacity, &member, &path, &capacity_ndps);
    }
}

fn chord_rotation_remedies(check: semio_s_plugin_norm_compliance::CheckBuilder, a: &semio_s_artifact_norm_en1998_model::En1998Assessment, capacity: &ChordCapacity, path: &str, ls: &str, sd_factor: f64) -> semio_s_plugin_norm_compliance::CheckBuilder {
    let dl = limits_damage(ls);
    let direct = if dl { capacity.yield_entered } else { capacity.ultimate_entered };
    let demand = a.chord_rotation_demand_rad.abs();
    let required = demand * capacity.cf * a.gamma_el / if ls.starts_with("sd") || ls.starts_with("significant") { sd_factor } else { 1.0 };
    if capacity.retrofitted(ls) {
        let (field, current) = retrofit_entry(a, ls);
        return check.remedy(Remedy::at_least(
            SubjectRef::new(&a.id, format!("{path}.{field}"), lc("Chord rotation capacity after the retrofit", "Sehnendrehwinkel-Kapazität nach der Ertüchtigung")),
            q_dim(current),
            q_dim(required),
            lc("Strengthen the retrofit until its chord rotation capacity reaches the demand, or reduce the demand.", "Ertüchtigung verstärken, bis ihre Sehnendrehwinkel-Kapazität die Einwirkung erreicht, oder die Einwirkung verringern."),
        ));
    }
    if let (Some(member), false, false) = (capacity.member, direct, dl) {
        let reach = |m: &part_3::RcMember| part_3::chord_rotation_capacity_rad(ls, capacity.yield_rad, part_3::chord_rotation_ultimate_rad(m, a.gamma_el, &capacity.coefficients), sd_factor).unwrap_or(0.0);
        let tighter = |spacing: f64| part_3::RcMember { s_h: spacing, ..member };
        if member.a_sx > 0.0 && member.s_h > 0.0 && reach(&tighter(0.02)) >= demand {
            let (mut high, mut low) = (member.s_h, 0.02);
            for _ in 0..48 {
                let mid = 0.5 * (high + low);
                if reach(&tighter(mid)) >= demand { low = mid } else { high = mid }
            }
            return check.remedy(Remedy::at_most(
                SubjectRef::new(&a.id, format!("{path}.stirrupSpacingM"), lc("Stirrup spacing s_h", "Bügelabstand s_h")),
                q_len(member.s_h),
                q_len(low),
                lc("Reduce the stirrup spacing in the plastic hinge region to raise the confinement and the ultimate chord rotation.", "Bügelabstand im Gelenkbereich verringern, um Umschnürung und Bruch-Sehnendrehwinkel zu erhöhen."),
            ));
        }
        let doubled = part_3::RcMember { a_s2: 2.0 * member.a_s1, ..member };
        if reach(&doubled) >= demand {
            let (mut low, mut high) = (member.a_s2, doubled.a_s2);
            for _ in 0..48 {
                let mid = 0.5 * (low + high);
                if reach(&part_3::RcMember { a_s2: mid, ..member }) >= demand { high = mid } else { low = mid }
            }
            return check.remedy(Remedy::at_least(
                SubjectRef::new(&a.id, format!("{path}.compressionSteelAreaM2"), lc("Compression reinforcement A_s2", "Druckbewehrung A_s2")),
                Quantity::new(QuantityKind::Area, member.a_s2),
                Quantity::new(QuantityKind::Area, high),
                lc("Raise the compression reinforcement: the ratio ω'/ω enters the ultimate chord rotation.", "Druckbewehrung erhöhen: das Verhältnis ω'/ω geht in den Bruch-Sehnendrehwinkel ein."),
            ));
        }
    }
    if let Some(limit) = capacity.of_section(ls, a.gamma_el, sd_factor).filter(|limit| *limit < demand) {
        return check.remedy(Remedy::at_most(
            SubjectRef::new(&a.id, format!("{path}.chordRotationDemandRad"), lc("Chord rotation demand", "Sehnendrehwinkel-Einwirkung")),
            q_dim(demand),
            q_dim(limit),
            lc("Reduce the demand: stiffen, isolate or lighten the building.", "Einwirkung verringern: Gebäude aussteifen, isolieren oder erleichtern."),
        ));
    }
    let (field, current) = if dl { ("chordRotationYieldRad", a.chord_rotation_yield_rad) } else { ("chordRotationUltimateRad", a.chord_rotation_ultimate_rad) };
    check.remedy(Remedy::at_least(
        SubjectRef::new(&a.id, format!("{path}.{field}"), lc("Chord rotation capacity", "Sehnendrehwinkel-Kapazität")),
        q_dim(current),
        q_dim(required),
        lc("Retrofit the member (jacket, FRP) until the chord rotation capacity reaches the demand, or reduce the demand.", "Bauteil ertüchtigen (Mantel, FRP), bis die Sehnendrehwinkel-Kapazität die Einwirkung erreicht, oder die Einwirkung verringern."),
    ))
}

fn chord_rotation_derivation(report: &mut CheckReport, annex: AnnexChoice, a: &semio_s_artifact_norm_en1998_model::En1998Assessment, capacity: &ChordCapacity, member: &part_3::RcMember, path: &str, capacity_ndps: &[&'static str]) {
    let k = &capacity.coefficients;
    let xi = part_3::yield_neutral_axis_ratio(member, k.steel_modulus_mpa);
    let response = member.section_response(k);
    let phi = response.map_or_else(|| part_3::yield_curvature_per_m(member, k.steel_modulus_mpa), |r| r.kappa_y);
    let (m_y, phi_u, m_u) = response.map_or((f64::NAN, f64::NAN, f64::NAN), |r| (r.m_y / 1000.0, r.kappa_u, r.m_u / 1000.0));
    let stress = part_3::concrete_stress_ratio_at_yield(member, k.steel_modulus_mpa);
    let alpha = part_3::confinement_effectiveness(member);
    let rho_sx = part_3::transverse_ratio(member);
    let subject = || SubjectRef::new(&a.id, format!("{path}.sectionDepthM"), lc(&a.id, &a.id));
    let (yield_rad, ultimate_rad) = (part_3::chord_rotation_yield_rad(member, k), part_3::chord_rotation_ultimate_rad(member, a.gamma_el, k));
    report.push(
        CheckResult::assess(format!("en1998.3.{}.chordRotation.derivation", a.id), "DIN EN 1998-3", ClauseId::new("EN 1998-3", "3", "A.3.2"), subject(), lc("Chord rotation capacity derived from the member section", "Aus dem Bauteilquerschnitt abgeleitete Sehnendrehwinkel-Kapazität"))
            .informative(q_dim(ultimate_rad))
            .annex(annex)
            .explanation(lc(
                &format!("ξ_y {xi:.3}, φ_y {phi:.5} 1/m, M_y {:.1} kNm, φ_u {:.5} 1/m, M_u {:.1} kNm, θ_y {:.5} rad, α {alpha:.3}, ρ_sx {rho_sx:.5}, θ_um {:.5} rad (strengths over CF {:.2}, γ_el {:.2})", m_y, phi_u, m_u, yield_rad, ultimate_rad, capacity.cf, a.gamma_el),
                &format!("ξ_y {}, φ_y {} 1/m, M_y {} kNm, φ_u {} 1/m, M_u {} kNm, θ_y {} rad, α {}, ρ_sx {}, θ_um {} rad (Festigkeiten über CF {}, γ_el {})", semio_s_plugin_norm_compliance::german_number(format_args!("{xi:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{phi:.5}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_y)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", phi_u)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_u)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", yield_rad)), semio_s_plugin_norm_compliance::german_number(format_args!("{alpha:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{rho_sx:.5}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", ultimate_rad)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", capacity.cf)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", a.gamma_el))),
            ))
            .ndps(&["ndp.en1998.en3.annex-a.theta-y.base", "ndp.en1998.en3.annex-a.theta-y.slenderness", "ndp.en1998.en3.annex-a.theta-y.bar-slip", "ndp.en1998.en3.annex-a.theta-um.base", "ndp.en1998.en3.annex-a.theta-um.axial", "ndp.en1998.en3.annex-a.theta-um.reinforcement", "ndp.en1998.en3.annex-a.theta-um.shear-span", "ndp.en1998.en3.annex-a.theta-um.confinement", "ndp.en1998.en3.annex-a.theta-um.diagonal", "ndp.en1998.en3.annex-a.steel-modulus-mpa", "ndp.en1998.en3.annex-a.section.eps-c2-permille", "ndp.en1998.en3.annex-a.section.eps-cu-permille", "ndp.en1998.en3.annex-a.section.parabola-exponent", "ndp.en1998.en3.annex-a.section.eps-su-permille", "ndp.en1998.en3.annex-a.section.max-concrete-mpa"])
            .ndps(capacity_ndps)
            .build(),
    );
    let linear = CheckResult::assess(format!("en1998.3.{}.chordRotation.linearity", a.id), "DIN EN 1998-3", ClauseId::new("EN 1998-3", "3", "A.3.2"), subject(), lc("Concrete stress at yield within the linear range of the cracked section", "Betonspannung beim Fließen im linearen Bereich des gerissenen Querschnitts"))
        .annex(annex);
    let linear = match capacity.beyond_model() {
        Some(reason) => outside_model(linear, reason).remedy(Remedy::advisory(SubjectRef::new(&a.id, format!("{path}.chordRotationYieldRad"), lc("Yield chord rotation θ_y", "Fließ-Sehnendrehwinkel θ_y")), lc("Enter θ_y from a separate section analysis.", "θ_y aus einer gesonderten Querschnittsberechnung eingeben."))),
        None if response.is_some() => linear.informative(q_dim(if stress.is_finite() { stress } else { 0.0 })).explanation(lc(
            &format!("σ_c/f_c at yield = {stress:.2} of the linear cracked section, which is not used: φ_y comes from the fibre section"),
            &format!("σ_c/f_c beim Fließen = {} des linearen gerissenen Querschnitts, der nicht verwendet wird: φ_y stammt aus dem Faserquerschnitt", semio_s_plugin_norm_compliance::german_number(format_args!("{stress:.2}"))),
        )),
        None => linear.utilization(q_dim(stress), q_dim(1.0)).explanation(lc(&format!("σ_c/f_c at yield = {stress:.2}: the linear cracked section holds"), &format!("σ_c/f_c beim Fließen = {}: der lineare gerissene Querschnitt gilt", semio_s_plugin_norm_compliance::german_number(format_args!("{stress:.2}"))))),
    };
    report.push(linear.ndps(capacity_ndps).build());
    if member.a_sx > 0.0 && (member.b_0 <= 0.0 || member.h_0 <= 0.0) {
        let core = |leaf: &str, en: &str, de: &str, current: f64, required: f64| Remedy::at_least(SubjectRef::new(&a.id, format!("{path}.{leaf}"), lc(en, de)), Quantity::new(QuantityKind::Length, current), Quantity::new(QuantityKind::Length, required), lc(&format!("Enter the confined core {en} of at least {:.3} m (section {en} minus the cover) so that the confinement term counts.", required), &format!("Den umschnürten Kern {de} von mindestens {} m (Querschnitt abzüglich Überdeckung) eingeben, damit der Umschnürungsterm angesetzt wird.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", required)))));
        let mut core_check =
            CheckResult::assess(format!("en1998.3.{}.chordRotation.core", a.id), "DIN EN 1998-3", ClauseId::new("EN 1998-3", "3", "A.3.2"), SubjectRef::new(&a.id, format!("{path}.coreWidthM"), lc(&a.id, &a.id)), lc("Confined core dimensions", "Abmessungen des umschnürten Kerns"))
                .status(semio_s_plugin_norm_compliance::CheckStatus::Warning)
                .annex(annex)
                .explanation(lc("Stirrups are given but the core b_0 and h_0 are missing: the confinement term is not counted.", "Bügel sind angegeben, aber der Kern b_0 und h_0 fehlt: der Umschnürungsterm wird nicht berücksichtigt."));
        if member.b_0 <= 0.0 {
            core_check = core_check.remedy(core("coreWidthM", "width b_0", "Breite b_0", member.b_0, (member.b - 0.06).max(0.1)));
        }
        if member.h_0 <= 0.0 {
            core_check = core_check.remedy(core("coreDepthM", "depth h_0", "Höhe h_0", member.h_0, (member.h - 0.06).max(0.1)));
        }
        report.push(core_check.build());
    }
}

/// 🌉 Checks the capacity-design shear of a ductile pier against its shear resistance.
pub fn check_pier(report: &mut CheckReport, annex: AnnexChoice, b: &semio_s_artifact_norm_en1998_model::En1998Bridge) {
    let path = id_sel("bridges", &b.id);
    let base = CheckResult::assess(
        format!("en1998.2.{}.pier.shear", b.id),
        "DIN EN 1998-2",
        ClauseId::new("EN 1998-2", "2", "5.6.3.3"),
        SubjectRef::new(&b.id, format!("{path}.pierShearRdN"), lc(&b.id, &b.id)),
        lc("Pier capacity-design shear V_CD = γ₀·M_Rd/L_s", "Pfeiler-Kapazitätsquerkraft V_CD = γ₀·M_Rd/L_s"),
    );
    let needs = [
        Need::new(&b.id, &path, "pierHeightM", "pier height", "Pfeilerhöhe", b.pier_height_m),
        Need::new(&b.id, &path, "pierMomentRdNm", "plastic hinge moment M_Rd of the pier", "plastisches Gelenkmoment M_Rd des Pfeilers", b.pier_moment_rd_nm),
    ];
    if !needs.iter().all(Need::is_met) {
        let described = needs.iter().any(Need::is_met) || b.pier_shear_rd_n > 0.0;
        report.push(if described { require(base, &needs) } else { base.not_applicable(lc("No pier is entered: neither pier rows nor the pier data of the bridge.", "Es ist kein Pfeiler eingegeben: weder Pfeilerzeilen noch Pfeilerdaten der Brücke.")) }.annex(annex).build());
        return;
    }
    let gamma_0 = ndp_number("ndp.en1998.en2.pier.gamma-0", annex);
    let demand = part_2::pier_capacity_design_shear_n(gamma_0, b.pier_moment_rd_nm, b.pier_height_m);
    let mut check = base
    .utilization(q_force(demand), floor_limit(q_force(b.pier_shear_rd_n)))
    .annex(annex)
    .explanation(lc(&format!("V_CD = {gamma_0}·{:.0} Nm / {:.2} m = {demand:.0} N, V_Rd = {:.0} N", b.pier_moment_rd_nm, b.pier_height_m, b.pier_shear_rd_n), &format!("V_CD = {gamma_0}·{:.0} Nm / {} m = {demand:.0} N, V_Rd = {:.0} N", b.pier_moment_rd_nm, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", b.pier_height_m)), b.pier_shear_rd_n, gamma_0 = semio_s_plugin_norm_compliance::german_number(gamma_0))));
    if demand > b.pier_shear_rd_n {
        check = check.remedy(Remedy::at_least(SubjectRef::new(&b.id, format!("{path}.pierShearRdN"), lc("Pier shear resistance", "Pfeilerquerkrafttragfähigkeit")), q_force(b.pier_shear_rd_n), q_force(demand), lc("Increase the shear reinforcement of the pier.", "Querkraftbewehrung des Pfeilers erhöhen.")));
    }
    report.push(check.ndp("ndp.en1998.en2.pier.gamma-0").build());
}

/// 🪵️🪨️ Checks the timber connection and masonry wall data of one member.
pub fn check_member_materials(report: &mut CheckReport, annex: AnnexChoice, bid: &str, bpath: &str, m: &Member) {
    let mpath = format!("{bpath}.members[id={}]", m.id);
    let (d_max, t_factor, slenderness, t_min) = (ndp_number("ndp.en1998.en1.timber.max-diameter-mm", annex), ndp_number("ndp.en1998.en1.timber.min-thickness-factor", annex), ndp_number("ndp.en1998.en1.masonry.slenderness-max", annex), ndp_number("ndp.en1998.en1.masonry.min-thickness-m", annex));
    let wall = m.material == semio_s_artifact_norm_en1998_model::StructuralMaterial::Masonry && m.role == semio_s_artifact_norm_en1998_model::MemberKind::Wall;
    if m.fastener_diameter_mm <= 0.0 && m.timber_thickness_mm > 0.0 {
        let check = CheckResult::assess(format!("en1998.1.{bid}.member.{}.timberConnection", m.id), "DIN EN 1998-1", ClauseId::new("EN 1998-1", "1", "8.3"), SubjectRef::new(bid, format!("{mpath}.fastenerDiameterMm"), lc(&m.id, &m.id)), lc("Ductile timber connection: fastener diameter and member thickness", "Duktiler Holzanschluss: Verbindungsmitteldurchmesser und Holzdicke"));
        report.push(require(check, &[Need::new(bid, &mpath, "fastenerDiameterMm", "fastener diameter", "Verbindungsmitteldurchmesser", m.fastener_diameter_mm)]).annex(annex).build());
    }
    if m.wall_thickness_m <= 0.0 && (wall || m.wall_effective_height_m > 0.0) {
        let check = CheckResult::assess(format!("en1998.1.{bid}.member.{}.masonryWall", m.id), "DIN EN 1998-1", ClauseId::new("EN 1998-1", "1", "9.5.1"), SubjectRef::new(bid, format!("{mpath}.wallThicknessM"), lc(&m.id, &m.id)), lc("Masonry wall: slenderness h_ef/t_ef and thickness", "Mauerwerkswand: Schlankheit h_ef/t_ef und Dicke"));
        report.push(require(check, &[Need::new(bid, &mpath, "wallThicknessM", "wall thickness", "Wanddicke", m.wall_thickness_m)]).annex(annex).build());
    }
    if m.fastener_diameter_mm > 0.0 {
        let util = part_1::timber_connection_utilization(m.fastener_diameter_mm, m.timber_thickness_mm);
        let mut check = CheckResult::assess(
            format!("en1998.1.{bid}.member.{}.timberConnection", m.id),
            "DIN EN 1998-1",
            ClauseId::new("EN 1998-1", "1", "8.3"),
            SubjectRef::new(bid, format!("{mpath}.fastenerDiameterMm"), lc(&m.id, &m.id)),
            lc("Ductile timber connection: fastener diameter and member thickness", "Duktiler Holzanschluss: Verbindungsmitteldurchmesser und Holzdicke"),
        )
        .utilization(q_dim(util.min(1e9)), q_dim(1.0))
        .annex(annex)
        .explanation(lc(&format!("d = {:.1} mm (limit {d_max}), thickness {:.1} mm (at least {t_factor}·d = {:.1} mm)", m.fastener_diameter_mm, m.timber_thickness_mm, t_factor * m.fastener_diameter_mm), &format!("d = {} mm (Grenze {d_max}), Dicke {} mm (mindestens {t_factor}·d = {} mm)", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m.fastener_diameter_mm)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m.timber_thickness_mm)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", t_factor * m.fastener_diameter_mm)), t_factor = semio_s_plugin_norm_compliance::german_number(t_factor), d_max = semio_s_plugin_norm_compliance::german_number(d_max))));
        if util > 1.0 {
            check = check.remedy(Remedy::at_most(SubjectRef::new(bid, format!("{mpath}.fastenerDiameterMm"), lc("Fastener diameter", "Verbindungsmitteldurchmesser")), q_dim(m.fastener_diameter_mm), q_dim((m.timber_thickness_mm / t_factor).min(d_max)), lc("Use a smaller fastener diameter or a thicker timber member.", "Kleineren Verbindungsmitteldurchmesser oder dickeres Holz verwenden.")));
        }
        report.push(check.ndps(&["ndp.en1998.en1.timber.max-diameter-mm", "ndp.en1998.en1.timber.min-thickness-factor"]).build());
    }
    if m.wall_thickness_m > 0.0 {
        let util = part_1::masonry_wall_utilization(m.wall_effective_height_m, m.wall_thickness_m);
        let mut check = CheckResult::assess(
            format!("en1998.1.{bid}.member.{}.masonryWall", m.id),
            "DIN EN 1998-1",
            ClauseId::new("EN 1998-1", "1", "9.5.1"),
            SubjectRef::new(bid, format!("{mpath}.wallThicknessM"), lc(&m.id, &m.id)),
            lc("Masonry wall: slenderness h_ef/t_ef and thickness", "Mauerwerkswand: Schlankheit h_ef/t_ef und Dicke"),
        )
        .utilization(q_dim(util.min(1e9)), q_dim(1.0))
        .annex(annex)
        .explanation(lc(&format!("h_ef/t_ef = {:.2} (limit {slenderness}), t_ef = {:.3} m (at least {t_min} m)", m.wall_effective_height_m / m.wall_thickness_m, m.wall_thickness_m), &format!("h_ef/t_ef = {} (Grenze {slenderness}), t_ef = {} m (mindestens {t_min} m)", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", m.wall_effective_height_m / m.wall_thickness_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", m.wall_thickness_m)), t_min = semio_s_plugin_norm_compliance::german_number(t_min), slenderness = semio_s_plugin_norm_compliance::german_number(slenderness))));
        if util > 1.0 {
            check = check.remedy(Remedy::at_least(SubjectRef::new(bid, format!("{mpath}.wallThicknessM"), lc("Wall thickness", "Wanddicke")), q_len(m.wall_thickness_m), q_len((m.wall_effective_height_m / slenderness).max(t_min)), lc("Increase the wall thickness or reduce the effective height.", "Wanddicke erhöhen oder wirksame Höhe verringern.")));
        }
        report.push(require(check, &[Need::new(bid, &mpath, "wallEffectiveHeightM", "effective wall height", "wirksame Wandhöhe", m.wall_effective_height_m)]).ndps(&["ndp.en1998.en1.masonry.slenderness-max", "ndp.en1998.en1.masonry.min-thickness-m"]).build());
    }
}

struct N2Governing {
    along_y: bool,
    assessment: part_1::N2Assessment,
    storey_height_m: f64,
    capacity_m: f64,
    utilisation: f64,
}

fn n2_direction(building: &semio_s_artifact_norm_en1998_model::En1998Building, along_y: bool, resistance: &[f64], theta_rad: f64, spectrum: &dyn Fn(f64) -> f64, t_c: f64) -> Option<N2Governing> {
    let n = building.storeys.len();
    let masses: Vec<f64> = building.storeys.iter().enumerate().map(|(i, st)| part_1::storey_seismic_mass_kg(st, i + 1 == n)).collect();
    let stiffness: Vec<f64> = building.storeys.iter().map(|st| if along_y { cracked_stiffness::storey_y(building, st) } else { cracked_stiffness::storey_x(building, st) }).collect();
    if masses.iter().chain(&stiffness).any(|v| *v <= 0.0) {
        return None;
    }
    let (_, shapes) = part_1::shear_building_modes(&masses, &stiffness);
    let first = shapes.first()?;
    let roof = *first.last()?;
    if roof.abs() < 1e-12 {
        return None;
    }
    let shape: Vec<f64> = first.iter().map(|v| v / roof).collect();
    let assessment = part_1::n2_assess(&masses, &stiffness, resistance, &shape, spectrum, t_c)?;
    let storey_height_m = building.storeys[assessment.weakest].height_m;
    let capacity_m = part_1::n2_roof_capacity_m(&assessment, storey_height_m, theta_rad);
    let utilisation = if capacity_m > 0.0 { assessment.target_roof_m / capacity_m } else { f64::INFINITY };
    Some(N2Governing { along_y, assessment, storey_height_m, capacity_m, utilisation })
}

/// 🌋️ Checks the N2 target displacement of the roof at the limit states SD and NC against the roof displacement capacity of the pushover mechanism (EN 1998-1 Annex B, EN 1998-3 2.3): the weakest storey deforms up to the chord rotation capacity of the limit state, the other storeys stay at their plateau drift. Remedies: a larger chord rotation capacity or a stronger weakest storey.
pub fn check_n2_performance(report: &mut CheckReport, annex: AnnexChoice, document: &En1998Snapshot, a: &semio_s_artifact_norm_en1998_model::En1998Assessment, gamma_i: f64, a_g: f64, s: f64, tb: f64, tc: f64, td: f64, action: &[&'static str]) {
    let Some(building) = document.buildings.iter().find(|b| b.id == a.supported_building_id) else { return };
    let resistance: Vec<f64> = building.storeys.iter().map(|st| st.shear_resistance_n).collect();
    let bpath = id_sel("buildings", &building.id);
    let storey_needs = |entered: &[(&str, &str, &str, fn(&semio_s_artifact_norm_en1998_model::En1998Storey) -> f64)]| -> Vec<Need> {
        building
            .storeys
            .iter()
            .flat_map(|st| {
                let spath = format!("{bpath}.storeys[id={}]", st.id);
                entered.iter().map(move |(field, en, de, value)| Need::new(&building.id, &spath, field, &format!("{en} of storey {}", st.id), &format!("{de} des Geschosses {}", st.id), value(st))).collect::<Vec<_>>()
            })
            .collect()
    };
    let strengths = storey_needs(&[("shearResistanceN", "shear resistance", "Querkraftwiderstand", |st| st.shear_resistance_n)]);
    let model = storey_needs(&[
        ("permanentGkN", "permanent load", "ständige Last", |st| st.permanent_gk_n),
        ("stiffnessX", "stiffness in x", "Steifigkeit in x", |st| st.stiffness_x),
        ("stiffnessY", "stiffness in y", "Steifigkeit in y", |st| st.stiffness_y),
    ]);
    let pushover = a.analysis_method == semio_s_artifact_norm_en1998_model::AnalysisMethodChoice::Pushover;
    let sd_factor = ndp_number("ndp.en1998.en3.chord-rotation.sd-factor", annex);
    let path = id_sel("assessments", &a.id);
    for (limit_state, label_en, label_de) in [(semio_s_artifact_norm_en1998_model::LimitState::Sd, "SD", "SD"), (semio_s_artifact_norm_en1998_model::LimitState::Nc, "NC", "NC")] {
        let state = limit_state.token();
        let base = CheckResult::assess(
            format!("en1998.3.{}.n2.{state}", a.id),
            "DIN EN 1998-3",
            ClauseId::new("EN 1998-3", "3", "2.3"),
            SubjectRef::new(&a.id, format!("{path}.chordRotationUltimateRad"), lc(&a.id, &a.id)),
            lc(&format!("N2 target displacement against the displacement capacity at {label_en}"), &format!("N2-Zielverschiebung gegen die Verschiebungskapazität bei {label_de}")),
        );
        if !pushover && !strengths.iter().any(Need::is_met) {
            report.push(base.not_applicable(lc("The storeys have no shear resistance and the pushover method is not chosen: the target displacement is not checked.", "Die Geschosse haben keinen Querkraftwiderstand und das Pushover-Verfahren ist nicht gewählt: die Zielverschiebung wird nicht nachgewiesen.")).annex(annex).build());
            continue;
        }
        if building.storeys.is_empty() || !strengths.iter().all(Need::is_met) {
            let storeys = Need::new(&building.id, &bpath, "storeys", "storeys of the building", "Geschosse des Gebäudes", building.storeys.len() as f64);
            report.push(require(base, &[strengths.as_slice(), &[storeys]].concat()).annex(annex).build());
            continue;
        }
        let probe = semio_s_artifact_norm_en1998_model::En1998Assessment { limit_state, ..a.clone() };
        let (capacity, capacity_ndps) = record_ndp_reads(|| chord_capacity(annex, &probe));
        let Some(theta) = part_3::chord_rotation_capacity_rad(state, capacity.yield_rad, capacity.ultimate_rad, sd_factor).filter(|t| *t > 0.0) else {
            let capacity = [Need::new(&a.id, &path, "chordRotationUltimateRad", "chord rotation capacity θ_um, directly or by the member section", "Sehnendrehwinkel-Kapazität θ_um, direkt oder über den Bauteilquerschnitt", 0.0)];
            report.push(if pushover { require(base, &capacity) } else { confirm(base, &capacity) }.annex(annex).build());
            continue;
        };
        if !model.iter().all(Need::is_met) {
            report.push(require(base, &model).annex(annex).build());
            continue;
        }
        let (ag_factor, period_ndps) = record_ndp_reads(|| part_3::limit_state_ag_factor(state, annex));
        let a_g_state = gamma_i * a_g * ag_factor;
        let spectrum = move |t: f64| part_1::elastic_response_spectrum(a_g_state, s, tb, tc, td, t);
        let (worst, stiffness_ndps) = record_ndp_reads(|| [false, true].into_iter().filter_map(|along_y| n2_direction(building, along_y, &resistance, theta, &spectrum, tc)).fold(None, |best: Option<N2Governing>, next| match best { Some(b) if b.utilisation >= next.utilisation => Some(b), _ => Some(next) }));
        let Some(worst) = worst else {
            report.push(base.evidence_only(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis).explanation(lc("No pushover mechanism can be derived from the storeys: the target displacement is not verified.", "Aus den Geschossen lässt sich kein Pushover-Mechanismus ableiten: die Zielverschiebung ist nicht nachgewiesen.")).annex(annex).build());
            continue;
        };
        let weakest = &building.storeys[worst.assessment.weakest];
        let direction = if worst.along_y { "y" } else { "x" };
        let mut check = base
        .utilization(q_len(worst.assessment.target_roof_m), floor_limit(q_len(worst.capacity_m)))
        .annex(annex)
        .explanation(lc(
            &format!("d_t = {:.1} mm against d_cap = {:.1} mm in direction {direction} (T* {:.3} s, q_u {:.2}, d_y {:.1} mm, weakest storey {} with h {:.2} m and capacity θ = {theta:.5} rad; the other storeys stay at their plateau drift)", worst.assessment.target_roof_m * 1000.0, worst.capacity_m * 1000.0, worst.assessment.target.t_star, worst.assessment.target.q_u, worst.assessment.yield_displacement * 1000.0, weakest.id, worst.storey_height_m),
            &format!("d_t = {} mm gegen d_cap = {} mm in Richtung {direction} (T* {} s, q_u {}, d_y {} mm, schwächstes Geschoss {} mit h {} m und Kapazität θ = {} rad; die übrigen Geschosse bleiben bei ihrer Plateau-Verschiebung)", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", worst.assessment.target_roof_m * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", worst.capacity_m * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", worst.assessment.target.t_star)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", worst.assessment.target.q_u)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", worst.assessment.yield_displacement * 1000.0)), weakest.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", worst.storey_height_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{theta:.5}"))),
        ));
        let retrofitted = capacity.retrofitted(state);
        if worst.utilisation <= 1.0 && retrofitted {
            check = check.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);
        }
        if worst.utilisation > 1.0 {
            let required_theta = part_1::n2_required_drift_capacity_rad(&worst.assessment, worst.storey_height_m);
            let factor = if state == "sd" { sd_factor } else { 1.0 };
            if capacity.of_section(state, a.gamma_el, sd_factor).is_some_and(|limit| limit < required_theta) && !retrofitted {
                check = check.remedy(retrofit_remedy(a, &path, state));
            } else if required_theta.is_finite() && factor > 0.0 {
                let (field, current) = if retrofitted { retrofit_entry(a, state) } else { ("chordRotationUltimateRad", a.chord_rotation_ultimate_rad) };
                check = check.remedy(Remedy::at_least(
                    SubjectRef::new(&a.id, format!("{path}.{field}"), lc("Chord rotation capacity θ_um", "Sehnendrehwinkel-Kapazität θ_um")),
                    q_dim(current),
                    q_dim(required_theta * capacity.cf * a.gamma_el / factor),
                    lc("Retrofit the critical members (jacket, FRP) until the chord rotation capacity lets the weakest storey follow the target displacement.", "Maßgebende Bauteile ertüchtigen (Mantel, FRP), bis die Sehnendrehwinkel-Kapazität dem schwächsten Geschoss die Zielverschiebung erlaubt."),
                ));
            }
            let stronger = |factor: f64| {
                let scaled: Vec<f64> = resistance.iter().enumerate().map(|(i, r)| if i == worst.assessment.weakest { r * factor } else { *r }).collect();
                n2_direction(building, worst.along_y, &scaled, theta, &spectrum, tc).map_or(f64::INFINITY, |g| g.utilisation)
            };
            if stronger(8.0) <= 1.0 {
                let (mut low, mut high) = (1.0, 8.0);
                for _ in 0..48 {
                    let mid = 0.5 * (low + high);
                    if stronger(mid) <= 1.0 { high = mid } else { low = mid }
                }
                check = check.remedy(Remedy::at_least(
                    SubjectRef::new(&building.id, format!("{}.storeys[id={}].shearResistanceN", id_sel("buildings", &building.id), weakest.id), lc("Shear resistance of the weakest storey", "Querkraftwiderstand des schwächsten Geschosses")),
                    q_force(weakest.shear_resistance_n),
                    q_force(weakest.shear_resistance_n * high),
                    lc("Strengthen the weakest storey: a higher plateau lowers the ductility demand q_u and with it the target displacement.", "Schwächstes Geschoss verstärken: ein höheres Plateau senkt die Duktilitätsanforderung q_u und damit die Zielverschiebung."),
                ));
            }
        }
        report.push(check.ndp("ndp.en1998.en3.chord-rotation.sd-factor").ndps(action).ndps(&capacity_ndps).ndps(&period_ndps).ndps(&stiffness_ndps).build());
    }
}
