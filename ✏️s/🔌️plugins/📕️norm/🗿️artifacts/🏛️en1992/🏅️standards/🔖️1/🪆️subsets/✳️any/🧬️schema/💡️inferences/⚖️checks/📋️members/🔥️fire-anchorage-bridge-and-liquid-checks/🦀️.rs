//! 🔥️ Fire, anchorage, bridge and liquid checks: the fire resistance, the anchorage and laps, the bridge stress and the liquid retaining tightness of the member evaluation. See [`super`].

use super::*;

/// 🔥 Mean axis distance (m) of the placed bars, each to its nearest exposed face, `None` without such bars: beams and slabs count the bars below the centroid, compression and tension members every bar. For beams with one layer it is at most the side distance of a corner bar less the 10 mm of a_sd while the web is not wider than `ample` (m). See EN 1992-1-2 5.2(15) and 5.6.
fn placed_axis_distance(sec: &Sec, kind: MemberKind, ample: f64) -> Option<f64> {
    let g = sec.gross_props();
    let every = matches!(kind, MemberKind::Column | MemberKind::Wall | MemberKind::TensionMember);
    let wall = matches!(kind, MemberKind::Wall | MemberKind::LiquidRetaining);
    let bars: Vec<&Bar> = sec.bars.iter().filter(|bar| every || bar.z < g.zc).collect();
    let side = |bar: &Bar| sec.chord(bar.z).map_or(f64::INFINITY, |(left, right)| (bar.y - left).min(right - bar.y));
    let upright = matches!(kind, MemberKind::Slab | MemberKind::FlatSlab) || wall;
    let nearest = |bar: &Bar| {
        let across = if every || wall { (bar.z - g.z_bot).min(g.z_top - bar.z) } else { bar.z - g.z_bot };
        if upright { across } else { across.min(side(bar)) }
    };
    let area: f64 = bars.iter().map(|bar| bar.a).sum();
    let mean = (area > 0.0).then(|| bars.iter().map(|bar| bar.a * nearest(bar)).sum::<f64>() / area * 1e-3)?;
    let one_layer = bars.iter().all(|bar| (bar.z - bars[0].z).abs() < 1.0);
    let corner = bars.iter().map(|bar| side(bar)).fold(f64::INFINITY, f64::min) * 1e-3 - 0.010;
    let beam = matches!(kind, MemberKind::Beam | MemberKind::Bridge) && one_layer && sec.web_width() * 1e-3 <= ample + 1e-9;
    Some(if beam { mean.min(corner) } else { mean })
}

