//! 🌀️ Eigen modes and the static deflection of one member from the shared mechanics kernel ([`mechanics`]): the exact buckling load factor and mode shape for the drawn supports, the lateral-torsional mode of the declared moment diagram and restraints, and the Hermite deflection line under the serviceability moment. Nothing is sampled from a sine.

use super::kit::{add, mul};
use super::layout::is_upright;
use super::mechanics as mech;
use super::model::{SteelMaterial, SteelMember, SteelSection};
use super::scene::{DisplacementSample, Frame, Vec3};

pub const MODE_AMPLITUDE: f64 = 0.04;
pub const DEFLECTION_TARGET: f64 = 0.05;

/// 🌀️ One computed shape: the kernel load factor (`Ncr` in N for the unit axial load, `Mcr` in Nm for the LTB moment, the display magnification for a deflection) and the displacement samples in world directions.
pub struct Eigen {
    pub factor: f64,
    pub samples: Vec<DisplacementSample>,
}

fn world(frame: &Frame, u: [f64; 3]) -> Vec3 {
    add(&add(&mul(&frame.x, u[0]), &mul(&frame.y, u[1])), &mul(&frame.z, u[2]))
}

fn props(member: &SteelMember, section: &SteelSection, material: &SteelMaterial) -> mech::member_modes::Props {
    mech::member_modes::Props { length: member.length, e: material.e_modulus, g: material.g_modulus, a: section.area, iy: section.iy, iz: section.iz, j: section.it }
}

fn ends(member: &SteelMember) -> mech::member_modes::Ends {
    if is_upright(member) { mech::member_modes::Ends::Cantilever } else { mech::member_modes::Ends::Pinned }
}

fn mapped(frame: &Frame, curve: mech::member_modes::Curve, scale: f64) -> Vec<DisplacementSample> {
    curve.into_iter().map(|(at, u)| DisplacementSample { at, delta: world(frame, u.map(|v| v * scale)) }).collect()
}

/// 🌀️ Flexural buckling under a unit compression at the free end: `factor` is `Ncr`, the shape (largest translation 1) the first mode of the drawn supports (fixed base for a column, pinned and roller ends otherwise).
pub fn flexural(member: &SteelMember, section: &SteelSection, material: &SteelMaterial, frame: &Frame) -> Option<Eigen> {
    let (ncr, curve) = mech::member_modes::buckling(&props(member, section, material), ends(member)).ok()?;
    Some(Eigen { factor: ncr, samples: mapped(frame, curve, 1.0) })
}

thread_local! {
    static INLINE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 🧱️ Runs `build` as a complete, deterministic projection: every lateral-torsional mode inside is solved afresh on the spot and never read from or written to the store, so the whole scene is the full evaluation and a live paint is measured against it honestly.
pub fn inline<R>(build: impl FnOnce() -> R) -> R {
    let outer = INLINE.with(|flag| flag.replace(true));
    let built = build();
    INLINE.with(|flag| flag.set(outer));
    built
}

fn mapped_ltb(frame: &Frame, factor: f64, shape: &[(f64, f64)]) -> Eigen {
    Eigen { factor, samples: shape.iter().map(|(at, lateral)| DisplacementSample { at: *at, delta: mul(&frame.y, *lateral) }).collect() }
}

/// 🦋️ Lateral-torsional buckling of the declared moment diagram with fork ends, the load height of the declared load application and the lateral and twist restraints every `ltbRestraintSpacing`: `factor` is `Mcr` for the peak `m_ed`, the shape the displacement of the member as the lateral deflection plus the twist at half the section height. A fresh eigen solve.
pub fn lateral_torsional(member: &SteelMember, section: &SteelSection, material: &SteelMaterial, frame: &Frame, m_ed: f64) -> Option<Eigen> {
    checks::ltb_modes::solve(member, section, material, m_ed).map(|(factor, shape)| mapped_ltb(frame, factor, &shape))
}

/// 👀️ The mode a paint draws: inside [`inline`] a fresh solve of the unit peak, otherwise the mode the evaluation session settled, `None` while it is pending. A paint never solves.
pub fn lateral_torsional_painted(member: &SteelMember, section: &SteelSection, material: &SteelMaterial, frame: &Frame) -> Option<Eigen> {
    if INLINE.with(std::cell::Cell::get) {
        let (unit_factor, shape) = checks::ltb_modes::solve(member, section, material, 1.0)?;
        return Some(mapped_ltb(frame, unit_factor, &shape));
    }
    let settled = checks::ltb_modes::settled(member, section, material)?;
    let (unit_factor, shape) = settled.as_ref().as_ref()?;
    Some(mapped_ltb(frame, *unit_factor, shape))
}

/// ⏳️ Whether the paint of the member waits for the session: the lateral-torsional mode is not settled and a paint may not solve it.
pub fn pending(member: &SteelMember, section: &SteelSection, material: &SteelMaterial) -> bool {
    !INLINE.with(std::cell::Cell::get) && checks::ltb_modes::settled(member, section, material).is_none()
}

/// 📐️ Deflection line of a simply supported member under the serviceability moment `m_sls` (parabolic: its uniform load; otherwise the end couples `M` and `ψ M`): `factor` is the display magnification that brings the largest deflection to a twentieth of the member length.
pub fn deflection(member: &SteelMember, section: &SteelSection, material: &SteelMaterial, frame: &Frame, m_sls: f64) -> Option<Eigen> {
    if is_upright(member) || m_sls <= 0.0 {
        return None;
    }
    let l = member.length;
    let loads = if member.moment_diagram == semio_s_artifact_norm_en1993_model::MomentDiagram::Parabolic {
        mech::member_modes::Loads { udl: 8.0 * m_sls / (l * l), ..Default::default() }
    } else {
        let psi = if member.moment_diagram == semio_s_artifact_norm_en1993_model::MomentDiagram::Uniform { 1.0 } else { member.end_moment_ratio_psi };
        mech::member_modes::Loads { couples: (m_sls, m_sls * psi), ..Default::default() }
    };
    let curve = mech::member_modes::deflection(&props(member, section, material), mech::member_modes::Ends::Pinned, &loads).ok()?;
    let top = curve.iter().flat_map(|(_, u)| u.iter()).fold(0.0_f64, |m, v| m.max(v.abs()));
    (top > 0.0).then(|| Eigen { factor: (DEFLECTION_TARGET * l / top).max(1.0), samples: mapped(frame, curve, 1.0) })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod unit;
