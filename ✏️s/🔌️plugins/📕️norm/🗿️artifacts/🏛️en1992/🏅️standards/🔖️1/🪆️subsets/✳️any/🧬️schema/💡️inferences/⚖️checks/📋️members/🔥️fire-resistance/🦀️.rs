//! 🔥️ Fire resistance at the rated time: bending with axial force on the reduced sections of EN 1992-1-2 Annex B.1 (500 °C isotherm) and Annex B.2 (zone method), both read from the single fire field. See [`super`].

use super::*;

/// 🔥️ What the fire rows of a member assume in its favour, and what to do about it, in both languages.
pub(super) struct FireAssumption {
    reason: LocalizedCopy,
    action: LocalizedCopy,
}

/// 🔥️ The [`FireAssumption`] of the tabulated rows (`table`, EN 1992-1-2 5.3 and 5.4) or of the bending rows of `member`: a column `compressed` in fire has neither its load level nor its effective length l_0,fi, a compressed member no second-order moment about either axis, and a wall is heated on one side only; `None` when nothing is assumed.
pub(super) fn fire_assumption(member: &RcMember, compressed: bool, table: bool, fck: f64) -> Option<FireAssumption> {
    let column = compressed && member.kind == MemberKind::Column;
    let level = part_1_2_fire::COLUMN_LOAD_LEVEL;
    let mut reasons = Vec::new();
    if table && column {
        reasons.push(l(
            &format!("The load level in fire (mu_fi) is not calculated, the table is read at μ_fi = {level}; the effective length in fire l_0,fi (l0_fi) is not entered and not compared with the range of the table."),
            &format!("Der Ausnutzungsgrad im Brandfall (mu_fi) ist nicht berechnet, die Tabelle wird bei μ_fi = {} gelesen; die Knicklänge im Brandfall l_0,fi (l0_fi) ist nicht angegeben und nicht mit dem Bereich der Tabelle verglichen.", semio_s_plugin_norm_compliance::german_number(level)),
        ));
    }
    if !table && compressed {
        reasons.push(l(
            "M_Ed,fi is the first-order moment: the effective length in fire l_0,fi (l0_fi) is not entered, so second-order effects in fire are included about neither axis.",
            "M_Ed,fi ist das Moment nach Theorie I. Ordnung: Die Knicklänge im Brandfall l_0,fi (l0_fi) ist nicht angegeben, daher fehlen die Einflüsse nach Theorie II. Ordnung im Brandfall um beide Achsen.",
        ));
    }
    if matches!(member.kind, MemberKind::Wall | MemberKind::LiquidRetaining) {
        reasons.push(l("Fire is assumed on one side of the wall only.", "Eine Brandbeanspruchung ist nur auf einer Seite der Wand angenommen."));
    }
    if table && fck > 50.0 {
        reasons.push(l("The fire tables hold for normal strength concrete; above C50/60 larger dimensions and axis distances are needed (EN 1992-1-2 6.4.3), for which the program has no confirmed rule.", "Die Brandschutztabellen gelten für normalfesten Beton; über C50/60 sind größere Abmessungen und Achsabstände nötig (EN 1992-1-2, 6.4.3), für die das Programm keine bestätigte Regel hat."));
    }
    if table && member.kind == MemberKind::RibbedSlab {
        reasons.push(l("The slab table is read for the topping only; the rib width and the axis distance in the rib are not compared with the tables of ribbed slabs.", "Die Plattentabelle gilt nur für die Deckenplatte; Rippenbreite und Achsabstand in der Rippe sind nicht mit den Tabellen für Rippendecken verglichen."));
    }
    if table && member.kind == MemberKind::Slab && member.fire.as_ref().is_some_and(|fire| fire.slab_system == semio_s_artifact_norm_en1992_model::SlabFireSystem::TwoWay) {
        reasons.push(l("The axis distance is that of a two-way slab supported at all four edges with l_y/l_x ≤ 1.5; a longer slab needs a larger one, and its side ratio is not entered.", "Der Achsabstand gilt für eine zweiachsig gespannte, vierseitig gelagerte Platte mit l_y/l_x ≤ 1,5; eine längere Platte braucht einen größeren, und ihr Seitenverhältnis ist nicht angegeben."));
    }
    let action = if member.kind == MemberKind::Column {
        let (case, inputs_en, inputs_de) = if table { ("R-01", "mu_fi and l0_fi", "mu_fi und l0_fi") } else { ("R-05", "l0_fi", "l0_fi") };
        l(&format!("Verify {} with a design case {case} and enter {inputs_en} there.", member.id), &format!("{} mit einem Bemessungsfall {case} nachweisen und dort {inputs_de} angeben.", member.id))
    } else {
        l(&format!("Verify {} separately for its heated sides and its effective length in fire.", member.id), &format!("{} für die beflammten Seiten und die Knicklänge im Brandfall gesondert nachweisen.", member.id))
    };
    (!reasons.is_empty()).then(|| {
        let (en, de): (Vec<String>, Vec<String>) = reasons.into_iter().map(|reason| (reason.en, reason.de)).unzip();
        FireAssumption { reason: l(&en.join(" "), &de.join(" ")), action }
    })
}

