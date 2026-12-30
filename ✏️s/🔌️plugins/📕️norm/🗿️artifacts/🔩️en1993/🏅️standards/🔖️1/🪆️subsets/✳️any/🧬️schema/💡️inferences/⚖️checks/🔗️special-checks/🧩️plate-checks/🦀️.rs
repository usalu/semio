//! 🧩️ Joint plate and foundation block checks: fin plate and splice cover plates (bolt group with eccentricity, bearing, block tearing, net section, weld) and base plate bearing on grout and concrete with the anchors in tension and shear (EN 1993-1-8 3.6, 3.10.2, 4.5.3.2, 6.2.2, 6.2.5, 6.2.8; EN 1992-1-1 6.7). See [EN 1993-1-8](https://eurocodes.jrc.ec.europa.eu/).

use super::*;
use crate::clauses::joint_components as jc;
use crate::clauses::joints as jt;
use semio_s_artifact_norm_en1993_model::{FoundationBlock, JointPlate, SteelJoint};
use semio_s_plugin_norm_mechanics::fastening::{cone_breakout, ConeInput};

const GAMMA_C: &str = "ndp.en1992.m-01.gamma-c-persistent";
const GAMMA_INST: &str = "ndp.en1992.gamma-inst";
const K1_CONE: &str = "ndp.en1992.cone-k-cast-cracked";

fn subject(coll: &str, id: &str, field: &str, en: &str, de: &str) -> SubjectRef {
    SubjectRef::new(id, format!("{coll}[id={id}].{field}"), loc(en, de))
}

fn scale(u: f64) -> f64 {
    if u.is_finite() { u.max(1.0) } else { 2.0 }
}

fn joint<'a>(d: &'a En1993Snapshot, id: &str) -> Option<&'a SteelJoint> {
    d.joints.iter().find(|j| j.id == id)
}

/// 🧮 The design load of the bolt group of a plate: forces across and along the line of action (N), moment (N mm) and the registry ids of the combinations it comes from; a moment `M_j,Ed` entered as design value cites none.
pub struct PlateLoad {
    pub fx: f64,
    pub fy: f64,
    pub mz: f64,
    pub ndps: Vec<&'static str>,
}

/// 🧮 Bolt coordinates (mm) around the centroid: `n_1` rows along the line of action (y), `n_2` per row across (x); none beyond the range of the model.
pub fn bolt_points(p: &JointPlate) -> Vec<(f64, f64)> {
    if !super::model_range::plate_holds(p) {
        return Vec::new();
    }
    let (n1, n2) = (p.bolt_rows.max(1) as usize, p.bolts_per_row.max(1) as usize);
    let (p1, p2) = (p.pitch * 1e3, p.gauge * 1e3);
    (0..n1).flat_map(|r| (0..n2).map(move |c| ((c as f64 - (n2 as f64 - 1.0) / 2.0) * p2, (r as f64 - (n1 as f64 - 1.0) / 2.0) * p1))).collect()
}

/// 🧮 Force (N) and moment (N mm) on the bolt group of a plate, one per ultimate combination of the joint: flange cover plates carry the flange force `M/(h - t_f) + |N| A_f/A` of the flange where both add up, fin and web cover plates carry the shear with the eccentricity of the bolt line.
pub fn plate_loads(document: &En1993Snapshot, p: &JointPlate, j: &SteelJoint) -> Vec<PlateLoad> {
    let pairs = joint_force_pairs(document, j);
    if p.role != "flangeCover" {
        return pairs.into_iter().map(|f| PlateLoad { fx: f.axial, fy: f.shear, mz: f.shear * p.eccentricity * 1e3, ndps: f.ndps }).collect();
    }
    let Some(section) = document.members.iter().find(|m| m.id == j.member_id).and_then(|m| document.sections.iter().find(|s| s.id == m.section_id)) else { return Vec::new() };
    let lever = section.h - section.tf;
    if lever <= 0.0 || section.area <= 0.0 {
        return Vec::new();
    }
    let flange = |axial: f64, ndps: Vec<&'static str>| PlateLoad { fx: 0.0, fy: j.moment_demand.abs() / lever + axial * section.b * section.tf / section.area, mz: 0.0, ndps };
    let combined: Vec<PlateLoad> = pairs.into_iter().filter(|f| f.axial > 0.0).map(|f| flange(f.axial, f.ndps)).collect();
    if combined.is_empty() { vec![flange(0.0, Vec::new())] } else { combined }
}

/// 🎯 The plate load with the largest `demand`, the first of equal ones.
pub fn governing_load(loads: &[PlateLoad], demand: impl Fn(&PlateLoad) -> f64) -> Option<&PlateLoad> {
    loads.iter().fold(None, |best: Option<&PlateLoad>, l| if best.is_none_or(|b| demand(l) > demand(b)) { Some(l) } else { best })
}

/// 🔩 The force of the most loaded bolt of an elastic group (N).
pub fn elastic_bolt_force(points: &[(f64, f64)], load: &PlateLoad) -> f64 {
    (0..points.len()).map(|i| jt::bolt_group_force(points, load.fx, load.fy, load.mz, i)).fold(0.0, f64::max)
}

/// 🧮 Bolt group resistance per bolt (N): shear over the shear planes and bearing on the plates.
pub fn bolt_resistance(p: &JointPlate, gm2: f64) -> (f64, f64) {
    let (d, d0, e1, e2) = (p.bolt_diameter * 1e3, p.hole_diameter * 1e3, p.end_distance * 1e3, p.edge_distance * 1e3);
    let (fu, fub) = (p.plate_fu / 1e6, jt::bolt_fub(&p.bolt_class));
    let (p1, p2) = (p.pitch * 1e3, p.gauge * 1e3);
    let end = jt::alpha_b(true, e1, p1, d0, fub, fu);
    let alpha = if p.bolt_rows > 1 { end.min(jt::alpha_b(false, e1, p1, d0, fub, fu)) } else { end };
    let k1 = if p.bolts_per_row > 1 { jt::k1_bearing(true, e2, p2, d0) } else { jt::k1_edge(e2, d0) };
    (jt::fv_rd(&p.bolt_class, d, true, gm2) * f64::from(p.shear_planes.max(1)), jt::fb_rd(k1, alpha, fu, d, p.plate_thickness * 1e3 * f64::from(p.plate_count.max(1)), gm2, 1.0))
}

/// 🧮 Bearing resistance per bolt (N) across the line of action: end and edge distance, pitch and gauge change places (Table 3.4).
pub fn bearing_across(p: &JointPlate, gm2: f64) -> f64 {
    let (d, d0, e1, e2) = (p.bolt_diameter * 1e3, p.hole_diameter * 1e3, p.end_distance * 1e3, p.edge_distance * 1e3);
    let (fu, fub) = (p.plate_fu / 1e6, jt::bolt_fub(&p.bolt_class));
    let (p1, p2) = (p.pitch * 1e3, p.gauge * 1e3);
    let end = jt::alpha_b(true, e2, p2, d0, fub, fu);
    let alpha = if p.bolts_per_row > 1 { end.min(jt::alpha_b(false, e2, p2, d0, fub, fu)) } else { end };
    let k1 = if p.bolt_rows > 1 { jt::k1_bearing(true, e1, p1, d0) } else { jt::k1_edge(e1, d0) };
    jt::fb_rd(k1.max(0.0), alpha.max(0.0), fu, d, p.plate_thickness * 1e3 * f64::from(p.plate_count.max(1)), gm2, 1.0)
}

