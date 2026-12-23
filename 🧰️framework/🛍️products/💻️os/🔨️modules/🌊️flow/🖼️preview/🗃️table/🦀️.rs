//! 🗃️ Resident geometry lookup across the current and earlier converged evaluations, and the mesh table a 3D preview publishes from it.

use crate::{apply_show_mode_mesh, inline_preview_mesh, mesh_has_preview_geometry, preview_history_handle, preview_mesh_role, PreviewBounds, PreviewChannelItem, PreviewMeshBounds, PreviewMeshIds};
use semio_framework::MeshData;
use semio_os_flow::FlowEvalSession;
use std::{cell::Cell, collections::{BTreeMap, HashMap}, sync::atomic::{AtomicU64, Ordering}};

thread_local! {
    static PREVIEW_TESSELLATIONS: Cell<u64> = const { Cell::new(0) };
}

/// 🔢️ Counts resident mesh misses while preparing preview tables.
pub fn preview_tessellation_count() -> u64 {
    PREVIEW_TESSELLATIONS.with(Cell::get)
}

/// 🧭️ Which evaluation a window can publish and use to resolve preview geometry.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PreviewEvaluationSource {
    WithFallback,
    Current,
}

impl PreviewEvaluationSource {
    /// 📄️ The evaluation text this policy paints.
    pub fn text(self, session: &FlowEvalSession) -> &str {
        match self {
            Self::WithFallback => session.painted_eval_json(),
            Self::Current => session.eval_json(),
        }
    }
}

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

    pub fn for_source(session: &'a FlowEvalSession, source: PreviewEvaluationSource) -> Self {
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

/// 📌️ The mesh and resolved source used by one directional viewport instance.
pub struct PreviewMeshPlacement {
    pub mesh_id: String,
    pub source_handle: Option<String>,
}

/// 🖼️ A completed mesh table shared by hover, selection and camera republications.
pub struct PreviewMeshTable {
    pub bounds: Option<PreviewBounds>,
    pub meshes_json: String,
    pub placements: BTreeMap<String, PreviewMeshPlacement>,
    pub hover_aliases: HashMap<String, String>,
    pub hover_revision: u64,
}

static PREVIEW_HOVER_REVISION: AtomicU64 = AtomicU64::new(1);

/// 🧩️ The handle and resident mesh one item resolved to.
pub type MeshResolution<'session> = Option<(String, &'session MeshData)>;

/// 🏗️ Publishes one mesh per distinct source and places every instance on it.
pub fn build_preview_mesh_table(items: &[(String, &PreviewChannelItem<'_>)], resolved: &[MeshResolution<'_>], show_mode: &str) -> PreviewMeshTable {
    use semio_framework_pack_json::{Object, Value};
    let mut bounds = PreviewMeshBounds::default();
    let mut meshes = Vec::new();
    let mut mesh_ids = PreviewMeshIds::default();
    let mut placements = BTreeMap::new();
    for ((instance, item), resolution) in items.iter().zip(resolved) {
        let instance = instance.clone();
        let inline = item.inline.as_ref();
        let source_handle = resolution.as_ref().map(|(handle, _)| handle.as_str());
        let mesh_id = if let Some(mesh) = mesh_ids.get(source_handle, inline) {
            mesh.clone()
        } else {
            let data = match inline {
                Some(inline) => inline_preview_mesh(inline),
                None => {
                    if resolution.is_none() { PREVIEW_TESSELLATIONS.with(|count| count.set(count.get().saturating_add(1))); }
                    resolution.as_ref().map(|(_, mesh)| (*mesh).clone())
                }
            };
            let Some(data) = data.map(|mesh| apply_show_mode_mesh(mesh, show_mode)).filter(mesh_has_preview_geometry) else { continue };
            let mesh_id = format!("eval-{instance}");
            let mut mesh = Object::new();
            mesh.insert("id", Value::String(mesh_id.clone()));
            mesh.insert("role", Value::String(preview_mesh_role(inline, &data).into()));
            bounds.include(&data);
            mesh.insert("data", Value::from(data));
            meshes.push(Value::Object(mesh));
            mesh_ids.insert(source_handle, inline, mesh_id.clone());
            if let (None, Some((_, native))) = (inline, resolution) {
                mesh_ids.track_native_hover(native, &mesh_id);
            }
            mesh_id
        };
        placements.insert(instance, PreviewMeshPlacement { mesh_id, source_handle: source_handle.map(str::to_owned) });
    }
    PreviewMeshTable {
        bounds: bounds.finish(),
        meshes_json: semio_framework_pack_json::to_string(&Value::Array(meshes)),
        placements,
        hover_aliases: mesh_ids.into_hover_aliases(),
        hover_revision: PREVIEW_HOVER_REVISION.fetch_add(1, Ordering::Relaxed),
    }
}
