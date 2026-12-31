//! ⚓️ `shell-dock` component structs: `ShellDockState` (RENDERER-WP4 step T1).
//!
//! Fields are cut from the former `ShellState` in declaration order and keep their names.

use super::*;

/// 🪪️ Commits only unique IDs created by this app's actual dock reconciliation.
pub fn reconcile_agent_window_owners(owners: &mut BTreeMap<String, (String, u32, String)>, before: &[String], committed: &[String], owner: &(String, u32, String), rebuilt: bool) {
    if rebuilt { owners.clear(); }
    owners.retain(|id, _| committed.iter().filter(|current| *current == id).count() == 1);
    for id in committed {
        if (rebuilt || !before.contains(id)) && committed.iter().filter(|current| *current == id).count() == 1 {
            owners.insert(id.clone(), owner.clone());
        }
    }
}

#[cfg(test)]
mod agent_window_commit_tests {
    use super::*;

    #[test]
    fn commits_only_actual_unique_window_creations() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        let owner = ("plugin".to_string(), 3, "app".to_string());
        for case in fixture["cases"].as_array().unwrap() {
            let list = |key: &str| case[key].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect::<Vec<_>>();
            let mut owners = list("existing").into_iter().map(|id| (id, owner.clone())).collect();
            reconcile_agent_window_owners(&mut owners, &list("before"), &list("committed"), &owner, case["rebuilt"].as_bool().unwrap());
            assert_eq!(owners.keys().cloned().collect::<Vec<_>>(), list("expected"), "{}", case["id"]);
        }
    }
}

/// 🎚️ Last focused program and selection projected by the Tool dock.
pub struct ToolDockFocus {
    pub plugin: String,
    pub app: String,
    pub instance: u32,
    pub mode: String,
    pub tool: Option<String>,
}

/// 🪟️ A hosted app owns its own committed tree and a candidate awaiting its new body.
pub struct HostedDockWorkspace {
    pub owner: (String, u32, String),
    pub base_window_id: String,
    pub dock: DockState,
    pub pending: Option<DockState>,
    pub pending_mode: Option<String>,
    pub authored_ids: std::collections::BTreeMap<String, String>,
    pub pending_authored_ids: Option<std::collections::BTreeMap<String, String>>,
    pub revision: u64,
}

impl HostedDockWorkspace {
    pub fn new(owner: (String, u32, String), window: &str, kind: &str) -> Self {
        let root = semio_ui_layout::layout::WindowLayoutNode::Window { window_kind_id: kind.into(), title: None, instance_id: Some(window.into()), template_id: None, corner: None };
        let mut dock = DockState::default();
        dock.apply_layout_diff(&semio_ui_layout::layout::WindowLayout { root });
        dock.sync_active_window(window);
        Self { owner, base_window_id: window.into(), dock, pending: None, pending_mode: None, authored_ids: [(kind.into(), window.into())].into(), pending_authored_ids: None, revision: 0 }
    }

    pub fn stage_window(&mut self, kind: &str, declared: Option<&semio_ui_layout::layout::WindowLayoutNode>, occupied: &[String]) -> Result<(String, bool), String> {
        if self.pending.is_some() || self.revision == u64::MAX { return Err("hosted window topology is unavailable".into()); }
        if let Some((id, _)) = self.dock.window_instances().into_iter().find(|(_, mounted)| mounted == kind) {
            if self.dock.active_window_id.as_deref() != Some(id.as_str()) {
                self.dock.activate_window(&id);
                self.revision += 1;
            }
            return Ok((id, false));
        }
        let id = (1..).map(|index| format!("{}::{}-{index}", self.base_window_id, kind)).find(|id| !occupied.contains(id) && self.dock.window_kind_id(id).is_none()).ok_or("hosted window ID exhausted")?;
        let window = semio_ui_layout::layout::WindowLayoutNode::Window { window_kind_id: kind.into(), title: None, instance_id: Some(id.clone()), template_id: None, corner: None };
        let root = ui_contract::window_layout_ops::open_window_to_right(self.dock.to_window_layout().root, &window, declared);
        let mut candidate = self.dock.clone();
        candidate.apply_layout_diff(&semio_ui_layout::layout::WindowLayout { root });
        candidate.sync_active_window(&id);
        let mut authored = self.authored_ids.clone();
        authored.entry(kind.into()).or_insert_with(|| id.clone());
        self.pending = Some(candidate);
        self.pending_mode = None;
        self.pending_authored_ids = Some(authored);
        Ok((id, true))
    }

