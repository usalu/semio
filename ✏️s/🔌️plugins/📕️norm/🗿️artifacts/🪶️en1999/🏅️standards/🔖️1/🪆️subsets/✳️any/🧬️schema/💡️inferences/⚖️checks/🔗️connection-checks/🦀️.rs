//! 🔗️ EN 1999 connection checks: bolts, rivets and welds (EN 1999-1-1 §8) of one aluminium connection.

use super::*;
use super::joints;
use super::part_en1990::GoverningEffects;

//#region 🔖️ComplianceHelpers
struct Demand {
    n: f64,
    v: f64,
    m: f64,
    m_y: f64,
    m_z: f64,
}

fn demand(g: &GoverningEffects) -> Demand {
    Demand { n: g.n_ed, v: g.v_y_ed.hypot(g.v_z_ed), m: g.m_y_ed.hypot(g.m_z_ed), m_y: g.m_y_ed.abs(), m_z: g.m_z_ed.abs() }
}

struct Bolting {
    n_bolts: f64,
    d0: f64,
    f_v_rd: f64,
    f_b_rd: f64,
    f_t_rd: f64,
    f_v_ed: f64,
    f_t_ed: f64,
    governing: usize,
    beta_lf: f64,
    rivet: bool,
    shear_rows: Vec<&'static str>,
    tension_rows: Vec<&'static str>,
    hole_rows: Vec<&'static str>,
}

/// 🔖️ The effects `g` with the registry `rows` of the resistances a check compares them with.
fn resting(g: &GoverningEffects, rows: &[&'static str]) -> GoverningEffects {
    GoverningEffects { ndps: [g.ndps.as_slice(), rows].concat(), ..g.clone() }
}

fn bolting(conn: &AluminiumConnection, alloy: &part_1_1::AlloyProps, params: &na_de::AnnexParams, d: &Demand) -> Bolting {
    let b = &conn.bolts;
    let n_bolts = (f64::from(b.rows) * f64::from(b.bolts_per_row)).max(1.0);
    let l_j = (f64::from(b.rows) - 1.0).max(0.0) * b.pitch;
    let least_spacing = semio_s_plugin_norm_compliance::record_ndp_reads(|| joints::min_spacing_d0() * joints::hole_diameter(b.diameter)).0;
    let ((beta_lf, f_v_rd, f_b_rd, forces), shear_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        let beta_lf = joints::long_joint_factor(l_j, b.diameter);
        let f_ub = joints::fastener_fu_pa(&b.material);
        (
            beta_lf,
            joints::shear_resistance(&b.material, b.diameter, params.gamma_m2) * beta_lf,
            joints::bearing_resistance(b.edge_distance, b.pitch, if b.bolts_per_row > 1 { b.edge_distance.min(0.5 * b.gauge.max(least_spacing)) } else { b.edge_distance }, b.diameter, b.plate_thickness, alloy.f_u_pa, f_ub, params.gamma_m2),
            joints::fastener_forces(conn.force_method, b.rows, b.bolts_per_row, b.pitch, b.gauge, d.v, conn.load_eccentricity),
        )
    });
    let shear_rows = [shear_rows, alloy.rows.ultimate()].concat();
    let (d0, hole_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| joints::hole_diameter(b.diameter));
    let (f_t_rd, tension_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| joints::tension_resistance(&b.material, b.diameter, params.gamma_m2));
    let along = (f64::from(b.rows.max(1)), b.pitch);
    let across = (f64::from(b.bolts_per_row.max(1)), b.gauge);
    let tension_of = |moment: f64, own: (f64, f64), other: (f64, f64)| {
        let (count, arm) = if own.0 > 1.0 { own } else { other };
        let z2 = count * (count * count - 1.0) / 12.0 * arm * arm * n_bolts / count;
        if z2 > 0.0 { moment * (count - 1.0) * 0.5 * arm / z2 } else { moment / arm.max(1e-6) }
    };
    let f_m = tension_of(d.m_y, along, across) + tension_of(d.m_z, across, along);
    let governing = joints::governing_fastener(&forces);
    Bolting {
        n_bolts,
        d0,
        f_v_rd,
        f_b_rd,
        f_t_rd,
        f_v_ed: forces.get(governing).map_or(d.v / n_bolts, joints::FastenerForce::resultant),
        f_t_ed: d.n.max(0.0) / n_bolts + f_m,
        governing,
        beta_lf,
        rivet: joints::is_rivet(&b.material),
        shear_rows,
        tension_rows,
        hole_rows,
    }
}

fn conn_subject(conn: &AluminiumConnection, path: &str) -> SubjectRef {
    SubjectRef::new(&conn.id, format!("connections[id={}].{path}", conn.id), conn_label(&conn.id))
}

