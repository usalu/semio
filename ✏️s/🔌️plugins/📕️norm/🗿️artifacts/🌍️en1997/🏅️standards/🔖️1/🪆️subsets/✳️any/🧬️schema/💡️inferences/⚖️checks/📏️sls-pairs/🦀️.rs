//! 📏️ Serviceability pair checks of the spread foundations from their persisted placements (EN 1997-1 §6.6 and Annex H, DIN 1054:2021): settlement per footing (oedometric and elastic) with the influence of the neighbouring footings superposed, differential settlement, angular distortion of every pair, tilt of the fitted settlement plane and the relative rotation of every pair against that plane.

use super::*;
use crate::catalogue::{evaluate_outcomes, settlement as sl, Case};
use semio_s_artifact_norm_en1997_model::Placement;
use semio_s_plugin_norm_compliance::ndp_number;

/// 📐️ Settlements `(oedometric, elastic)` of an isolated footing at the characteristic serviceability pressure of its governing load case.
pub fn footing_settlements(doc: &En1997Snapshot, footing: &SpreadFoundation, gwl: f64) -> (f64, f64) {
    let q = service_pressure(footing, doc.annex);
    let oedometric = oedometric_settlement(doc, footing, gwl);
    let elastic = part_1::elastic_settlement_layered(&doc.layers, footing.width, footing.length, footing.embedment, q).0;
    (oedometric, elastic)
}

/// 📐️ The oedometric one of [`footing_settlements`].
pub fn oedometric_settlement(doc: &En1997Snapshot, footing: &SpreadFoundation, gwl: f64) -> f64 {
    part_1::settlement_oedometric_with_gwl(&doc.layers, footing.width, footing.length, footing.embedment, service_pressure(footing, doc.annex), gwl).0
}

/// 🤝 Settlements `(oedometric, elastic)` that `others` add under the centre of `receiver`: for every other footing the stress-strain integral (oedometric) or Love's half-space displacement (elastic, equivalent ν and E_m of the receiving footing) of its pressure at that point, in the loaded footing's frame (placement yaw).
fn added_settlements<'a>(doc: &En1997Snapshot, receiver: &SpreadFoundation, at: &Placement, others: impl Iterator<Item = (&'a SpreadFoundation, &'a Placement)>) -> (f64, f64) {
    let equivalent = part_1::elastic_equivalent(&doc.layers, receiver.width, receiver.embedment);
    others.fold((0.0, 0.0), |(oedometric, elastic), (loaded, from)| {
        let (dx, dy) = (at.x - from.x, at.y - from.y);
        let (s, c) = from.yaw.sin_cos();
        let (px, py) = (dx * c + dy * s, -dx * s + dy * c);
        let q = service_pressure(loaded, doc.annex);
        let displaced = equivalent.as_ref().map_or(0.0, |(nu, e_m, _)| sl::displacement_rect_at(q, loaded.width, loaded.length, px, py, *nu, *e_m));
        (oedometric + sl::stress_strain_settlement_at(&doc.layers, loaded.width, loaded.length, loaded.embedment, q, px, py), elastic + displaced)
    })
}

/// 📍️ The footings that have a base area and a placement, in document order.
pub fn placed_footings(doc: &En1997Snapshot) -> Vec<(&SpreadFoundation, &Placement)> {
    doc.footings.iter().filter(|f| f.width > 1e-6 && f.length > 1e-6).filter_map(|f| doc.placements.iter().find(|p| p.id == f.id).map(|p| (f, p))).collect()
}

/// 🤝 The placed neighbours of `footing`, each with the settlements `(oedometric, elastic)` it adds; nothing while the footing has no placement.
pub fn neighbours_of<'a>(doc: &'a En1997Snapshot, footing: &SpreadFoundation) -> Vec<(&'a SpreadFoundation, (f64, f64))> {
    let placed = placed_footings(doc);
    let Some((_, at)) = placed.iter().find(|(own, _)| own.id == footing.id) else { return Vec::new() };
    placed.iter().filter(|(other, _)| other.id != footing.id).map(|other| (other.0, added_settlements(doc, footing, at, std::iter::once(*other)))).collect()
}

/// 🤝 The settlements `(oedometric, elastic)` that all placed neighbours of `footing` add to its own.
pub fn settlement_from_neighbours(doc: &En1997Snapshot, footing: &SpreadFoundation) -> (f64, f64) {
    neighbours_of(doc, footing).into_iter().fold((0.0, 0.0), |sum, (_, added)| (sum.0 + added.0, sum.1 + added.1))
}

