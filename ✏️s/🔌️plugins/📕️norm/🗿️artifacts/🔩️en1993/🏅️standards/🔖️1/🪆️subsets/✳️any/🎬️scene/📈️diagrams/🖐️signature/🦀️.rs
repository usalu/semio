//! 🖐️ Signature diagrams of the EN 1993 workspace: the profile view with the class of every part, and the bolted connection layout with draggable pitch, gauge, end and edge distances; each has a table twin. See [`super`].

use super::*;

/// 🆔️ The diagram key of the profile view; the diagram id is `profile:<member id>`.
pub const PROFILE: &str = "profile";

/// 🆔️ The diagram key of the bolt layout; the diagram id is `bolt-layout:<joint id>`.
pub const BOLT_LAYOUT: &str = "bolt-layout";

fn class_tone(class: u8) -> Tone {
    match class {
        0..=2 => Tone::Info,
        3 => Tone::Warning,
        _ => Tone::Error,
    }
}

/// 🖐️ The profile view of one member: the outline of its catalogue section with the class of the flange and of the web (EN 1993-1-1 Table 5.2) written next to the part, the overall class and the table twin of c/t per part; the catalogue picker lives in the window, the section of the member is chosen through `sectionId`.
pub fn profile(d: &En1993Snapshot, member: &SteelMember) -> Option<Diagram2d> {
    let (section, material) = material_of(d, member)?;
    let eps = part_1_1::epsilon(material.fy);
    let c_flange = (section.b - section.tw - 2.0 * section.r) / 2.0;
    let c_web = section.h - 2.0 * section.tf - 2.0 * section.r;
    let flange = part_1_1::flange_class(c_flange, section.tf, material.fy);
    let web = part_1_1::web_class(c_web, section.tw, material.fy);
    let class = part_1_1::section_class_rolled_i(section, material.fy);
    let note = |id: &str, at: Vec2, en: String, de: String, class: u8| DiagramNote { id: id.into(), at, text: loc(&en, &de), tone: class_tone(class) };
    Some(Diagram2d {
        id: format!("{PROFILE}:{}", member.id),
        title: loc(&format!("Profile and section class – {}", member.label), &format!("Profil und Querschnittsklasse – {}", member.label)),
        description: loc(
            &format!("Catalogue section {} with the class of every part (EN 1993-1-1 Table 5.2, ε = {eps:.2}); the flange is class {flange}, the web class {web}, the section class {class}.", section.designation),
            &format!("Katalogprofil {} mit der Klasse jedes Teils (EN 1993-1-1 Tabelle 5.2, ε = {}); der Flansch ist Klasse {flange}, der Steg Klasse {web}, der Querschnitt Klasse {class}.", section.designation, semio_s_plugin_norm_compliance::german_number(format_args!("{eps:.2}"))),
        ),
        axes: vec![axis("Section width y", "Querschnittsbreite y", QuantityKind::Length, "m", AxisScale::Linear, Some((-0.8 * section.b, 0.8 * section.b))), axis("Section height z", "Querschnittshöhe z", QuantityKind::Length, "m", AxisScale::Linear, Some((-0.7 * section.h, 0.7 * section.h)))],
        series: vec![Series::Section { id: "section".into(), label: loc(&section.designation, &section.designation), shape: kit::section_shape(section), strain: None, stress: None, neutral_axis: None }],
        markers: Vec::new(),
        annotations: vec![
            note("class-flange", Vec2::new(0.0, 0.55 * section.h), format!("Flange: class {flange}, c/t = {:.1}", c_flange / section.tf), format!("Flansch: Klasse {flange}, c/t = {}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", c_flange / section.tf))), flange),
            note("class-web", Vec2::new(0.0, 0.0), format!("Web: class {web}, c/t = {:.1}", c_web / section.tw), format!("Steg: Klasse {web}, c/t = {}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", c_web / section.tw))), web),
            note("class", Vec2::new(0.0, -0.55 * section.h), format!("Section class {class}"), format!("Querschnittsklasse {class}"), class),
        ],
        focus: Some(EntityRef::new(EntityKind::Member, &member.id, format!("members[id={}]", member.id))),
        legend: false,
        table_twin: DataTable { columns: vec![
            column("Part (1 flange, 2 web)", "Teil (1 Flansch, 2 Steg)", "1", vec![1.0, 2.0]),
            column("Outstand or depth c", "Überstand oder Höhe c", "m", vec![c_flange, c_web]),
            column("Thickness t", "Dicke t", "m", vec![section.tf, section.tw]),
            column("Slenderness c/t", "Schlankheit c/t", "1", vec![c_flange / section.tf, c_web / section.tw]),
            column("Class", "Klasse", "1", vec![f64::from(flange), f64::from(web)]),
        ] },
    })
}

