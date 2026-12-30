//! 🖐️ Signature diagrams of the EN 1994 workspace: the composite section (slab, sheeting, steel section, plastic neutral axis) with draggable slab thickness and sheeting height, and the stud layout along the span with the degree of shear connection and one draggable marker per stud station; each has a table twin. See [`super`].

use super::*;
use super::super::checks::part_studs;
use super::super::kit::{shown_of, MAX_STUDS_DRAWN};

/// 🆔️ The diagram key of the composite section; the diagram id is `composite-section:<beam id>`.
pub const COMPOSITE_SECTION: &str = "composite-section";

/// 🆔️ The diagram key of the stud layout; the diagram id is `stud-layout:<beam id>`.
pub const STUD_LAYOUT: &str = "stud-layout";

fn mm(value: f64) -> f64 {
    value * 1.0e3
}

fn i_ring(h: f64, b: f64, tw: f64, tf: f64) -> Vec<Vec2> {
    [(-b / 2.0, -h), (b / 2.0, -h), (b / 2.0, -h + tf), (tw / 2.0, -h + tf), (tw / 2.0, -tf), (b / 2.0, -tf), (b / 2.0, 0.0), (-b / 2.0, 0.0), (-b / 2.0, -tf), (-tw / 2.0, -tf), (-tw / 2.0, -h + tf), (-b / 2.0, -h + tf)].iter().map(|&(y, z)| Vec2::new(y, mm(z))).collect()
}

fn sheeting_line(f: &BeamFacts) -> Vec<Vec2> {
    let ribs = 6_usize;
    let pitch = f.b_eff / ribs as f64;
    let trough = cat::within(f.beam.sheeting.rib_width_m, 0.0, 0.6 * pitch);
    let flat = (pitch - trough) / 2.0;
    let mut points = vec![Vec2::new(-f.b_eff / 2.0, mm(f.hp))];
    for k in 0..ribs {
        let y = -f.b_eff / 2.0 + pitch * k as f64;
        points.extend([Vec2::new(y + flat, mm(f.hp)), Vec2::new(y + flat + 0.15 * trough, 0.0), Vec2::new(y + flat + 0.85 * trough, 0.0), Vec2::new(y + flat + trough, mm(f.hp)), Vec2::new(y + pitch, mm(f.hp))]);
    }
    points
}

