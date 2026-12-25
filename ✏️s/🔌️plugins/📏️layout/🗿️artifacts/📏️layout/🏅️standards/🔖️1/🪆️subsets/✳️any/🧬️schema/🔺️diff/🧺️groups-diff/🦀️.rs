//! 🧺️ The diff of one group change: the page patch carries the whole normalised list, so the central inverse restores it. See [`super`].

use super::*;
use semio_s_artifact_layout_layout_model::groups::GroupChange;

/// 🔺️ The diff of `change` on the page `page_id`, with `target` naming what a refusal is about.
pub fn layout_groups_diff(base: &LayoutSnapshot, page_id: &str, target: &str, change: GroupChange<'_>) -> protocol::MutationOutcome<LayoutDiff> {
    let Some(page) = base.pages.iter().find(|page| page.id == page_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Page \"{page_id}\" does not exist."), [page_id.to_string()]);
    };
    if let Some((code, message)) = change.refusal(&page.groups, &page.frames) {
        return if code == "mutation.invariant" { protocol::MutationOutcome::fatal(code, message, [target.to_string()]) } else { protocol::MutationOutcome::error(code, message, [target.to_string()]) };
    }
    if change.unchanged(&page.groups) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The groups already read that way.");
    }
    protocol::MutationOutcome::new(LayoutDiff {
        pages: Some(LayoutPagesDelta { modified: vec![LayoutPagesModification { id: page_id.to_string(), patch: PagePatch { groups: Some(change.built(&page.groups, &page.frames)), ..Default::default() } }], ..Default::default() }),
        ..Default::default()
    })
}
