//! 🚨️ Refusal: the shared note of a refused live scene with the names of the VDI 3805 collections.

use super::kit::ENTITY_KINDS;
use super::scene::{StructuralScene, Violation};

pub use super::scene::projection::refusal::{MOST_NAMED, REFUSAL_NOTE_ID};

/// 🚨️ [`super::scene::projection::refusal::noted`] with the VDI 3805 names.
pub fn noted(scene: StructuralScene, refused: &[Violation]) -> StructuralScene {
    let kinds: Vec<_> = ENTITY_KINDS.iter().map(|kind| (kind.collection, kind.label_en, kind.label_de)).collect();
    super::scene::projection::refusal::noted(scene, refused, &kinds)
}
