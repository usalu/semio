//! 📦️ Shared preview mesh publication for an exact evaluation, session and display quality.
use super::*;
use std::{cell::RefCell, rc::Rc};

struct CachedPreviewMeshTable {
    source: String,
    policy: PreviewEvaluationSource,
    residency: Option<(u64, u64)>,
    tolerance_bits: u64,
    show_mode: String,
    widgets: Vec<String>,
    sources: Vec<Option<String>>,
    table: Rc<PreviewMeshTable>,
}

thread_local! {
    static PREVIEW_MESH_TABLE: RefCell<Option<CachedPreviewMeshTable>> = const { RefCell::new(None) };
    }

/// 🧹️ Clears the last preview table before taking a cold measurement.
pub fn reset_preview_mesh_table() {
    PREVIEW_MESH_TABLE.with(|table| table.borrow_mut().take());
}

/// 🪟️ Reuses a table while the evaluated geometry, visible widgets and resolved meshes agree.
pub fn preview_mesh_table(
    evaluation: &PreviewEvaluation<'_>,
    preview_ids: &[String],
    session: Option<&FlowEvalSession>,
    show_mode: &str,
    tolerance: f64,
) -> Option<Rc<PreviewMeshTable>> {
    let document = evaluation.geometry()?;
    let items: Vec<_> = preview_ids.iter().flat_map(|id| {
        preview_viewport_items_for_widget(document, id).into_iter().map(move |item| (id.as_str(), item))
    }).collect();
    let lookup = session.map(|session| evaluation.mesh_lookup(session));
    let resolved: Vec<MeshResolution<'_>> = items.iter().map(|(id, item)| {
        lookup.as_ref()?.resolve(id, item).map(|(handle, mesh)| (handle.into_owned(), mesh))
    }).collect();
    let source = evaluation.source();
    let residency = session.map(|session| (session.preview_mesh_cache_identity(), session.preview_mesh_epoch()));
    let tolerance_bits = tolerance.to_bits();
    Some(PREVIEW_MESH_TABLE.with(|slot| {
        let mut slot = slot.borrow_mut();
        if let Some(cached) = slot.as_ref().filter(|cached| {
            cached.residency == residency && cached.tolerance_bits == tolerance_bits
                && cached.policy == evaluation.evaluation_source
                && cached.show_mode == show_mode && cached.widgets == preview_ids && cached.source == source
                && cached.sources.iter().map(Option::as_deref).eq(resolved.iter().map(|row| row.as_ref().map(|(handle, _)| handle.as_str())))
        }) {
            return Rc::clone(&cached.table);
        }
        let instances: Vec<_> = items.iter().map(|(widget, item)| (item.address(widget).instance, item)).collect();
        let table = Rc::new(build_preview_mesh_table(&instances, &resolved, show_mode));
        *slot = Some(CachedPreviewMeshTable {
            source: source.to_owned(),
            policy: evaluation.evaluation_source,
            residency,
            tolerance_bits,
            show_mode: show_mode.to_owned(),
            widgets: preview_ids.to_vec(),
            sources: resolved.into_iter().map(|row| row.map(|(handle, _)| handle)).collect(),
            table: Rc::clone(&table),
        });
        table
    }))
}