fn count_remedies(conn: &AluminiumConnection, u: f64) -> Vec<Remedy> {
    if u <= 1.0 { return Vec::new(); }
    let rows = f64::from(conn.bolts.rows);
    let per = f64::from(conn.bolts.bolts_per_row);
    vec![
        Remedy::at_least(conn_subject(conn, "bolts.rows"), Quantity::new(QuantityKind::Dimensionless, rows), Quantity::new(QuantityKind::Dimensionless, (rows * u * 1.01).ceil().max(rows + 1.0)), loc("Add bolt rows.", "Schraubenreihen ergänzen.")),
        Remedy::at_least(conn_subject(conn, "bolts.boltsPerRow"), Quantity::new(QuantityKind::Dimensionless, per), Quantity::new(QuantityKind::Dimensionless, (per * u * 1.01).ceil().max(per + 1.0)), loc("Add bolts per row.", "Schrauben je Reihe ergänzen.")),
    ]
}

/// 📏️ Asks for a thicker plate where the utilisation `u` is above 1 and Table 3.2 still gives the thicker plate a strength.
fn thicker_plate(conn: &AluminiumConnection, material: &AluminiumMaterial, welded: bool, u: f64) -> Vec<Remedy> {
    let t = conn.bolts.plate_thickness;
    if u <= 1.0 { return Vec::new(); }
    part_1_1::thickness_with_strength(&material.designation, material.product_form, welded, t, t * u * 1.01)
        .map(|needed| Remedy::at_least(conn_subject(conn, "bolts.plateThickness"), q_length(t), q_length(needed), loc("Increase the plate thickness.", "Blechdicke erhöhen.")))
        .into_iter()
        .collect()
}

/// 🧭 The governing effects a connection check reads: bolt shear, block tearing and plate tension the shear force, bolt tension and punching the axial force and the moments, the pin checks and the weld the axial force and the shear force (the weld and the interaction also the moments).
fn reads_of<'a>(id: &str, g: &GoverningEffects) -> Vec<(&'a str, f64)> {
    let shear = [("vYK", g.v_y_ed), ("vZK", g.v_z_ed)];
    let moments = [("mYK", g.m_y_ed), ("mZK", g.m_z_ed)];
    let axial = ("nK", g.n_ed);
    if id.ends_with("tension") || id.ends_with("punch") {
        [("nK", g.n_ed.max(0.0))].into_iter().chain(moments).collect()
    } else if id.ends_with("weld") || id.ends_with("vt") || id.ends_with("haz") {
        [axial].into_iter().chain(shear).chain(moments).collect()
    } else if id.contains(".pin.") {
        [axial].into_iter().chain(shear).collect()
    } else {
        shear.into_iter().collect()
    }
}

/// 🔗 The loads a connection check rests on: its own actions, or the largest internal forces of its member when it has none.
fn loads_text(conn: &AluminiumConnection) -> (String, String) {
    if conn.actions.is_empty() {
        return (
            format!("the connection has no actions of its own, so it is checked with the largest internal forces of member '{}'", conn.member_id),
            format!("der Anschluss hat keine eigenen Einwirkungen und wird daher mit den größten Schnittgrößen des Bauteils '{}' nachgewiesen", conn.member_id),
        );
    }
    actions_digest(&conn.actions)
}

/// 🗣️ The English phrases of the connection texts with their German ones, see [`in_both`].
const CONNECTION_WORDS: [(&str, &str); 11] = [("with outer plates", "mit Außenblechen"), ("(instantaneous-centre method)", "(Momentanpolverfahren)"), ("(elastic method)", "(elastisches Verfahren)"), ("per bolt", "je Schraube"), ("single line, concentric", "eine Reihe, zentrisch"), (" lines,", " Reihen,"), ("per plane", "je Scherfuge"), ("pin(s)", "Bolzen"), ("per pin", "je Bolzen"), ("weld metal", "Schweißgut"), ("HAZ boundary", "WEZ-Rand")];

fn emit(out: &mut Vec<CheckResult>, conn: &AluminiumConnection, gaps: &(String, String), annex: AnnexChoice, g: &GoverningEffects, id: &str, sec: &str, title: (&str, &str), path: &str, computed: Quantity, limit: Quantity, expl: String, remedies: Vec<Remedy>) {
    emit_in_both(out, conn, gaps, annex, g, id, sec, title, path, computed, limit, in_both(expl, &CONNECTION_WORDS), remedies);
}