/// 🔥 Checks the fire resistance minimum dimensions and the axis distance, the smaller of the entered one and that of the placed bars; `compressed` tells whether the fire situation compresses the member, see [`fire_assumption`]. A tension member also needs the area 2 b_min² (5.5), so its dimension is at most √(A_c/2).
pub(super) fn check_fire(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, b: f64, sec: &Sec, compressed: bool) {
    let b = if member.kind == MemberKind::TensionMember { b.min((sec.gross_props().area * 0.5e-6).sqrt()) } else { b };
    if let Some(fire) = &member.fire {
        let assumption = fire_assumption(member, compressed, true, sec.c.fck);
        let (b_min, a_req) = part_1_2_fire::required_for(member.kind, member.support, fire.rating, fire.slab_system);
        let placed = placed_axis_distance(sec, member.kind, part_1_2_fire::ample_width_m(member.support, fire.rating)).filter(|distance| *distance < fire.axis_distance - 1e-6);
        let a = placed.unwrap_or(fire.axis_distance);
        let (from_en, from_de) = if placed.is_some() { (format!("; the placed bars govern, entered are {:.0} mm", fire.axis_distance * 1000.0), format!("; die angeordneten Stäbe sind maßgebend, angegeben sind {:.0} mm", fire.axis_distance * 1000.0)) } else { Default::default() };
        let mut fa = CheckResult::assess(format!("en1992.1-2.a.{}", member.id), part_12(), ClauseId::new("EN 1992-1-2", "§5.6", "5.6"), member_ref(doc, member, &member_path(&member.id, "fire.axisDistance")), l("Fire axis distance", "Achsabstand Brandschutz")).remedies_attached_by("attach_minimal_remedies")
            .minimum(length_m(a), length_m(a_req))
            .annex(annex)
            .explanation(l(
                &format!("Fire axis distance a={:.0} mm ≥ a_req={:.0} mm ({:?}; {} slab){from_en}", a * 1000.0, a_req * 1000.0, fire.rating, fire.slab_system.label().0),
                &format!("Brandschutz-Achsabstand a={:.0} mm ≥ a_erf={:.0} mm ({:?}; Platte {} gespannt){from_de}", a * 1000.0, a_req * 1000.0, fire.rating, fire.slab_system.label().1),
            ));
        let ample = part_1_2_fire::ample_width_m(member.support, fire.rating);
        let bars_at = |cover: f64| {
            let moved = RcMember { cover, ..member.clone() };
            let trial = Sec { bars: member_section(&moved, sec.c.fck * 1.0e6, 500.0e6, 200.0e9, annex, false).bars, ..sec.clone() };
            placed_axis_distance(&trial, member.kind, ample)
        };
        if a < a_req {
            let mut short = Vec::new();
            if fire.axis_distance < a_req {
                short.push(Remedy::at_least(
                    member_ref(doc, member, &member_path(&member.id, "fire.axisDistance")),
                    length_m(fire.axis_distance),
                    length_m(a_req),
                    l(
                        &format!("Increase fire axis distance of {} from {:.0} mm to at least {:.0} mm.", member.id, fire.axis_distance * 1000.0, a_req * 1000.0),
                        &format!("Achsabstand Brandschutz von {} von {:.0} mm auf mindestens {:.0} mm erhöhen.", member.id, fire.axis_distance * 1000.0, a_req * 1000.0),
                    ),
                ));
            }
            if let Some(distance) = placed_axis_distance(sec, member.kind, ample).filter(|distance| *distance < a_req - 1e-9) {
                match (1..=200u32).map(|step| member.cover + f64::from(step) * 0.001).find(|cover| bars_at(*cover).is_some_and(|reached| reached >= a_req - 1e-9)) {
                    Some(cover) => short.push(Remedy::at_least(
                        member_ref(doc, member, &member_path(&member.id, "cover")),
                        length_m(member.cover),
                        length_m(cover),
                        l(
                            &format!("Increase cover of {} from {:.0} mm to at least {:.0} mm so that the placed bars reach an axis distance of {:.0} mm.", member.id, member.cover * 1000.0, cover * 1000.0, a_req * 1000.0),
                            &format!("Betondeckung von {} von {:.0} mm auf mindestens {:.0} mm erhöhen, damit die angeordneten Stäbe einen Achsabstand von {:.0} mm erreichen.", member.id, member.cover * 1000.0, cover * 1000.0, a_req * 1000.0),
                        ),
                    )),
                    None => short.push(Remedy::advisory(
                        member_ref(doc, member, &member_path(&member.id, "longitudinal")),
                        l(
                            &format!("Place the bars of {} farther from the exposed face: mean axis distance from {:.0} mm to at least {:.0} mm.", member.id, distance * 1000.0, a_req * 1000.0),
                            &format!("Stäbe von {} weiter von der beflammten Seite anordnen: mittlerer Achsabstand von {:.0} mm auf mindestens {:.0} mm.", member.id, distance * 1000.0, a_req * 1000.0),
                        ),
                    )),
                }
            }
            let joint: Vec<String> = short.iter().filter(|remedy| remedy.applicable).map(|remedy| remedy.target.path.clone()).collect();
            for mut remedy in short {
                if remedy.applicable && joint.len() > 1 {
                    remedy.options = joint.clone();
                }
                fa = fa.remedy(remedy);
            }
        }
        out.push(under_assumption(doc, member, ndps(fa, &["ndp.en1992.r-01.1", "ndp.en1992.fire-tables"]).build(), assumption.as_ref()));
        let mut fb = CheckResult::assess(format!("en1992.1-2.bmin.{}", member.id), part_12(), ClauseId::new("EN 1992-1-2", "§5.6", "5.6"), member_ref(doc, member, &member_path(&member.id, "width")), l("Fire minimum width", "Mindestbreite Brandschutz"))
            .minimum(length_m(b), length_m(b_min))
            .annex(annex)
            .explanation(l(
                &format!("Fire min. dimension b/h={:.0} mm ≥ {:.0} mm", b * 1000.0, b_min * 1000.0),
                &format!("Brandschutz Mindestdickemaß b/h={:.0} mm ≥ {:.0} mm", b * 1000.0, b_min * 1000.0),
            ));
        if b < b_min {
            fb = fb.remedy(Remedy::at_least(
                member_ref(doc, member, &member_path(&member.id, "width")),
                length_m(b),
                length_m(b_min),
                l(
                    &format!("Increase width of {} from {:.0} mm to at least {:.0} mm for fire.", member.id, b * 1000.0, b_min * 1000.0),
                    &format!("Breite von {} von {:.0} mm auf mindestens {:.0} mm für Brandschutz erhöhen.", member.id, b * 1000.0, b_min * 1000.0),
                ),
            ));
        }
        out.push(under_assumption(doc, member, ndps(fb, &["ndp.en1992.r-01.1", "ndp.en1992.fire-tables"]).build(), assumption.as_ref()));
    }
}

