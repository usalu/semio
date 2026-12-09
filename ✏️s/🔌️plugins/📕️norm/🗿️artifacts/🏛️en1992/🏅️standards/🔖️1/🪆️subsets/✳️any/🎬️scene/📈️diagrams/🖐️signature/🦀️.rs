//! 🖐️ Signature diagram of the Sections workspace: the RC section designer, the concrete outline with the nominal cover line, the rebar layout and the draggable cover and width markers; its table twin lists every bar. See [`super`].

use super::*;

/// 🆔️ The diagram key of the RC section designer; the diagram id is `rc-section:<member id>`.
pub const RC_SECTION: &str = "rc-section";

/// 🖐️ The RC section designer of one member: concrete outline, cover line c_nom (EN 1992-1-1 4.4.1), one point per reinforcing bar labelled by its diameter, a cover marker that writes `cover` and, for a rectangular member, a width marker that writes `width`.
pub fn rc_section(m: &RcMember, sec: &checks::Sec, kind: EntityKind, path: &str) -> Diagram2d {
    let outline = m.outline();
    let ring = |points: &[(f64, f64)]| points.iter().map(|&(y, z)| Vec2::new(y, z)).collect::<Vec<_>>();
    let y_min = outline.iter().map(|p| p.0).fold(f64::MAX, f64::min);
    let y_max = outline.iter().map(|p| p.0).fold(f64::MIN, f64::max);
    let z_mid = outline.iter().map(|p| p.1).sum::<f64>() / outline.len().max(1) as f64;
    let mut d = base(m, RC_SECTION, titled(m, "RC section designer", "Stahlbeton-Querschnittseditor"), loc("Concrete outline, nominal cover line c_nom (EN 1992-1-1 4.4.1) and the reinforcing bars of the member; drag the cover or width marker, or type the value in the marker row.", "Betonkontur, Nennmaß der Betondeckung c_nom (EN 1992-1-1 4.4.1) und Bewehrungsstäbe des Bauteils; Deckungs- oder Breitenmarker ziehen oder den Wert in der Markerzeile eingeben."), vec![axis("Section width y", "Querschnittsbreite y", QuantityKind::Length, "m"), axis("Section height z", "Querschnittshöhe z", QuantityKind::Length, "m")], kind, path);
    d.series.push(Series::Polygon { id: "concrete".into(), label: loc("Concrete outline", "Betonkontur"), ring: ring(&outline), fill: Fill { tone: Tone::Neutral, opacity: 0.1 }, hatch: None });
    let line = fire_field::offset_polygon(&outline, &vec![m.cover; outline.len()]);
    if line.len() >= 3 {
        d.series.push(Series::Polygon { id: "cover".into(), label: loc(&format!("Cover line, c = {} mm", mm(m.cover)), &format!("Deckungslinie, c = {} mm", mm(m.cover))), ring: ring(&line), fill: Fill { tone: Tone::Info, opacity: 0.04 }, hatch: None });
    }
    let diameters: Vec<f64> = sec.bars.iter().map(|b| (4.0 * b.a / PI).sqrt()).collect();
    d.series.push(Series::Scatter {
        id: "bars".into(),
        label: loc("Reinforcing bars", "Bewehrungsstäbe"),
        points: sec.bars.iter().zip(&diameters).map(|(b, phi)| ScatterPoint { at: Vec2::new(b.y * 1e-3, b.z * 1e-3), tone: Tone::Neutral, label: Some(loc(&format!("Ø{phi:.0} mm"), &format!("Ø{phi:.0} mm"))) }).collect(),
    });
    let writes = |suffix: &str, base: f64| FieldBinding { path: format!("{path}.{suffix}"), map: Affine { base, k: 1.0 }, unit: "m".into(), quantise: Some(Quantise::Round { step: 1.0e-3 }) };
    d.markers.push(Marker { id: "reference:cover".into(), at: Vec2::new(y_min + m.cover, z_mid), shape: MarkerShape::Cross, tone: Tone::Info, label: loc(&format!("Nominal cover c = {} mm", mm(m.cover)), &format!("Nennmaß der Betondeckung c = {} mm", mm(m.cover))), utilisation: None, bound_check: None, binding: Some(writes("cover", -y_min)) });
    if m.section_points.len() < 3 {
        d.markers.push(Marker { id: "reference:width".into(), at: Vec2::new(y_max, z_mid), shape: MarkerShape::Diamond, tone: Tone::Info, label: loc(&format!("Section width b = {} mm", mm(m.width)), &format!("Querschnittsbreite b = {} mm", mm(m.width))), utilisation: None, bound_check: None, binding: Some(writes("width", -y_min)) });
    }
    let column_of = |values: Vec<f64>| if values.is_empty() { vec![0.0] } else { values };
    let rows = sec.bars.len().max(1);
    d.table_twin = DataTable { columns: vec![
        column("Bar y", "Stab y", "m", column_of(sec.bars.iter().map(|b| b.y * 1e-3).collect())),
        column("Bar z", "Stab z", "m", column_of(sec.bars.iter().map(|b| b.z * 1e-3).collect())),
        column("Bar diameter", "Stabdurchmesser", "mm", column_of(diameters)),
        column("Nominal cover c", "Nennmaß der Betondeckung c", "m", vec![m.cover; rows]),
    ] };
    d
}