/// 🤝 Settlements `(oedometric, elastic)` of every placed footing with the influence of all its neighbours superposed, as the scene dish does.
pub fn settlements_with_interaction(doc: &En1997Snapshot, placed: &[(&SpreadFoundation, &Placement)], gwl: f64) -> Vec<(f64, f64)> {
    placed
        .iter()
        .enumerate()
        .map(|(i, (receiver, at))| {
            let (own, added) = (footing_settlements(doc, receiver, gwl), added_settlements(doc, receiver, at, placed.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, other)| *other)));
            (own.0 + added.0, own.1 + added.1)
        })
        .collect()
}

/// 📐️ Angular distortion of a pair from the catalogue entry SLS-04 (`tan ω = |s_a − s_b| / L`) against the limit `1/limit_den`.
fn pair_distortion(annex: AnnexChoice, s_a: f64, s_b: f64, length: f64, limit: f64) -> f64 {
    let case = Case::new("pair", annex).with_n("s_a", s_a).with_n("s_b", s_b).with_n("l", length).with_n("limit_den", 1.0 / limit);
    semio_s_plugin_norm_compliance::record_ndp_reads(|| evaluate_outcomes("SLS-04", &case)).0.ok().and_then(|outcomes| outcomes.into_iter().find(|o| o.key == "tan_omega")).map_or(f64::INFINITY, |o| o.value())
}

/// 📐️ Least-squares plane `s = a + b·x + c·y` through settlement points; `None` for fewer than three points or collinear positions.
pub fn settlement_plane(points: &[(f64, f64, f64)]) -> Option<(f64, f64, f64)> {
    let n = points.len() as f64;
    if points.len() < 3 {
        return None;
    }
    let (mx, my, ms) = (points.iter().map(|p| p.0).sum::<f64>() / n, points.iter().map(|p| p.1).sum::<f64>() / n, points.iter().map(|p| p.2).sum::<f64>() / n);
    let (mut sxx, mut sxy, mut syy, mut sxs, mut sys) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (x, y, s) in points {
        let (dx, dy, ds) = (x - mx, y - my, s - ms);
        sxx += dx * dx;
        sxy += dx * dy;
        syy += dy * dy;
        sxs += dx * ds;
        sys += dy * ds;
    }
    let det = sxx * syy - sxy * sxy;
    if det.abs() <= 1e-12 * (sxx * syy).abs().max(1e-30) {
        return None;
    }
    let (b, c) = ((sxs * syy - sys * sxy) / det, (sys * sxx - sxs * sxy) / det);
    Some((ms - b * mx - c * my, b, c))
}

/// 🏔️ Whether the settlements `(oedometric, elastic)` of a footing stop at the end of the entered layers and are therefore unverified.
fn settlements_cut_short(doc: &En1997Snapshot, footing: &SpreadFoundation, gwl: f64) -> (bool, bool) {
    let q = service_pressure(footing, doc.annex);
    (
        part_1::remaining_stress_ratio(&doc.layers, footing.width, footing.length, footing.embedment, q, gwl).is_some(),
        part_1::uncovered_averaging_depth(&doc.layers, footing.width, footing.embedment).is_some(),
    )
}

/// 📏️ One ratio against its limit; within the limit it stays unverified while a settlement it rests on is `cut_short`.
#[allow(clippy::too_many_arguments, reason = "every argument is one field of the reported check")]
fn ratio_result(id: String, title: (&str, &str), clause: &str, subject: SubjectRef, annex: AnnexChoice, value: f64, limit: f64, explanation: (String, String), remedy: (&str, &str), cut_short: bool, loads: &[&SpreadFoundation]) -> CheckResult {
    let (layers, subject_label) = (SubjectRef { path: "layers".into(), ..subject.clone() }, subject.label.clone());
    let mut check = CheckResult::assess(id, "EN 1997-1", ClauseId::new("EN 1997-1", "6", clause), subject.clone(), loc(title.0, title.1))
        .annex(annex)
        .utilization(Quantity::new(QuantityKind::Dimensionless, value), Quantity::new(QuantityKind::Dimensionless, limit))
        .explanation(loc(&explanation.0, &explanation.1));
    if value > limit {
        check = check.remedy(Remedy::at_most(subject, Quantity::new(QuantityKind::Dimensionless, value), Quantity::new(QuantityKind::Dimensionless, limit), loc(remedy.0, remedy.1)));
    }
    if cut_short && value <= limit {
        check = check
            .status(CheckStatus::UnverifiedBasis)
            .explanation(loc(
                &format!("{} A settlement it rests on is itself unverified, because the entered soil layers end too early.", explanation.0),
                &format!("{} Eine zugrunde liegende Setzung ist selbst nicht nachgewiesen, weil die eingegebenen Bodenschichten zu früh enden.", explanation.1),
            ))
            .remedy(Remedy::advisory(layers, loc("Enter the soil layers down to the depth that the settlement of each footing needs.", "Die Bodenschichten bis zu der Tiefe eingeben, die die Setzung jedes Fundaments braucht.")));
    }
    let owner = missing_inputs::Owner { collection: "footings", id: loads.first().map_or("", |footing| footing.id.as_str()), en: subject_label.en, de: subject_label.de, annex };
    let loads: Vec<missing_inputs::Need> = loads.iter().flat_map(|footing| missing_inputs::footing_loads(footing)).collect();
    owner.resting_on(check, value / limit, &loads).ndps(&["ndp.en1997.sls.angular-distortion-limit", "ndp.en1997.sls.tilt-limit", "ndp.en1997.6.6.settlement-cutoff-ratio", "ndp.en1997.6.6.elastic-averaging-depth", "ndp.en1997.6.6.neighbour-depth-factor"]).build()
}