/// 🫥 Explains a length check of a bar layer; one that `holds` although no number of bars is entered is `unverifiedBasis`, since the bar spacing behind the required length is unknown.
fn explained_length(check: CheckBuilder, doc: &En1992Snapshot, member: &RcMember, layer: &semio_s_artifact_norm_en1992_model::BarLayer, holds: bool, (en, de): (String, String)) -> CheckBuilder {
    if layer.count > 0 || !holds {
        return check.explanation(l(&en, &de));
    }
    check
        .status(CheckStatus::UnverifiedBasis)
        .remedy(Remedy::advisory(member_ref(doc, member, &layer_path(&member.id, &layer.id, "count")), l(&format!("Enter the number of bars of {}/{}.", member.id, layer.id), &format!("Stabanzahl von {}/{} angeben.", member.id, layer.id))))
        .explanation(l(&format!("{en}; the number of bars is not entered, so the bar spacing is unknown and the required length is only a lower bound."), &format!("{de}; die Stabanzahl ist nicht angegeben, daher ist der Stababstand unbekannt und die erforderliche Länge nur eine Untergrenze.")))
}

/// ⚓ Checks the anchorage lengths and the lap lengths of the longitudinal layers.
pub(super) fn check_anchorage_and_laps(
    doc: &En1992Snapshot,
    member: &RcMember,
    out: &mut Vec<CheckResult>,
    annex: AnnexChoice,
    concrete: &semio_s_artifact_norm_en1992_model::ConcreteGrade,
    f_yk: f64,
    params: &na_de::AnnexParams,
) {
    for layer in &member.longitudinal {
        let eta1 = if layer.bond_condition == semio_s_artifact_norm_en1992_model::BondCondition::Poor { 0.7 } else { 1.0 };
        let f_bd = f_bd(annex, concrete.f_ck / 1.0e6, layer.diameter * 1000.0, layer.bond_condition != semio_s_artifact_norm_en1992_model::BondCondition::Poor) * 1.0e6;
        let sigma_sd = params.f_yd_pa(f_yk);
        let lb_rqd = part_1_1::l_b_rqd_m(layer.diameter, sigma_sd, f_bd);
        let n_bars = layer.count.max(1) as f64;
        let spacing = if n_bars > 1.0 { (member.width - 2.0 * member.cover - layer.diameter) / (n_bars - 1.0) } else { f64::MAX };
        let cd = ((spacing - layer.diameter) / 2.0).min(member.cover).max(layer.diameter);
        let alpha2 = (1.0 - 0.15 * (cd - layer.diameter) / layer.diameter).clamp(0.7, 1.0);
        let lbd = part_1_1::l_bd_m(lb_rqd, layer.diameter, alpha2);
        let anc = CheckResult::assess(format!("en1992.8.4.anchorage.{}.{}", member.id, layer.id), part_11(), clause_11("§8.4"), member_ref(doc, member, &layer_path(&member.id, &layer.id, "anchorageLength")), l("Anchorage length", "Verankerungslänge"))
            .minimum(length_m(layer.anchorage_length), length_m(lbd))
            .annex(annex);
        let mut anc = explained_length(
            anc,
            doc,
            member,
            layer,
            layer.anchorage_length >= lbd,
            (
                format!("l_bd,prov={:.0} mm ≥ l_bd={:.0} mm (f_bd={:.2} MPa, η1={:.2})", layer.anchorage_length * 1000.0, lbd * 1000.0, f_bd / 1e6, eta1),
                format!("l_bd,vorh={:.0} mm ≥ l_bd={:.0} mm (f_bd={} MPa; η1={})", layer.anchorage_length * 1000.0, lbd * 1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", f_bd / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", eta1))),
            ),
        );
        if layer.anchorage_length < lbd {
            anc = anc.remedy(Remedy::at_least(
                member_ref(doc, member, &layer_path(&member.id, &layer.id, "anchorageLength")),
                length_m(layer.anchorage_length),
                length_m(lbd),
                l(
                    &format!("Increase anchorage of {}/{} to ≥ {:.0} mm.", member.id, layer.id, lbd * 1000.0),
                    &format!("Verankerung von {}/{} auf ≥ {:.0} mm erhöhen.", member.id, layer.id, lbd * 1000.0),
                ),
            ));
        }
        out.push(ndps(anc, &["ndp.en1992.b-01.1"]).build());
        let alpha6 = alpha_6(annex, layer.lap_share, layer.diameter * 1000.0, false);
        let l0 = part_1_1::l_0_m(lbd, layer.diameter, alpha6);
        let lap = CheckResult::assess(format!("en1992.8.7.lap.{}.{}", member.id, layer.id), part_11(), clause_11("§8.7"), member_ref(doc, member, &layer_path(&member.id, &layer.id, "lapLength")), l("Lap length", "Übergreifungslänge"))
            .minimum(length_m(layer.lap_length), length_m(l0))
            .annex(annex);
        let mut lap = explained_length(
            lap,
            doc,
            member,
            layer,
            layer.lap_length >= l0,
            (
                format!("l_0,prov={:.0} mm ≥ l_0={:.0} mm (α6={:.1}){}", layer.lap_length * 1000.0, l0 * 1000.0, alpha6, if layer.lap_share > 0.0 { "" } else { "; the share of lapped bars is 0, which is taken as no lap, a lap needs a larger α6" }),
                format!("l_0,vorh={:.0} mm ≥ l_0={:.0} mm (α6={}){}", layer.lap_length * 1000.0, l0 * 1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", alpha6)), if layer.lap_share > 0.0 { "" } else { "; der Anteil gestoßener Stäbe ist 0 und gilt als kein Stoß, ein Stoß braucht ein größeres α6" }),
            ),
        );
        if layer.lap_length < l0 {
            lap = lap.remedy(Remedy::at_least(
                member_ref(doc, member, &layer_path(&member.id, &layer.id, "lapLength")),
                length_m(layer.lap_length),
                length_m(l0),
                l(
                    &format!("Increase lap of {}/{} to ≥ {:.0} mm.", member.id, layer.id, l0 * 1000.0),
                    &format!("Übergreifung von {}/{} auf ≥ {:.0} mm erhöhen.", member.id, layer.id, l0 * 1000.0),
                ),
            ));
        }
        out.push(ndps(lap, &["ndp.en1992.b-04.1"]).build());
    }
}

