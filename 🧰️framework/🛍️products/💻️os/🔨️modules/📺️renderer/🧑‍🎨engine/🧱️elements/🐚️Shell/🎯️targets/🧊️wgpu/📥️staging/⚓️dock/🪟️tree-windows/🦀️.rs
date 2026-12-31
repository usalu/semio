//! ⚓️ `shell-dock` staging of `tree-windows`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;
use super::UiDirtyScope;
use std::collections::{BTreeMap, BTreeSet};
use semio_ui_wgpu_light::tree_window::{served_requests, TreeWindowRequest, TreeWindowServedMemory};

#[cfg(not(target_arch = "wasm32"))]
fn native_scene_kind_allowed(kind: semio_ui_declaration::ui::SurfaceKind, allow_authored_canvas2d: bool) -> bool {
    matches!(kind, semio_ui_declaration::ui::SurfaceKind::World3d | semio_ui_declaration::ui::SurfaceKind::Paint2d) || (kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d && allow_authored_canvas2d)
}

/// 🚚️ Advertises the native scene page receiver only for its projected mounted window body.
#[cfg(not(target_arch = "wasm32"))]
pub fn advertise_native_scene_resources(view: &mut semio_framework::ViewModel, window: &str, body: &str, kind: semio_ui_declaration::ui::SurfaceKind, allow_authored_canvas2d: bool) -> bool {
    use ui_contract::window_resource::{WindowResource, WINDOW_RESOURCE_SCENE_SUPPORT_KEY};
    if view.tree_windows.len() > semio_framework::VIEW_CONTEXT_TREE_WINDOWS { return false; }
    view.tree_windows.retain(|row| row.node_key != WINDOW_RESOURCE_SCENE_SUPPORT_KEY);
    if !native_scene_kind_allowed(kind, allow_authored_canvas2d) { return false; }
    if view.window_id.as_deref() != Some(window) || window.is_empty() || body.is_empty() { return false; }
    if view.tree_windows.len() == semio_framework::VIEW_CONTEXT_TREE_WINDOWS {
        let removable = view.tree_windows.iter().rposition(|row| row.body_key != body && WindowResource::parse_request_key(&row.node_key).is_none())
            .or_else(|| view.tree_windows.iter().rposition(|row| WindowResource::parse_request_key(&row.node_key).is_none()));
        let Some(index) = removable else { return false };
        view.tree_windows.remove(index);
    }
    let offset = if matches!(kind, semio_ui_declaration::ui::SurfaceKind::Canvas2d | semio_ui_declaration::ui::SurfaceKind::Paint2d) { ui_contract::window_resource::WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET } else { 0 };
    view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: body.to_owned(), node_key: WINDOW_RESOURCE_SCENE_SUPPORT_KEY.to_owned(), open: None, offset, rows: 0 });
    true
}

/// 🪟️ One body's host-owned tree state, keyed by window path (`TreeWindowBodyState`).
#[derive(Clone, Debug, Default)]
pub struct TreeWindowBodyState {
    pub open: BTreeMap<String, bool>,
    pub form_pages: BTreeMap<String, u32>,
    resource_pages: BTreeMap<String, BTreeMap<String, u32>>,
    pub windows: BTreeMap<String, (u32, u32)>,
    pub measured: BTreeSet<String>,
    table_viewports: BTreeMap<String, WindowTables>,
}

#[derive(Clone, Debug, Default)]
struct WindowTables {
    tables: BTreeMap<String, TableViewport>,
    served: Vec<(String, TreeWindowServedMemory)>,
    measured: BTreeMap<String, (u32, u32)>,
    viewport_rows: Option<u32>,
}

#[derive(Clone, Debug, Default)]
struct TableViewport {
    selection: Option<(String, String)>,
    columns: Option<TreeWindowRequest>,
    rows: Option<TreeWindowRequest>,
}

impl ShellDockState {
    /// 📍️ Resolves the painted pane to its current guest body before accepting scroll or selection measurements.
    fn mounted_tree_body_key(&self, surface: &str, docs: &DocumentState, plugins: &PluginState) -> Option<String> {
        let (session, kind) = self.mounted_window(docs, plugins, surface)?;
        if docs.is_primary_session(session) && self.dock_instance_owner.as_ref().is_none_or(|(plugin, instance, app)| {
            plugin != &session.plugin_id || *instance != session.instance_id || app != &session.app.id
        }) { return None; }
        tree_window_sendable_identifier(&kind.body_key).then(|| kind.body_key.clone())
    }

