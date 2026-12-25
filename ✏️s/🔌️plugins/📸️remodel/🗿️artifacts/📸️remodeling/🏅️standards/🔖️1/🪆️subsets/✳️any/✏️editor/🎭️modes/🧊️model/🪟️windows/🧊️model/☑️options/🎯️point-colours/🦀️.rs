//! 🎯️ Remodeling play app — the Model window's point colouring: sparse points as photographed, by reprojection error or
//! by the number of pictures that see them, with the legend in words. The colouring and the legend are the ones the
//! viewer shows.

use crate::editor::remodeling::transient::RemodelingTransient;
use semio_plugin::{BuiltNode, Locale, UiAssemblyResult};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::REMODELING_PLAY_APP_ID;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::inspection::{point_colours, point_quality, InspectionChoice, InspectionControls};
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{remodeling_recolour_sparse, RemodelingViewData};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

/// 🗳️ The editor's inspection choice as the shared views read it.
pub fn choice(cursor: &RemodelingTransient) -> InspectionChoice {
    InspectionChoice { point_colours: cursor.point_colours.clone(), picture: cursor.frame_picture.clone(), view: 0, pair: cursor.match_pair, match_number: cursor.match_number }
}

/// 🖌️ Redraws the sparse layer in the chosen colouring, thinned to `points_max`.
pub fn recolour(view: &mut RemodelingViewData, scene: &RemodelingSnapshot, cursor: &RemodelingTransient, points_max: usize) {
    let Some(by_views) = choice(cursor).by_views() else { return };
    let Some(quality) = point_quality(scene) else { return };
    remodeling_recolour_sparse(view, scene, &point_colours(&quality, by_views), points_max);
}

/// 🗝️ The choice and its legend, for a document with sparse points: once their quality is stored, while no mesh exists
/// yet, or once a colouring was chosen.
pub fn notes(scene: &RemodelingSnapshot, cursor: &RemodelingTransient, locale: Locale, meshless: bool) -> UiAssemblyResult<Vec<BuiltNode>> {
    let chosen = choice(cursor);
    if scene.results.sparse.is_none() || (chosen.by_views().is_none() && !meshless && point_quality(scene).is_none()) {
        return Ok(Vec::new());
    }
    InspectionControls { controller: REMODELING_PLAY_APP_ID, prefix: "remodeling-model", locale }.point_legend(scene, &chosen)
}
