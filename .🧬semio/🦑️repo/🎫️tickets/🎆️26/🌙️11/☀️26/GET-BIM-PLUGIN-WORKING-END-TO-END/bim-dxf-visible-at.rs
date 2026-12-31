
/// 🔎️ Tests one underlay at its stable ordered-map index for a view.
pub fn visible_at<'a>(snapshot: &'a ModelSnapshot, view_id: &str, index: usize) -> Option<(&'a str, i32)> {
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{AnnotationHost, ViewKind};
    let (id, underlay) = snapshot.underlays.get_index(index)?;
    if !underlay.visible { return None; }
    let view = snapshot.views.get(view_id)?;
    let drawn = view.detail_of.as_ref().and_then(|parent| snapshot.views.get(parent)).unwrap_or(view);
    let plan = matches!(drawn.kind, ViewKind::Plan | ViewKind::CeilingPlan);
    if !plan && !matches!(drawn.kind, ViewKind::Section | ViewKind::Elevation) { return None; }
    let shown = match &underlay.on {
        AnnotationHost::Storey { storey } => plan && drawn.storey.as_ref() == Some(storey),
        AnnotationHost::View { view: host } => host == view_id || view.detail_of.as_ref() == Some(host),
    };
    (shown && snapshot.underlay_files.contains_key(underlay.file.as_str())).then_some((id.as_str(), underlay.order))
}