/// 📏️ Checks the entered lengths of the placed bars (`bars[]`): every resistance counts a placed bar in full at every section, which holds for a bar that runs through the member between its covers. A shorter bar stays open, since the document holds no moment line for the curtailment of EN 1992-1-1 9.2.1.3; below twice the least anchorage length max(10 φ, 100 mm) of 8.4.4 no section can use it, so it fails. A length of 0 is a bar that runs through and gives no row.
pub(super) fn check_bar_lengths(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice) {
    use semio_s_artifact_norm_en1992_model::BarPoint;
    const TOLERANCE: f64 = 1.0e-6;
    let whole = (member.span - 2.0 * member.cover).max(0.0);
    let through = if whole > TOLERANCE { whole - TOLERANCE } else { f64::INFINITY };
    let least = |bar: &BarPoint| (2.0 * (10.0 * bar.diameter).max(0.1)).min(through);
    let entered: Vec<&BarPoint> = member.bars.iter().filter(|bar| bar.length > 0.0).collect();
    let short: Vec<&BarPoint> = entered.iter().copied().filter(|bar| bar.length < through).collect();
    let useless = short.iter().filter(|bar| bar.length < least(bar)).count();
    let share = |bar: &BarPoint| bar.length / if short.is_empty() { through } else { least(bar) };
    let Some(worst) = (if short.is_empty() { &entered } else { &short }).iter().copied().min_by(|a, b| share(a).total_cmp(&share(b))) else { return };
    let target = member_ref(doc, member, &member_path(&member.id, &format!("bars[id={}].length", worst.id)));
    let mm = |metres: f64| format!("{:.0}", metres * 1000.0);
    let (id, length, span) = (&worst.id, mm(worst.length), mm(member.span));
    let check = CheckResult::assess(format!("en1992.8.4.bar-length.{}", member.id), part_11(), clause_11("§8.4"), target.clone(), l("Length of the placed bars", "Länge der Einzelstäbe"))
        .minimum(length_m(worst.length), length_m(if short.is_empty() { through } else { least(worst) }))
        .annex(annex);
    let advice = l(
        "Enter 0 for every bar that runs through the member; verify the others against the moment line, with the shift of design case DT-02 and the anchorage of B-03.",
        "Für jeden Stab, der durch das Bauteil läuft, 0 eingeben; die übrigen an der Zugkraftlinie nachweisen, mit dem Versatzmaß des Bemessungsfalls DT-02 und der Verankerung nach B-03.",
    );
    let check = match (short.len(), useless) {
        (0, _) => check.explanation(l(
            &format!("Every bar with an entered length runs through the member; the shortest, {id}, is {length} mm long."),
            &format!("Jeder Stab mit angegebener Länge läuft durch das Bauteil; der kürzeste, {id}, ist {length} mm lang."),
        )),
        (count, 0) => check.status(CheckStatus::UnverifiedBasis).remedy(Remedy::advisory(target, advice)).explanation(l(
            &format!("Bars with an entered length that end inside the member of {span} mm: {count}; the shortest for its diameter, {id}, is {length} mm long. The resistances count them in full at every section. Whether they reach far enough is not verified."),
            &format!("Stäbe mit angegebener Länge, die im Bauteil von {span} mm enden: {count}; der für seinen Durchmesser kürzeste, {id}, ist {length} mm lang. Die Widerstände zählen sie in jedem Schnitt voll mit. Ob sie weit genug reichen, ist nicht nachgewiesen."),
        )),
        (_, count) => check
            .remedy(if count == 1 && whole > TOLERANCE {
                Remedy::at_least(target, length_m(worst.length), length_m(whole), l(&format!("Lengthen bar {id} to {} mm, so that it runs through the member.", mm(whole)), &format!("Stab {id} auf {} mm verlängern, damit er durch das Bauteil läuft.", mm(whole))))
            } else {
                Remedy::advisory(target, advice)
            })
            .explanation(l(
                &format!("Bars too short to be anchored on both sides of any section: {count}; bar {id} is {length} mm long, at least 2 max(10 φ, 100 mm) = {} mm is needed. The resistances count them in full.", mm(least(worst))),
                &format!("Stäbe, die zu kurz sind, um beidseits eines Schnitts verankert zu sein: {count}; Stab {id} ist {length} mm lang, nötig sind mindestens 2 max(10 φ, 100 mm) = {} mm. Die Widerstände zählen sie voll mit.", mm(least(worst))),
            )),
    };
    out.push(check.build());
}