    pub fn stage_mode(&mut self, mode: &str, layout: &semio_ui_layout::layout::WindowLayout, occupied: &[String]) -> Result<(), String> {
        if self.pending.is_some() || self.revision == u64::MAX { return Err("hosted window topology is unavailable".into()); }
        let mut root = layout.root.clone();
        let mut used = std::collections::BTreeSet::new();
        let mut mapping = std::collections::BTreeMap::new();
        namespace_hosted_layout(&mut root, &self.base_window_id, &self.dock.window_instances(), occupied, &self.authored_ids, &mut used, &mut mapping)?;
        let mut candidate = self.dock.clone();
        candidate.apply_layout_diff(&semio_ui_layout::layout::WindowLayout { root });
        self.pending = Some(candidate);
        self.pending_mode = Some(mode.into());
        self.pending_authored_ids = Some(mapping);
        Ok(())
    }
}

fn namespace_hosted_layout(node: &mut semio_ui_layout::layout::WindowLayoutNode, base: &str, existing: &[(String, String)], occupied: &[String], authored: &std::collections::BTreeMap<String, String>, used: &mut std::collections::BTreeSet<String>, mapping: &mut std::collections::BTreeMap<String, String>) -> Result<(), String> {
    use semio_ui_layout::layout::WindowLayoutNode;
    match node {
        WindowLayoutNode::Window { window_kind_id, instance_id, .. } => {
            let original = instance_id.clone().unwrap_or_else(|| window_kind_id.clone());
            if mapping.contains_key(&original) { return Err("hosted layout has duplicate window IDs".into()); }
            let id = authored.get(&original).filter(|id| !used.contains(*id) && existing.iter().any(|(current, kind)| current == *id && kind == window_kind_id)).cloned().or_else(|| existing.iter().find(|(id, kind)| kind == window_kind_id && !used.contains(id)).map(|(id, _)| id.clone())).unwrap_or_else(|| {
                (1..).map(|index| format!("{base}::{window_kind_id}-{index}")).find(|id| !occupied.contains(id) && !used.contains(id)).expect("finite window IDs leave a free ordinal")
            });
            used.insert(id.clone());
            mapping.insert(original, id.clone());
            *instance_id = Some(id);
        }
        WindowLayoutNode::Stack { children, active_window_id, .. } => {
            for child in children { namespace_hosted_layout(child, base, existing, occupied, authored, used, mapping)?; }
            if let Some(active) = active_window_id.as_mut() { *active = mapping.get(active).cloned().ok_or("hosted layout active window is absent")?; }
        }
        WindowLayoutNode::Split { children, .. } => {
            for child in children { namespace_hosted_layout(child, base, existing, occupied, authored, used, mapping)?; }
        }
    }
    Ok(())
}

/// 🎟️ The exact hosted owner and mounts captured for one dock gesture.
#[derive(Clone)]
pub struct HostedDockGesture {
    pub owner: (String, u32, String),
    pub revision: u64,
    pub mounts: Vec<(String, String)>,
    pub original: DockState,
}

