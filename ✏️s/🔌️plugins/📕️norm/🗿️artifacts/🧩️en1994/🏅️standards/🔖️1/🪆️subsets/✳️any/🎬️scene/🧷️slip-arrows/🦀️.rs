//! 🧷️ Interface slip arrows of the EN 1994 scene: one arrow per sampled stud station on the steel-slab interface, pointing the way the slab slips against the steel, its length following the slip `δ(x)` over 6 mm. The arrows are information without a verdict: EN 1994-1-1, 6.6.1.1 asks for the characteristic slip capacity of a stud from push-out tests, which the document does not hold. The values are those of the `slip-distribution` diagram.

use super::beams::local_frame;
use super::diagrams::{slip_at, slip_inputs, SLIP_CAPACITY_MM};
use super::facts::BeamFacts;
use super::kit::*;
use super::layout::Layout;
use super::scene::*;
use super::SceneInput;

pub const MAX_ARROWS: usize = 12;
const SHAFT: f64 = 0.01;
const MIN_SLIP_MM: f64 = 1e-3;

/// 📏️ The arrow length in m: the slip over the capacity, times 0.8 stud pitches, never below a visible stub.
pub fn arrow_length(slip_mm: f64, pitch: f64) -> f64 {
    (slip_mm.abs() / SLIP_CAPACITY_MM * 0.8 * pitch).max(0.1 * pitch)
}

/// 🧷️ The sampled arrows of one beam as `(x, signed slip in mm)`; stations without slip are left out.
pub fn arrows(f: &BeamFacts) -> Vec<(f64, f64)> {
    let (peak, p_rk) = slip_inputs(f);
    let stations = f.station_xs();
    let count = stations.len().min(MAX_ARROWS);
    (0..count).map(|k| stations[k * stations.len() / count]).map(|x| (x, slip_at(f, peak, p_rk, x))).filter(|(_, slip)| slip.abs() > MIN_SLIP_MM).collect()
}

/// 🧷️ Adds the slip arrows of every composite beam.
pub(crate) fn project(input: &SceneInput, layout: &Layout, out: &mut Out) {
    for beam in &input.document.beams {
        if !out.wants(&beam.id) {
            continue;
        }
        let Some(pose) = layout.pose(&beam.id) else { continue };
        let f = BeamFacts::of(input.document, beam);
        if f.l_total <= 1e-6 || f.steel.height_m <= 1e-6 {
            continue;
        }
        let pitch = f.station_pitch();
        for (k, (x, slip)) in arrows(&f).into_iter().enumerate() {
            let length = arrow_length(slip, pitch);
            let frame = local_frame(pose, (x, 0.0, 0.0), (1.0_f64.copysign(slip), 0.0, 0.0), (0.0, 1.0, 0.0));
            let end = add(&frame.origin, &mul(&frame.x, length));
            let geometry = Geometry::Member(MemberGeometry {
                axis: polyline(&[frame.origin.clone(), end.clone()]),
                frame: frame.clone(),
                section: steel_shape_rect(),
                section_taper: None,
                start_offset: Vec2::ZERO,
                end_offset: Vec2::ZERO,
                start_release: EndRelease::Rigid,
                end_release: EndRelease::Rigid,
                stations: Vec::new(),
            });
            let ratio = slip.abs() / SLIP_CAPACITY_MM;
            let shown = if slip.abs() < 0.005 { 0.0 } else { slip };
            let name = loc(&format!("Slip arrow {} of beam {}: δ = {shown:+.2} mm", k + 1, crate::checks::names::short(&beam.id)), &format!("Schlupfpfeil {} von Träger {}: δ = {} mm", k + 1, crate::checks::names::short(&beam.id), semio_s_plugin_norm_compliance::german_number(format_args!("{shown:+.2}"))));
            let detail = loc(
                &format!("Interface slip {:.2} mm at x = {x:.2} m from the load–slip model, {:.0} % of 6 mm (EN 1994-1-1, 6.6.1.1); information, not a check", slip.abs(), ratio * 100.0),
                &format!("Fugenschlupf {} mm bei x = {} m aus dem Last-Schlupf-Modell, {:.0} % von 6 mm (EN 1994-1-1, 6.6.1.1); Information, kein Nachweis", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", slip.abs())), semio_s_plugin_norm_compliance::german_number(format_args!("{x:.2}")), ratio * 100.0),
            );
            let spec = Spec::new(EntityKind::Member, format!("{}:slip-{}", beam.id, k + 1), "beams", geometry, MaterialRole::Steel, name, LAYER_SLIP).detailed(detail);
            out.push(spec, &[frame.origin, end]);
        }
    }
}

fn steel_shape_rect() -> SectionShape {
    SectionShape::parametric(ProfileKind::Rect, &[("h", SHAFT), ("b", SHAFT)])
}