/// 🔥️ `check` with its `assumption` named: a satisfied row stays open and says what to do, a failure stays a failure.
pub(super) fn under_assumption(doc: &En1992Snapshot, member: &RcMember, mut check: CheckResult, assumption: Option<&FireAssumption>) -> CheckResult {
    let Some(FireAssumption { reason, action }) = assumption else { return check };
    check.explanation = l(&format!("{} [{}]", check.explanation.en, reason.en), &format!("{} [{}]", check.explanation.de, reason.de));
    if check.status != CheckStatus::Fail {
        check.status = CheckStatus::UnverifiedBasis;
        check.remedies.push(Remedy::advisory(member_ref(doc, member, &member_path(&member.id, "fire")), action.clone()));
    }
    check
}

/// 🗜️ Whether a combination of the situation `sit` compresses the member.
pub(super) fn compressed_at(effects: &[DesignEffects], sit: &str) -> bool {
    effects.iter().any(|e| e.situation == sit && e.n_ed < 0.0)
}

/// 🔥 Checks M_Ed,fi ≤ M_Rd,fi(N_Ed,fi) of the isotherm section and of the zone section at the rated duration, each with the combination of the highest ratio among `effects` of the fire situation `sit` (frequent or quasi-permanent, EN 1990 6.4.3.3 with EN 1991-1-2 4.3.1); the bars keep `k_s(θ_s) A_s`, the concrete of the reduced section keeps f_ck.
pub(super) fn check_fire_resistance(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, sections: &Sections, f_yk: f64, effects: &[DesignEffects], sit: &str, mesh: fire_field::Mesh) {
    let Some(fire) = member.fire.as_ref() else { return };
    let sec = &sections.sagging().sec;
    let actions = if sec.tendons.is_empty() { undominated(effects, sit) } else { effects.iter().filter(|e| e.situation == sit).collect() };
    if sec.bars.is_empty() {
        return;
    }
    let (outline, faces) = (member.outline(), fire_field::exposed_faces(member.kind));
    let Some(field) = fire_field::solve_outline_on(mesh, &outline, faces, fire_field::rating_minutes(fire.rating), fire_field::MOISTURE_DEFAULT) else {
        let (least, most) = fire_field::SIDE_RANGE;
        let target = member_ref(doc, member, &member_path(&member.id, if member.section_points.len() >= 3 { "sectionPoints" } else { "height" }));
        let check = CheckResult::assess(format!("en1992.1-2.range.{}", member.id), part_12(), ClauseId::new("EN 1992-1-2", "§B.1", "B.1"), target.clone(), l("Fire bending resistance is not calculated", "Biegetragfähigkeit im Brandfall wird nicht berechnet")).annex(annex);
        out.push(missing_input(
            check,
            CheckStatus::UnverifiedBasis,
            target,
            l(
                &format!("The section (width {} m, height {} m) is outside the range of our model: the fire field resolves sides of at least {least} m and heated sides of at most {most} m. This is a limit of the program, not of the standard.", member.width, member.height),
                &format!("Der Querschnitt (Breite width {} m, Höhe height {} m) liegt außerhalb des Bereichs unseres Modells: Das Temperaturfeld erfasst Seiten ab {} m und beflammte Seiten bis {} m. Das ist eine Grenze des Programms, nicht der Norm.", semio_s_plugin_norm_compliance::german_number(member.width), semio_s_plugin_norm_compliance::german_number(member.height), semio_s_plugin_norm_compliance::german_number(least), semio_s_plugin_norm_compliance::german_number(most)),
            ),
            l("Verify the fire resistance of this section with another method.", "Den Feuerwiderstand dieses Querschnitts mit einem anderen Verfahren nachweisen."),
        ));
        return;
    };
    let to_mm = |ring: &[(f64, f64)]| -> Vec<(f64, f64)> { ring.iter().map(|p| (p.0 * 1000.0, p.1 * 1000.0)).collect() };
    let zone = fire_field::zone_section(&outline, faces, &field, fire_field::zones(), fire_field::zone_exponent_of(member.kind));
    let (kind_en, kind_de) = if sit == "sls_freq" { ("frequent", "häufige") } else { ("quasi-permanent", "quasi-ständige") };
    let assumption = fire_assumption(member, compressed_at(effects, sit), false, sec.c.fck);
    let methods = [
        ("nm", "B.1", field.isotherm_ring(fire_field::LEVEL_500, 72), l("500 °C isotherm section, N-M at fire time", "500-°C-Isothermenquerschnitt, N-M zur Branddauer"), l("500 °C isotherm", "500-°C-Isotherme")),
        ("zone", "B.2", zone.contour.clone(), l("Zone method section, N-M at fire time", "Zonenmethode-Querschnitt, N-M zur Branddauer"), l("zone method", "Zonenmethode")),
    ];
    for (key, annex_ref, ring, title, name) in methods {
        let reduced = (ring.len() >= 3).then(|| fire_field::reduced_section(sec, to_mm(&ring), &field, f_yk / 1.0e6, fire_field::in_compression(member.kind))).map(|r| Sec { fcd: r.fcd * if key == "zone" { zone.core } else { 1.0 }, ..r }).map(|r| (r.flipped(), r));
        let mut known: Vec<((bool, f64), f64)> = Vec::new();
        let mut resistance = |e: &DesignEffects| -> f64 {
            let key = (e.is_hogging(), e.n_ed);
            if let Some((_, m_rd)) = known.iter().find(|(k, _)| *k == key) {
                return *m_rd;
            }
            let face = reduced.as_ref().map(|(hogging, sagging)| if key.0 { hogging } else { sagging });
            let m_rd = face.and_then(|s| s.m_rd_y(-e.n_ed)).map_or(0.0, |r| r.0 / 1000.0);
            known.push((key, m_rd));
            m_rd
        };
        let excess = |e: &DesignEffects| reduced.as_ref().map_or((e.n_ed != 0.0).then_some((e.n_ed.abs(), 0.0)), |(hogging, sagging)| if e.is_hogging() { hogging } else { sagging }.axial_excess(-e.n_ed));
        let unreachable = |e: &DesignEffects, m_rd: f64| if m_rd <= 1.0 { excess(e) } else { None };
        let ratio = |e: &DesignEffects, m_rd: f64| unreachable(e, m_rd).map_or(e.m_ed.abs() / m_rd.max(1.0), |(n, n_rd)| n / n_rd.max(1.0));
        let Some((e, m_rd)) = actions.iter().map(|e| (*e, resistance(e))).max_by(|a, b| ratio(a.0, a.1).total_cmp(&ratio(b.0, b.1))) else { continue };
        let beyond = unreachable(e, m_rd);
        let (demand, capacity) = beyond.map_or((moment_nm(e.m_ed.abs()), moment_nm(m_rd.max(1.0))), |(n, n_rd)| (force_n(n), force_n(n_rd.max(1.0))));
        let (beyond_en, beyond_de) = beyond.map_or(Default::default(), |(n, n_rd)| (format!("; |N_Ed,fi| = {:.0} kN is beyond N_Rd,fi = {:.0} kN", n / 1e3, n_rd / 1e3), format!("; |N_Ed,fi| = {:.0} kN übersteigt N_Rd,fi = {:.0} kN", n / 1e3, n_rd / 1e3)));
        let (m_ed, n_comp) = (e.m_ed.abs(), -e.n_ed);
        let check = CheckResult::assess(format!("en1992.1-2.{key}.{}", member.id), part_12(), ClauseId::new("EN 1992-1-2", &format!("§{annex_ref}"), annex_ref), member_ref(doc, member, &member_path(&member.id, "fire")), title).remedies_attached_by("attach_minimal_remedies")
            .utilization(demand, capacity)
            .annex(annex)
            .explanation(l(
                &format!("{} {:?}: M_Ed,fi={:.1} kNm ≤ M_Rd,fi={:.1} kNm at N_Ed,fi={:.0} kN ({kind_en} combination {}; θ_max={:.0} °C, a_z,max={:.0} mm{})", name.en, fire.rating, m_ed / 1e3, m_rd / 1e3, -n_comp / 1e3, e.combination_id, field.peak(), zone.damage.iter().copied().fold(0.0, f64::max) * 1e3, beyond_en),
                &format!("{} {:?}: M_Ed,fi={} kNm ≤ M_Rd,fi={} kNm bei N_Ed,fi={:.0} kN ({kind_de} Kombination {}; θ_max={:.0} °C, a_z,max={:.0} mm{})", name.de, fire.rating, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_rd / 1e3)), -n_comp / 1e3, e.combination_id, field.peak(), zone.damage.iter().copied().fold(0.0, f64::max) * 1e3, beyond_de),
            ));
        out.push(under_assumption(doc, member, ndps(check.ndps(&e.reads), &["ndp.en1992.fire-ks-kc"]).build(), assumption.as_ref()));
    }
}