/// 🌉 Checks the bridge stress limits and the fatigue stress range.
pub(super) fn check_bridge(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, f_ck: f64) {
    for (value, id, clause, number, field, title, what) in [
        (member.bridge_sigma_c, "en1992-2.7.2", "§7.2", "7.2", "bridgeSigmaC", l("Bridge concrete stress (frequent)", "Brücken Betonspannung (häufig)"), ("frequent concrete stress", "häufige Betonspannung")),
        (member.bridge_delta_sigma_s, "en1992-2.6.8", "§6.8.4", "6.8.4", "bridgeDeltaSigmaS", l("Bridge reinforcement fatigue", "Brücken Ermüdung Betonstahl"), ("fatigue stress range of the reinforcement", "Ermüdungsschwingbreite des Betonstahls")),
    ] {
        if matches!(member.kind, MemberKind::Bridge) && value <= 0.0 {
            let target = member_ref(doc, member, &member_path(&member.id, field));
            let check = CheckResult::assess(format!("{id}.{}", member.id), part_2(), ClauseId::new("EN 1992-2", clause, number), target.clone(), title).annex(annex);
            out.push(missing_input(check, CheckStatus::UnverifiedBasis, target, l(&format!("The {} of the bridge is not entered (0); the check is not verified.", what.0), &format!("Für die Brücke ist keine {} angegeben (0); der Nachweis ist nicht geführt.", what.1)), l(&format!("Enter the {}.", what.0), &format!("{} angeben.", what.1))));
        }
    }
    if member.bridge_sigma_c > 0.0 {
        let lim = part_2::concrete_stress_limit_pa(annex, f_ck);
        let share = ndp(annex, "ndp.en1992.bridge-sigma-c-char");
        let share_de = share.to_string().replace('.', ",");
        let mut br = CheckResult::assess(format!("en1992-2.7.2.{}", member.id), part_2(), ClauseId::new("EN 1992-2", "§7.2", "7.2"), member_ref(doc, member, &member_path(&member.id, "bridgeSigmaC")), l("Bridge concrete stress (frequent)", "Brücken Betonspannung (häufig)"))
            .utilization(stress_pa(member.bridge_sigma_c), stress_pa(lim))
            .annex(annex);
        br = unsourced(br, within_limit(member.bridge_sigma_c / lim), l(&format!("Bridge frequent concrete stress σ_c ≤ {share} f_ck."), &format!("Brücke häufige Betondruckspannung σ_c ≤ {share_de} f_ck.")), l("The limit may belong to the characteristic combination, whose stress is not smaller.", "Die Grenze gehört möglicherweise zur charakteristischen Kombination, deren Spannung nicht kleiner ist."));
        if member.bridge_sigma_c > lim {
            br = br.remedy(Remedy::at_most(
                member_ref(doc, member, &member_path(&member.id, "bridgeSigmaC")),
                stress_pa(member.bridge_sigma_c),
                stress_pa(lim),
                l(&format!("Reduce frequent concrete stress to ≤ {share} f_ck."), &format!("Häufige Betonspannung auf ≤ {share_de} f_ck reduzieren.")),
            ));
        }
        out.push(ndps(br, &[]).build().citing(&[]));
    }
    if member.bridge_delta_sigma_s > 0.0 {
        let lim = part_2::fatigue_limit_pa();
        let mut bf = CheckResult::assess(format!("en1992-2.6.8.{}", member.id), part_2(), ClauseId::new("EN 1992-2", "§6.8.4", "6.8.4"), member_ref(doc, member, &member_path(&member.id, "bridgeDeltaSigmaS")), l("Bridge reinforcement fatigue", "Brücken Ermüdung Betonstahl"))
            .utilization(stress_pa(member.bridge_delta_sigma_s), stress_pa(lim))
            .annex(annex)
            .explanation(l("Bridge reinforcement fatigue Δσ_s ≤ Δσ_Rsk/γ_S,fat", "Brücke Betonstahl-Ermüdung Δσ_s ≤ Δσ_Rsk/γ_S,fat"));
        if member.bridge_delta_sigma_s > lim {
            bf = bf.remedy(Remedy::at_most(
                member_ref(doc, member, &member_path(&member.id, "bridgeDeltaSigmaS")),
                stress_pa(member.bridge_delta_sigma_s),
                stress_pa(lim),
                l("Reduce fatigue stress range.", "Ermüdungsspannungsschwingbreite reduzieren."),
            ));
        }
        out.push(ndps(bf, &["ndp.en1992.f-03.1"]).build());
    }
}