/// 🧱️ Whether two rectangular bases overlap in plan: no side direction of either separates them (separating-axis test).
fn overlapping((a, at): (&SpreadFoundation, &Placement), (b, there): (&SpreadFoundation, &Placement)) -> bool {
    let axes = [at.yaw, at.yaw + std::f64::consts::FRAC_PI_2, there.yaw, there.yaw + std::f64::consts::FRAC_PI_2].map(|angle| (angle.cos(), angle.sin()));
    let reach = |footing: &SpreadFoundation, yaw: f64, (x, y): (f64, f64)| 0.5 * (footing.width * (yaw.cos() * x + yaw.sin() * y).abs() + footing.length * (yaw.cos() * y - yaw.sin() * x).abs());
    axes.into_iter().all(|axis| ((there.x - at.x) * axis.0 + (there.y - at.y) * axis.1).abs() < reach(a, at.yaw, axis) + reach(b, there.yaw, axis) - 1e-6)
}

/// 📍️ The footings the pair checks cannot reach: one without a placement beside placed ones stays unverified, two footings at one position are an input error, and two that overlap in plan stay unverified, because no check knows a common base.
fn push_placement_gaps(doc: &En1997Snapshot, report: &mut CheckReport, annex: AnnexChoice, placed: &[(&SpreadFoundation, &Placement)]) {
    let owner = |id: &'_ str| (format!("Footing {id}"), format!("Fundament {id}"));
    let verification = |id: String| missing_inputs::Verification { id, part: "EN 1997-1".into(), clause: ClauseId::new("EN 1997-1", "6", "6.6.2"), title: loc("Placement for the differential settlement", "Platzierung für die Setzungsdifferenz") };
    for footing in doc.footings.iter().filter(|footing| !doc.placements.iter().any(|placement| placement.id == footing.id)) {
        let (en, de) = owner(&footing.id);
        let row = missing_inputs::Owner { collection: "footings", id: &footing.id, en, de, annex };
        let need = missing_inputs::Need { path: "placements".into(), en: "placement of the footing", de: "Platzierung des Fundaments", given: false };
        report.extend(row.missing(verification(format!("en1997.6.6.placement.{}", footing.id)), CheckStatus::UnverifiedBasis, &[need]));
    }
    for (index, (first, at)) in placed.iter().enumerate() {
        for (second, _) in placed[index + 1..].iter().filter(|(_, other)| (other.x - at.x).hypot(other.y - at.y) < 1e-6).take(1) {
            let (en, de) = owner(&second.id);
            let row = missing_inputs::Owner { collection: "footings", id: &second.id, en, de, annex };
            let need = missing_inputs::Need { path: id_path("placements", &second.id, "x"), en: "a position of its own for the footing", de: "eigene Lage des Fundaments", given: false };
            report.extend(row.missing(verification(format!("en1997.6.6.coincident.{}.{}", first.id, second.id)), CheckStatus::Fail, &[need]));
        }
        for (second, _) in placed[index + 1..].iter().filter(|other| (other.1.x - at.x).hypot(other.1.y - at.y) >= 1e-6 && overlapping(placed[index], **other)).take(1) {
            let (en, de) = owner(&second.id);
            let row = missing_inputs::Owner { collection: "footings", id: &second.id, en, de, annex };
            let need = missing_inputs::Need { path: id_path("placements", &second.id, "x"), en: "a position clear of the other footing, which this one overlaps in plan", de: "eine Lage neben dem anderen Fundament, das dieses im Grundriss überdeckt", given: false };
            report.extend(row.missing(verification(format!("en1997.6.6.overlap.{}.{}", first.id, second.id)), CheckStatus::UnverifiedBasis, &[need]));
        }
    }
}