/// 🎯 The bolt of an elastic group with the largest utilisation, as its force and the resistance in the direction of that force (N): shear by the resultant, bearing by the components along and across, (F_y/F_b,y)² + (F_x/F_b,x)² ≤ 1.
pub fn governing_bolt(p: &JointPlate, points: &[(f64, f64)], load: &PlateLoad, gm2: f64) -> (f64, f64) {
    let ((fv, along), across) = (bolt_resistance(p, gm2), bearing_across(p, gm2));
    let part = |force: f64, resistance: f64| if force.abs() <= 1e-9 { 0.0 } else { force.abs() / resistance };
    let used = |force: &(f64, f64)| {
        let resultant = force.0.hypot(force.1);
        (resultant, (resultant / fv).max(part(force.1, along).hypot(part(force.0, across))))
    };
    let (force, utilisation) = super::bolt_group_ic_checks::elastic_forces(points, load.fx, load.fy, load.mz).iter().map(used).fold((0.0, 0.0), |best, bolt| if bolt.1 > best.1 { bolt } else { best });
    (force, if utilisation > 0.0 { force / utilisation } else { fv.min(along) })
}

/// 🎯 The largest bearing utilisation of the bolts of an elastic group, by the components along and across.
fn bearing_use(p: &JointPlate, points: &[(f64, f64)], load: &PlateLoad, gm2: f64) -> f64 {
    let (along, across) = (bolt_resistance(p, gm2).1, bearing_across(p, gm2));
    let part = |force: f64, resistance: f64| if force.abs() <= 1e-9 { 0.0 } else { force.abs() / resistance };
    super::bolt_group_ic_checks::elastic_forces(points, load.fx, load.fy, load.mz).iter().map(|force| part(force.1, along).hypot(part(force.0, across))).fold(0.0, f64::max)
}

/// 🧊 The governing block (mm²) and its resistance (N) along and across the line of action (EN 1993-1-8 3.10.2); across, rows and columns, pitch and gauge, end and edge distance change places.
fn blocks(p: &JointPlate, gm0: f64, gm2: f64) -> [((f64, f64), f64); 2] {
    let (t, concentric) = (p.plate_thickness * 1e3 * f64::from(p.plate_count.max(1)), p.eccentricity <= 0.0);
    let (fu, fy) = (p.plate_fu / 1e6, p.plate_fy / 1e6);
    [(p.bolt_rows, p.bolts_per_row, p.pitch, p.gauge, p.end_distance, p.edge_distance), (p.bolts_per_row, p.bolt_rows, p.gauge, p.pitch, p.edge_distance, p.end_distance)].map(|(n1, n2, p1, p2, e1, e2)| {
        let areas = jt::block_tearing_areas(n1, n2, p1 * 1e3, p2 * 1e3, e1 * 1e3, e2 * 1e3, p.hole_diameter * 1e3, t, concentric, fu, fy, gm0, gm2);
        (areas, jt::block_tearing(fu, fy, areas.0, areas.1, concentric, gm0, gm2))
    })
}

fn block_use(blocks: &[((f64, f64), f64); 2], load: &PlateLoad) -> f64 {
    let part = |force: f64, resistance: f64| if force == 0.0 { 0.0 } else { force.abs() / resistance };
    part(load.fy, blocks[0].1) + part(load.fx, blocks[1].1)
}

/// 🔗 The part of the member the plate is bolted to, as a plate with the same bolts: its web beside a fin or web cover plate, its flange below a flange cover plate. A web without a notch has no end in the direction of the shear force.
fn connected_part(document: &En1993Snapshot, p: &JointPlate, j: &SteelJoint) -> Option<JointPlate> {
    let member = document.members.iter().find(|m| m.id == j.member_id)?;
    let (section, material) = (find_section(document, &member.section_id)?, find_material(document, &member.material_id)?);
    let flange = p.role == "flangeCover";
    let thickness = if flange { section.tf } else { section.tw };
    (thickness > 0.0 && material.fu > 0.0 && material.fy > 0.0).then(|| JointPlate { plate_thickness: thickness, plate_count: 1, plate_fu: material.fu, plate_fy: material.fy, end_distance: if flange { p.end_distance } else { UNNOTCHED }, ..p.clone() })
}

/// 📏️ The end distance (m) of a web without a notch: larger than every limit of Table 3.4.
const UNNOTCHED: f64 = 10.0;

/// 📐️ The share of a rectangular plate that carries shear beside bending, 1/1.27 (from memory, ECCS publication on simple joints; stricter than the full area).
const PLATE_SHEAR: f64 = 1.27;

/// 🧾️ The strength of the plate itself at its bolt line: shear on the gross and the net section, and bending with the axial force beside the shear (EN 1993-1-1 6.2.6, 6.2.8), as the utilisation and the height, shear resistance and elastic moment (mm, N, N mm).
fn plate_section(p: &JointPlate, load: &PlateLoad, gm0: f64, gm2: f64) -> (f64, f64, f64, f64) {
    let (t, d0, fy, fu) = (p.plate_thickness * 1e3 * f64::from(p.plate_count.max(1)), p.hole_diameter * 1e3, p.plate_fy / 1e6, p.plate_fu / 1e6);
    let rows = f64::from(p.bolt_rows.max(1));
    let h = if p.plate_height > 0.0 { p.plate_height } else { (rows - 1.0) * p.pitch + 2.0 * p.end_distance } * 1e3;
    let gross = h * t / PLATE_SHEAR * fy / (3.0_f64.sqrt() * gm0);
    let net = ((h - rows * d0) * t).max(0.0) * fu / (3.0_f64.sqrt() * gm2);
    let v_rd = gross.min(net);
    let left = crate::clauses::resistance::beside_shear(load.fy, gross);
    let (m_el, n_pl) = (h * h * t / 6.0 * fy / gm0, h * t * fy / gm0);
    let part = |force: f64, resistance: f64| if force == 0.0 { 0.0 } else { force.abs() / resistance };
    let bending = part(load.mz, m_el * left) + part(load.fx, n_pl * left);
    (part(load.fy, v_rd).max(bending), h, v_rd, m_el)
}

/// ⚖️ A utilisation as the force and the resistance that belong to it (N); a resistance of zero stays zero.
fn rated(force: f64, utilisation: f64) -> (f64, f64) {
    (force, if utilisation.is_finite() && utilisation > 0.0 { force / utilisation } else { 0.0 })
}

fn plate_valid(p: &JointPlate) -> bool {
    p.plate_thickness > 0.0 && p.plate_fu > 0.0 && p.plate_fy > 0.0 && p.bolt_diameter > 0.0 && p.hole_diameter > 0.0 && p.bolt_rows > 0 && p.bolts_per_row > 0 && p.end_distance > 0.0 && p.edge_distance > 0.0
}

fn force_check(id: String, clause: (&str, &str), subject: SubjectRef, title: LocalizedCopy, ed: f64, rd: f64, annex: AnnexChoice, gammas: &[&str], explanation: LocalizedCopy) -> semio_s_plugin_norm_compliance::CheckBuilder {
    let mut builder = CheckResult::assess(id, "DIN EN 1993-1-8", ClauseId::new("EN 1993-1-8", clause.0, clause.1), subject.clone(), title)
        .annex(annex)
        .ndps(gammas)
        .utilization(Quantity::new(QuantityKind::Force, ed), Quantity::new(QuantityKind::Force, rd))
        .explanation(explanation);
    if ed > rd && ed > 0.0 {
        let scaled = rd;
        builder = builder.remedy(Remedy::at_most(subject, force_n(ed), force_n(scaled), loc(&format!("Limit the force to {:.1} kN or enlarge the connection.", scaled / 1e3), &format!("Kraft auf {} kN begrenzen oder den Anschluss vergrößern.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", scaled / 1e3))))));
    }
    builder
}

fn force_case(id: String, clause: (&str, &str), subject: SubjectRef, title: LocalizedCopy, ed: f64, rd: f64, annex: AnnexChoice, gammas: &[&str], explanation: LocalizedCopy) -> CheckResult {
    force_check(id, clause, subject, title, ed, rd, annex, gammas, explanation).build()
}

