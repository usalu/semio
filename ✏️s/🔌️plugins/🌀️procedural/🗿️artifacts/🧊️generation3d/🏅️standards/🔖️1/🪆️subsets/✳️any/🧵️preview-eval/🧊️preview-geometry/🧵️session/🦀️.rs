//! 🧵️ Session-owned preview geometry retention and tessellation.

use super::*;

/// 🧵️ Borrows the canonical mesh completed by the retained preview chain.
pub fn session_preview_mesh<'a>(handle: &str, session: &'a FlowEvalSession) -> Option<&'a MeshData> {
    session.preview_mesh(handle).filter(|mesh| mesh_has_preview_geometry(mesh))
}

/// 🧭️ Resolves resident geometry by its source handle and its evaluated channel.
pub struct PreviewMeshLookup<'a> {
    session: &'a FlowEvalSession,
    source: PreviewEvaluationSource,
    converged: [std::cell::OnceCell<Option<semio_framework_pack_json::Value>>; 2],
}

impl<'a> PreviewMeshLookup<'a> {
    pub fn new(session: &'a FlowEvalSession) -> Self {
        Self::for_source(session, PreviewEvaluationSource::WithFallback)
    }

    pub(super) fn for_source(session: &'a FlowEvalSession, source: PreviewEvaluationSource) -> Self {
        Self { session, source, converged: Default::default() }
    }

    pub fn resolve<'item>(&self, widget: &str, item: &'item PreviewChannelItem<'_>) -> Option<(std::borrow::Cow<'item, str>, &'a MeshData)> {
        if item.handle.is_empty() { return None; }
        if let Some(mesh) = session_preview_mesh(&item.handle, self.session) {
            return Some((std::borrow::Cow::Borrowed(&item.handle), mesh));
        }
        if self.source == PreviewEvaluationSource::Current || self.session.preview_diagnostics(&item.handle).is_some() { return None; }
        let history = [self.session.converged_eval_json(), self.session.previous_converged_eval_json()];
        for (slot, text) in self.converged.iter().zip(history) {
            let Some(eval) = slot.get_or_init(|| {
                semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
            }).as_ref() else { continue };
            if let Some(handle) = preview_history_handle(eval, widget, item) {
                if let Some(mesh) = session_preview_mesh(handle, self.session) {
                    return Some((std::borrow::Cow::Owned(handle.to_owned()), mesh));
                }
            }
        }
        None
    }
}

fn visit_retained_preview_items<'a>(
    eval: &'a semio_framework_pack_json::Value,
    host: &semio_framework_artifact_flow_flow::FlowHostSnapshot,
    mut visit: impl FnMut(&str, PreviewChannelItem<'a>),
) {
    let widgets = preview_widget_ids(host);
    let visible: HashSet<_> = widgets.iter().map(String::as_str).collect();
    for id in &widgets {
        for item in preview_viewport_items_for_widget(eval, id) {
            visit(id, item);
        }
    }
    for (id, channel) in semio_s_artifact_procedural_3d_mesh_bridge::retained_geometry_channels(host) {
        if visible.contains(id.as_str()) { continue; }
        for item in preview_channel_items_for_widget(eval, &id).into_iter().filter(|item| channel.as_ref().is_none_or(|channel| *channel == item.channel)) {
            visit(&id, item);
        }
    }
}

/// 🖌️ What the preview would paint from `eval` given the session's current mesh packs — changes when
/// `flowTessellateResolve` lands even though the evaluation text did not move one byte.
fn preview_mesh_residency_digest(session: &FlowEvalSession, host_snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot, eval: &semio_framework_pack_json::Value, source: PreviewEvaluationSource) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    session.preview_mesh_epoch().hash(&mut hasher);
    let lookup = PreviewMeshLookup::for_source(session, source);
    visit_retained_preview_items(eval, host_snapshot, |id, item| {
        if !item.handle.is_empty() {
            lookup.resolve(id, &item).map(|(handle, _)| handle).hash(&mut hasher);
        }
    });
    hasher.finish()
}

/// 📤️ Whether the addressed preview window owes a fresh publication. The painted evaluation text is
/// the primary signal; mesh residency is the second — tessellation can finish without moving eval
/// json, and a signature that looked only at bytes pinned the first (empty or stale) table forever
/// (`📓️slider-mesh-supersession-fallback-2026-09-15.md`, viewer `preview_mesh_signature`).
pub fn preview_eval_publication_for(session: &mut FlowEvalSession, host_snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot, retained_eval: Option<&str>, source: PreviewEvaluationSource) -> FlowEvalPublication {
    let painted = source.text(session);
    let digest = if painted.is_empty() {
        0
    } else {
        semio_framework_pack_json::parse(painted, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|eval| preview_mesh_residency_digest(session, host_snapshot, &eval, source)).unwrap_or(0)
    };
    let evaluated = (!painted.is_empty()).then_some(painted);
    let publication = match source {
        PreviewEvaluationSource::WithFallback => session.eval_publication_for(retained_eval),
        PreviewEvaluationSource::Current if evaluated == retained_eval => FlowEvalPublication::Retained,
        PreviewEvaluationSource::Current => FlowEvalPublication::Changed(evaluated.map(str::to_owned)),
    };
    if matches!(publication, FlowEvalPublication::Retained) {
        if session.published_preview_mesh_digest() == digest {
            return FlowEvalPublication::Retained;
        }
        let snapshot = evaluated.map(str::to_owned);
        session.note_published_preview_mesh_digest(digest);
        return FlowEvalPublication::Changed(snapshot);
    }
    session.note_published_preview_mesh_digest(digest);
    publication
}