    /// 🪟️ Measures the painted pane or shell panel and schedules only its declared body for refresh.
    pub fn observe_tree_windows(&mut self, surface_id: &str, docs: &DocumentState, plugins: &PluginState) {
        let mounted = self.mounted_tree_body_key(surface_id, docs, plugins);
        let body = match &mounted {
            Some(body) => body.clone(),
            None if self.dock.window_kind_id(surface_id).is_some() || docs.spawned_session.as_ref().is_some_and(|session| {
                session.view_state.window_instances.iter().any(|entry| entry.id == surface_id)
            }) => return,
            None => self.tree_window_body_key(surface_id, docs),
        };
        let now = semio_framework_job::default_now_us().map_or(0, |now| now / 1_000);
        let Some((viewport_height, containers)) = semio_renderer_wgpu_ui_engine::retained_ui_engine::tree_window_measures(surface_id) else {
            if mounted.is_some() {
                self.tree_windows.retain_table_paths(&body, surface_id, []);
                self.tree_windows.report_window_viewport(&body, surface_id, &[], 0, now);
            }
            return;
        };
        let viewport = mounted.as_ref().map(|_| {
            self.tree_windows.bodies.entry(body.clone()).or_default().table_viewports.entry(surface_id.to_owned()).or_default()
        });
        let (mut requests, memory) = {
            let served = viewport.as_ref().map(|state| state.served.as_slice())
                .or_else(|| self.tree_window_served.get(&body).map(Vec::as_slice)).unwrap_or_default();
            served_requests(&containers, viewport_height, served, ui_contract::TREE_WINDOW_BODY_NODE_BUDGET)
        };
        let row_px = f64::from(semio_ui_wgpu_layout::layout::tree_window_row_extent_px(semio_ui_declaration::ui::UiTreeWindowRowExtent::Standard));
        let viewport_rows = ((viewport_height / row_px).ceil() as u32).max(1);
        if let Some(viewport) = viewport {
            viewport.served = memory;
            self.tree_windows.retain_table_paths(&body, surface_id, containers.iter().map(|container| container.key.as_str()));
            self.tree_windows.report_table_rows(&body, surface_id, &mut requests, now);
            self.tree_windows.report_window_viewport(&body, surface_id, &requests, viewport_rows, now);
        } else {
            self.tree_window_served.insert(body.clone(), memory);
            self.tree_windows.report(&body, &requests, viewport_rows, now);
        }
    }

    /// 📍 Applies a newly selected cell to the matching table in the current app instance.
    pub fn observe_table_selection(&mut self, surface_id: &str, docs: &DocumentState, plugins: &PluginState, selection: &std::collections::HashMap<String, semio_framework::DomainSelection>) {
        use ui_contract::{TableCellPick, WindowTableProjection, table_column_window_key};
        let Some(body) = self.mounted_tree_body_key(surface_id, docs, plugins) else { return };
        if let Some(window) = self.tree_windows.bodies.get_mut(&body).and_then(|state| state.table_viewports.get_mut(surface_id)) {
            for viewport in window.tables.values_mut() {
                if viewport.selection.as_ref().is_some_and(|(domain, id)| selection.get(domain).and_then(|entry| entry.ids.last()) != Some(id)) {
                    viewport.selection = None;
                }
            }
        }
        for (domain, selected) in selection {
            let Some((id, target)) = TableCellPick::active(&selected.ids, surface_id) else { continue };
            if !tree_window_sendable_identifier(target.table) { continue; }
            let previous = self.tree_windows.bodies.get(&body)
                .and_then(|state| state.table_viewports.get(surface_id))
                .and_then(|window| window.tables.get(target.table))
                .and_then(|viewport| viewport.selection.as_ref());
            if previous.is_some_and(|(owner, last)| owner == domain && last == id) { continue; }
            let path = table_column_window_key(target.table);
            let column = WindowTableProjection { window: surface_id, path: &path }.key();
            let rows = WindowTableProjection { window: surface_id, path: target.table }.key();
            if !tree_window_sendable_identifier(&column) || !tree_window_sendable_identifier(&rows) { continue; }
            let Some(reveal) = semio_renderer_wgpu_ui_engine::retained_ui_engine::reveal_table_cell(domain, target) else { continue };
            let state = self.tree_windows.bodies.entry(body.clone()).or_default();
            let window = state.table_viewports.entry(surface_id.to_owned()).or_default();
            let viewport = window.tables.entry(target.table.to_owned()).or_default();
            viewport.selection = Some((domain.clone(), id.to_owned()));
            let mut changed = reveal.scrolled;
            if let Some((offset, rows)) = reveal.columns {
                let next = TreeWindowRequest { key: column, offset, rows };
                if viewport.columns.as_ref() != Some(&next) {
                    viewport.columns = Some(next);
                    changed = true;
                }
            }
            if changed {
                self.tree_windows.pending.insert(body.clone());
                self.tree_windows.open_now = true;
            }
        }
    }