fn emit_in_both(out: &mut Vec<CheckResult>, conn: &AluminiumConnection, gaps: &(String, String), annex: AnnexChoice, g: &GoverningEffects, id: &str, sec: &str, title: (&str, &str), path: &str, computed: Quantity, limit: Quantity, expl: (String, String), mut remedies: Vec<Remedy>) {
    let u = if limit.value > 0.0 { computed.value.abs() / limit.value } else { 0.0 };
    remedies.extend(leaf_remedies("connections", &conn.id, &conn.actions, u, &conn_label(&conn.id), "Reduce the connection load", "Anschlusslast senken", &reads_of(id, g)));
    out.push(partly_covered(utilization_builder(
        format!("{id}.{}", conn.id),
        "DIN EN 1999-1-1",
        clause(sec),
        conn_subject(conn, path),
        loc(title.0, title.1),
        computed,
        limit,
        annex,
        &g.ndps,
        loc(&(format!("{} (ULS {}, lead {}); {}", expl.0, g.label(), g.action_id, loads_text(conn).0) + &gaps.0), &(format!("{} (GZT {}, führend {}); {}", expl.1, g.label(), g.action_id, loads_text(conn).1) + &gaps.1)),
        remedies,
    ), u, gaps.0.is_empty()).build());
}

fn bolted_checks(conn: &AluminiumConnection, gaps: &(String, String), annex: AnnexChoice, params: &na_de::AnnexParams, alloy: &part_1_1::AlloyProps, g: &GoverningEffects, material: &AluminiumMaterial, out: &mut Vec<CheckResult>) {
    let d = demand(g);
    let bt = bolting(conn, alloy, params, &d);
    let b = &conn.bolts;
    if !joints::is_fastener_grade(&b.material) {
        let subject = conn_subject(conn, "bolts.material");
        out.push(
            CheckResult::assess(format!("en1999.8.5.grade.{}", conn.id), "DIN EN 1999-1-1", clause("8.5"), subject.clone(), loc("Fastener grade", "Verbindungsmittelgüte"))
                .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
                .explanation(loc(&format!("Unknown fastener grade '{}'.", b.material), &format!("Unbekannte Verbindungsmittelgüte '{}'.", b.material)))
                .annex(annex)
                .remedy(Remedy::one_of(subject, joints::FASTENER_GRADES.iter().map(|s| (*s).to_string()).collect(), loc("Pick a supported fastener grade.", "Unterstützte Verbindungsmittelgüte wählen.")))
                .build(),
        );
        return;
    }
    let f_rd = bt.f_v_rd.min(bt.f_b_rd);
    let u = bt.f_v_ed / f_rd.max(1e-9);
    let rem = count_remedies(conn, u);
    emit(out, conn, gaps, annex, &resting(g, &bt.shear_rows), "en1999.8.5.bolt", "8.5", ("Bolt shear and bearing", "Schrauben Abscheren und Lochleibung"), "bolts.rows",
        q_force(bt.f_v_ed), q_force(f_rd.max(1e-9)),
        format!("F_v,Ed,max = {:.2} kN (i = {}), V/n = {:.2} kN, e = {:.0} mm ({}), F_v,Rd = {:.2} kN (β_Lf = {:.3}), F_b,Rd = {:.2} kN, n = {}", bt.f_v_ed / 1e3, bt.governing + 1, d.v / bt.n_bolts / 1e3, conn.load_eccentricity * 1e3, english_name(&conn.force_method), bt.f_v_rd / 1e3, bt.beta_lf, bt.f_b_rd / 1e3, bt.n_bolts), rem);
    if !bt.rivet {
        let u_t = bt.f_t_ed / bt.f_t_rd.max(1e-9);
        emit(out, conn, gaps, annex, &resting(g, &bt.tension_rows), "en1999.8.5.tension", "8.5", ("Bolt tension", "Schrauben Zug"), "bolts.rows", q_force(bt.f_t_ed), q_force(bt.f_t_rd.max(1e-9)),
            format!("F_t,Ed = {:.2} kN per bolt, F_t,Rd = {:.2} kN", bt.f_t_ed / 1e3, bt.f_t_rd / 1e3), count_remedies(conn, u_t));
        let factor = joints::shear_tension_factor();
        let u_vt = bt.f_v_ed / f_rd.max(1e-9) + bt.f_t_ed / (factor * bt.f_t_rd.max(1e-9));
        emit(out, conn, gaps, annex, &resting(g, &[bt.shear_rows.as_slice(), bt.tension_rows.as_slice()].concat()), "en1999.8.5.vt", "8.5", ("Bolt shear and tension interaction", "Schrauben Interaktion Abscheren und Zug"), "bolts.rows", q_dim(u_vt), q_dim(1.0),
            format!("F_v,Ed/F_Rd + F_t,Ed/({factor}·F_t,Rd) = {u_vt:.3}"), count_remedies(conn, u_vt));
        let b_p = joints::punching_resistance(b.diameter, b.plate_thickness, alloy.f_u_pa, params.gamma_m2);
        let u_p = bt.f_t_ed / b_p.max(1e-9);
        emit(out, conn, gaps, annex, &resting(g, &alloy.rows.ultimate()), "en1999.8.5.punch", "8.5", ("Punching shear B_p,Rd", "Durchstanzen B_p,Rd"), "bolts.plateThickness", q_force(bt.f_t_ed), q_force(b_p.max(1e-9)),
            format!("B_p,Rd = {:.2} kN (d_m = {}·d)", b_p / 1e3, joints::mean_diameter_ratio()),
            thicker_plate(conn, material, false, u_p));
    }
    for suffix in ["pitch", "edge", "gauge", "emax"] {
        let (name_en, name_de, path, actual, factor) = match suffix {
            "pitch" => ("Pitch p1", "Teilung p1", "bolts.pitch", b.pitch, Some(joints::min_pitch_d0())),
            "edge" => ("Edge distances e1, e2", "Randabstände e1, e2", "bolts.edgeDistance", b.edge_distance, Some(joints::min_edge_d0())),
            "gauge" => ("Spacing p2", "Lochabstand p2", "bolts.gauge", b.gauge, Some(joints::min_spacing_d0())),
            _ => ("Edge distances e1, e2", "Randabstände e1, e2", "bolts.edgeDistance", b.edge_distance, None),
        };
        let (is_min, applies) = (factor.is_some(), suffix != "gauge" || b.bolts_per_row > 1);
        let bound = factor.map_or_else(|| joints::max_edge(b.plate_thickness), |f| f * bt.d0);
        let (en, de) = factor.map_or_else(
            || (format!("{name_en} ≤ 4·t + 40 mm"), format!("{name_de} ≤ 4·t + 40 mm")),
            |f| (format!("{name_en} ≥ {f}·d0"), format!("{name_de} ≥ {}·d0", f.to_string().replace('.', ","))),
        );
        let (en, de) = (en.as_str(), de.as_str());
        let util = if !applies { 0.0 } else if is_min { bound / actual.max(1e-9) } else { actual / bound.max(1e-9) };
        let mut result = CheckResult::assess(format!("en1999.8.5.{suffix}.{}", conn.id), "DIN EN 1999-1-1", clause("8.5"), conn_subject(conn, path), loc(en, de))
            .utilization(q_dim(util), q_dim(1.0))
            .annex(annex)
            .explanation(loc(&format!("{en}: {:.1} mm against {:.1} mm (d0 = {:.1} mm)", actual * 1e3, bound * 1e3, bt.d0 * 1e3), &format!("{de}: {} mm gegenüber {} mm (d0 = {} mm)", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", actual * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", bound * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", bt.d0 * 1e3)))));
        if util > 1.0 {
            result = result.remedy(if is_min {
                Remedy::at_least(conn_subject(conn, path), q_length(actual), q_length(bound), loc("Increase the distance.", "Abstand vergrößern."))
            } else {
                Remedy::at_most(conn_subject(conn, path), q_length(actual), q_length(bound), loc("Reduce the distance.", "Abstand verkleinern."))
            });
        }
        out.push(result.ndps(if is_min { &bt.hole_rows } else { &[] }).ndp_reads().build());
    }
    if b.rows > 1 {
        let p_max = joints::max_pitch(b.plate_thickness);
        let u_p = b.pitch / p_max.max(1e-9);
        let mut c = CheckResult::assess(format!("en1999.8.5.pmax.{}", conn.id), "DIN EN 1999-1-1", clause("8.5"), conn_subject(conn, "bolts.pitch"), loc("Pitch p1 ≤ min(14·t, 200 mm)", "Teilung p1 ≤ min(14·t, 200 mm)"))
            .utilization(q_dim(u_p), q_dim(1.0))
            .annex(annex)
            .explanation(loc(&format!("Pitch p1 = {:.1} mm, maximum p1,max = {:.1} mm", b.pitch * 1e3, p_max * 1e3), &format!("Teilung p1 = {} mm, Höchstwert p1,max = {} mm", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", b.pitch * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", p_max * 1e3)))));
        if u_p > 1.0 { c = c.remedy(Remedy::at_most(conn_subject(conn, "bolts.pitch"), q_length(b.pitch), q_length(p_max), loc("Reduce the pitch.", "Teilung verkleinern."))); }
        out.push(c.ndp_reads().build());
    }
    let block = joints::block_tearing(b.rows, b.edge_distance, b.pitch, b.edge_distance, b.diameter, b.plate_thickness, alloy.f_u_pa, alloy.f_o_pa, params.gamma_m1, params.gamma_m2);
    let u_blk = d.v / block.max(1e-9);
    emit(out, conn, gaps, annex, &resting(g, &[alloy.rows.yielding(), alloy.rows.ultimate()].concat()), "en1999.8.5.block", "8.5.2.3", ("Block tearing", "Blockversagen"), "bolts.edgeDistance", q_force(d.v), q_force(block.max(1e-9)),
        format!("V_eff,Rd = {:.2} kN (single line, concentric)", block / 1e3),
        if u_blk > 1.0 { vec![Remedy::at_least(conn_subject(conn, "bolts.edgeDistance"), q_length(b.edge_distance), q_length(b.edge_distance * u_blk * 1.1), loc("Increase the edge distance.", "Randabstand vergrößern."))] } else { Vec::new() });
    let width = joints::plate_width(b.bolts_per_row, b.gauge, b.edge_distance);
    let net = joints::net_width(width, bt.d0, b.bolts_per_row, b.gauge, conn.hole_stagger);
    let (n_o_rd, n_u_rd) = joints::plate_tension_resistances(width, net, b.plate_thickness, alloy.f_o_pa, alloy.f_u_pa, params.gamma_m1, params.gamma_m2);
    let net_factor = part_1_1::net_section_factor();
    let n_rd = n_o_rd.min(n_u_rd).max(1e-9);
    let u_net = d.v / n_rd;
    let mut net_remedies = Vec::new();
    if u_net > 1.0 {
        let wider = (u_net * 1.01 - 1.0) * net / 2.0;
        net_remedies.extend(thicker_plate(conn, material, false, u_net));
        net_remedies.push(Remedy::at_least(conn_subject(conn, "bolts.edgeDistance"), q_length(b.edge_distance), q_length(b.edge_distance + wider.max(1e-3)), loc("Increase the edge distance (wider plate).", "Randabstand vergrößern (breiteres Blech).")));
    }
    emit(out, conn, gaps, annex, &resting(g, &[alloy.rows.yielding(), alloy.rows.ultimate(), bt.hole_rows].concat()), "en1999.8.5.net", "6.2.3", ("Plate tension at the bolt lines (gross yield, net section)", "Blechzug an den Schraubenlinien (Brutto-Fließen, Nettoquerschnitt)"), "bolts.plateThickness", q_force(d.v), q_force(n_rd),
        format!("b = {:.1} mm, b_net = {:.2} mm (n = {} lines, d0 = {:.1} mm, s = {:.1} mm), N_o,Rd = {:.2} kN, N_u,Rd = {net_factor}·A_net·f_u/γ_M2 = {:.2} kN (A_net = {:.1} mm²)", width * 1e3, net * 1e3, b.bolts_per_row, bt.d0 * 1e3, conn.hole_stagger * 1e3, n_o_rd / 1e3, n_u_rd / 1e3, net * b.plate_thickness * 1e6), net_remedies);
}

fn pinned_checks(conn: &AluminiumConnection, gaps: &(String, String), annex: AnnexChoice, params: &na_de::AnnexParams, alloy: &part_1_1::AlloyProps, g: &GoverningEffects, material: &AluminiumMaterial, out: &mut Vec<CheckResult>) {
    let d = demand(g);
    let b = &conn.bolts;
    if !joints::is_fastener_grade(&b.material) {
        let subject = conn_subject(conn, "bolts.material");
        out.push(
            CheckResult::assess(format!("en1999.8.5.grade.{}", conn.id), "DIN EN 1999-1-1", clause("8.5"), subject.clone(), loc("Pin grade", "Bolzengüte"))
                .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
                .explanation(loc(&format!("Unknown pin grade '{}'.", b.material), &format!("Unbekannte Bolzengüte '{}'.", b.material)))
                .annex(annex)
                .remedy(Remedy::one_of(subject, joints::FASTENER_GRADES.iter().map(|s| (*s).to_string()).collect(), loc("Pick a supported pin grade.", "Unterstützte Bolzengüte wählen.")))
                .build(),
        );
        return;
    }
    let n_pins = (f64::from(b.rows) * f64::from(b.bolts_per_row)).max(1.0);
    let f_ed = d.v.hypot(d.n.abs()) / n_pins;
    let f_v_ed = f_ed * 0.5;
    let (f_v_rd, shear_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| joints::pin_shear_resistance(&b.material, b.diameter, params.gamma_m2));
    let (f_b_rd, bearing_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| joints::pin_bearing_resistance(b.plate_thickness, b.diameter, alloy.f_o_pa, params.gamma_m1));
    let ((m_ed, m_rd), bending_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (joints::pin_bending_moment(f_ed, b.plate_thickness), joints::pin_bending_resistance(&b.material, b.diameter, params.gamma_m2)));
    let diameter_remedy = |u: f64| if u > 1.0 { vec![Remedy::at_least(conn_subject(conn, "bolts.diameter"), q_length(b.diameter), q_length(b.diameter * u.sqrt() * 1.01), loc("Increase the pin diameter.", "Bolzendurchmesser erhöhen."))] } else { Vec::new() };
    let u_v = f_v_ed / f_v_rd.max(1e-9);
    emit(out, conn, gaps, annex, &resting(g, &shear_rows), "en1999.8.5.pin.shear", "8.5", ("Pin shear (double shear)", "Bolzen Abscheren (zweischnittig)"), "bolts.diameter", q_force(f_v_ed), q_force(f_v_rd.max(1e-9)),
        format!("F_v,Ed = {:.2} kN per plane, F_v,Rd = {:.2} kN, {} pin(s)", f_v_ed / 1e3, f_v_rd / 1e3, n_pins), diameter_remedy(u_v));
    let u_b = f_ed / f_b_rd.max(1e-9);
    let mut rem_b = diameter_remedy(u_b);
    rem_b.extend(thicker_plate(conn, material, false, u_b));
    emit(out, conn, gaps, annex, &resting(g, &[bearing_rows, alloy.rows.yielding()].concat()), "en1999.8.5.pin.bearing", "8.5", ("Plate bearing at the pin", "Lochleibung am Bolzen"), "bolts.plateThickness", q_force(f_ed), q_force(f_b_rd.max(1e-9)),
        format!("F_Ed = {:.2} kN per pin, F_b,Rd = {}·t·d·f_o/γ_M1 = {:.2} kN", f_ed / 1e3, joints::pin_bearing_factor(), f_b_rd / 1e3), rem_b);
    let u_m = m_ed / m_rd.max(1e-9);
    emit(out, conn, gaps, annex, &resting(g, &bending_rows), "en1999.8.5.pin.bend", "8.5", ("Pin bending", "Bolzen Biegung"), "bolts.diameter", q_moment(m_ed), q_moment(m_rd.max(1e-9)),
        format!("M_Ed = F_Ed·(b + 2·a)/8 = {:.1} N·m with outer plates a = b/2, M_Rd = {:.1} N·m", m_ed, m_rd), diameter_remedy(u_m));
    let u_i = u_m * u_m + u_v * u_v;
    emit(out, conn, gaps, annex, &resting(g, &[shear_rows.as_slice(), bending_rows.as_slice()].concat()), "en1999.8.5.pin.int", "8.5", ("Pin shear and bending interaction", "Bolzen Interaktion Abscheren und Biegung"), "bolts.diameter", q_dim(u_i), q_dim(1.0),
        format!("(M_Ed/M_Rd)² + (F_v,Ed/F_v,Rd)² = {u_i:.3}"), diameter_remedy(u_i.sqrt()));
}

fn welded_checks(conn: &AluminiumConnection, gaps: &(String, String), annex: AnnexChoice, params: &na_de::AnnexParams, alloy: &part_1_1::AlloyProps, g: &GoverningEffects, material: &AluminiumMaterial, out: &mut Vec<CheckResult>) {
    let d = demand(g);
    let w = &conn.welds;
    let parent_t = conn.bolts.plate_thickness.max(w.throat / 0.7);
    let band = part_1_1::resolve_alloy_for_thickness(&material.designation, material.product_form, parent_t).unwrap_or(*alloy);
    let listed = joints::filler_fw_pa(&w.filler_alloy, &material.designation);
    if listed.is_none() {
        out.push(CheckResult::assess(format!("en1999.8.6.filler.{}", conn.id), "DIN EN 1999-1-1", clause("8.6"), conn_subject(conn, "welds.fillerAlloy"), loc("Filler metal for the parent alloy", "Schweißzusatz für den Grundwerkstoff"))
            .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
            .explanation(loc(
                &format!("Table 8.8 gives no weld strength for filler {} on alloy {}, so the weld has no resistance.", w.filler_alloy, material.designation),
                &format!("Tabelle 8.8 nennt keine Nahtfestigkeit für den Zusatz {} auf der Legierung {}, daher hat die Naht keinen Widerstand.", w.filler_alloy, material.designation),
            ))
            .annex(annex)
            .remedy(Remedy::one_of(conn_subject(conn, "welds.fillerAlloy"), vec!["5356".into(), "5183".into()], loc("Choose a filler the table lists for this alloy.", "Einen Zusatz wählen, den die Tabelle für diese Legierung nennt.")))
            .ndp_reads()
            .build());
    }
    let f_w = listed.unwrap_or(0.0);
    let (metal, haz) = joints::weld_resistance_per_length(w.throat, w.beta_w, f_w, band.f_u_pa, band.rho_u_haz, params.gamma_mw, params.gamma_m2);
    let rd = metal.min(haz);
    let len = w.length.max(1e-9);
    let f_ed = (d.n.abs() / len + 6.0 * d.m / (len * len)).hypot(d.v / len);
    let b_haz = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_1_1::haz_width(parent_t)).0.max(w.haz_extent);
    let u = f_ed / rd.max(1e-9);
    let mut rem = Vec::new();
    if u > 1.0 {
        rem.push(Remedy::at_least(conn_subject(conn, "welds.throat"), q_length(w.throat), q_length(w.throat * u * 1.01), loc("Increase the weld throat.", "Nahtdicke erhöhen.")));
        rem.push(Remedy::at_least(conn_subject(conn, "welds.length"), q_length(w.length), q_length(w.length * u * 1.05), loc("Increase the weld length.", "Nahtlänge erhöhen.")));
    }
    if listed.is_some() { emit(out, conn, gaps, annex, &resting(g, &[band.rows.ultimate(), band.rows.haz_ultimate()].concat()), "en1999.8.6.weld", "8.6", ("Fillet weld resistance (metal and HAZ)", "Kehlnahtwiderstand (Schweißgut und WEZ)"), "welds.throat",
        Quantity::new(QuantityKind::Force, f_ed), Quantity::new(QuantityKind::Force, rd),
        format!("f_Ed = {:.1} N/mm, weld metal {:.1} N/mm (f_w = {:.0} MPa, β_w = {:.2}, γ_Mw = {:.2}), HAZ boundary {:.1} N/mm (ρ_u,haz = {:.2}), b_haz = {:.0} mm", f_ed / 1e3, metal / 1e3, f_w / 1e6, w.beta_w, params.gamma_mw, haz / 1e3, band.rho_u_haz, b_haz * 1e3), rem); }
    let t_p = conn.bolts.plate_thickness;
    let a_g = t_p * len;
    let n_of = |a_haz: f64| ((a_g - a_haz * (1.0 - band.rho_o_haz)) * band.f_o_pa / params.gamma_m1).min((a_g - a_haz * (1.0 - band.rho_u_haz)) * band.f_u_pa / params.gamma_m2);
    let (a_haz, haz_en, haz_de) = match w.direction {
        WeldDirection::Longitudinal => {
            let b_haz = part_1_1::haz_width(parent_t).max(w.haz_extent);
            ((2.0 * b_haz * t_p).min(a_g), format!("longitudinal weld, HAZ strips of b_haz = {:.0} mm on both sides capped at the gross area", b_haz * 1e3), format!("Längsnaht, WEZ-Streifen von b_haz = {:.0} mm auf beiden Seiten, höchstens die Bruttofläche", b_haz * 1e3))
        }
        WeldDirection::Transverse => (a_g, "transverse weld, the full plate width counts as HAZ".into(), "Quernaht, die volle Blechbreite zählt als WEZ".into()),
    };
    let n_haz = n_of(a_haz);
    let f_haz = (d.n.abs() + 6.0 * d.m / len).hypot(3.0f64.sqrt() * d.v);
    let u_haz = f_haz / n_haz.max(1e-9);
    let mut rem_haz = thicker_plate(conn, material, true, u_haz);
    if u_haz > 1.0 && rem_haz.is_empty() {
        rem_haz.push(Remedy::at_least(conn_subject(conn, "welds.length"), q_length(w.length), q_length(w.length * u_haz * 1.05), loc("Increase the weld length.", "Nahtlänge erhöhen.")));
    }
    let (factors, factors_de) = in_both(format!("ρ_o,haz = {:.2}, ρ_u,haz = {:.2} of a MIG weld, b = L_w", band.rho_o_haz, band.rho_u_haz), &[("of a MIG weld", "einer MIG-Naht")]);
    emit_in_both(out, conn, gaps, annex, &resting(g, &band.rows.welded()), "en1999.8.6.haz", "8.6", ("Connected plate in the heat-affected zone", "Angeschlossenes Blech in der Wärmeeinflusszone"), "bolts.plateThickness", q_force(f_haz), q_force(n_haz),
        (format!("N_haz,Rd = min(A_o·f_o/γ_M1, A_u·f_u/γ_M2) = {:.2} kN: {haz_en}, {factors}", n_haz / 1e3),
            format!("N_haz,Rd = min(A_o·f_o/γ_M1, A_u·f_u/γ_M2) = {} kN: {haz_de}, {factors_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", n_haz / 1e3)))), rem_haz);
    let l_min = joints::min_weld_length(w.throat);
    let u_l = l_min / len;
    let (per_throat, least) = joints::min_weld_length_limits();
    let (limits, limits_de) = in_both(format!("max({per_throat}·a, {} mm)", least * 1e3), &[]);
    let mut c = CheckResult::assess(format!("en1999.8.6.length.{}", conn.id), "DIN EN 1999-1-1", clause("8.6"), conn_subject(conn, "welds.length"), loc(&format!("Minimum weld length {limits}"), &format!("Mindestnahtlänge {limits_de}")))
        .utilization(q_dim(u_l), q_dim(1.0))
        .annex(annex)
        .explanation(loc(&format!("Weld length L = {:.0} mm, minimum L,min = {:.0} mm", len * 1e3, l_min * 1e3), &format!("Nahtlänge L = {:.0} mm, Mindestwert L,min = {:.0} mm", len * 1e3, l_min * 1e3)));
    if u_l > 1.0 { c = c.remedy(Remedy::at_least(conn_subject(conn, "welds.length"), q_length(w.length), q_length(l_min), loc("Lengthen the weld.", "Naht verlängern."))); }
    out.push(c.ndp_reads().build());
}