/// ⚓️ `ShellDockState`: the dock model, anchors, drags, splits, layouts and window content geometry.
pub struct ShellDockState {
    /// 🧭️ Every anchor's own open/size/active-path chrome, slotted by `PanelAnchor::index` — the
    /// wgpu twin of React's `panels[anchor]` reducer state.
    pub panel_anchors: [PanelAnchorState; 8],
    /// 🧭️ The live per-anchor tab trees, `apply_dock_skeleton(default_dock, dock_override)`.
    pub dock_tabs: ShellDock,
    /// 🗄️ The persisted arrangement override, `None` while the dock equals its computed default.
    pub dock_override: Option<DockSkeleton>,
    /// 🧠️ Per branch tab, the child last open under it — React's `panelPathMemory`.
    pub panel_path_memory: HashMap<String, String>,
    /// 🪟️ The params each agent-opened extra window was given.
    pub extra_window_params: HashMap<String, serde_json::Value>,
    /// 🌳️ Branch ids folded shut in an anchor's tab bar, keyed `{anchor}/{branchId}`.
    pub dock_collapsed_branches: HashMap<String, bool>,
    /// 🎯️ The tab id a pointer is dragging between anchors, plus the anchor it started in.
    pub dock_tab_drag: Option<(String, PanelAnchor)>,
    /// 🗄️ The app id whose persisted dock layer is currently loaded — the change detector that reloads
    /// the override on an app switch without clobbering a reveal on every other chrome sync.
    pub dock_loaded_app_id: Option<String>,
    pub tool_dock_focus: Option<ToolDockFocus>,
    pub panel_resize_origin_width: f32,
    pub dock: DockState,
    pub hosted_workspace: Option<HostedDockWorkspace>,
    pub hosted_gesture: Option<HostedDockGesture>,
    pub split_resize_path: Option<Vec<usize>>,
    pub split_resize_index: usize,
    pub split_resize_axis_total: f32,
    pub dock_drag: Option<DockDragState>,
    pub pending_dock_drag: Option<(DockDragPayload, (f32, f32))>,
    /// 🖼️ The render-only dock tree this frame paints, hit-tests and solves drop zones against —
    /// `DockState::render_view` of the committed [`Self::dock`]: the mobile flat stack below React's
    /// breakpoint, the docked-out tree while a drag floats, and the committed tree otherwise. Written
    /// once per frame by `plan_dock_windows`, so the plan, the chrome and the pointer never disagree.
    pub dock_view: DockState,
    /// 🪪️ App instance whose layout was last reconciled into `dock`; commands are refused while a
    /// successor session is mounted but its dock has not crossed `sync_dock` yet.
    pub dock_instance_owner: Option<(String, u32, String)>,
    /// 🪪️ Exact tab IDs committed for the owning app instance; unknown or duplicate IDs have no agent authority.
    pub agent_window_owners: std::collections::BTreeMap<String, (String, u32, String)>,
    /// 🪟️ Effective incoming layout and ordered window IDs last accepted by the dock.
    pub dock_input_identity: Option<DockInputIdentity>,
    /// 🪟️ Host-owned tree windows of every body this shell paints — what crosses as `ViewModel.tree_windows`.
    pub tree_windows: TreeWindowScheduler,
    /// 🧠️ Per body, what the observer learned from the guest's answers (`TreeWindowServedMemoryV1`).
    pub tree_window_served: HashMap<String, Vec<(String, semio_ui_wgpu_light::tree_window::TreeWindowServedMemory)>>,
    pub dock_canvas_bounds: Rect,
    /// 📐️ Separator metric captured with this frame's dock plan so later pointer resize math uses
    /// the same themed physical geometry that paint, drop targets and body publication used.
    pub dock_axis_separator: f32,
    pub dock_drop_tab_bars: Vec<(Vec<usize>, WindowStackCorner, Rect, Vec<f32>)>,
    pub dock_drop_bodies: Vec<(Vec<usize>, Rect, String)>,
    /// 🪟️ The windows this frame's chrome walk paints, in dock order, each with the content rect the
    /// dock solved for it. Written once per frame by `render_main_window_step`'s plan phase and read
    /// by its body loop — the wgpu twin of React's `shellLayout` pane walk. Before this existed the
    /// walk painted `active_window_id` alone over the whole body, so an app whose authored mode
    /// layout places two windows (generation3d's edit mode = Flow + Preview, `[68, 32]`) only ever
    /// laid out one of them and the other's engine surface was never created
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    pub dock_window_plan: Vec<(String, Rect)>,
    /// 🐛️ Last `[TRACE] ` dock-plan line, so the trace prints on CHANGE rather than once per frame.
    pub dock_plan_trace: Option<String>,
    pub layout_override: Option<semio_ui_declaration::layout::WindowLayout>,
    /// 📱️ The plugin hooks of the shell: device tracker, input modality, selection and the bottom sheet of the plugin's current layout choice.
    pub shell_hooks: semio_framework::ShellHookDriver,
    pub split_resize_origin: Vec<f32>,
    pub split_resize_secondary_path: Option<Vec<usize>>,
    pub split_resize_secondary_index: usize,
    pub split_resize_secondary_axis_total: f32,
    pub split_resize_secondary_origin: Vec<f32>,
    /// 🖥️ The `framework.display.layout` leaf's save-name box — React's `layoutSaveLabel`
    /// (`📌️ChromePanels/🟦️.tsx`'s `DisplayHostApi`). Session-local, exactly as React's `useState` is.
    pub layout_save_label: String,
    /// 🖥️ Layouts the user saved through `framework.display.save` — React's `displayUserLayouts`, the
    /// `origin: "user"` half of the roster, projected from the `os.config.ui-preferences` log and written back as
    /// `setNamedLayout` events ([`ShellState::load_persisted_named_layouts`]/[`ShellState::persist_named_layouts`]).
    /// The app's own `named_layouts` supply the `origin: "builtin"` half.
    pub user_layouts: Vec<semio_ui_declaration::layout::NamedLayout>,
    /// 📱️ The single mobile panel's own chrome — React's `mobilePanelVisible`/`mobilePanelPath`,
    /// the flattened counterpart of the eight `PanelAnchorState`s.
    pub mobile_panel_visible: bool,
    pub mobile_panel_path: Vec<String>,
    pub mobile_panel_page: Option<(usize, usize)>,
    pub mobile_panel_folded: Option<String>,
    /// 🖱️ Last-rendered full window content bounds per window id — used to apply the active utility's
    /// cursor while the pointer is inside that window's frame (Architecture Decision 8, P5).
    pub window_content_rects: HashMap<String, Rect>,
    /// 🪟️ Last-rendered dock-stack frame per active window id (the content rectangle with its glass chips inside).
    pub window_frames: HashMap<String, WindowFrame>,
}