    /// 🪟️ The body a retained surface's windows belong to: the guest body it renders, else (a shell-owned panel) the surface itself.
    pub fn tree_window_body_key(&self, surface_id: &str, docs: &DocumentState) -> String {
        self.document_body_key(surface_id, docs).unwrap_or_else(|| surface_id.to_owned())
    }
}

/// 🚧️ Whether one path may cross in a view context (`treeWindowSendableIdentifierV1`): non-empty, at most 256 code points, no C0
/// control character and no DEL.
pub fn tree_window_sendable_identifier(identifier: &str) -> bool {
    !identifier.is_empty() && identifier.chars().count() <= 256 && !identifier.chars().any(|character| character.is_ascii_control())
}

impl TreeWindowScheduler {
    /// 🧹 Discard retired row projections without disturbing a table that only streams columns.
    fn retain_table_paths<'a>(&mut self, body: &str, window: &str, paths: impl IntoIterator<Item = &'a str>) {
        let Some(surface) = self.bodies.get_mut(body).and_then(|state| state.table_viewports.get_mut(window)) else { return };
        if surface.tables.is_empty() { return; }
        let live: BTreeSet<_> = paths.into_iter().collect();
        let before = surface.tables.len();
        surface.tables.retain(|path, table| live.contains(path.as_str()) || (table.rows.is_none() && (table.selection.is_some() || table.columns.is_some())));
        if before != surface.tables.len() {
            self.pending.insert(body.to_owned());
            self.open_now = true;
        }
    }

    fn report_table_rows(&mut self, body: &str, window: &str, requests: &mut Vec<TreeWindowRequest>, now_ms: u64) {
        let Some(state) = self.bodies.get_mut(body) else { return };
        let Some(surface) = state.table_viewports.get_mut(window) else { return };
        requests.retain_mut(|measured| {
            let Some(viewport) = surface.tables.get_mut(&measured.key) else { return true };
            let next = TreeWindowRequest {
                key: ui_contract::WindowTableProjection { window, path: &measured.key }.key(),
                offset: measured.offset,
                rows: measured.rows,
            };
            if viewport.rows.as_ref() != Some(&next) {
                viewport.rows = Some(next);
                self.pending.insert(body.to_owned());
                self.armed_at.get_or_insert(now_ms);
            }
            let Some(&(offset, rows)) = surface.measured.get(&measured.key) else { return false };
            measured.offset = offset;
            measured.rows = rows;
            true
        });
    }

    /// 📮️ Schedules one exact resource address within its mounted window's body.
    pub fn set_window_resource_page(&mut self, body: &str, window: &str, key: &str, page: u32) {
        if ![body, window, key].into_iter().all(tree_window_sendable_identifier) {
            return;
        }
        let state = self.bodies.entry(body.to_owned()).or_default();
        let changed = if page == 0 {
            let Some(pages) = state.resource_pages.get_mut(window) else { return };
            let removed = pages.remove(key).is_some();
            if pages.is_empty() {
                state.resource_pages.remove(window);
            }
            removed
        } else {
            let pages = state.resource_pages.entry(window.to_owned()).or_default();
            pages.insert(key.to_owned(), page) != Some(page)
        };
        if changed {
            self.pending.insert(body.to_owned());
            self.open_now = true;
        }
    }

    /// 🧹️ Retires resource requests for windows that left the live dock roster.
    pub fn retain_resource_windows(&mut self, live: impl Fn(&str) -> bool) {
        for (body, state) in &mut self.bodies {
            let before = state.resource_pages.len() + state.table_viewports.len();
            state.resource_pages.retain(|window, _| live(window));
            state.table_viewports.retain(|window, _| live(window));
            if state.resource_pages.len() + state.table_viewports.len() != before {
                self.pending.insert(body.clone());
                self.open_now = true;
            }
        }
    }

    /// 🧹️ Retires projections of an exact pane, including any page set before it closed.
    pub fn retire_window(&mut self, window_id: &str) {
        for (body, state) in &mut self.bodies {
            let form = state.form_pages.remove(window_id).is_some();
            let resources = state.resource_pages.remove(window_id).is_some();
            let tables = state.table_viewports.remove(window_id).is_some();
            if form || resources || tables {
                self.pending.insert(body.clone());
                self.open_now = true;
            }
        }
    }

    /// 📄️ Stores one explicit page for its live window independently of scroll measurements.
    pub fn set_form_page(&mut self, body: &str, window_id: &str, page: u32) {
        if !tree_window_sendable_identifier(body) || !tree_window_sendable_identifier(window_id) {
            return;
        }
        let state = self.bodies.entry(body.to_owned()).or_default();
        if state.form_pages.get(window_id).copied().unwrap_or(0) == page {
            return;
        }
        if page == 0 {
            state.form_pages.remove(window_id);
        } else {
            state.form_pages.insert(window_id.to_owned(), page);
        }
        self.pending.insert(body.to_owned());
        self.open_now = true;
    }

    /// 🪟️ Records the user opening or closing one container (`setOpen`) — due immediately, and opening forgets what the observer
    /// last measured for it so the first-paint allowance speaks for it again.
    pub fn set_open(&mut self, body: &str, node_key: &str, open: bool) {
        let state = self.bodies.entry(body.to_owned()).or_default();
        if state.open.get(node_key) == Some(&open) {
            return;
        }
        state.open.insert(node_key.to_owned(), open);
        if open {
            state.measured.remove(node_key);
            state.windows.remove(node_key);
        }
        self.pending.insert(body.to_owned());
        self.open_now = true;
    }

    /// 🪟️ One body's WHOLE window report (`reportWindows`): replaces its windows (pruning containers that left the body), opens
    /// every measured container the host was not told otherwise about, and arms the debounce — unless nothing changed.
    pub fn report(&mut self, body: &str, requests: &[TreeWindowRequest], rows: u32, now_ms: u64) {
        let state = self.bodies.entry(body.to_owned()).or_default();
        let next: BTreeMap<String, (u32, u32)> = requests.iter().map(|request| (request.key.clone(), (request.offset, request.rows))).collect();
        let same_windows = next == state.windows;
        let mut opened_any = false;
        for key in next.keys() {
            state.measured.insert(key.clone());
            if !state.open.contains_key(key) {
                state.open.insert(key.clone(), true);
                opened_any = true;
            }
        }
        let widest = self.viewport_rows.unwrap_or(0).max(rows);
        let same_rows = self.viewport_rows == Some(widest) || (self.viewport_rows.is_none() && widest == 0);
        if same_windows && same_rows && !opened_any {
            return;
        }
        state.windows = next;
        self.viewport_rows = (widest > 0).then_some(widest);
        self.pending.insert(body.to_owned());
        self.armed_at.get_or_insert(now_ms);
    }

    /// 📏️ Retains measurements against the painted instance so peers can reuse both body and node keys.
    pub fn report_window_viewport(&mut self, body: &str, window: &str, requests: &[TreeWindowRequest], rows: u32, now_ms: u64) {
        if !tree_window_sendable_identifier(body) || !tree_window_sendable_identifier(window) { return; }
        let viewport_rows = (rows > 0).then_some(rows);
        let state = match self.bodies.get_mut(body).and_then(|state| state.table_viewports.get_mut(window)) {
            Some(state) => state,
            None if requests.is_empty() && viewport_rows.is_none() => return,
            None => self.bodies.entry(body.to_owned()).or_default().table_viewports.entry(window.to_owned()).or_default(),
        };
        let measured = requests.iter().filter(|request| tree_window_sendable_identifier(&request.key))
            .map(|request| (request.key.clone(), (request.offset, request.rows))).collect();
        if state.measured != measured || state.viewport_rows != viewport_rows {
            state.measured = measured;
            state.viewport_rows = viewport_rows;
            self.pending.insert(body.to_owned());
            self.armed_at.get_or_insert(now_ms);
        }
    }

    /// 👁️ Overlays the live pane's measured viewport on its authored render context.
    pub fn project_window_viewport(&self, view: &mut semio_framework::ViewModel, body: &str, window: &str) {
        if view.window_id.as_deref() != Some(window) { return; }
        view.tree_windows = self.view_state_fields_for(|id| id == window, |_| false);
        view.tree_viewport_rows = None;
        let Some(state) = self.bodies.get(body).and_then(|state| state.table_viewports.get(window)) else { return };
        if let Some(rows) = state.viewport_rows { view.tree_viewport_rows = Some(rows); }
        for (key, &(offset, rows)) in &state.measured {
            if view.tree_windows.len() >= semio_framework::VIEW_CONTEXT_TREE_WINDOWS { break; }
            if view.tree_windows.iter().any(|request| request.body_key == body && request.node_key == *key) { continue; }
            view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: body.to_owned(), node_key: key.clone(), open: Some(true), offset, rows });
        }
    }

    /// 🪟️ The bodies that should refresh NOW: every pending one not already in flight, once an open toggle asked or the debounce
    /// elapsed (`flush`). Each returned body is in flight until [`Self::settled`].
    pub fn due(&mut self, now_ms: u64) -> Vec<String> {
        let elapsed = self.armed_at.is_some_and(|armed| now_ms.saturating_sub(armed) >= TREE_WINDOW_REPORT_DEBOUNCE_MS);
        if !(self.open_now || elapsed) {
            return Vec::new();
        }
        self.open_now = false;
        self.armed_at = None;
        let due: Vec<String> = self.pending.iter().filter(|body| !self.in_flight.contains(*body)).cloned().collect();
        for body in &due {
            self.pending.remove(body);
            self.in_flight.insert(body.clone());
        }
        due
    }

    /// 🪟️ A body's refresh crossed (`settled`): a body that moved meanwhile is due again at once.
    pub fn settled(&mut self, body: &str) {
        self.in_flight.remove(body);
        if self.pending.contains(body) {
            self.open_now = true;
        }
    }

    /// 🪟️ Every body whose refresh is still crossing.
    pub fn in_flight(&self) -> Vec<String> {
        self.in_flight.iter().cloned().collect()
    }

    /// 🪟️ The window one container of `body` asks for — what a shell-owned windowed panel materialises. `None` for a container
    /// the host never measured (the builder's first-paint allowance speaks for it).
    pub fn window_of(&self, body: &str, node_key: &str) -> Option<(u32, u32)> {
        let state = self.bodies.get(body)?;
        match (state.open.get(node_key), state.windows.get(node_key)) {
            (Some(false), _) => Some((0, 0)),
            (_, Some(window)) => Some(*window),
            _ => None,
        }
    }

    /// 🪟️ The measured viewport rows, or the first-paint default when nothing was measured yet.
    pub fn viewport_rows_or_default(&self) -> u32 {
        self.viewport_rows.unwrap_or(TREE_WINDOW_DEFAULT_ROWS)
    }

    /// 🪟️ What crosses to every guest (`viewStateFields`): every known container of every body, bodies and keys in sorted order;
    /// a never-measured open container asks one viewport, a measured one exactly its window. A path that is no view-context
    /// identifier (empty, over 256 code points, a control character) never crosses — it would take the whole crossing down.
    pub fn view_state_fields(&self) -> (Vec<semio_framework::TreeWindowRequest>, Option<u32>) {
        (self.view_state_fields_for(|_| true, |_| true), self.viewport_rows)
    }

    /// 📋️ Projects explicit pane requests and body-level tree state owned by the recipient.
    pub fn view_state_fields_for(&self, owns_window: impl Fn(&str) -> bool, owns_body: impl Fn(&str) -> bool) -> Vec<semio_framework::TreeWindowRequest> {
        let mut flattened = Vec::new();
        let mut pages = Vec::new();
        for (body, state) in &self.bodies {
            pages.extend(state.resource_pages.iter().filter(|(window, _)| owns_window(window)).flat_map(|(_, resources)| resources.iter().map(|(key, page)| semio_framework::TreeWindowRequest { body_key: body.clone(), node_key: key.clone(), open: None, offset: *page, rows: 1 })));
            pages.extend(state.form_pages.iter().filter(|(window, _)| owns_window(window)).map(|(window_id, page)| semio_framework::TreeWindowRequest { body_key: body.clone(), node_key: window_id.clone(), open: None, offset: *page, rows: 1 }));
            for viewport in state.table_viewports.iter().filter(|(window, _)| owns_window(window)).flat_map(|(_, surface)| surface.tables.values()) {
                for request in viewport.rows.iter().chain(&viewport.columns) {
                    pages.push(semio_framework::TreeWindowRequest { body_key: body.clone(), node_key: request.key.clone(), open: Some(true), offset: request.offset, rows: request.rows });
                }
            }
            if !owns_body(body) { continue; }
            let keys: BTreeSet<&String> = state.open.keys().chain(state.windows.keys()).collect();
            for key in keys {
                if state.form_pages.contains_key(key) || !tree_window_sendable_identifier(key) || !tree_window_sendable_identifier(body) {
                    continue;
                }
                let open = state.open.get(key).copied();
                let window = state.windows.get(key).copied();
                let rows = window.map_or_else(|| if open == Some(false) || state.measured.contains(key) { 0 } else { self.viewport_rows_or_default() }, |(_, rows)| rows);
                flattened.push(semio_framework::TreeWindowRequest { body_key: body.clone(), node_key: key.clone(), open, offset: window.map_or(0, |(offset, _)| offset), rows });
            }
        }
        pages.extend(flattened);
        pages.truncate(semio_framework::VIEW_CONTEXT_TREE_WINDOWS);
        pages
    }
}