/// 🧩️ Appends the fin plate and splice cover plate checks of every admitted plate.
pub fn check_joint_plates(document: &En1993Snapshot, annex: AnnexChoice, params: AnnexParams, scope: Scope<'_>, report: &mut CheckReport) {
    let (gm0, gm2) = (params.gamma_m0, params.gamma_m2);
    for p in document.joint_plates.iter().filter(|p| scope.admits("jointPlates", &p.id) && plate_valid(p) && super::model_range::plate_holds(p)) {
        let Some(j) = joint(document, &p.joint_id) else { continue };
        let (loads, points) = (plate_loads(document, p, j), bolt_points(p));
        let governing = governing_load(&loads, |l| { let (force, resistance) = governing_bolt(p, &points, l, gm2); force / resistance });
        let (fx, fy, mz) = governing.map_or((0.0, 0.0, 0.0), |l| (l.fx, l.fy, l.mz));
        let ndps = governing.map_or(&[][..], |l| l.ndps.as_slice());
        let cited = |gammas: &[&'static str], ndps: &[&'static str]| [gammas, ndps].concat();
        let at = |field: &str, en: &str, de: &str| subject("jointPlates", &p.id, field, en, de);
        if fx == 0.0 && fy == 0.0 {
            report.push(
                CheckResult::assess(format!("en1993.1-8.3.6.plate.{}", p.id), "DIN EN 1993-1-8", ClauseId::new("EN 1993-1-8", "3", "3.6"), at("jointId", "Joint force", "Anschlusskraft"), loc("Bolt group of the plate", "Schraubengruppe des Blechs"))
                    .annex(annex)
                    .not_applicable(loc("Not checked, because the joint of this plate carries no force. Enter the joint forces if they exist.", "Nicht nachgewiesen, weil der Anschluss dieses Blechs keine Kraft überträgt. Die Anschlusskräfte eingeben, wenn sie vorhanden sind."))
                    .build(),
            );
            continue;
        }
        let (((fv, fb), across, (f_ed, f_rd)), bolt_reads) = record_ndp_reads(|| (bolt_resistance(p, gm2), bearing_across(p, gm2), governing_bolt(p, &points, &PlateLoad { fx, fy, mz, ndps: Vec::new() }, gm2)));
        let plastic = (p.group_method == semio_s_artifact_norm_en1993_model::BoltGroupMethod::InstantaneousCentre).then(|| super::bolt_group_ic_checks::ic_case(document, p, annex, params)).flatten();
        report.push(plastic.unwrap_or_else(|| force_case(
            format!("en1993.1-8.3.6.plate.{}", p.id),
            ("3", "3.6"),
            at("boltDiameter", "Bolt diameter", "Schraubendurchmesser"),
            loc("Plate bolt group: shear and bearing", "Schraubengruppe des Blechs: Abscheren und Lochleibung"),
            f_ed,
            f_rd,
            annex,
            &[&[AnnexParams::GAMMA_M2][..], &bolt_reads, ndps].concat(),
            loc(
                &format!("Elastic bolt group of {} bolts, F_Ed=({:.1} kN along, {:.1} kN across, {:.2} kNm): F_b,Ed,max={:.1} kN against F_v,Rd={:.1} kN (Table 3.4, {} shear planes) and F_b,Rd={:.1} kN along and {:.1} kN across (bearing on {} plate(s) of {:.0} mm).", points.len(), fy / 1e3, fx / 1e3, mz / 1e6, f_ed / 1e3, fv / 1e3, p.shear_planes.max(1), fb / 1e3, across / 1e3, p.plate_count.max(1), p.plate_thickness * 1e3),
                &format!("Elastische Schraubengruppe mit {} Schrauben, F_Ed=({} kN längs, {} kN quer, {} kNm): F_b,Ed,max={} kN gegen F_v,Rd={} kN (Tabelle 3.4, {} Scherfugen) und F_b,Rd={} kN längs und {} kN quer (Lochleibung an {} Blech(en) von {:.0} mm).", points.len(), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", fy / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", fx / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", mz / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", f_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", fv / 1e3)), p.shear_planes.max(1), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", fb / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", across / 1e3)), p.plate_count.max(1), p.plate_thickness * 1e3),
            ),
        )));
        let t = p.plate_thickness * 1e3 * f64::from(p.plate_count.max(1));
        let plate_blocks = blocks(p, gm0, gm2);
        let [((a_nt, a_nv), block_along), ((a_nt_x, a_nv_x), block_across)] = plate_blocks;
        let governing_block = governing_load(&loads, |l| block_use(&plate_blocks, l));
        let (block_ed, block) = governing_block.map_or((0.0, block_along), |l| rated(l.fy.hypot(l.fx), block_use(&plate_blocks, l)));
        let block_ndps = governing_block.map_or(&[][..], |l| l.ndps.as_slice());
        let (across_en, across_de) = if fx.abs() > 0.0 { (format!("; across it A_nt={a_nt_x:.0} mm², A_nv={a_nv_x:.0} mm², {:.1} kN, both shares added", block_across / 1e3), format!("; quer dazu A_nt={a_nt_x:.0} mm², A_nv={a_nv_x:.0} mm², {} kN, beide Anteile addiert", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", block_across / 1e3)))) } else { (String::new(), String::new()) };
        report.push(force_case(
            format!("en1993.1-8.3.10.plateblock.{}", p.id),
            ("3", "3.10.2"),
            at("endDistance", "End distance", "Randabstand"),
            loc("Plate block tearing", "Blockversagen des Blechs"),
            block_ed,
            block,
            annex,
            &cited(&[AnnexParams::GAMMA_M0, AnnexParams::GAMMA_M2], block_ndps),
            loc(
                &format!("Block tearing: A_nt={a_nt:.0} mm², A_nv={a_nv:.0} mm², V_eff,{}Rd={:.1} kN along the shear force{across_en}.", if p.eccentricity <= 0.0 { "1," } else { "2," }, block_along / 1e3),
                &format!("Blockversagen: A_nt={a_nt:.0} mm², A_nv={a_nv:.0} mm², V_eff,{}Rd={} kN in Richtung der Querkraft{across_de}.", if p.eccentricity <= 0.0 { "1," } else { "2," }, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", block_along / 1e3))),
            ),
        ));
        if let Some(part) = connected_part(document, p, j) {
            let part_blocks = blocks(&part, gm0, gm2);
            let flange = p.role == "flangeCover";
            let used = |l: &PlateLoad| bearing_use(&part, &points, l, gm2).max(if flange { block_use(&part_blocks, l) } else { block_use(&part_blocks, &PlateLoad { fy: 0.0, ndps: Vec::new(), ..*l }) });
            let load = governing_load(&loads, used);
            let (used, part_reads) = record_ndp_reads(|| load.map_or(0.0, used));
            let (ed, rd) = rated(load.map_or(0.0, |l| l.fy.hypot(l.fx)), used);
            let (name_en, name_de) = if flange { ("flange", "Flansch") } else { ("web", "Steg") };
            let (note_en, note_de) = if flange { ("end and edge distance as entered for the plate", "Randabstände wie beim Blech eingegeben") } else { ("web without a notch, distance to the end of the member as entered for the edge of the plate", "Steg ohne Ausklinkung, Abstand zum Trägerende wie der Randabstand des Blechs") };
            report.push(force_case(
                format!("en1993.1-8.3.6.part.{}", p.id),
                ("3", "3.6"),
                at("boltDiameter", "Bolt diameter", "Schraubendurchmesser"),
                loc("Connected member: bearing and block tearing", "Angeschlossenes Bauteil: Lochleibung und Blockversagen"),
                ed,
                rd,
                annex,
                &[&[AnnexParams::GAMMA_M0, AnnexParams::GAMMA_M2][..], &part_reads, load.map_or(&[][..], |l| l.ndps.as_slice())].concat(),
                loc(
                    &format!("The {name_en} of the member, t={:.1} mm, f_u={:.0} N/mm², under the same bolts ({note_en}): utilisation {used:.3}.", part.plate_thickness * 1e3, part.plate_fu / 1e6),
                    &format!("{name_de} des Bauteils, t={} mm, f_u={:.0} N/mm², unter denselben Schrauben ({note_de}): Ausnutzung {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", part.plate_thickness * 1e3)), part.plate_fu / 1e6, semio_s_plugin_norm_compliance::german_number(format_args!("{used:.3}"))),
                ),
            ));
        }
        if p.role != "flangeCover" {
            let load = governing_load(&loads, |l| plate_section(p, l, gm0, gm2).0);
            let (used, h, v_rd, m_el) = load.map_or((0.0, 0.0, 0.0, 0.0), |l| plate_section(p, l, gm0, gm2));
            let (ed, rd) = rated(load.map_or(0.0, |l| l.fy.hypot(l.fx)), used);
            report.push(force_case(
                format!("en1993.1-1.6.2.8.platesection.{}", p.id),
                ("6", "6.2.8"),
                at("plateHeight", "Plate height", "Blechhöhe"),
                loc("Plate section: shear with bending", "Blechquerschnitt: Querkraft mit Biegung"),
                ed,
                rd,
                annex,
                &cited(&[AnnexParams::GAMMA_M0, AnnexParams::GAMMA_M2], load.map_or(&[][..], |l| l.ndps.as_slice())),
                loc(
                    &format!("Height {h:.0} mm, thickness {t:.0} mm: V_Rd={:.1} kN, the smaller of the gross section over 1.27 and the net section, M_el,Rd={:.2} kNm, reduced beside a large shear force; utilisation {used:.3}. Lateral buckling of a long plate is not checked.", v_rd / 1e3, m_el / 1e6),
                    &format!("Höhe {h:.0} mm, Dicke {t:.0} mm: V_Rd={} kN, der kleinere Wert aus Bruttoquerschnitt durch 1,27 und Nettoquerschnitt, M_el,Rd={} kNm, neben großer Querkraft abgemindert; Ausnutzung {}. Das seitliche Ausweichen eines langen Blechs ist nicht nachgewiesen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_rd / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", m_el / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{used:.3}"))),
                ),
            ));
        }
        if p.role == "flangeCover" {
            if let Some((section, material)) = document.members.iter().find(|m| m.id == j.member_id).and_then(|m| find_section(document, &m.section_id).zip(find_material(document, &m.material_id))).filter(|(s, m)| s.w_pl_y > 0.0 && s.area > 0.0 && m.fy > 0.0 && m.fu > 0.0) {
                let gross = section.b * section.tf;
                let net = ((section.b - f64::from(p.bolts_per_row) * p.hole_diameter) * section.tf).max(0.0);
                let axial = joint_force_pairs(document, j).iter().map(|f| f.axial).fold(0.0, f64::max);
                let demand = j.moment_demand.abs() * gross / section.w_pl_y + axial * gross / section.area;
                let (n_pl, n_u) = (gross * material.fy / gm0, 0.9 * net * material.fu / gm2);
                report.push(force_case(
                    format!("en1993.1-1.6.2.5.flangenet.{}", p.id),
                    ("6", "6.2.5"),
                    at("holeDiameter", "Hole diameter", "Lochdurchmesser"),
                    loc("Member flange with bolt holes", "Trägerflansch mit Schraubenlöchern"),
                    demand,
                    n_pl.min(n_u),
                    annex,
                    &cited(&[AnnexParams::GAMMA_M0, AnnexParams::GAMMA_M2], ndps),
                    loc(
                        &format!("Flange force from M_Ed A_f/W_pl,y + N_Ed A_f/A={:.1} kN; A_f f_y/γ_M0={:.1} kN (gross), 0.9 A_f,net f_u/γ_M2={:.1} kN (net, {} holes across).", demand / 1e3, n_pl / 1e3, n_u / 1e3, p.bolts_per_row),
                        &format!("Flanschkraft aus M_Ed A_f/W_pl,y + N_Ed A_f/A={} kN; A_f f_y/γ_M0={} kN (brutto), 0,9 A_f,net f_u/γ_M2={} kN (netto, {} Löcher quer).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", demand / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_pl / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_u / 1e3)), p.bolts_per_row),
                    ),
                ));
            }
        }
        if p.role == "flangeCover" && p.plate_width > 0.0 {
            let (gross, net) = (p.plate_width * 1e3 * t, (p.plate_width * 1e3 - f64::from(p.bolts_per_row) * p.hole_diameter * 1e3) * t);
            let (n_pl, n_u) = (gross * p.plate_fy / 1e6 / gm0, 0.9 * net * p.plate_fu / 1e6 / gm2);
            report.push(force_case(
                format!("en1993.1-1.6.2.3.platenet.{}", p.id),
                ("6", "6.2.3"),
                at("plateWidth", "Plate width", "Blechbreite"),
                loc("Cover plate tension: gross and net section", "Zug der Stoßlasche: Brutto- und Nettoquerschnitt"),
                fy,
                n_pl.min(n_u),
                annex,
                &cited(&[AnnexParams::GAMMA_M0, AnnexParams::GAMMA_M2], ndps),
                loc(&format!("N_pl,Rd={:.1} kN (gross), N_u,Rd=0.9 A_net f_u/γ_M2={:.1} kN (net, {} holes across).", n_pl / 1e3, n_u / 1e3, p.bolts_per_row), &format!("N_pl,Rd={} kN (brutto), N_u,Rd=0,9 A_net f_u/γ_M2={} kN (netto, {} Löcher quer).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_pl / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_u / 1e3)), p.bolts_per_row)),
            ));
        }
        if p.role == "finPlate" && p.weld_throat > 0.0 && p.weld_fu > 0.0 && p.weld_beta_w > 0.0 && p.plate_height > 0.0 {
            let (a, l) = (p.weld_throat * 1e3, p.plate_height * 1e3);
            let stresses = |load: &PlateLoad| ((load.mz.abs() / (a * l * l / 3.0) + load.fx.abs() / (2.0 * a * l)) / 2.0_f64.sqrt(), load.fy.abs() / (2.0 * a * l));
            let Some(load) = governing_load(&loads, |l| { let (sigma, tau) = stresses(l); jt::weld_directional(sigma, sigma, tau, p.weld_fu / 1e6, p.weld_beta_w, gm2) }) else { continue };
            let ((sigma, tau), PlateLoad { fx, fy, mz, ndps }) = (stresses(load), load);
            let (fx, fy, mz) = (*fx, *fy, *mz);
            let (u, weld_reads) = record_ndp_reads(|| jt::weld_directional(sigma, sigma, tau, p.weld_fu / 1e6, p.weld_beta_w, gm2));
            let k = scale(u);
            let mut weld =
                CheckResult::assess(format!("en1993.1-8.4.5.plateweld.{}", p.id), "DIN EN 1993-1-8", ClauseId::new("EN 1993-1-8", "4", "4.5.3.2"), at("weldThroat", "Weld throat thickness", "Nahtdicke"), loc("Fin plate weld: directional method", "Naht der Fahnenblechs: richtungsbezogenes Verfahren"))
                    .annex(annex)
                    .ndps(&cited(&[AnnexParams::GAMMA_M2], ndps))
                    .ndps(&weld_reads)
                    .utilization(dimensionless(u), dimensionless(1.0))
                    .explanation(loc(
                        &format!("Two fillet welds of a={a:.1} mm over {l:.0} mm: σ⊥=τ⊥={sigma:.1} N/mm² from M=V z={:.2} kNm and N={:.1} kN, τ∥={tau:.1} N/mm² from V={:.1} kN; both criteria of 4.5.3.2 give a utilisation of {u:.2}.", mz / 1e6, fx / 1e3, fy / 1e3),
                        &format!("Zwei Kehlnähte a={} mm über {l:.0} mm: σ⊥=τ⊥={} N/mm² aus M=V z={} kNm und N={} kN, τ∥={} N/mm² aus V={} kN; beide Kriterien nach 4.5.3.2 ergeben eine Ausnutzung von {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{a:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{sigma:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", mz / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", fx / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{tau:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", fy / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{u:.2}"))),
                    ));
            if !(u <= 1.0) {
                weld = weld
                    .remedy(Remedy::at_least(at("weldThroat", "Weld throat thickness", "Nahtdicke"), length_m(a / 1e3), length_m(a * k / 1e3), loc(&format!("Increase the weld throat to at least {:.1} mm.", a * k), &format!("Nahtdicke auf mindestens {} mm erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", a * k))))))
                    .remedy(Remedy::at_least(at("plateHeight", "Plate height", "Fahnenblechhöhe"), length_m(l / 1e3), length_m(l * k / 1e3), loc(&format!("Or lengthen the weld (plate height) to at least {:.0} mm.", l * k), &format!("Oder die Naht (Blechhöhe) auf mindestens {:.0} mm verlängern.", l * k))));
            }
            report.push(weld.build());
        }
    }
}

/// 🧮 Width (m) of the column flange `b_fc` of the section of the member that carries the base plate joint, `None` while the member, its section or the width is missing.
pub fn column_flange_width(document: &En1993Snapshot, j: &SteelJoint) -> Option<f64> {
    let b = document.members.iter().find(|m| m.id == j.member_id).and_then(|m| document.sections.iter().find(|s| s.id == m.section_id))?.b;
    (b > 0.0).then_some(b)
}

/// 🧮 Bearing of the base plate on grout and concrete (mm, N, MPa) as the c-strip of the flange T-stub with `b_eff = t_fc + 2c` and `l_eff = b_fc + 2c`, both limited by the plate (EN 1993-1-8 6.2.5(3)), and the load spreading of the block (EN 1992-1-1 6.7); `bfc` in m.
pub fn base_bearing(b: &FoundationBlock, j: &SteelJoint, bfc: f64, fcd: f64, gm0: f64) -> jc::CStrip {
    let (lp, bp, tp, fyp, tfc) = (j.base_plate_length * 1e3, j.plate_width * 1e3, j.plate_thickness * 1e3, j.plate_fy / 1e6, j.column_flange_thickness * 1e3);
    let (a, w, h) = (b.block_length * 1e3, b.block_width * 1e3, b.block_depth * 1e3);
    jc::base_plate_c_strip(tfc, bfc * 1e3, tp, fyp, gm0, lp, bp, 2.0 / 3.0, fcd, &|b1, l1| (b1 * l1, a.min(b1 + h).min(3.0 * b1) * w.min(l1 + h).min(3.0 * l1)))
}

/// 🧮 Anchor forces (N) from the base plate statics, tension positive: (T on the tension side, C on the compression side).
pub fn base_forces(j: &SteelJoint) -> (f64, f64) {
    let (n, m, zl, zr) = (j.base_normal_force, j.base_moment.abs(), j.base_lever_left, j.base_lever_right);
    if zl + zr <= 0.0 {
        return (n.max(0.0), (-n).max(0.0));
    }
    let t = (m + n * zr) / (zl + zr);
    if t <= 0.0 { (0.0, (-n).max(0.0)) } else { (t, (t - n).max(0.0)) }
}

/// 🧮 Compression (N) of the left and the right flange T-stub from the statics of `base_forces`; with the whole section in compression the force splits over both flanges, otherwise the compression side carries `C` alone.
pub fn base_flange_compression(j: &SteelJoint) -> (f64, f64) {
    let (n, m, zl, zr) = (j.base_normal_force, j.base_moment.abs(), j.base_lever_left, j.base_lever_right);
    if zl + zr <= 0.0 {
        return (0.0, (-n).max(0.0));
    }
    let t = (m + n * zr) / (zl + zr);
    if t > 0.0 { (0.0, (t - n).max(0.0)) } else { ((-t).max(0.0), (t - n).max(0.0)) }
}

/// 🧮 The least base normal force (tension positive) at which no flange T-stub carries more than `fc`; `None` when no force within the scanned range does.
fn base_normal_remedy(j: &SteelJoint, fc: f64) -> Option<Remedy> {
    let compression = |n: f64| {
        let (left, right) = base_flange_compression(&SteelJoint { base_normal_force: n, ..j.clone() });
        left.max(right)
    };
    let step = j.base_normal_force.abs().max(fc) / 100.0;
    let (mut bad, mut ok) = (j.base_normal_force, (1..=400).map(|i| j.base_normal_force + step * f64::from(i)).find(|n| compression(*n) <= fc)?);
    for _ in 0..60 {
        let mid = 0.5 * (ok + bad);
        if compression(mid) <= fc { ok = mid } else { bad = mid }
    }
    let required = (ok * 10.0).ceil() / 10.0;
    Some(Remedy::at_least(SubjectRef::new(&j.id, format!("joints[id={}].baseNormalForce", j.id), loc("Base normal force", "Fußnormalkraft")), force_n(j.base_normal_force), force_n(required), loc(&format!("Limit the compression: base normal force at least {:.1} kN, or enlarge the block or the plate.", required / 1e3), &format!("Druck begrenzen: Fußnormalkraft mindestens {} kN, oder Block oder Platte vergrößern.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", required / 1e3))))))
}

/// 🧱️ Appends the grout, bearing, anchor tension and anchor shear checks of every admitted foundation block.
pub fn check_foundation_blocks(document: &En1993Snapshot, annex: AnnexChoice, params: AnnexParams, scope: Scope<'_>, report: &mut CheckReport) {
    let (gm0, gm2) = (params.gamma_m0, params.gamma_m2);
    for b in document.foundation_blocks.iter().filter(|b| scope.admits("foundationBlocks", &b.id)) {
        let Some(j) = joint(document, &b.joint_id) else { continue };
        let Some(gamma_c) = semio_s_plugin_norm_compliance::ndp_number_opt(GAMMA_C, annex) else { continue };
        let Some(bfc) = column_flange_width(document, j) else { continue };
        if !base_valid(b, j) {
            continue;
        }
        let at = |field: &str, en: &str, de: &str| subject("foundationBlocks", &b.id, field, en, de);
        let ([strength_factor, thickness_factor], grout_reads) = record_ndp_reads(|| ["strength", "thickness"].map(|key| semio_s_plugin_norm_compliance::ndp_common(&format!("ndp.en1993.1-8.6.2.5.grout-{key}"))));
        let (limit, fck_min) = (thickness_factor * j.base_plate_length.min(j.plate_width), strength_factor * b.concrete_fck);
        let u_grout = (b.grout_thickness / limit).max(fck_min / b.grout_fck);
        let mut grout =
            CheckResult::assess(format!("en1993.1-8.6.2.grout.{}", b.id), "DIN EN 1993-1-8", ClauseId::new("EN 1993-1-8", "6", "6.2.5"), at("groutThickness", "Grout thickness", "Dicke des Vergussmörtels"), loc("Grout condition for β_j = 2/3", "Vergussbedingung für β_j = 2/3"))
                .annex(annex)
                .ndps(&grout_reads)
                .utilization(dimensionless(u_grout), dimensionless(1.0))
                .explanation(loc(
                    &format!("β_j=2/3 requires f_ck,grout ≥ {strength_factor} f_ck ({:.1} MPa ≥ {:.1} MPa) and t_g ≤ {thickness_factor} min(a, b) ({:.1} mm ≤ {:.1} mm).", b.grout_fck / 1e6, fck_min / 1e6, b.grout_thickness * 1e3, limit * 1e3),
                    &format!("β_j=2/3 verlangt f_ck,Mörtel ≥ {} f_ck ({} MPa ≥ {} MPa) und t_g ≤ {} min(a, b) ({} mm ≤ {} mm).", german(strength_factor), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", b.grout_fck / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", fck_min / 1e6)), german(thickness_factor), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", b.grout_thickness * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", limit * 1e3))),
                ));
        if b.grout_thickness > limit {
            grout = grout.remedy(Remedy::at_most(at("groutThickness", "Grout thickness", "Dicke des Vergussmörtels"), length_m(b.grout_thickness), length_m(limit), loc(&format!("Reduce the grout thickness to at most {:.1} mm.", limit * 1e3), &format!("Vergussdicke auf höchstens {} mm verringern.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", limit * 1e3))))));
        }
        if b.grout_fck < fck_min {
            grout = grout.remedy(Remedy::at_least(at("groutFck", "Grout strength", "Mörtelfestigkeit"), stress_pa(b.grout_fck), stress_pa(fck_min), loc(&format!("Use a grout of at least {:.1} MPa.", fck_min / 1e6), &format!("Einen Mörtel von mindestens {} MPa verwenden.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", fck_min / 1e6))))));
        }
        if !(u_grout <= 1.0) && b.grout_thickness <= limit && b.grout_fck >= fck_min {
            grout = grout.remedy(Remedy::at_most(at("groutThickness", "Grout thickness", "Dicke des Vergussmörtels"), length_m(b.grout_thickness), length_m(b.grout_thickness / scale(u_grout)), loc("Reduce the grout thickness.", "Vergussdicke verringern.")));
        }
        report.push(forgotten_entries::open(grout, u_grout <= 1.0, &[forgotten_entries::grout(b)]).build());
        let (t, _) = base_forces(j);
        let c = {
            let (left, right) = base_flange_compression(j);
            left.max(right)
        };
        if u_grout <= 1.0 && c > 0.0 {
            let jc::CStrip { beta_j: beta, k_j: kj, f_jd: fjd, b_eff, l_eff, fc_rd: fc, .. } = base_bearing(b, j, bfc, b.concrete_fck / 1e6 / gamma_c, gm0);
            let mut bearing =
                CheckResult::assess(format!("en1993.1-8.6.2.bearing.{}", b.id), "DIN EN 1993-1-8", ClauseId::new("EN 1993-1-8", "6", "6.2.5"), at("concreteFck", "Concrete strength", "Betonfestigkeit"), loc("Base plate bearing on grout and concrete", "Fußplatte auf Mörtel und Beton: Pressung"))
                    .annex(annex)
                    .ndps(&[AnnexParams::GAMMA_M0, GAMMA_C])
                    .utilization(force_n(c), force_n(fc))
                    .explanation(loc(
                        &format!("f_jd=β_j F_Rdu/(b_eff l_eff)={fjd:.1} MPa with β_j={beta:.3}, k_j={kj:.2} from the block spreading (EN 1992-1-1 6.7, F_Rdu ≤ 3 f_cd A_c0), f_cd={:.1} MPa; flange T-stub b_eff=t_fc+2c={b_eff:.0} mm, l_eff=b_fc+2c={l_eff:.0} mm (limited by the plate edges), b_fc={:.0} mm, F_c,Rd={:.1} kN against C_Ed={:.1} kN.", b.concrete_fck / 1e6 / gamma_c, bfc * 1e3, fc / 1e3, c / 1e3),
                        &format!("f_jd=β_j F_Rdu/(b_eff l_eff)={} MPa mit β_j={}, k_j={} aus der Lastausbreitung im Block (EN 1992-1-1 6.7, F_Rdu ≤ 3 f_cd A_c0), f_cd={} MPa; Flansch-T-Stummel b_eff=t_fc+2c={b_eff:.0} mm, l_eff=b_fc+2c={l_eff:.0} mm (durch die Plattenränder begrenzt), b_fc={:.0} mm, F_c,Rd={} kN gegen C_Ed={} kN.", semio_s_plugin_norm_compliance::german_number(format_args!("{fjd:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{beta:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{kj:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", b.concrete_fck / 1e6 / gamma_c)), bfc * 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", fc / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", c / 1e3))),
                    ))
                    ;
            if c > fc {
                if let Some(remedy) = base_normal_remedy(j, fc) {
                    bearing = bearing.remedy(remedy);
                }
            }
            report.push(bearing.build());
        }
        if t > 0.0 && b.anchor_count > 0 && b.anchor_stress_area > 0.0 {
            let ((fub, k2), anchor_reads) = record_ndp_reads(|| (jt::bolt_fub(&b.anchor_class), jt::k2()));
            let a_s = b.anchor_stress_area * 1e6;
            let per = t / f64::from(b.anchor_count);
            let rd = k2 * fub * a_s / gm2;
            report.push(force_case(
                format!("en1993.1-8.6.2.anchort.{}", b.id),
                ("6", "6.2.6"),
                at("anchorCount", "Anchors in tension", "Zugbeanspruchte Anker"),
                loc("Anchor tension", "Ankerzug"),
                per,
                rd,
                annex,
                &[&[AnnexParams::GAMMA_M2][..], &anchor_reads].concat(),
                loc(&format!("T_Ed={:.1} kN on {} anchors, F_t,Rd={k2} f_ub A_s/γ_M2={:.1} kN; the pull-out and cone failure of the concrete are not checked.", t / 1e3, b.anchor_count, rd / 1e3), &format!("T_Ed={} kN auf {} Anker, F_t,Rd={} f_ub A_s/γ_M2={} kN; Herausziehen und Betonausbruch sind nicht nachgewiesen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", t / 1e3)), b.anchor_count, german(k2), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", rd / 1e3)))),
            ));
        }
        let pairs = joint_force_pairs(document, j);
        let (v, shear_ndps) = pairs.iter().fold((0.0, &[][..]), |best, f| if f.shear > best.0 { (f.shear, f.ndps.as_slice()) } else { best });
        if v > 0.0 && b.anchor_count > 0 && b.anchor_stress_area > 0.0 {
            let ((fub, fyb), anchor_reads) = record_ndp_reads(|| (jt::bolt_fub(&b.anchor_class), jt::bolt_fyb(&b.anchor_class)));
            let a_s = b.anchor_stress_area * 1e6;
            let alpha = 0.44 - 0.0003 * fyb;
            let shear_rd = f64::from(b.anchor_count) * alpha * fub * a_s / gm2;
            let ((tension_rd, divisor), tension_reads) = record_ndp_reads(|| (f64::from(b.anchor_count) * jt::k2() * fub * a_s / gm2, jt::interaction_divisor()));
            let tension = t.max(0.0);
            let rd = v / (v / shear_rd + tension / (divisor * tension_rd));
            let (with_en, with_de) = if tension > 0.0 {
                (format!(" With the tension T_Ed={:.1} kN of the same anchors F_v,Ed/F_v,Rd + F_t,Ed/({divisor} F_t,Rd) = {:.3} (Table 3.4), which leaves {:.1} kN for shear.", tension / 1e3, v / rd, rd / 1e3), format!(" Mit dem Zug T_Ed={} kN derselben Anker ist F_v,Ed/F_v,Rd + F_t,Ed/({} F_t,Rd) = {} (Tabelle 3.4), für Abscheren bleiben {} kN.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", tension / 1e3)), semio_s_plugin_norm_compliance::german_number(divisor), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", v / rd)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", rd / 1e3))))
            } else {
                (String::new(), String::new())
            };
            report.push(force_case(
                format!("en1993.1-8.6.2.anchorv.{}", b.id),
                ("6", "6.2.2"),
                at("anchorDiameter", "Anchor diameter", "Ankerdurchmesser"),
                loc("Anchor shear without friction", "Ankerabscheren ohne Reibung"),
                v,
                rd,
                annex,
                &[&[AnnexParams::GAMMA_M2][..], &anchor_reads, if tension > 0.0 { &tension_reads[..] } else { &[] }, shear_ndps].concat(),
                loc(&format!("V_Ed={:.1} kN carried by the {} anchors alone: F_v,Rd=n α_b f_ub A_s/γ_M2={:.1} kN with α_b=0.44-0.0003 f_yb={alpha:.3}; friction in the joint is not used.{with_en}", v / 1e3, b.anchor_count, shear_rd / 1e3), &format!("V_Ed={} kN allein von den {} Ankern: F_v,Rd=n α_b f_ub A_s/γ_M2={} kN mit α_b=0,44-0,0003 f_yb={}; Reibung in der Fuge wird nicht angesetzt.{with_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v / 1e3)), b.anchor_count, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", shear_rd / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{alpha:.3}")))),
            ));
        }
        check_base_plate_components(b, j, bfc, annex, params, gamma_c, u_grout <= 1.0, report);
    }
}