impl ShellDockState {

    /// 🪟️ Whether the presented dock belongs to the currently mounted hosted owner.
    pub fn hosted_view_visible(&self, docs: &DocumentState) -> bool {
        self.hosted_workspace.as_ref().zip(docs.spawned_session.as_ref()).is_some_and(|(workspace, session)| {
            workspace.owner == (session.plugin_id.clone(), session.instance_id, session.app.id.clone())
                && workspace.dock.window_instances().iter().any(|(id, _)| self.dock_view.window_kind_id(id).is_some())
        })
    }

    /// 🎯️ The captured gesture tree; a missing hosted owner never falls through to primary.
    pub fn gesture_dock(&self) -> Option<&DockState> {
        match self.hosted_gesture.as_ref() {
            Some(gesture) => self.hosted_workspace.as_ref().filter(|workspace| workspace.owner == gesture.owner && workspace.revision == gesture.revision).map(|workspace| &workspace.dock),
            None => Some(&self.dock),
        }
    }

    /// 🎯️ The mutable captured gesture tree.
    pub fn gesture_dock_mut(&mut self) -> Option<&mut DockState> {
        match self.hosted_gesture.as_ref() {
            Some(gesture) => self.hosted_workspace.as_mut().filter(|workspace| workspace.owner == gesture.owner && workspace.revision == gesture.revision).map(|workspace| &mut workspace.dock),
            None => Some(&mut self.dock),
        }
    }

    /// ↩️ Restores an uncommitted hosted gesture without touching a successor workspace.
    pub fn cancel_hosted_gesture(&mut self) {
        if let Some(gesture) = self.hosted_gesture.take() {
            if let Some(workspace) = self.hosted_workspace.as_mut().filter(|workspace| workspace.owner == gesture.owner && workspace.revision == gesture.revision) { workspace.dock = gesture.original; }
        }
    }

    /// ↔️ Applies resize only while the captured hosted mounts still own the gesture.
    pub fn apply_captured_split_drag(&mut self, docs: &DocumentState, windows: &WindowState, path: &Vec<usize>, index: usize, delta: f32, total: f32, origin: &[f32]) -> bool {
        if let Some(gesture) = self.hosted_gesture.as_ref() {
            if !self.hosted_gesture_current(gesture, docs, windows) {
                let gesture = gesture.clone();
                if let Some(workspace) = self.hosted_workspace.as_mut().filter(|workspace| workspace.owner == gesture.owner && workspace.revision == gesture.revision) { workspace.dock = gesture.original; }
                return false;
            }
        }
        let Some(dock) = self.gesture_dock_mut() else { return false };
        dock.apply_split_drag_with_origin(path, index, delta, total, origin);
        true
    }