/// 💧 The inputs of the tightness crack width that are not entered; a zero in any of them lowers the width or raises its limit.
fn missing_liquid_fields(member: &RcMember) -> Vec<&'static str> {
    [("liquidSigmaS", member.liquid_sigma_s), ("liquidSRMax", member.liquid_s_r_max), ("liquidRhoPEff", member.liquid_rho_p_eff), ("hdOverH", member.hd_over_h)].into_iter().filter(|(_, value)| *value <= 0.0).map(|(field, _)| field).collect()
}

/// 💧 Checks the tightness crack limit of liquid retaining members (EN 1992-3 7.3): the larger of the crack width from the entered values (Eq. 7.9 with α_e = E_s/E_cm of the member's concrete) and of the one `derived` from the section under the quasi-permanent combinations.
pub(super) fn check_liquid_retaining(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, e_s: f64, e_cm: f64, derived: Option<(&DesignEffects, f64)>) {
    if matches!(member.kind, MemberKind::LiquidRetaining) && member.tightness.is_none() {
        let target = member_ref(doc, member, &member_path(&member.id, "tightness"));
        let check = CheckResult::assess(format!("en1992-3.crack.{}", member.id), part_3(), ClauseId::new("EN 1992-3", "§7.3", "7.3"), target.clone(), l("Liquid-retaining crack width", "Rissbreite Flüssigkeitsbehälter")).annex(annex);
        out.push(missing_input(check, CheckStatus::UnverifiedBasis, target, l("No tightness class is chosen for this liquid-retaining member; its tightness is not verified.", "Für dieses Bauteil eines Flüssigkeitsbehälters ist keine Dichtheitsklasse gewählt; die Dichtheit ist nicht nachgewiesen."), l("Choose the tightness class; TC0 states that leakage is acceptable.", "Dichtheitsklasse wählen; TC0 bedeutet, dass Leckage zulässig ist.")));
        return;
    }
    if matches!(member.kind, MemberKind::LiquidRetaining) || member.tightness.is_some() {
        if let Some(tc) = member.tightness {
            match part_3_liquid::tightness_crack_limit_m(tc, member.hd_over_h) {
                None => out.push(
                    CheckResult::assess(format!("en1992-3.crack.{}", member.id), part_3(), ClauseId::new("EN 1992-3", "§7.3", "7.3"), member_ref(doc, member, &member_path(&member.id, "tightness")), l("Liquid-retaining crack width", "Rissbreite Flüssigkeitsbehälter"))
                        .not_applicable(l("TC0: no crack-width requirement", "TC0: keine Rissbreitenanforderung"))
                        .annex(annex)
                        .build(),
                ),
                Some(lim) if !missing_liquid_fields(member).is_empty() && !(member.hd_over_h > 0.0 && derived.is_some_and(|(_, width)| width > lim)) => {
                    let fields = missing_liquid_fields(member);
                    let target = member_ref(doc, member, &member_path(&member.id, fields[0]));
                    let (en, de): (Vec<String>, Vec<String>) = fields.iter().map(|field| names::label(&member_path(&member.id, field))).map(|label| (label.en, label.de)).unzip();
                    let (en, de) = (en.join(", "), de.join(", "));
                    let check = CheckResult::assess(format!("en1992-3.crack.{}", member.id), part_3(), ClauseId::new("EN 1992-3", "§7.3", "7.3"), target.clone(), l("Liquid-retaining crack width", "Rissbreite Flüssigkeitsbehälter")).annex(annex);
                    out.push(missing_input(check, CheckStatus::UnverifiedBasis, target, l(&format!("Inputs of the crack width are not entered (0): {en}; the tightness is not verified."), &format!("Eingaben der Rissbreite sind nicht angegeben (0): {de}; die Dichtheit ist nicht nachgewiesen.")), l(&format!("Enter {en}."), &format!("{de} angeben."))));
                }
                Some(lim) => {
                    let entered = crack_width_value(member.liquid_s_r_max, strain_difference_alpha(member.liquid_sigma_s, e_s, e_s / e_cm, member.liquid_rho_p_eff.max(1e-4), 0.4, member.liquid_f_ct_eff));
                    let governing = derived.filter(|(_, width)| *width > entered);
                    let w_k = governing.map_or(entered, |(_, width)| width);
                    let (from_en, from_de) = match governing {
                        Some((effect, _)) => (format!(" from the section under {}; the entered values give only {:.3} mm", effect.combination_id, entered * 1000.0), format!(" aus dem Querschnitt unter {}; die angegebenen Werte ergeben nur {} mm", effect.combination_id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", entered * 1000.0)))),
                        None => Default::default(),
                    };
                    let mut liq = CheckResult::assess(format!("en1992-3.crack.{}", member.id), part_3(), ClauseId::new("EN 1992-3", "§7.3", "7.3"), member_ref(doc, member, &member_path(&member.id, if governing.is_some() { "actions" } else { "liquidSigmaS" })), l("Liquid-retaining crack width", "Rissbreite Flüssigkeitsbehälter")).remedies_attached_by("attach_minimal_remedies")
                        .utilization(length_m(w_k), length_m(lim))
                        .annex(annex)
                        .explanation(l(&format!("w_k={:.3} mm, limit={:.3} mm{from_en}", w_k * 1000.0, lim * 1000.0), &format!("w_k={} mm, Grenzwert={} mm{from_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", w_k * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", lim * 1000.0)))));
                    if let Some((effect, _)) = governing {
                        liq = liq.ndps(&effect.reads);
                    }
                    if entered > lim && governing.is_none() {
                        let sig_req = member.liquid_sigma_s * lim / entered;
                        liq = liq.remedy(Remedy::at_most(
                            member_ref(doc, member, &member_path(&member.id, "liquidSigmaS")),
                            stress_pa(member.liquid_sigma_s),
                            stress_pa(sig_req),
                            l("Reduce steel stress under quasi-permanent combination.", "Stahlspannung unter quasi-ständiger Einwirkungskombination reduzieren."),
                        ));
                    }
                    out.push(ndps(liq, &["ndp.en1992.lq-01.1"]).build());
                }
            }
        }
    }
}

