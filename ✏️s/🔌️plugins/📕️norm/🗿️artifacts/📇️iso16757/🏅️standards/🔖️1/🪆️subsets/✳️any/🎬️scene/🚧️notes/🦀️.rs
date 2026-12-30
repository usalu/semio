//! 🚧️ Notes: the sentence of the scene description that names every object not drawn completely with its cause in English and German, and the shared note of a refused scene.

use super::kit::ENTITY_KINDS;
use super::layout::{Layout, Roundness};
use super::model::part_2::bound_dimensions::{bound_differences, difference_note, geometry_users};
use super::model::Iso16757Snapshot;
use super::scene::{StructuralScene, Violation};

/// 🔢️ The places one note names; further ones are counted.
const NAMED: usize = 5;

/// 🧾️ Every place with its cause, at most [`NAMED`], as `place: cause` in English and German.
fn listed(places: &[((String, String), (String, String))]) -> (String, String) {
    let more = if places.len() > NAMED { "; …" } else { "" };
    let join = |side: fn(&(String, String)) -> &str| places.iter().take(NAMED).map(|(place, causes)| format!("{}: {}", side(place), side(causes))).collect::<Vec<_>>().join("; ") + more;
    (join(|causes| &causes.0), join(|causes| &causes.1))
}

/// 🚧️ The sentence that names what is missing from the drawing and why; empty when everything is drawn.
fn undrawn(layout: &Layout) -> (String, String) {
    let gaps = layout.undrawn();
    if gaps.is_empty() {
        return Default::default();
    }
    let (en, de) = listed(&gaps.iter().map(|gap| (gap.place.clone(), gap.cause.words())).collect::<Vec<_>>());
    (format!(" Not drawn completely ({}): {en}.", gaps.len()), format!(" Nicht vollständig gezeichnet ({}): {de}.", gaps.len()))
}

/// 🔗️ The sentences about dimensions drawn as entered although their bound property gives another length; empty without a difference.
pub(crate) fn bound(document: &Iso16757Snapshot) -> (String, String) {
    let users = geometry_users(document);
    let found: Vec<_> = document.geometry.objects.iter().flat_map(|(id, object)| bound_differences(document, id, object, users.get(id.as_str()).map_or(&[][..], Vec::as_slice))).collect();
    difference_note(&found).map_or_else(Default::default, |(en, de)| (format!(" Geometry object '{}': {en}", found[0].object), format!(" Geometrieobjekt '{}': {de}", found[0].object)))
}

/// ⚪️ The sentences of the scene description about what is drawn coarser or not at all; empty for a complete fine drawing.
pub(crate) fn limits(layout: &Layout) -> (String, String) {
    let (mut en, mut de) = undrawn(layout);
    if layout.roundness() != Roundness::FINE {
        en += " Round bodies are drawn with fewer sides, because the drawing is very large.";
        de += " Runde Körper sind mit weniger Seiten gezeichnet, weil die Zeichnung sehr groß ist.";
    }
    (en, de)
}

/// 🚫️ [`super::scene::projection::refusal::noted`] with the ISO 16757 names.
pub(crate) fn refused(scene: StructuralScene, fast: &[Violation]) -> StructuralScene {
    let kinds: Vec<_> = ENTITY_KINDS.iter().map(|kind| (kind.collection, kind.label_en, kind.label_de)).collect();
    super::scene::projection::refusal::noted(scene, fast, &kinds)
}