    /// 🧭️ Commits a hosted reorder only while its captured owner and every mount remain live.
    pub fn commit_hosted_drop(&mut self, gesture: &HostedDockGesture, docs: &DocumentState, windows: &WindowState, payload: &DockDragPayload, zone: &DockDropZone) -> bool {
        if payload.kind == DockDragKind::NewWindow || !self.hosted_gesture_current(gesture, docs, windows) || !gesture.mounts.iter().any(|(id, _)| id == &payload.window_id) { return false; }
        let Some(workspace) = self.hosted_workspace.as_mut() else { return false };
        if workspace.dock.window_kind_id(&payload.window_id) != Some(payload.window_kind_id.as_str()) { return false; }
        let mut next = workspace.dock.clone();
        let mut before = next.window_instances();
        if !next.apply_drop(payload, zone) { return false; }
        let mut after = next.window_instances();
        before.sort();
        after.sort();
        if before != after || !next.activate_window(&payload.window_id) { return false; }
        workspace.dock = next;
        workspace.revision += 1;
        true
    }

    /// 🎟️ Selects the presented tree and captures its owner before pointer work begins.
    pub fn capture_presented_gesture(&mut self, docs: &DocumentState, windows: &WindowState) -> bool {
        if self.hosted_view_visible(docs) {
            self.hosted_gesture = self.capture_hosted_gesture(docs, windows);
            self.hosted_gesture.is_some()
        } else {
            self.hosted_gesture = None;
            true
        }
    }

    /// 🎟️ Captures a hosted layout only when every exact window mount and body is live.
    pub fn capture_hosted_gesture(&self, docs: &DocumentState, windows: &WindowState) -> Option<HostedDockGesture> {
        let workspace = self.hosted_workspace.as_ref()?;
        let session = docs.spawned_session.as_ref()?;
        if workspace.pending.is_some() || workspace.revision == u64::MAX || workspace.owner != (session.plugin_id.clone(), session.instance_id, session.app.id.clone()) { return None; }
        let mut mounts = Vec::new();
        for (id, kind) in workspace.dock.window_instances() {
            if self.dock.window_kind_id(&id).is_some() || !docs.window_ui.contains_key(&id) || !session.view_state.window_instances.iter().any(|window| window.id == id && window.window_kind_id == kind) { return None; }
            mounts.push((id.clone(), windows.window_control_mounts.get(&id)?.to_owned()));
        }
        if mounts.is_empty() { return None; }
        Some(HostedDockGesture { owner: workspace.owner.clone(), revision: workspace.revision, mounts, original: workspace.dock.clone() })
    }

    /// 🛡️ Rejects a gesture after its owner, topology, or any captured mount changes.
    pub fn hosted_gesture_current(&self, gesture: &HostedDockGesture, docs: &DocumentState, windows: &WindowState) -> bool {
        self.capture_hosted_gesture(docs, windows).is_some_and(|current| current.owner == gesture.owner && current.revision == gesture.revision && current.mounts == gesture.mounts)
    }
    /// 🎯️ Focuses only the unique committed dock that owns this window ID.
    pub fn sync_window_focus(&mut self, id: &str) -> bool {
        let primary = self.dock.window_kind_id(id).is_some();
        let hosted = self.hosted_workspace.as_ref().is_some_and(|workspace| workspace.dock.window_kind_id(id).is_some());
        match (primary, hosted) {
            (true, false) => self.dock.activate_window(id),
            (false, true) => self.hosted_workspace.as_mut().is_some_and(|workspace| {
                if workspace.pending.is_some() || workspace.revision == u64::MAX { return false; }
                if workspace.dock.active_window_id.as_deref() == Some(id) { return true; }
                if !workspace.dock.activate_window(id) { return false; }
                workspace.revision += 1;
                true
            }),
            _ => false,
        }
    }
}
