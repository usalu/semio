//! 🌀️ The lateral-torsional mode of one member from the shared mechanics kernel, as evaluation output: the unit of the session solves it off the paint thread into a bounded store, the scene reads the settled mode and never solves on a paint.

use semio_s_artifact_norm_en1993_model::{LoadApplication, MomentDiagram, SteelMaterial, SteelMember, SteelSection};
use semio_s_plugin_norm_mechanics as mech;
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

const LTB_STRIDE: usize = 4;
const STORE_LIMIT: usize = 4096;

/// 🧷️ The most lateral restraints between the ends of a member whose mode is solved: the kernel solves dense matrices that grow with the square of the restraints, and no drawing shows more half waves.
pub const RESTRAINTS_SOLVED: usize = 64;

/// 🌀️ Critical moment per unit of peak moment and the lateral displacement (with the twist at half the section height) at the fraction `at` of the member length.
pub type LtbMode = (f64, Vec<(f64, f64)>);

thread_local! {
    static SOLVES: Cell<usize> = const { Cell::new(0) };
}

static STORE: LazyLock<Mutex<HashMap<ModeKey, Arc<Option<LtbMode>>>>> = LazyLock::new(Default::default);

/// 🔑️ Everything the solve reads but the peak moment, by bit pattern: the moment diagram scales linearly with the peak, so the mode of the unit peak scaled by `m_ed` is the mode of any peak, and every change of shape (diagram, end-moment ratio, load height, length, restraints, section, material) is another key.
#[derive(PartialEq, Eq, Hash, Clone)]
pub struct ModeKey {
    diagram: std::mem::Discriminant<MomentDiagram>,
    application: std::mem::Discriminant<LoadApplication>,
    values: [u64; 11],
}

impl ModeKey {
    pub fn of(member: &SteelMember, section: &SteelSection, material: &SteelMaterial) -> Self {
        let values = [member.length, member.ltb_restraint_spacing, member.end_moment_ratio_psi, section.h, section.iy, section.iz, section.iw, section.it, section.area, material.e_modulus, material.g_modulus].map(f64::to_bits);
        Self { diagram: std::mem::discriminant(&member.moment_diagram), application: std::mem::discriminant(&member.load_application), values }
    }
}

/// 🔢️ How many eigen solves the calling thread ran so far: the hook of the laws that a paint solves nothing, whatever other threads solve meanwhile.
pub fn solves() -> usize {
    SOLVES.get()
}

fn moments(member: &SteelMember, m_ed: f64) -> (Vec<(f64, f64)>, Vec<(f64, f64)>) {
    let l = member.length;
    match member.moment_diagram {
        MomentDiagram::Uniform => (mech::ltb::uniform_moment(m_ed, l), Vec::new()),
        MomentDiagram::Parabolic => ((0..=8).map(|i| i as f64 / 8.0).map(|s| (s * l, m_ed * 4.0 * s * (1.0 - s))).collect(), vec![(0.0, 8.0 * m_ed / (l * l)), (l, 8.0 * m_ed / (l * l))]),
        _ => {
            let psi = member.end_moment_ratio_psi;
            let top = psi.abs().max(1.0);
            (mech::ltb::end_moments(m_ed / top, m_ed * psi / top, l), Vec::new())
        }
    }
}

/// 🧷️ The lateral restraints between the ends of `member` at its entered spacing.
pub fn restraint_count(member: &SteelMember) -> usize {
    let (spacing, inner) = (member.ltb_restraint_spacing, member.length - 1e-6);
    if spacing <= 1e-6 || spacing >= inner { 0 } else { ((inner / spacing).ceil() as usize).saturating_sub(1) }
}

/// 🦋️ A fresh solve of the lateral-torsional mode for the peak moment `m_ed` (fork ends, the declared diagram, load height and restraints every `ltbRestraintSpacing`), `None` beyond [`RESTRAINTS_SOLVED`]: never reads or writes the store.
pub fn solve(member: &SteelMember, section: &SteelSection, material: &SteelMaterial, m_ed: f64) -> Option<LtbMode> {
    let restraints = restraint_count(member);
    if restraints > RESTRAINTS_SOLVED {
        return None;
    }
    SOLVES.set(SOLVES.get() + 1);
    let l = member.length;
    let (moment, line_load) = moments(member, m_ed);
    let height = match member.load_application {
        LoadApplication::TopFlange => section.h / 2.0,
        LoadApplication::BottomFlange => -section.h / 2.0,
        _ => 0.0,
    };
    let restraints = (1..=restraints).map(|k| mech::LtbRestraint { x: k as f64 * member.ltb_restraint_spacing, lateral: true, twist: true }).collect();
    let ltb = mech::LtbMember {
        length: l,
        e: material.e_modulus,
        g: material.g_modulus,
        iz: section.iz,
        iw: section.iw,
        j: section.it,
        polar_radius_sq: (section.iy + section.iz) / section.area,
        end_i: mech::ltb::fork_end(),
        end_j: mech::ltb::fork_end(),
        restraints,
        moment,
        line_load,
        load_height: height,
        elements: 32,
        ..Default::default()
    };
    let result = mech::ltb::ltb_analyze(&ltb, &mech::Control::none()).ok()?;
    let last = result.shape.len().saturating_sub(1);
    let shape = result.shape.iter().enumerate().filter(|(i, _)| i % LTB_STRIDE == 0 || *i == last).map(|(_, p)| (p.x / l, p.lateral + p.twist * section.h / 2.0)).collect();
    Some((result.mcr, shape))
}

/// 🧵️ Settles the mode of the member into the store (the unit of the evaluation session): solves the unit peak once per shape key.
pub fn settle(member: &SteelMember, section: &SteelSection, material: &SteelMaterial) {
    let key = ModeKey::of(member, section, material);
    if STORE.lock().is_ok_and(|store| store.contains_key(&key)) {
        return;
    }
    let solved = Arc::new(solve(member, section, material, 1.0));
    if let Ok(mut store) = STORE.lock() {
        if store.len() >= STORE_LIMIT {
            store.clear();
        }
        store.insert(key, solved);
    }
}

/// 👀️ The settled mode of the unit peak: `None` while the session has not settled this shape, `Some(None)` for a shape the kernel cannot solve.
pub fn settled(member: &SteelMember, section: &SteelSection, material: &SteelMaterial) -> Option<Arc<Option<LtbMode>>> {
    STORE.lock().ok()?.get(&ModeKey::of(member, section, material)).cloned()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod unit;