/// 🤝 Largest number of footing pairs that are all listed; beyond it each footing lists the pair with its largest value of every measure, so the rows grow with the footings and not with their square, and no larger value is left out.
pub const ALL_PAIRS_MAX: usize = 64;

/// 🤝 The listed pairs `(i, j)`, i < j, of `count` footings, see [`ALL_PAIRS_MAX`].
fn listed_pairs(count: usize, measures: &[&dyn Fn(usize, usize) -> f64]) -> std::collections::BTreeSet<(usize, usize)> {
    if count * count.saturating_sub(1) / 2 <= ALL_PAIRS_MAX {
        return (0..count).flat_map(|i| (i + 1..count).map(move |j| (i, j))).collect();
    }
    measures.iter().flat_map(|measure| (0..count).filter_map(move |i| (0..count).filter(|j| *j != i).map(|j| (i.min(j), i.max(j))).max_by(|a, b| measure(a.0, a.1).total_cmp(&measure(b.0, b.1))))).collect()
}

pub fn check_sls_pairs(doc: &En1997Snapshot, report: &mut CheckReport, annex: AnnexChoice, gwl: f64, scope: Scope<'_>) {
    if !scope.part("sls-pairs") {
        return;
    }
    let placed = placed_footings(doc);
    if placed.len() < 2 {
        report.push(
            CheckResult::assess("en1997.6.6.pairs.na", "EN 1997-1", ClauseId::new("EN 1997-1", "6", "6.6"), SubjectRef::whole(loc("Project", "Projekt")), loc("Differential settlement and tilt", "Setzungsdifferenz und Schiefstellung"))
                .not_applicable(loc("Fewer than two footings with a persisted placement.", "Weniger als zwei Fundamente mit gespeicherter Platzierung."))
                .annex(annex)
                .build(),
        );
        return;
    }
    if doc.layers.is_empty() {
        report.push(
            CheckResult::assess("en1997.6.6.pairs.na", "EN 1997-1", ClauseId::new("EN 1997-1", "6", "6.6"), SubjectRef::whole(loc("Project", "Projekt")), loc("Differential settlement and tilt", "Setzungsdifferenz und Schiefstellung"))
                .not_applicable(loc("No soil layer is entered; every footing reports it as an input error.", "Es ist keine Bodenschicht eingegeben; jedes Fundament meldet das als Eingabefehler."))
                .annex(annex)
                .build(),
        );
        return;
    }
    push_placement_gaps(doc, report, annex, &placed);
    let settlements = settlements_with_interaction(doc, &placed, gwl);
    let loaded: Vec<&SpreadFoundation> = placed.iter().map(|(footing, _)| *footing).collect();
    let cut: Vec<(bool, bool)> = placed.iter().map(|(footing, _)| settlements_cut_short(doc, footing, gwl)).collect();
    let (beta_limit, tilt_limit) = (ndp_number("ndp.en1997.sls.angular-distortion-limit", annex), ndp_number("ndp.en1997.sls.tilt-limit", annex));
    for (method, pick, en, de) in [("oed", 0usize, "oedometric", "ödometrisch"), ("el", 1usize, "elastic", "elastisch")] {
        let value = |i: usize| if pick == 0 { settlements[i].0 } else { settlements[i].1 };
        let short = |i: usize| if pick == 0 { cut[i].0 } else { cut[i].1 };
        let any_short = (0..placed.len()).any(short);
        let points: Vec<(f64, f64, f64)> = placed.iter().enumerate().map(|(i, (_, p))| (p.x, p.y, value(i))).collect();
        let plane = settlement_plane(&points);
        let distance = |i: usize, j: usize| (placed[j].1.x - placed[i].1.x).hypot(placed[j].1.y - placed[i].1.y);
        let distortion = |i: usize, j: usize| if distance(i, j) < 1e-6 { 0.0 } else { pair_distortion(annex, value(i), value(j), distance(i, j), beta_limit) };
        let rotation = |i: usize, j: usize| match plane {
            Some((_, gx, gy)) if distance(i, j) >= 1e-6 => ((value(j) - value(i) - gx * (placed[j].1.x - placed[i].1.x) - gy * (placed[j].1.y - placed[i].1.y)) / distance(i, j)).abs(),
            _ => 0.0,
        };
        let listed = listed_pairs(placed.len(), &[&distortion, &rotation]);
        let (more_en, more_de) = if listed.len() * 2 < placed.len() * (placed.len() - 1) { (format!(" With {} footings only the governing pairs of each footing are listed.", placed.len()), format!(" Bei {} Fundamenten sind nur die maßgebenden Paare jedes Fundaments aufgeführt.", placed.len())) } else { Default::default() };
        for i in 0..placed.len() {
            for j in listed.range((i, 0)..(i + 1, 0)).map(|(_, j)| *j) {
                let (a, b) = (placed[i], placed[j]);
                let (dx, dy) = (b.1.x - a.1.x, b.1.y - a.1.y);
                let length = dx.hypot(dy);
                if length < 1e-6 {
                    continue;
                }
                let delta = value(j) - value(i);
                let subject = SubjectRef::new(&a.0.id, format!("footings[id={}]", a.0.id), loc(&format!("Footing {}", a.0.id), &format!("Fundament {}", a.0.id)));
                let beta = pair_distortion(annex, value(i), value(j), length, beta_limit);
                report.push(ratio_result(
                    format!("en1997.6.6.angular.{method}.{}.{}", a.0.id, b.0.id),
                    (&format!("Angular distortion {} – {} ({en})", a.0.id, b.0.id), &format!("Winkelverdrehung {} – {} ({de})", a.0.id, b.0.id)),
                    "6.6.2",
                    subject.clone(),
                    annex,
                    beta,
                    beta_limit,
                    (format!("Δs = {:.1} mm over L = {:.2} m gives β = 1/{:.0}.{more_en}", delta.abs() * 1000.0, length, 1.0 / beta.max(1e-12)), format!("Δs = {} mm auf L = {} m ergibt β = 1/{:.0}.{more_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", delta.abs() * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", length)), 1.0 / beta.max(1e-12))),
                    ("Widen or found deeper the footing with the larger settlement, or place the footings closer.", "Das Fundament mit der größeren Setzung verbreitern oder tiefer gründen, oder die Fundamente näher zusammenrücken."),
                    short(i) || short(j),
                    &loaded,
                ));
                if let Some((_, gx, gy)) = plane {
                    let relative = (delta / length - (gx * dx + gy * dy) / length).abs();
                    report.push(ratio_result(
                        format!("en1997.6.6.rotation.{method}.{}.{}", a.0.id, b.0.id),
                        (&format!("Relative rotation {} – {} ({en})", a.0.id, b.0.id), &format!("Relative Verdrehung {} – {} ({de})", a.0.id, b.0.id)),
                        "6.6.2",
                        subject,
                        annex,
                        relative,
                        beta_limit,
                        (format!("Pair slope minus fitted tilt component: {:.5}.", relative), format!("Paarneigung abzüglich Neigungskomponente der Ausgleichsebene: {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", relative)))),
                        ("Reduce the settlement scatter between the two footings.", "Die Setzungsstreuung zwischen den beiden Fundamenten verringern."),
                        any_short,
                        &loaded,
                    ));
                }
            }
        }
        let tilt = match plane {
            Some((_, gx, gy)) => gx.hypot(gy),
            None => {
                let (a, b) = (placed[0], placed[1]);
                (value(1) - value(0)).abs() / (b.1.x - a.1.x).hypot(b.1.y - a.1.y).max(1e-9)
            }
        };
        let subject = SubjectRef::new(&placed[0].0.id, "footings", loc("Footings", "Fundamente"));
        report.push(ratio_result(
            format!("en1997.6.6.tilt.{method}"),
            (&format!("Tilt of the settlement plane ({en})", ), &format!("Schiefstellung der Setzungsebene ({de})")),
            "6.6.2",
            subject,
            annex,
            tilt,
            tilt_limit,
            (format!("Gradient of the fitted settlement plane {:.5} (1/{:.0}).", tilt, 1.0 / tilt.max(1e-12)), format!("Gradient der Ausgleichsebene {} (1/{:.0}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", tilt)), 1.0 / tilt.max(1e-12))),
            ("Equalise the footing pressures or stiffen the soft side of the structure.", "Die Fundamentpressungen angleichen oder die weiche Seite des Bauwerks aussteifen."),
            any_short,
            &loaded,
        ));
    }
}
