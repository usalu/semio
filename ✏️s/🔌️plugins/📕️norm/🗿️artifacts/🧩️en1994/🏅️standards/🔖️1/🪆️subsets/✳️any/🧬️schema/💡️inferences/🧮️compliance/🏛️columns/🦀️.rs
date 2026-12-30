//! 🏛️ Composite column checks: EN 1994-1-1 §6.7 (C-25..C-30).

use super::*;

fn cref(col: &CompositeColumn, leaf: &str) -> SubjectRef {
    SubjectRef::new(col.id.clone(), format!("columns[id={}].{leaf}", col.id), lc(format!("Column {}", names::short(&col.id)), format!("Stütze {}", names::short(&col.id))))
}

/// 🫙️ Names every action with a 0 in `leaf` beside another value: the 0 may be right (centric load, pure moment), so it changes no status.
fn taken_as_none(col: &CompositeColumn, leaf: &str, zero: impl Fn(&semio_s_artifact_norm_en1994_model::ColumnAction) -> bool) -> (String, String) {
    let (name_en, name_de) = names::field(&format!("columns[].actions[].{leaf}"));
    col.actions.iter().filter(|x| zero(x)).map(|x| (format!(" Action {} has {name_en} = 0 beside other values; 0 is taken as none.", x.id), format!(" Einwirkung {} hat {name_de} = 0 neben anderen Werten; 0 gilt als keine.", x.id))).unzip()
}

/// 📏️ Names the entered length as the buckling length: the document holds neither a buckling length nor the bracing of the frame, so nothing confirms that both ends are held against sway.
pub fn buckling_length(col: &CompositeColumn) -> LocalizedCopy {
    let length = format!("{:.2}", col.length_m);
    lc(
        format!("The entered length of {length} m is used as buckling length: both ends held against sway, factor 1.0. In an unbraced frame the buckling length is longer and has to be entered instead."),
        format!("Die eingegebene Länge von {} m wird als Knicklänge verwendet: beide Enden gegen seitliches Verschieben gehalten, Beiwert 1,0. In einem verschieblichen Rahmen ist die Knicklänge größer und stattdessen einzugeben.", semio_s_plugin_norm_compliance::german_number(&length)),
    )
}

/// 🕳️ Names the axis distance of the bars where it is not entered; the stiffness, the moment resistance and the fire resistance rest on it.
pub fn unplaced_bars(col: &CompositeColumn) -> Option<LocalizedCopy> {
    (col.reinforcement_as_m2 > 0.0 && col.rebar_cover_m <= 1e-6).then(|| {
        let assumed = part_column::rebar_axis_m(col) * 1e3;
        lc(format!("The axis distance of the longitudinal bars is not entered; {assumed:.0} mm are an own assumption."), format!("Der Achsabstand der Längsbewehrung ist nicht eingegeben; {assumed:.0} mm sind eine eigene Annahme."))
    })
}

/// 🕳️ Names the dimensions of an encased I-section that are not entered: the equivalent tube puts its steel at the outer faces, which raises the moment resistance and hides the weak axis.
pub fn equivalent_tube(col: &CompositeColumn) -> Option<LocalizedCopy> {
    (col.kind != semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled && part_column::true_geometry(col).is_none()).then(|| lc("The dimensions of the encased I-section are not entered (height, flange width, web and flange thickness); the equivalent tube used instead has its steel at the outer faces and no weak axis, so it can be too favourable.", "Die Abmessungen des einbetonierten I-Profils sind nicht eingegeben (Höhe, Flanschbreite, Steg- und Flanschdicke); das ersatzweise verwendete Rohr hat seinen Stahl an den Außenflächen und keine schwache Achse und kann daher zu günstig sein."))
}

/// 🧱️ The thickest wall or flange [mm] the remedies offer.
const THICKEST_PLATE_MM: u32 = 40;
/// 🧱️ The concrete classes of the simplified method as f_ck [MPa].
const CONCRETE_CLASSES_MPA: [f64; 7] = [20.0, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0];

