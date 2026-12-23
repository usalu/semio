//! 🧪️ Test-only inferred preview fixtures use the owned headless oracle explicitly.
use super::{packed_cells, Wfc3dTransient};

/// 🔬️ The preview a solve of `document` leaves behind; an unsatisfiable document is the contradiction verdict, not a fixture failure.
pub fn solved_preview(document: &crate::Wfc3dSnapshot) -> Wfc3dTransient {
    match crate::inferences::solve_with_job(document) {
        Ok(commit) => Wfc3dTransient { source_revision: Vec::new(), contradiction: false, cells: packed_cells(document.slots.iter().map(|slot| slot.id.as_str()), document.tiles.iter().map(|tile| tile.id.as_str()), |slot| commit.assignments.get(slot).map(String::as_str)) },
        Err(failure) if failure.message() == "wfc-unsatisfiable" => Wfc3dTransient { contradiction: true, ..Wfc3dTransient::default() },
        Err(failure) => panic!("test preview fixture must solve through its original caller: {failure:?}"),
    }
}