/// 🖐️ The composite section of one beam in the local frame (`z = 0` the top flange face): the slab over the effective width b_eff, the profiled sheeting drawn schematically at six ribs over b_eff, the steel section, the plastic neutral axis at the position the stress blocks give, and two markers that write `slabThicknessM` and `sheeting.heightM`; the steel section is chosen in the window through `steel.designation`.
pub fn composite_section(f: &BeamFacts, report: &CheckReport) -> Diagram2d {
    let id = f.beam.id.as_str();
    let s = &f.steel;
    let check = worst(report, id, &["en1994.6.2.1.3.mrd."]);
    let pna = f.pna_z();
    let writes = |name: &str, base: f64| field(format!("beams[id={id}].{name}"), Affine { base, k: 1.0e-3 }, "mm", Some(Quantise::Round { step: 5.0e-3 }));
    let corner = f.b_eff / 2.0;
    let marker = |name: &str, z: f64, en: String, de: String, shape: MarkerShape, binding: Option<FieldBinding>| Marker { id: if binding.is_some() { format!("reference:{name}") } else { name.into() }, at: Vec2::new(if binding.is_some() { corner } else { 0.0 }, mm(z)), shape, tone: if binding.is_some() { Tone::Info } else { tone_of_check(check) }, label: loc(&en, &de), utilisation: if binding.is_some() { None } else { check.map(|c| c.utilization) }, bound_check: if binding.is_some() { None } else { check.map(|c| c.id.clone()) }, binding };
    Diagram2d {
        id: format!("{COMPOSITE_SECTION}:{id}"),
        title: loc(&format!("Composite section – beam {}", crate::checks::names::short(id)), &format!("Verbundquerschnitt – Träger {}", crate::checks::names::short(id))),
        description: loc(
            &format!("{} with a slab of {:.0} mm over b_eff = {:.2} m and profiled sheeting of {:.0} mm (schematic ribs); the plastic neutral axis lies {:.0} mm below the slab top (EN 1994-1-1 6.2.1.2); drag the slab or sheeting marker, or type the value in its row.", s.designation, mm(f.depth), f.b_eff, mm(f.hp), (f.depth - pna) * 1e3),
            &format!("{} mit einer Platte von {:.0} mm über b_eff = {} m und Profilblech von {:.0} mm (Rippen schematisch); die plastische Nulllinie liegt {:.0} mm unter der Plattenoberkante (EN 1994-1-1 6.2.1.2); den Platten- oder Profilblechmarker ziehen oder den Wert in der Zeile eingeben.", s.designation, mm(f.depth), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", f.b_eff)), mm(f.hp), (f.depth - pna) * 1e3),
        ),
        axes: vec![axis("Width y", "Breite y", QuantityKind::Length, "m", Some((-0.6 * f.b_eff, 0.6 * f.b_eff))), axis("Height z", "Höhe z", QuantityKind::Length, "mm", Some((-1.15 * mm(s.height_m), 1.15 * mm(f.depth))))],
        series: vec![
            Series::Polygon { id: "slab".into(), label: loc("Concrete slab", "Betonplatte"), ring: vec![Vec2::new(-corner, mm(f.hp)), Vec2::new(corner, mm(f.hp)), Vec2::new(corner, mm(f.depth)), Vec2::new(-corner, mm(f.depth))], fill: Fill { tone: Tone::Neutral, opacity: 0.12 }, hatch: None },
            Series::Polyline { id: "sheeting".into(), label: loc("Profiled sheeting", "Profilblech"), points: sheeting_line(f), style: stroke(Tone::Info, 2.0, Dash::Solid) },
            Series::Polygon { id: "steel".into(), label: loc(&s.designation, &s.designation), ring: i_ring(s.height_m, s.width_m, s.tw_m, s.tf_m), fill: Fill { tone: Tone::Info, opacity: 0.18 }, hatch: None },
            limit("pna", "Plastic neutral axis", "Plastische Nulllinie", AxisRef::Y, mm(pna), stroke(Tone::Warning, 1.5, Dash::Dashed)),
        ],
        markers: vec![
            marker("slab-thickness", f.depth, format!("Slab thickness h = {:.0} mm", mm(f.depth)), format!("Plattendicke h = {:.0} mm", mm(f.depth)), MarkerShape::Diamond, Some(writes("slabThicknessM", 0.0))),
            marker("sheeting-height", f.hp, format!("Sheeting height h_p = {:.0} mm", mm(f.hp)), format!("Profilblechhöhe h_p = {:.0} mm", mm(f.hp)), MarkerShape::Cross, Some(writes("sheeting.heightM", 0.0))),
            marker("pna-point", pna, format!("Plastic neutral axis x_pl = {:.0} mm below the slab top, η = {:.2}", (f.depth - pna) * 1e3, f.eta), format!("Plastische Nulllinie x_pl = {:.0} mm unter der Plattenoberkante, η = {}", (f.depth - pna) * 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", f.eta))), MarkerShape::Circle, None),
        ],
        annotations: vec![DiagramNote { id: "pna-label".into(), at: Vec2::new(-0.55 * f.b_eff, mm(pna)), text: loc(&format!("x_pl = {:.0} mm", (f.depth - pna) * 1e3), &format!("x_pl = {:.0} mm", (f.depth - pna) * 1e3)), tone: tone_of_check(check) }],
        focus: beam_entity(id),
        legend: true,
        table_twin: DataTable { columns: vec![
            column("Slab thickness h", "Plattendicke h", "m", vec![f.depth]),
            column("Sheeting height h_p", "Profilblechhöhe h_p", "m", vec![f.hp]),
            column("Concrete above the ribs h_c", "Beton über den Rippen h_c", "m", vec![f.hc]),
            column("Effective width b_eff", "Mitwirkende Breite b_eff", "m", vec![f.b_eff]),
            column("Steel section depth", "Stahlprofilhöhe", "m", vec![s.height_m]),
            column("Plastic neutral axis below the slab top", "Plastische Nulllinie unter Plattenoberkante", "m", vec![f.depth - pna]),
        ] },
    }
}

/// 🖐️ The stud layout of one beam along its length: the steel flange in plan, one point per stud at its position x and transverse offset, the degree of shear connection η and the stud count in the note, and one marker per stud station that writes `studs[id=…].xM` of its first stud, for the same studs as the 3D view, at most [`MAX_STUDS_DRAWN`]; the table twin lists every drawn stud with its resistance P_Rd and the running sum.
pub fn stud_layout(f: &BeamFacts, report: &CheckReport) -> Diagram2d {
    let id = f.beam.id.as_str();
    let check = worst(report, id, &["en1994.6.2.1.3.mrd.", "en1994.6.6."]);
    let mut ys = f.stud_ys();
    ys.truncate(MAX_STUDS_DRAWN);
    let rows = &f.studs.rows[..ys.len()];
    let (more_en, more_de) = shown_of(ys.len(), f.studs.rows.len());
    let half = f.steel.width_m / 2.0;
    let pitch = f.station_pitch();
    let heads: Vec<&part_studs::StudResistance> = f.station_heads();
    let mut running = 0.0;
    let cumulative: Vec<f64> = rows.iter().map(|row| { running += row.p_rd_n / 1.0e3; running }).collect();
    Diagram2d {
        id: format!("{STUD_LAYOUT}:{id}"),
        title: loc(&format!("Stud layout along the span – beam {}{more_en}", crate::checks::names::short(id)), &format!("Dübelanordnung über die Spannweite – Träger {}{more_de}", crate::checks::names::short(id))),
        description: loc(
            &format!("{} headed studs in {} stations, mean pitch {:.0} mm; degree of shear connection η = {:.2} against η_min = {:.2} ({} of {} required studs, EN 1994-1-1 6.6.1.2); drag a station marker to move its first stud.", f.n_f, heads.len(), mm(pitch), f.eta, f.eta_min, f.n_f, f.n_req),
            &format!("{} Kopfbolzen in {} Stationen, mittlerer Abstand {:.0} mm; Verdübelungsgrad η = {} gegen η_min = {} ({} von {} erforderlichen Dübeln, EN 1994-1-1 6.6.1.2); einen Stationsmarker ziehen, um den ersten Dübel zu verschieben.", f.n_f, heads.len(), mm(pitch), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", f.eta)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", f.eta_min)), f.n_f, f.n_req),
        ),
        axes: vec![axis("Position x along the beam", "Lage x entlang des Trägers", QuantityKind::Length, "m", Some((-0.02 * f.l_total, 1.02 * f.l_total))), axis("Transverse offset y", "Querlage y", QuantityKind::Length, "m", Some((-1.4 * half, 1.4 * half)))],
        series: vec![
            Series::Polygon { id: "flange".into(), label: loc("Top flange", "Obergurt"), ring: vec![Vec2::new(0.0, -half), Vec2::new(f.l_total, -half), Vec2::new(f.l_total, half), Vec2::new(0.0, half)], fill: Fill { tone: Tone::Neutral, opacity: 0.1 }, hatch: None },
            Series::Scatter { id: "studs".into(), label: loc("Headed studs", "Kopfbolzen"), points: rows.iter().zip(&ys).map(|(row, y)| ScatterPoint { at: Vec2::new(row.x_m, *y), tone: if row.p_rd_n > 0.0 { Tone::Info } else { Tone::Error }, label: Some(loc(&format!("Ø{:.0} mm, P_Rd = {:.0} kN", mm(row.diameter_m), row.p_rd_n / 1.0e3), &format!("Ø{:.0} mm, P_Rd = {:.0} kN", mm(row.diameter_m), row.p_rd_n / 1.0e3))) }).collect() },
        ],
        markers: heads.iter().take(MAX_STUDS_DRAWN).map(|row| Marker { id: format!("reference:stud-{}", row.id), at: Vec2::new(row.x_m, 0.0), shape: MarkerShape::Diamond, tone: Tone::Info, label: loc(&format!("Station {}: stud {} at x = {:.2} m ({} per station)", row.station + 1, crate::checks::names::stud(&row.id), row.x_m, row.n_r), &format!("Station {}: Dübel {} bei x = {} m ({} je Station)", row.station + 1, crate::checks::names::stud(&row.id), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", row.x_m)), row.n_r)), utilisation: None, bound_check: None, binding: Some(field(format!("studs[id={}].xM", row.id), Affine::IDENTITY, "m", Some(Quantise::Round { step: 5.0e-3 }))) }).collect(),
        annotations: vec![DiagramNote { id: "eta".into(), at: Vec2::new(0.5 * f.l_total, 1.2 * half), text: loc(&format!("η = {:.2} (η_min = {:.2}), {} of {} studs", f.eta, f.eta_min, f.n_f, f.n_req), &format!("η = {} (η_min = {}), {} von {} Dübeln", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", f.eta)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", f.eta_min)), f.n_f, f.n_req)), tone: tone_of_check(check) }],
        focus: beam_entity(id),
        legend: true,
        table_twin: DataTable { columns: vec![
            column("Stud position x", "Dübellage x", "m", rows.iter().map(|row| row.x_m).collect()),
            column("Stud offset y", "Dübelquerlage y", "m", ys.clone()),
            column("Stud diameter", "Dübeldurchmesser", "m", rows.iter().map(|row| row.diameter_m).collect()),
            column("Resistance P_Rd", "Tragfähigkeit P_Rd", "kN", rows.iter().map(|row| row.p_rd_n / 1.0e3).collect()),
            column("Running sum of P_Rd", "Laufende Summe P_Rd", "kN", cumulative),
        ] },
    }
}