/// 🧹 Every brep handle whose tessellation pack must stay live across a handle supersession.
pub fn preview_mesh_retention_handles(eval: &semio_framework_pack_json::Value, host_snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot, session: &FlowEvalSession) -> HashSet<String> {
    let lookup = PreviewMeshLookup::new(session);
    let mut live: HashSet<String> = session.in_flight_preview_handles().map(str::to_owned).collect();
    for widget in &host_snapshot.widgets {
        let id = semio_s_artifact_procedural_3d_model::widget_id(widget);
        for item in preview_viewport_items_for_widget(eval, id) {
            if item.handle.is_empty() { continue; }
            if let Some((source, _)) = lookup.resolve(id, &item) {
                if source != item.handle.as_str() { live.insert(source.into_owned()); }
            }
            live.insert(item.handle);
        }
    }
    live
}

/// 🤲️ Geometry handles on preview widgets that still need an extension tessellate. Takes the ALREADY
/// PARSED evaluation: its caller parses the same document one line earlier to collect the live
/// handle set, and re-parsing a whole eval session per tick is the cost this path exists to avoid.
pub fn pending_preview_tessellate_handles(eval: &semio_framework_pack_json::Value, host_snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot, session: &FlowEvalSession, tolerance: f64) -> Vec<String> {
    let mut handles = Vec::new();
    visit_retained_preview_items(eval, host_snapshot, |_, item| {
        let handle = item.handle;
        if !handle.is_empty()
            && session.preview_diagnostics(&handle).is_none()
            && session.preview_mesh_for_tolerance(&handle, tolerance).is_none()
            && !session.preview_tessellate_failed(semio_os_flow::preview_tessellate_node_hash(&handle,tolerance.to_bits()))
        {
            handles.push(handle);
        }
    });
    handles
}

/// 📨 Extension invocations that tessellate preview handles inside the owning brep extension kernel.
///
/// 🔗️ Every converged tick retains the live mesh roster first, because the baseline the tick captured keeps its geometry membership pending until that retention finishes and the next capture is refused while it is; `issue` is false when the tick already owes extension answers, so only the retention runs and no handle is marked pending without being requested.
/// Each one names `flowTessellateResolve` as its response action, so the SDK's request registry
/// mints the `req`, parks the continuation and dispatches the mesh JSON straight back into the
/// addressed surface — a hand-minted `RequestId` owns no registry slot, so every tessellation result
/// would be discarded and the 3d preview could never paint.
pub fn preview_tessellate_invocations(window_id: &str, window_kind_id: &str, session: &mut FlowEvalSession, host_snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot, tolerance: f64, source: PreviewEvaluationSource, issue: bool, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Vec<ExtensionInvocation>, semio_framework_value::ValueError> {
    session.note_preview_tessellate_tolerance(tolerance);
    let tolerance_bits = tolerance.to_bits();
    let (live, pending) = {
        let eval_json = source.text(session);
        if eval_json.is_empty() && session.baseline_capture_terminal_is_empty() {
            return Ok(Vec::new());
        }
        let eval = semio_framework_pack_json::parse(eval_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|_| semio_framework_pack_json::Value::Object(semio_framework_pack_json::Object::new()));
        let live = preview_mesh_retention_handles(&eval, host_snapshot, session);
        (live, pending_preview_tessellate_handles(&eval, host_snapshot, session, tolerance))
    };
    retain_preview_meshes(session, live, effect)?;
    let Some(geometry_extension_address) = geometry_extension_address().ok().filter(|_| issue) else {
        return Ok(Vec::new());
    };
    let mut invocations = Vec::new();
    for handle in pending {
        let node_hash = semio_os_flow::preview_tessellate_node_hash(&handle, tolerance_bits);
        if session.note_pending_tessellate(node_hash, handle.clone(), tolerance) {
            let mut request_object = semio_framework_pack_json::Object::new();
            request_object.insert("handle", semio_framework_pack_json::Value::String(handle));
            request_object.insert("tolerance", semio_framework_pack_json::Value::from(tolerance));
            request_object.insert("nodeHash", semio_framework_pack_json::Value::from(node_hash));
            request_object.insert("windowId", semio_framework_pack_json::Value::String(window_id.to_string()));
            request_object.insert("windowKindId", semio_framework_pack_json::Value::String(window_kind_id.to_string()));
            let request_json = semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::Object(request_object));
            invocations.push(ExtensionInvocation::new(geometry_extension_address.clone(), "tessellate", request_json, "flowTessellateResolve"));
        }
    }
    Ok(invocations)
}

/// 💚️ Retains exactly the live roster of preview meshes, one step per loop inside the caller's original effect, and refuses a retention that stops making progress.
pub fn retain_preview_meshes(session: &mut FlowEvalSession, live: HashSet<String>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(), semio_framework_value::ValueError> {
    session.begin_retain_preview_meshes(live.into_iter().collect()).map_err(|(error, _)| error)?;
    while !session.preview_retention_terminal_is_empty() {
        session.retain_preview_meshes_step(effect)?;
        if session.preview_retention_step_progress() == Default::default() && !session.preview_retention_terminal_is_empty() {
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "preview mesh retention was granted too little to advance"));
        }
    }
    Ok(())
}
//#endregion 🧊️Geometry