/// 🧰️ What clears a failing row of the column, each value tried alone with the check itself (`ok`): the thinnest wall or flange, the lowest concrete class, and the largest share of one action in steps of 5 %, rounded down to whole kN or kNm.
fn remedies(col: &CompositeColumn, ok: impl Fn(&CompositeColumn) -> bool) -> Vec<Remedy> {
    let holds = |edit: &dyn Fn(&mut CompositeColumn)| {
        let mut trial = col.clone();
        edit(&mut trial);
        ok(&trial)
    };
    let mut found = Vec::new();
    if let Some(plate) = part_column::slender_plate(col) {
        let flange = plate.field == "sectionTfM";
        let current = if flange { col.section_tf_m } else { col.wall_thickness_m };
        let thinnest = (current * 1e3).floor() as u32 + 1;
        let set = |trial: &mut CompositeColumn, mm: u32| *(if flange { &mut trial.section_tf_m } else { &mut trial.wall_thickness_m }) = f64::from(mm) / 1e3;
        if let Some(mm) = (thinnest..=THICKEST_PLATE_MM).take_while(|mm| f64::from(*mm) / 1e3 <= col.outer_size_m / 4.0).find(|mm| holds(&|trial| set(trial, *mm))) {
            let action = if flange { lc("Increase the flange thickness.", "Flanschdicke erhöhen.") } else { lc("Increase the wall thickness.", "Wanddicke erhöhen.") };
            found.push(Remedy::at_least(cref(col, plate.field), length(current), length(f64::from(mm) / 1e3), action));
        }
    }
    if let Some(class) = CONCRETE_CLASSES_MPA.into_iter().map(|mpa| mpa * 1e6).filter(|pa| *pa > col.concrete_f_ck_pa).find(|pa| holds(&|trial| trial.concrete_f_ck_pa = *pa)) {
        found.push(Remedy::at_least(cref(col, "concreteFCkPa"), stress(col.concrete_f_ck_pa), stress(class), lc("Use a higher concrete class.", "Höhere Betonfestigkeitsklasse wählen.")));
    }
    let reduced = |value: f64| (1..20).rev().map(move |k| (value * f64::from(k) / 20.0 / 1e3).floor() * 1e3);
    let act = |leaf: &str, index: usize| cref(col, &format!("actions[id={}].{leaf}", col.actions[index].id));
    let imposed_first = || {
        let mut order: Vec<usize> = (0..col.actions.len()).collect();
        order.sort_by_key(|index| col.actions[*index].kind != semio_s_artifact_norm_en1994_model::ActionKind::Imposed);
        order
    };
    let axial = imposed_first().into_iter().filter(|index| col.actions[*index].n_k_n >= 1e3).find_map(|index| reduced(col.actions[index].n_k_n).find(|n| holds(&|trial| trial.actions[index].n_k_n = *n)).map(|n| (index, n)));
    if let Some((index, n)) = axial {
        found.push(Remedy::at_most(act("nKN", index), force(col.actions[index].n_k_n), force(n), lc("Reduce the axial demand.", "Normalkraft reduzieren.")));
    }
    let bending = imposed_first().into_iter().filter(|index| col.actions[*index].m_k_nm >= 1e3).find_map(|index| reduced(col.actions[index].m_k_nm).find(|m| holds(&|trial| trial.actions[index].m_k_nm = *m)).map(|m| (index, m)));
    if let Some((index, m)) = bending {
        found.push(Remedy::at_most(act("mKNm", index), moment(col.actions[index].m_k_nm), moment(m), lc("Reduce the moment demand.", "Moment reduzieren.")));
    }
    found
}

/// 🧰️ What the row of a failing column says when none of the [`remedies`] is enough alone.
fn larger_section(failing: bool, found: &[Remedy]) -> (&'static str, &'static str) {
    if failing && found.is_empty() { (" No thicker wall or flange, higher concrete class or smaller single action that was tried is enough alone; choose a larger section or reduce several actions.", " Keine der geprüften dickeren Wände oder Flansche, höheren Betonklassen oder kleineren einzelnen Einwirkungen reicht allein; einen größeren Querschnitt wählen oder mehrere Einwirkungen verringern.") } else { ("", "") }
}