/// 🪟️ The ONE place host-owned tree expansion and scroll windows are held and turned into refreshes (`createTreeWindowSchedulerV1`):
/// an open toggle is due at once, window reports coalesce on a [`TREE_WINDOW_REPORT_DEBOUNCE_MS`] trailing edge, at most ONE
/// refresh per body is in flight, and a body whose state moved while its refresh crossed is re-sent with the LATEST state the
/// moment it settles. Time is injected (milliseconds), so every rule is a pure law.
#[derive(Clone, Debug, Default)]
pub struct TreeWindowScheduler {
    pub bodies: BTreeMap<String, TreeWindowBodyState>,
    pub pending: BTreeSet<String>,
    pub in_flight: BTreeSet<String>,
    pub viewport_rows: Option<u32>,
    armed_at: Option<u64>,
    open_now: bool,
}

/// 🪟️ Rows a container the host has just opened asks for before any viewport was measured (`TREE_WINDOW_DEFAULT_ROWS`).
pub const TREE_WINDOW_DEFAULT_ROWS: u32 = 48;

/// 🪟️ Trailing-edge coalescing of window reports (`TREE_WINDOW_REPORT_DEBOUNCE_MS`, `🛠️ShellHelpers/🟦️.tsx`).
pub const TREE_WINDOW_REPORT_DEBOUNCE_MS: u64 = 40;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod native_scene_negotiation_tests {
    use super::*;
    #[test]
    fn canvas_requires_authority_and_world_remains_available() {
        use semio_ui_declaration::ui::SurfaceKind;
        assert!(!native_scene_kind_allowed(SurfaceKind::Canvas2d, false));
        assert!(native_scene_kind_allowed(SurfaceKind::Canvas2d, true));
        assert!(native_scene_kind_allowed(SurfaceKind::World3d, false));
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧲️plugins/🧬️component/🔣️roster.json")).unwrap();
        for case in fixture["negotiationCases"].as_array().unwrap() {
            let kind=if case["kind"]=="canvas" {SurfaceKind::Canvas2d}else{SurfaceKind::World3d};
            assert_eq!(native_scene_kind_allowed(kind,case["allowed"].as_bool().unwrap()),case["result"].as_bool().unwrap());
        }
    }
}