fn base_valid(b: &FoundationBlock, j: &SteelJoint) -> bool {
    b.concrete_fck > 0.0 && b.grout_fck > 0.0 && j.plate_width > 0.0 && j.base_plate_length > 0.0 && j.plate_thickness > 0.0 && j.plate_fy > 0.0 && b.block_length > 0.0 && b.block_width > 0.0
}

/// 🪨 EN 1993-1-8 6.2.5 and 6.2.6.11: `c = t_p √(f_y/(3 f_jd γ_M0))` of the base plate on its foundation block with the flange T-stub footprint `(t_fc + 2c) × (b_fc + 2c)` limited by the plate; `bfc` in m, `None` while the block, the joint or γ_C of the registry is missing.
pub fn compression_strip(b: &FoundationBlock, j: &SteelJoint, bfc: f64, annex: AnnexChoice) -> Option<jc::CStrip> {
    let gamma_c = semio_s_plugin_norm_compliance::ndp_number_opt(GAMMA_C, annex)?;
    if !base_valid(b, j) || bfc <= 0.0 {
        return None;
    }
    Some(base_bearing(b, j, bfc, b.concrete_fck / 1e6 / gamma_c, AnnexParams::for_choice(annex).gamma_m0))
}

/// 🪝 The tension T-stub of the anchors under the column flange (EN 1993-1-8 6.2.6.11 with Table 6.2 modes 1 to 3, with and without prying, and the effective lengths of Table 6.4 for the single row inside the flange; mm, N, MPa): modes, effective lengths and the anchor resistance `Σ F_t,Rd`.
pub fn tension_stub(b: &FoundationBlock, j: &SteelJoint, gm0: f64, gm2: f64) -> Option<(jc::TStubModes, jc::LEff, f64)> {
    let (m, e, tp, a_s, lb) = (j.bolt_to_web * 1e3, j.edge_distance * 1e3, j.plate_thickness * 1e3, b.anchor_stress_area * 1e6, j.anchor_length * 1e3);
    if m <= 0.0 || e <= 0.0 || tp <= 0.0 || a_s <= 0.0 || lb <= 0.0 || b.anchor_count == 0 || j.plate_fy <= 0.0 {
        return None;
    }
    let (n, leff) = (f64::from(b.anchor_count), jc::l_eff_column_flange_single(m, e));
    let sum_ft = n * jt::k2() * jt::bolt_fub(&b.anchor_class) * a_s / gm2;
    let stub = jc::t_stub_modes(leff.l1(), leff.l2(), tp, j.plate_fy / 1e6, m, jc::n_prying(e, m), 0.0, sum_ft, a_s, 1.0, lb, jc::Mode1Method::Two, gm0);
    Some((stub, leff, sum_ft))
}