fn hole(joint: &SteelJoint) -> f64 {
    joint.bolt_diameter + if joint.bolt_diameter <= 0.024 { 0.002 } else { 0.003 }
}

/// 🖐️ The bolt layout of one joint seen on its plate: the plate outline, one point per bolt, and four draggable markers writing `pitch`, `gauge`, `endDistance` and `edgeDistance`; a marker below the minimum of EN 1993-1-8 Table 3.3 (1.2 d₀ end and edge, 2.2 d₀ pitch, 2.4 d₀ gauge) is a warning and says so in words; the along-axis is in mm so a marker along it writes the pitch or the end distance, the across-axis is in m so a marker across it writes the gauge or the edge distance.
pub fn bolt_layout(joint: &SteelJoint) -> Diagram2d {
    let rows = joint.bolt_rows.max(1) as usize;
    let cols = joint.bolts_per_row.max(1) as usize;
    let (pitch, gauge, end, edge) = (joint.pitch, joint.gauge, joint.end_distance, joint.edge_distance);
    let length = 2.0 * end + pitch * (rows - 1) as f64;
    let width = 2.0 * edge + gauge * (cols - 1) as f64;
    let d0 = hole(joint);
    let mm = |value: f64| value * 1.0e3;
    let bolts: Vec<(f64, f64)> = (0..rows).flat_map(|i| (0..cols).map(move |j| (mm(end + pitch * i as f64), edge + gauge * j as f64))).collect();
    let tone_of = |value: f64, minimum: f64| if value + 1.0e-9 < minimum { Tone::Warning } else { Tone::Info };
    let words = |en: &str, de: &str, value: f64, minimum: f64| (format!("{en} = {:.0} mm{}", mm(value), if value + 1.0e-9 < minimum { format!(" (below {:.0} mm)", mm(minimum)) } else { String::new() }), format!("{de} = {:.0} mm{}", mm(value), if value + 1.0e-9 < minimum { format!(" (unter {:.0} mm)", mm(minimum)) } else { String::new() }));
    let writes = |field: &str, unit: &str, base: f64, k: f64, step: f64| FieldBinding { path: format!("joints[id={}].{field}", joint.id), map: Affine { base, k }, unit: unit.into(), quantise: Some(Quantise::Round { step }) };
    let marker = |id: &str, at: Vec2, label: (String, String), tone: Tone, binding: FieldBinding| Marker { id: format!("reference:{id}"), at, shape: MarkerShape::Diamond, tone, label: loc(&label.0, &label.1), utilisation: None, bound_check: None, binding: Some(binding) };
    let along_unit = |field: &str, base: f64| writes(field, "mm", base, 1.0e-3, 5.0e-3);
    let markers = vec![
        marker("pitch", Vec2::new(mm(end + pitch), edge), words("Pitch p₁", "Lochabstand p₁", pitch, 2.2 * d0), tone_of(pitch, 2.2 * d0), along_unit("pitch", -end)),
        marker("end-distance", Vec2::new(mm(end), width / 2.0), words("End distance e₁", "Randabstand e₁", end, 1.2 * d0), tone_of(end, 1.2 * d0), along_unit("endDistance", 0.0)),
        marker("gauge", Vec2::new(mm(end), edge + gauge), words("Gauge p₂", "Lochreihenabstand p₂", gauge, 2.4 * d0), tone_of(gauge, 2.4 * d0), writes("gauge", "m", -edge, 1.0, 5.0e-3)),
        marker("edge-distance", Vec2::new(mm(end + pitch * (rows - 1) as f64 / 2.0), edge), words("Edge distance e₂", "Randabstand e₂", edge, 1.2 * d0), tone_of(edge, 1.2 * d0), writes("edgeDistance", "m", 0.0, 1.0, 5.0e-3)),
    ];
    let count = rows * cols;
    let column_of = |values: Vec<f64>| values;
    Diagram2d {
        id: format!("{BOLT_LAYOUT}:{}", joint.id),
        title: loc(&format!("Bolted connection layout – {}", joint.id), &format!("Schraubenbild des Anschlusses – {}", joint.id)),
        description: loc(
            &format!("{rows} rows of {cols} bolts Ø{:.0} mm (hole {:.0} mm) on a plate {:.0} × {:.0} mm; drag a marker or type its value to change the pitch, gauge, end or edge distance; minima after EN 1993-1-8 Table 3.3.", mm(joint.bolt_diameter), mm(d0), mm(length), mm(width)),
            &format!("{rows} Reihen mit je {cols} Schrauben Ø{:.0} mm (Loch {:.0} mm) auf einem Blech {:.0} × {:.0} mm; einen Marker ziehen oder den Wert eingeben, um Lochabstand, Reihenabstand, Rand- oder Endabstand zu ändern; Mindestwerte nach EN 1993-1-8 Tabelle 3.3.", mm(joint.bolt_diameter), mm(d0), mm(length), mm(width)),
        ),
        axes: vec![axis("Along the force x", "In Kraftrichtung x", QuantityKind::Length, "mm", AxisScale::Linear, Some((-0.1 * mm(length).max(1.0), 1.1 * mm(length).max(1.0)))), axis("Across the force z", "Quer zur Kraft z", QuantityKind::Length, "m", AxisScale::Linear, Some((-0.1 * width.max(1.0e-3), 1.1 * width.max(1.0e-3))))],
        series: vec![
            Series::Polygon { id: "plate".into(), label: loc("Plate", "Blech"), ring: vec![Vec2::new(0.0, 0.0), Vec2::new(mm(length), 0.0), Vec2::new(mm(length), width), Vec2::new(0.0, width)], fill: Fill { tone: Tone::Neutral, opacity: 0.1 }, hatch: None },
            Series::Scatter { id: "bolts".into(), label: loc("Bolts", "Schrauben"), points: bolts.iter().map(|&(x, z)| ScatterPoint { at: Vec2::new(x, z), tone: Tone::Neutral, label: Some(loc(&format!("Ø{:.0} mm", mm(joint.bolt_diameter)), &format!("Ø{:.0} mm", mm(joint.bolt_diameter)))) }).collect() },
        ],
        markers,
        annotations: Vec::new(),
        focus: Some(EntityRef::new(EntityKind::Group, &joint.id, format!("joints[id={}]", joint.id))),
        legend: false,
        table_twin: DataTable { columns: vec![
            column("Bolt x", "Schraube x", "mm", column_of(bolts.iter().map(|b| b.0).collect())),
            column("Bolt z", "Schraube z", "m", column_of(bolts.iter().map(|b| b.1).collect())),
            column("Pitch p₁", "Lochabstand p₁", "m", vec![pitch; count]),
            column("Minimum p₁ = 2.2 d₀", "Mindestwert p₁ = 2,2 d₀", "m", vec![2.2 * d0; count]),
            column("Gauge p₂", "Lochreihenabstand p₂", "m", vec![gauge; count]),
            column("End distance e₁", "Endabstand e₁", "m", vec![end; count]),
            column("Edge distance e₂", "Randabstand e₂", "m", vec![edge; count]),
            column("Minimum e = 1.2 d₀", "Mindestwert e = 1,2 d₀", "m", vec![1.2 * d0; count]),
        ] },
    }
}