pub fn evaluate_column(report: &mut CheckReport, doc: &En1994Snapshot, col: &CompositeColumn) {
    let a = doc.annex;
    let ((axial, bending), combination) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_column::governing(col, a, doc.reliability_class));
    let (n_ed, n_rd, lam, chi, ncr) = (axial.forces.n_n, axial.n_rd_n, axial.lambda, axial.chi, axial.ncr_n);
    let n_pl = part_column::n_pl_rd_n(col, a);
    let delta = part_column::steel_contribution(col, a);
    let lb = part_column::local_buckling_util(col);
    let (buckling_en, buckling_de) = if part_column::slender_plate(col).is_some() {
        (format!("local buckling {lb:.2}"), format!("lokales Beulen {}", semio_s_plugin_norm_compliance::german_number(format_args!("{lb:.2}"))))
    } else {
        ("no local buckling, since the concrete covers the flanges by at least 40 mm and a sixth of their width (6.7.5.1, not compared with the printed standard)".to_string(), "kein lokales Beulen, da der Beton die Flansche mit mindestens 40 mm und einem Sechstel ihrer Breite überdeckt (6.7.5.1, nicht mit der gedruckten Norm verglichen)".to_string())
    };
    let values = part_column::section_values(col);
    let concrete = values[1].governing();
    let rho_s = if concrete > 0.0 { col.reinforcement_as_m2 / concrete } else { 0.0 };
    let (overruled_en, overruled_de): (String, String) = values.iter().filter(|v| v.is_overruled()).map(|v| (format!(" {} = {:.3e} is entered; the outer dimensions give {:.3e}, which governs.", names::field(&format!("columns[].{}", v.field)).0, v.entered, v.from_dimensions), format!(" {} = {} ist eingegeben; die Außenabmessungen ergeben {}, dieser Wert ist maßgebend.", names::field(&format!("columns[].{}", v.field)).1, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3e}", v.entered)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3e}", v.from_dimensions))))).unzip();
    let (shape_en, shape_de) = if col.kind == semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled { (" The comparison of the section values with the outer dimensions assumes a square tube.", " Der Vergleich der Querschnittswerte mit den Außenabmessungen setzt ein quadratisches Rohr voraus.") } else { ("", "") };
    let (note_en, note_de) = (format!("{overruled_en}{shape_en}"), format!("{overruled_de}{shape_de}"));

    let (no_axial_en, no_axial_de) = taken_as_none(col, "nKN", |x| x.n_k_n == 0.0 && x.m_k_nm != 0.0);
    let (no_moment_en, no_moment_de) = taken_as_none(col, "mKNm", |x| x.m_k_nm == 0.0 && x.n_k_n != 0.0);

    let filled = col.kind == semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled;
    let curve = part_column::buckling_curve(col, axial.axis);
    let (axis_en, axis_de) = match axial.axis {
        _ if filled => (format!("same section about both axes, curve {curve}"), format!("gleicher Querschnitt um beide Achsen, Linie {curve}")),
        part_column::Axis::Weak => (format!("buckling about the weak axis governs, curve {curve}"), format!("Knicken um die schwache Achse maßgebend, Linie {curve}")),
        part_column::Axis::Strong => (format!("buckling about the strong axis governs, curve {curve}"), format!("Knicken um die starke Achse maßgebend, Linie {curve}")),
    };
    let (plane_en, plane_de) = if filled { ("", "") } else { (" The moment acts about the strong axis.", " Das Moment wirkt um die starke Achse.") };
    let violation = if let Some(reason) = beyond_plates(part_column::thickest_plate_m(col)) {
        Some((reason.en.to_string(), reason.de.to_string()))
    } else if !(0.2..=0.9).contains(&delta) {
        Some((format!("steel contribution δ = {delta:.2} outside 0.2 to 0.9"), format!("Stahltraganteil δ = {} außerhalb 0,2 bis 0,9", semio_s_plugin_norm_compliance::german_number(format_args!("{delta:.2}")))))
    } else if lam > 2.0 {
        Some((format!("relative slenderness {lam:.2} above 2.0"), format!("bezogene Schlankheit {} über 2,0", semio_s_plugin_norm_compliance::german_number(format_args!("{lam:.2}")))))
    } else if part_column::grade_yield_pa(col) > 460e6 {
        Some(("f_y above 460 MPa".to_string(), "f_y über 460 MPa".to_string()))
    } else if part_column::grade_yield_pa(col) < 235e6 - 1.0 {
        Some(("f_y below 235 MPa".to_string(), "f_y unter 235 MPa".to_string()))
    } else if !(20e6 - 1.0..=50e6 + 1.0).contains(&col.concrete_f_ck_pa) {
        let mpa = col.concrete_f_ck_pa / 1e6;
        Some((format!("f_ck = {mpa:.0} MPa outside C20/25 to C50/60 (6.7.1(2), recalled)"), format!("f_ck = {mpa:.0} MPa außerhalb C20/25 bis C50/60 (6.7.1(2), nicht mit der gedruckten Norm verglichen)")))
    } else {
        None
    };
    let mut scope = head(a, format!("en1994.6.7.1.scope.{}", col.id), "1994-1-1", "6.7.1", cref(col, "kind"), "Simplified method: scope", "Vereinfachtes Verfahren: Anwendungsbereich").ndps(&combination)
        .utilization(dim((delta / 0.9).max(0.2 / delta.max(1e-9)).max(lam / 2.0)), dim(1.0))
        .explanation(lc(format!("δ = {delta:.2} ∈ [0.2, 0.9], λ̄ = {lam:.2} ≤ 2.0, ρ_s = {:.1} % (contribution capped at 6 %), {buckling_en}.", rho_s * 100.0), format!("δ = {} ∈ [0,2; 0,9], λ̄ = {} ≤ 2,0, ρ_s = {} % (Anrechnung bis 6 %), {buckling_de}.", semio_s_plugin_norm_compliance::german_number(format_args!("{delta:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{lam:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", rho_s * 100.0)))));
    if let Some((en, de)) = &violation {
        scope = scope.status(CheckStatus::UnverifiedBasis).explanation(lc(
            format!("Outside the scope of the simplified method: {en}. The resistance checks of this column are not covered by it."),
            format!("Außerhalb des Anwendungsbereichs des vereinfachten Verfahrens: {de}. Die Tragfähigkeitsnachweise dieser Stütze sind dadurch nicht gedeckt."),
        ));
    }
    let source = lc("The buckling curves and the initial bow (6.7.3.4 and Table 6.5) are not compared with the printed standard.", "Die Knicklinien und die Vorkrümmung (6.7.3.4 und Tabelle 6.5) sind nicht mit der gedruckten Norm verglichen.");
    let (bars, tube, sway) = (unplaced_bars(col), equivalent_tube(col), buckling_length(col));
    report.push(model_limits::resting_on(model_limits::opened(scope.build(), bars.iter().chain(&tube)), &sway));
    let beyond = violation.map(|(en, de)| lc(format!("Outside the scope of the simplified method: {en}."), format!("Außerhalb des Anwendungsbereichs des vereinfachten Verfahrens: {de}.")));

    let resists = |trial: &CompositeColumn| part_column::local_buckling_util(trial) <= 1.0 && part_column::governing(trial, a, doc.reliability_class).0.axial <= 1.0;
    let failing = axial.axial > 1.0 || lb > 1.0;
    let found = if failing { remedies(col, resists) } else { Vec::new() };
    let (larger_en, larger_de) = larger_section(failing, &found);
    let mut nchk = head(a, format!("en1994.6.7.3.npl.{}", col.id), "1994-1-1", "6.7.3", cref(col, "actions"), "Composite column axial resistance", "Normalkrafttragfähigkeit Verbundstütze").ndps(&combination)
        .utilization(force(if lb > 1.0 { n_ed.abs().max(lb * n_rd) } else { n_ed.abs() }), force(n_rd))
        .explanation(lc(format!("{}: N_Ed = {:.0} kN, N_pl,Rd = {:.0} kN, N_cr = {:.0} kN, λ̄ = {lam:.3}, χ = {chi:.3}, N_Rd = {:.0} kN ({axis_en}), {buckling_en}.{note_en}{no_axial_en}{larger_en}", axial.forces.label_en, n_ed / 1e3, n_pl / 1e3, ncr / 1e3, n_rd / 1e3), format!("{}: N_Ed = {:.0} kN, N_pl,Rd = {:.0} kN, N_cr = {:.0} kN, λ̄ = {}, χ = {}, N_Rd = {:.0} kN ({axis_de}), {buckling_de}.{note_de}{no_axial_de}{larger_de}", axial.forces.label_de, n_ed / 1e3, n_pl / 1e3, ncr / 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{lam:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{chi:.3}")), n_rd / 1e3)));
    for remedy in found {
        nchk = nchk.remedy(remedy);
    }
    report.push(model_limits::resting_on(model_limits::opened(nchk.build(), beyond.iter().chain(&bars).chain(&tube).chain([&source])), &sway));

    let bow = bending.forces.n_n.max(0.0) * bending.bow_m;
    let share = |axis: part_column::Axis| col.length_m.max(0.1) / part_column::initial_bow_m(col, axis);
    let (across_en, across_de) = bending.weak.map_or_else(Default::default, |w| {
        let share = share(part_column::Axis::Weak);
        (
            format!(" About the weak axis the bow L/{share:.0} gives {:.1} kNm of {:.1} kNm, together with the entered moment {:.2}.", w.m_ed_nm / 1e3, w.m_rd_nm / 1e3, w.utilisation),
            format!(" Um die schwache Achse ergibt die Vorkrümmung L/{share:.0} {} kNm von {} kNm, zusammen mit dem eingegebenen Moment {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", w.m_ed_nm / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", w.m_rd_nm / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", w.utilisation))),
        )
    });
    let (n_mn, m1, k, m_ed, util) = (bending.forces.n_n, bending.forces.m_nm.abs(), bending.k, bending.m_ed_nm, bending.interaction);
    let poly = part_column::interaction_polygon(col, a);
    let found = if util > 1.0 { remedies(col, |trial| part_column::governing(trial, a, doc.reliability_class).1.interaction <= 1.0) } else { Vec::new() };
    let (larger_en, larger_de) = larger_section(util > 1.0, &found);
    let mut mn = head(a, format!("en1994.6.7.3.mn.{}", col.id), "1994-1-1", "6.7.3.6", cref(col, "kind"), "Composite column M–N interaction", "M–N-Interaktion Verbundstütze").ndps(&combination)
        .utilization(dim(util), dim(1.0))
        .explanation(lc(format!("{}: N_Ed = {:.0} kN, M_Ed = k·(M₁ + N_Ed·e₀) = {k:.2}·({:.1} + {:.1}) = {:.1} kNm with the initial bow e₀ = L/{:.0}, α_M·μ_d·M_pl,Rd = {:.1} kNm; polygon A({:.0} kN, 0), C({:.0} kN, {:.1} kNm), D({:.0} kN, {:.1} kNm), B(0, {:.1} kNm).{plane_en}{across_en}{note_en}{no_axial_en}{no_moment_en}{larger_en}", bending.forces.label_en, n_mn / 1e3, m1 / 1e3, bow / 1e3, m_ed / 1e3, share(part_column::Axis::Strong), part_column::moment_resistance_at_n(col, a, n_mn) / 1e3, poly[0].n_n / 1e3, poly[1].n_n / 1e3, poly[1].m_nm / 1e3, poly[2].n_n / 1e3, poly[2].m_nm / 1e3, poly[3].m_nm / 1e3), format!("{}: N_Ed = {:.0} kN, M_Ed = k·(M₁ + N_Ed·e₀) = {}·({} + {}) = {} kNm mit der Vorkrümmung e₀ = L/{:.0}, α_M·μ_d·M_pl,Rd = {} kNm; Polygon A({:.0} kN, 0), C({:.0} kN, {} kNm), D({:.0} kN, {} kNm), B(0, {} kNm).{plane_de}{across_de}{note_de}{no_axial_de}{no_moment_de}{larger_de}", bending.forces.label_de, n_mn / 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{k:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m1 / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", bow / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_ed / 1e3)), share(part_column::Axis::Strong), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", part_column::moment_resistance_at_n(col, a, n_mn) / 1e3)), poly[0].n_n / 1e3, poly[1].n_n / 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", poly[1].m_nm / 1e3)), poly[2].n_n / 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", poly[2].m_nm / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", poly[3].m_nm / 1e3)))));
    for remedy in found {
        mn = mn.remedy(remedy);
    }
    report.push(model_limits::resting_on(model_limits::opened(mn.build(), beyond.iter().chain(&bars).chain(&tube).chain([&source])), &sway));
}