/// 🧰 Appends the compression plate bending (c-strip), tension T-stub, column base moment resistance and concrete cone checks of one foundation block; pull-out `N_Rk,p` needs the head bearing area, which the model does not carry, and is not modelled.
pub fn check_base_plate_components(b: &FoundationBlock, j: &SteelJoint, bfc: f64, annex: AnnexChoice, params: AnnexParams, gamma_c: f64, grout_ok: bool, report: &mut CheckReport) {
    let (gm0, gm2) = (params.gamma_m0, params.gamma_m2);
    let at = |field: &str, en: &str, de: &str| subject("foundationBlocks", &b.id, field, en, de);
    let joint_at = |field: &str, en: &str, de: &str| SubjectRef::new(&j.id, format!("joints[id={}].{field}", j.id), loc(en, de));
    let (t, _) = base_forces(j);
    let c_ed = {
        let (left, right) = base_flange_compression(j);
        left.max(right)
    };
    let strip = compression_strip(b, j, bfc, annex).filter(|_| grout_ok);
    if let Some(s) = strip.as_ref().filter(|_| c_ed > 0.0) {
        let (tp, bp, lp, tfc) = (j.plate_thickness * 1e3, j.plate_width * 1e3, j.base_plate_length * 1e3, j.column_flange_thickness * 1e3);
        let c_req = jc::base_plate_c_required(tfc, bfc * 1e3, bp, c_ed / s.f_jd);
        let b_req = tfc + 2.0 * c_req;
        let t_req = tp * c_req / s.c;
        let thick = b_req <= lp;
        let (ed, rd) = if thick { (t_req, tp) } else { (b_req, lp) };
        let remedy = if ed <= rd { None } else if thick { Some(Remedy::at_least(joint_at("plateThickness", "Base plate thickness", "Fußplattendicke"), length_m(tp / 1e3), length_m(t_req / 1e3), loc(&format!("Increase the base plate thickness to at least {t_req:.0} mm."), &format!("Fußplattendicke auf mindestens {t_req:.0} mm erhöhen.")))) } else { Some(Remedy::at_least(joint_at("basePlateLength", "Base plate length", "Fußplattenlänge"), length_m(lp / 1e3), length_m(b_req / 1e3), loc(&format!("Lengthen the base plate to at least {b_req:.0} mm, a thicker plate cannot widen the c-strip beyond it."), &format!("Fußplatte auf mindestens {b_req:.0} mm verlängern, eine dickere Platte kann den c-Streifen nicht darüber hinaus verbreitern.")))) };
        let mut builder = CheckResult::assess(format!("en1993.1-8.6.2.cbend.{}", b.id), "DIN EN 1993-1-8", ClauseId::new("EN 1993-1-8", "6", "6.2.6.11"), at("concreteFck", "Concrete strength", "Betonfestigkeit"), loc("Base plate bending in compression: c-strip", "Fußplattenbiegung auf Druck: c-Streifen"))
            .annex(annex)
            .ndps(&[AnnexParams::GAMMA_M0, GAMMA_C])
            .utilization(length_m(ed / 1e3), length_m(rd / 1e3))
            .explanation(loc(
                &format!("Equivalent T-stub in compression: c=t_p √(f_y/(3 f_jd γ_M0))={:.1} mm with f_jd={:.1} MPa, b_eff=t_fc+2c={:.0} mm, l_eff=b_fc+2c={:.0} mm (b_fc={:.0} mm, both limited by the plate); C_Ed={:.1} kN needs b_eff≥{b_req:.0} mm, i.e. t_p≥{t_req:.1} mm (plate length {lp:.0} mm).", s.c, s.f_jd, s.b_eff, s.l_eff, bfc * 1e3, c_ed / 1e3),
                &format!("Ersatz-T-Stummel auf Druck: c=t_p √(f_y/(3 f_jd γ_M0))={} mm mit f_jd={} MPa, b_eff=t_fc+2c={:.0} mm, l_eff=b_fc+2c={:.0} mm (b_fc={:.0} mm, beide durch die Platte begrenzt); C_Ed={} kN erfordert b_eff≥{b_req:.0} mm, also t_p≥{} mm (Plattenlänge {lp:.0} mm).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", s.c)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", s.f_jd)), s.b_eff, s.l_eff, bfc * 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", c_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{t_req:.1}"))),
            ));
        if let Some(r) = remedy {
            builder = builder.remedy(r);
        }
        report.push(builder.build());
    }
    let (stub, stub_reads) = record_ndp_reads(|| tension_stub(b, j, gm0, gm2));
    if let Some((st, leff, sum_ft)) = stub.as_ref().filter(|_| t > 0.0) {
        let subject_t = at("anchorCount", "Anchors in tension", "Zugbeanspruchte Anker");
        report.push(force_case(
            format!("en1993.1-8.6.2.tbend.{}", b.id),
            ("6", "6.2.6.11"),
            subject_t,
            loc("Base plate bending in tension: T-stub", "Fußplattenbiegung auf Zug: T-Stummel"),
            t,
            st.ft_rd,
            annex,
            &[&[AnnexParams::GAMMA_M0, AnnexParams::GAMMA_M2][..], &stub_reads].concat(),
            loc(
                &format!("T-stub mode {} {}: l_eff,1={:.0} mm, l_eff,2={:.0} mm, F_T,1={:.1} kN, F_T,2={} kN, F_T,3=ΣF_t,Rd={:.1} kN; T_Ed={:.1} kN, F_T,Rd={:.1} kN.", st.mode, if st.prying { "with prying" } else { "without prying (L_b > L_b*)" }, leff.l1(), leff.l2(), st.ft_1 / 1e3, if st.ft_2.is_finite() { format!("{:.1}", st.ft_2 / 1e3) } else { "n/a".into() }, sum_ft / 1e3, t / 1e3, st.ft_rd / 1e3),
                &format!("T-Stummel Modus {} {}: l_eff,1={:.0} mm, l_eff,2={:.0} mm, F_T,1={} kN, F_T,2={} kN, F_T,3=ΣF_t,Rd={} kN; T_Ed={} kN, F_T,Rd={} kN.", st.mode, if st.prying { "mit Hebelkräften" } else { "ohne Hebelkräfte (L_b > L_b*)" }, leff.l1(), leff.l2(), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", st.ft_1 / 1e3)), if st.ft_2.is_finite() { semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", st.ft_2 / 1e3)) } else { "k. A.".into() }, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sum_ft / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", t / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", st.ft_rd / 1e3))),
            ),
        ));
    }
    if let (Some(s), Some((st, _, sum_ft)), true) = (strip.as_ref(), stub.as_ref(), j.base_moment != 0.0) {
        let ft = st.ft_rd.min(*sum_ft);
        let m_rd = jc::base_plate_m_rd(j.base_normal_force, ft, s.fc_rd, ft, s.fc_rd, j.base_lever_left * 1e3, j.base_lever_right * 1e3).map_or(0.0, |m| m / 1e3);
        let u_mj = j.base_moment.abs() / m_rd;
        let mut mjrd =
            CheckResult::assess(format!("en1993.1-8.6.2.mjrd.{}", b.id), "DIN EN 1993-1-8", ClauseId::new("EN 1993-1-8", "6", "6.2.8.3"), at("concreteFck", "Concrete strength", "Betonfestigkeit"), loc("Column base moment resistance on the block", "Momententragfähigkeit des Stützenfußes auf dem Block"))
                .annex(annex)
                .ndps(&[AnnexParams::GAMMA_M0, AnnexParams::GAMMA_M2, GAMMA_C])
                .ndps(&stub_reads)
                .utilization(moment_nm(j.base_moment.abs()), moment_nm(m_rd))
                .explanation(loc(
                    &format!("M_j,Rd from the plastic equilibrium of F_T,Rd={:.1} kN and F_C,Rd={:.1} kN (f_jd={:.1} MPa of the block) on both sides at N_Ed={:.1} kN: M_j,Rd={:.1} kNm against M_Ed={:.1} kNm.", ft / 1e3, s.fc_rd / 1e3, s.f_jd, j.base_normal_force / 1e3, m_rd / 1e3, j.base_moment.abs() / 1e3),
                    &format!("M_j,Rd aus dem plastischen Gleichgewicht von F_T,Rd={} kN und F_C,Rd={} kN (f_jd={} MPa des Blocks) beidseitig bei N_Ed={} kN: M_j,Rd={} kNm gegen M_Ed={} kNm.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", ft / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", s.fc_rd / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", s.f_jd)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", j.base_normal_force / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_rd / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", j.base_moment.abs() / 1e3))),
                ));
        if !(u_mj <= 1.0) {
            let k = scale(u_mj);
            mjrd = mjrd
                .remedy(Remedy::at_least(joint_at("plateThickness", "Base plate thickness", "Fußplattendicke"), length_m(j.plate_thickness), length_m(j.plate_thickness * k.sqrt()), loc(&format!("Increase the base plate thickness to about {:.0} mm (T-stub mode 1 scales with t²).", j.plate_thickness * k.sqrt() * 1e3), &format!("Fußplattendicke auf etwa {:.0} mm erhöhen (T-Stummel Modus 1 skaliert mit t²).", j.plate_thickness * k.sqrt() * 1e3))))
                .remedy(Remedy::at_least(at("anchorCount", "Anchor count", "Ankeranzahl"), dimensionless(f64::from(b.anchor_count)), dimensionless((f64::from(b.anchor_count) * k).ceil()), loc(&format!("Or use at least {:.0} anchors.", (f64::from(b.anchor_count) * k).ceil()), &format!("Oder mindestens {:.0} Anker verwenden.", (f64::from(b.anchor_count) * k).ceil()))))
                .remedy(Remedy::at_least(joint_at("baseLeverRight", "Lever arm of the compression side", "Hebelarm der Druckseite"), length_m(j.base_lever_right), length_m(j.base_lever_right * k), loc(&format!("Or enlarge the lever arm to at least {:.0} mm.", j.base_lever_right * k * 1e3), &format!("Oder den Hebelarm auf mindestens {:.0} mm vergrößern.", j.base_lever_right * k * 1e3))));
        }
        report.push(mjrd.build());
    }
    if t > 0.0 && b.anchor_count > 0 && b.anchor_embedment > 0.0 {
        let annex_number = |id: &str| semio_s_plugin_norm_compliance::ndp_number_opt(id, annex);
        if let (Some(k1), Some(inst)) = (annex_number(K1_CONE), annex_number(GAMMA_INST)) {
            let cone = cone_breakout(&ConeInput::single(b.concrete_fck / 1e6, b.anchor_embedment * 1e3, k1, b.anchor_edge_distance * 1e3));
            let (per, rd) = (t / f64::from(b.anchor_count), cone.n_rk_c / (gamma_c * inst));
            let cone_check = force_check(
                format!("en1993.1-8.6.2.cone.{}", b.id),
                ("7", "7.2.1.4"),
                at("anchorEmbedment", "Embedment depth", "Verankerungstiefe"),
                loc("Anchor concrete cone breakout", "Betonausbruch der Anker"),
                per,
                rd,
                annex,
                &[GAMMA_C, GAMMA_INST, K1_CONE],
                loc(
                    &format!("Cracked concrete, cone of each anchor taken as isolated (spacing ≥ 3 h_ef is not verified): N0_Rk,c=k_1 √f_ck h_ef^1.5={:.1} kN, A_c,N/A0_c,N={:.3}, ψ_s,N={:.3}, ψ_re,N={:.3}, N_Rd,c=N_Rk,c/(γ_C γ_inst)={:.1} kN against N_Ed={:.1} kN; pull-out N_Rk,p is not modelled (head bearing area missing).", cone.n0_rk_c / 1e3, cone.ratio, cone.psi_s, cone.psi_re, rd / 1e3, per / 1e3),
                    &format!("Gerissener Beton, Ausbruchkegel jedes Ankers als einzeln angenommen (Abstand ≥ 3 h_ef nicht nachgewiesen): N0_Rk,c=k_1 √f_ck h_ef^1,5={} kN, A_c,N/A0_c,N={}, ψ_s,N={}, ψ_re,N={}, N_Rd,c=N_Rk,c/(γ_C γ_inst)={} kN gegen N_Ed={} kN; Herausziehen N_Rk,p ist nicht abgebildet (Kopfauflagefläche fehlt).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", cone.n0_rk_c / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", cone.ratio)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", cone.psi_s)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", cone.psi_re)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", rd / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", per / 1e3))),
                ),
            );
            report.push(forgotten_entries::open(cone_check, per <= rd, &[forgotten_entries::cone(b)]).build());
        }
    }
}