pub fn check_connection(conn: &AluminiumConnection, material: &AluminiumMaterial, member: Option<&AluminiumMember>, member_ids: &[String], annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> Vec<CheckResult> {
    let params = na_de::AnnexParams::for_choice(annex);
    if part_1_1::resolve_alloy(&material.designation, material.product_form).is_none() {
        return vec![alloy_unknown(format!("en1999.3.2.alloy.{}", conn.id), &conn.id, material, annex)];
    }
    let Some(member) = member else {
        return vec![CheckResult::assess(
            format!("en1999.8.ref.{}", conn.id), "DIN EN 1999-1-1", ClauseId::new("EN 1999-1-1", "§8", "8"),
            SubjectRef::new(&conn.id, format!("connections[id={}].memberId", conn.id), loc("Connection", "Anschluss")),
            loc("Connection member reference", "Anschluss-Bauteilverweis"),
        )
        .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
        .explanation(loc(
            &format!("Connection '{}' references missing member '{}'.", conn.id, conn.member_id),
            &format!("Anschluss '{}' verweist auf fehlendes Bauteil '{}'.", conn.id, conn.member_id),
        ))
        .annex(annex)
        .remedy(Remedy::one_of(
            SubjectRef::new(&conn.id, format!("connections[id={}].memberId", conn.id), conn_label(&conn.id)),
            member_ids.to_vec(),
            loc("Assign an existing member to the connection.", "Dem Anschluss ein vorhandenes Bauteil zuordnen."),
        ))
        .build()];
    };
    let Some(alloy) = part_1_1::resolve_alloy_for_thickness(&material.designation, material.product_form, conn.bolts.plate_thickness) else {
        return vec![alloy_unknown(format!("en1999.3.2.alloy.{}", conn.id), &conn.id, material, annex)];
    };
    use semio_s_artifact_norm_en1999_model::ConnectionKind as K;
    let kind = conn.kind;
    let uls: Vec<GoverningEffects> = if conn.actions.is_empty() {
        part_en1990::uls_combinations(member, &params, reliability_class)
    } else {
        part_en1990::uls_combinations(&part_en1990::connection_proxy(conn), &params, reliability_class)
    };
    let gaps = if conn.actions.is_empty() { effect_notes(member) } else { (String::new(), String::new()) };
    let covered = kind == K::Welded || joints::group_is_covered(conn.bolts.rows, conn.bolts.bolts_per_row);
    let mut sets = Vec::new();
    for g in &uls {
        let mut out = Vec::new();
        if covered && matches!(kind, K::Bolted | K::Combined) { bolted_checks(conn, &gaps, annex, &params, &alloy, g, material, &mut out); }
        if covered && kind == K::Pinned { pinned_checks(conn, &gaps, annex, &params, &alloy, g, material, &mut out); }
        if matches!(kind, K::Welded | K::Combined) { welded_checks(conn, &gaps, annex, &params, &alloy, g, material, &mut out); }
        sets.push(out);
    }
    worst_by_id(sets)
}
//#endregion 🔖️ComplianceHelpers