#[cfg(test)]
mod table_viewport_tests {
    use super::*;

    #[test]
    fn tables_in_the_same_window_keep_independent_rows() {
        let mut scheduler = TreeWindowScheduler::default();
        let body = scheduler.bodies.entry("document".into()).or_default();
        let surface = body.table_viewports.entry("sheet".into()).or_default();
        surface.tables.insert("grid".into(), TableViewport::default());
        surface.tables.insert("notes".into(), TableViewport::default());
        let mut requests = ["grid", "notes", "outline"].into_iter().enumerate()
            .map(|(i, key)| TreeWindowRequest { key: key.into(), offset: i as u32 * 10, rows: 4 }).collect();
        scheduler.report_table_rows("document", "sheet", &mut requests, 1);
        assert_eq!(requests, [TreeWindowRequest { key: "outline".into(), offset: 20, rows: 4 }]);
        let (fields, _) = scheduler.view_state_fields();
        let rows: Vec<_> = fields.iter().map(|field| {
            let projection = ui_contract::WindowTableProjection::parse(&field.node_key).unwrap();
            (projection.window, projection.path, field.offset)
        }).collect();
        assert_eq!(rows, [("sheet", "grid", 0), ("sheet", "notes", 10)]);
        scheduler.retain_table_paths("document", "sheet", ["notes"]);
        let (remaining, _) = scheduler.view_state_fields();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].offset, 10);
        scheduler.retain_resource_windows(|window| window != "sheet");
        assert!(scheduler.view_state_fields().0.is_empty());
    }
}
