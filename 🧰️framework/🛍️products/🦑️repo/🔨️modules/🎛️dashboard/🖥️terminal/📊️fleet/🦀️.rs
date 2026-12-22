//! 📊️ The Fleet window: one row per origin of the shared store with its readiness, gauges, sparklines, cache hit ratios,
//! offload and machine-name warning, a fleet total, five zoom levels and a drill-down per origin with one chart per metric of
//! every group. Every state is written as a word or a symbol next to its colour; the text of a row is a pure function of the
//! snapshot, so the same snapshot renders the same text on every terminal.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/📊️fleet/🔣️.json
//! @see 🧰️framework/🔨️modules/🖱️ui/⌨️tui/📈️charts/🦀️.rs

use super::launcher::Input;
use super::panes::{Filter, RowAction};
use super::windows::{Body, Dashboard, LinkState};
use dashboard_fleet::{Freshness, Policy, Range, Request, Row, Snapshot, StatusView, StoreState};
use dashboard_wire::ipc::{self, ClientMsg, SessionInfo};
use semio_ui_tui_charts::chart_scale::chart_labels;
use semio_ui_tui_core::theme::{GlyphSet, Status};
use semio_ui_tui_engine::Tui;
use ui_locale::Locale;

pub use dashboard_terminal_fleet_view::*;

/// 📸️ What the dashboard knows from the daemon: the newest snapshot and the request the daemon was last told to serve.
#[derive(Default)]
pub struct FleetState {
    snapshot: Option<Snapshot>,
    origin_order: Option<Vec<usize>>,
    status: Option<StatusView>,
    revision: u64,
    pub watching: Option<Request>,
}

impl FleetState {
    #[cfg(feature = "testkit")]
    pub fn snapshot(&self) -> Option<&Snapshot> { self.snapshot.as_ref() }

    #[cfg(feature = "testkit")]
    pub fn status(&self) -> Option<&StatusView> { self.status.as_ref() }

    fn update(&mut self, snapshot: Option<Snapshot>) {
        self.origin_order = snapshot.as_ref().and_then(|snapshot| {
            let rows = &snapshot.rows;
            if rows.windows(2).all(|pair| pair[0].origin <= pair[1].origin) { return None; }
            let mut order: Vec<_> = (0..rows.len()).collect();
            order.sort_unstable_by(|&left, &right| rows[left].origin.cmp(&rows[right].origin).then(left.cmp(&right)));
            Some(order)
        });
        self.snapshot = snapshot;
        self.revision = self.revision.wrapping_add(1);
    }

    fn row(&self, origin: &str) -> Option<&Row> {
        let rows = &self.snapshot.as_ref()?.rows;
        let row = if let Some(order) = &self.origin_order {
            let position = order.partition_point(|&index| rows[index].origin.as_str() < origin);
            rows.get(*order.get(position)?)
        } else {
            rows.get(rows.partition_point(|row| row.origin.as_str() < origin))
        };
        row.filter(|row| row.origin == origin)
    }

    fn set_status(&mut self, status: Option<StatusView>) {
        self.status = status;
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn clear(&mut self) {
        self.update(None);
        self.status = None;
        self.watching = None;
    }
}

/// 🗝️ The inputs to one Fleet row projection, independent of cursor, scroll offset and focus.
#[derive(PartialEq, Eq)]
pub struct FleetProjection {
    revision: u64,
    locale: Locale,
    glyphs: GlyphSet,
    range: Range,
    sort: Sort,
    preset: Preset,
    drill: Option<String>,
    query: String,
    width: u16,
}

pub const NAMED_TEST_TOOL: &str = "fleet-test-worker";

/// 🎯️ What the view that asked for a test on a worker shows now: something else, no row yet, or still that worker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingWorkerSelection { Changed, Waiting, Current }

#[derive(Debug, PartialEq, Eq)]
pub enum PendingWorkerDecision { Discard, WaitForWorker, Wait, Open, Unavailable }

pub fn pending_worker_decision(selection: PendingWorkerSelection, found: bool, discovering: bool) -> PendingWorkerDecision {
    match selection {
        PendingWorkerSelection::Changed => PendingWorkerDecision::Discard,
        PendingWorkerSelection::Waiting => PendingWorkerDecision::WaitForWorker,
        PendingWorkerSelection::Current if found => PendingWorkerDecision::Open,
        PendingWorkerSelection::Current if discovering => PendingWorkerDecision::Wait,
        PendingWorkerSelection::Current => PendingWorkerDecision::Unavailable,
    }
}

#[cfg(test)]
mod pending_worker_tests {
    use super::*;
    #[test]
    fn discovery_respects_the_original_selection() {
        for row in include_str!("🧬️pending-worker.tsv").lines().skip(1) {
            let fields: Vec<_> = row.split(char::from(9)).collect();
            let selection = match fields[0] { "changed" => PendingWorkerSelection::Changed, "waiting" => PendingWorkerSelection::Waiting, "current" => PendingWorkerSelection::Current, other => panic!("unknown selection {other}") };
            let actual = pending_worker_decision(selection, fields[1] == "1", fields[2] == "1");
            assert_eq!(format!("{actual:?}"), fields[3], "{row}");
        }
    }
}


pub fn requested_test(session: &SessionInfo) -> Option<(&str, &str)> {
    let (_, tool) = session.command.command_id.strip_prefix("tool:")?.rsplit_once('/')?;
    if tool != NAMED_TEST_TOOL { return None; }
    let parameter = |key| session.command.label.parameters.iter().find_map(|(name, value)| (name == key).then_some(value.as_str()));
    Some((parameter("worker")?, parameter("file")?))
}

impl Dashboard {
    pub fn selected_worker(&self, index: usize) -> Option<&str> {
        let view = self.fleet_view(index)?;
        let origin = view.drill.as_deref().or_else(|| match self.windows[index].pane.current() {
            Some(RowAction::FleetOrigin(origin)) => Some(origin.as_str()),
            _ => None,
        })?;
        (origin != "any").then_some(origin)
    }

    pub fn test_on_worker(&mut self, tui: &mut Tui, index: usize) {
        use super::windows::{Kind, Place};
        let Some(origin) = self.selected_worker(index).map(str::to_owned) else { return };
        let Some(command) = self.registry.as_ref().and_then(|registry| registry.entries().iter().find(|entry| {
            entry.kind == dashboard_registry::Kind::Tool && entry.source == "📋️project.json" && entry.subject == NAMED_TEST_TOOL
        })).map(|entry| entry.id.clone()) else {
            if self.inventory.is_some() {
                self.pending_worker_test = Some((self.windows[index].id.clone(), origin));
                self.notice = Some(self.text().fleet_test_waiting.as_str().into());
            } else {
                self.notice = Some(self.text().fleet_test_unavailable.as_str().into());
            }
            return;
        };
        self.clear_pending_worker_test();
        let launcher = self.create_window(tui, Kind::Launcher, Place::Preference);
        if let Body::Launcher(view) = &mut self.windows[launcher].body { view.open_with(&command, "worker", origin); }
        self.focus_window(tui, launcher);
    }

    pub fn resume_worker_test(&mut self, tui: &mut Tui) -> bool {
        let Some((window, origin)) = self.pending_worker_test.clone() else { return false };
        let index = self.focused_index(tui);
        let focused = self.windows.get(index).is_some_and(|candidate| candidate.id == window);
        let selection = match self.selected_worker(index) {
            Some(selected) if focused && selected == origin => PendingWorkerSelection::Current,
            None if focused && self.windows[index].pane.current().is_none() => PendingWorkerSelection::Waiting,
            _ => PendingWorkerSelection::Changed,
        };
        let found = self.registry.as_ref().is_some_and(|registry| registry.entries().iter().any(|entry| entry.kind == dashboard_registry::Kind::Tool && entry.source == "📋️project.json" && entry.subject == NAMED_TEST_TOOL));
        match pending_worker_decision(selection, found, self.inventory.is_some()) {
            PendingWorkerDecision::WaitForWorker | PendingWorkerDecision::Wait => false,
            PendingWorkerDecision::Discard => { self.clear_pending_worker_test(); true },
            PendingWorkerDecision::Open | PendingWorkerDecision::Unavailable => { self.clear_pending_worker_test(); self.test_on_worker(tui, index); true },
        }
    }

    pub fn clear_pending_worker_test(&mut self) {
        if self.pending_worker_test.take().is_some() && self.notice.as_deref() == Some(self.text().fleet_test_waiting.as_str()) {
            self.notice = None;
        }
    }

    fn fleet_view(&self, index: usize) -> Option<&FleetView> { match &self.windows.get(index)?.body { Body::Fleet(view) => Some(view), _ => None } }

    pub fn fleet_projection(&self, index: usize, query: &str, width: u16) -> Option<FleetProjection> {
        let view = self.fleet_view(index)?;
        Some(FleetProjection {
            revision: self.fleet.revision, locale: self.locale, glyphs: self.glyphs, range: view.range, sort: view.sort, preset: view.preset,
            drill: view.drill.clone(), query: if view.drill.is_none() { query.into() } else { String::new() },
            width: if view.drill.is_some() { width } else { 0 },
        })
    }

    pub fn fleet_observation_age(&self, index: usize) -> Option<(usize, String)> {
        let view = self.fleet_view(index)?;
        let snapshot = self.fleet.snapshot.as_ref()?;
        if !matches!(snapshot.store, StoreState::SavedRefreshing | StoreState::SavedUnavailable)
            || !snapshot.answers(&Request { range: view.range, columns: 0, origin: view.drill.clone() }) { return None; }
        let placement = if view.drill.is_some() { 0 } else { 2 };
        observation_notice(snapshot, self.text(), self.locale).map(|line| (placement, line.text))
    }

    /// 🧾️ The rows of the Fleet window `index`.
    pub fn fleet_rows(&self, index: usize, width: u16) -> Vec<(String, RowAction)> {
        let Some(view) = self.fleet_view(index) else { return Vec::new() };
        let mut lines = if view.drill.is_some() { detail_lines(self.fleet.snapshot.as_ref(), view, self.text(), self.locale, self.glyphs, width) } else { overview_lines(self.fleet.snapshot.as_ref(), view, &self.windows[index].pane.filter, self.text(), self.locale, self.glyphs) };
        if view.drill.is_none() { lines.extend(status_lines(self.fleet.status.as_ref(), self.text(), self.locale, ipc::now_ms())); }
        lines.into_iter().map(|line| { let action = line.origin.filter(|_| view.drill.is_none()).map_or(RowAction::None, RowAction::FleetOrigin); (line.text, action) }).collect()
    }

    pub fn fleet_worker_row(&self, index: usize, origin: &str, cached: &str) -> (String, Option<Status>, bool) {
        let Some(view) = self.fleet_view(index) else { return (String::new(), None, false) };
        let Some(snapshot) = self.fleet.snapshot.as_ref() else { return (String::new(), None, false) };
        let Some(row) = self.fleet.row(origin) else { return (String::new(), None, false) };
        let rendered = if cached.is_empty() {
            let text = self.text();
            let labels = chart_labels(self.locale);
            join(&view.preset.columns().iter().map(|column| cell(*column, row, snapshot, text, labels, self.glyphs)).collect::<Vec<_>>())
        } else {
            cached.to_owned()
        };
        (rendered, Some(status_of(row)), row.freshness != Freshness::Live)
    }

    /// 🩺️ Takes the fleet status of the daemon while the Fleet window watches.
    pub fn apply_fleet_status(&mut self, tui: &mut Tui, status: StatusView) {
        if !matches!(self.state, LinkState::Connected) || self.fleet.watching.is_none() && self.online() { return; }
        self.fleet.set_status(Some(status));
        self.refresh_panes(tui);
    }

    /// 🙋️ What the daemon should serve: the range and drill-down of the focused Fleet window, else of the first one.
    pub fn fleet_request(&self, tui: &Tui) -> Option<Request> {
        let focused = self.focused_index(tui);
        let index = if self.fleet_view(focused).is_some() { focused } else { (0..self.windows.len()).find(|index| self.fleet_view(*index).is_some())? };
        let view = self.fleet_view(index)?;
        let width = tui.scene.rect(self.windows[index].list).width;
        let columns = if view.drill.is_some() { chart_cells(width) as u16 } else { Policy::get().overview_columns };
        Some(Request { range: view.range, columns, origin: view.drill.clone() }.clamped())
    }

    /// 🔄️ Tells the daemon what to serve when it changed; a lost connection forgets what the daemon was told.
    pub fn sync_fleet(&mut self, tui: &Tui) {
        if !self.online() { self.fleet.watching = None; return; }
        let wanted = self.fleet_request(tui);
        if wanted == self.fleet.watching { return; }
        let message = match &wanted { Some(request) => ClientMsg::FleetWatch { request: request.clone() }, None => ClientMsg::FleetUnwatch {} };
        if self.send(&message).is_ok() {
            if wanted.is_none() { self.fleet.update(None); self.fleet.set_status(None); }
            self.fleet.watching = wanted;
        }
    }

    /// 📥️ Takes a snapshot of the daemon; one that answers an older request is dropped.
    pub fn apply_fleet(&mut self, tui: &mut Tui, snapshot: Snapshot) {
        if !matches!(self.state, LinkState::Connected) { return; }
        if let Some(request) = &self.fleet.watching {
            if !snapshot.answers(request) { return; }
        } else if self.online() || self.fleet_request(tui).is_none() {
            return;
        }
        self.fleet.update(Some(snapshot));
        self.refresh_panes(tui);
    }

    /// ⌨️ Keys of the Fleet window; true when the key was one of them.
    pub fn fleet_input(&mut self, tui: &mut Tui, index: usize, input: &Input) -> bool {
        let selected = match self.windows[index].pane.current() { Some(RowAction::FleetOrigin(origin)) => Some(origin.clone()), _ => None };
        let mut reselect = false;
        {
            let Body::Fleet(view) = &mut self.windows[index].body else { return false };
            match input {
                Input::Left => view.range = view.range.finer(),
                Input::Right => view.range = view.range.coarser(),
                Input::Char(digit @ '1'..='5') => view.range = Range::ALL[usize::from(*digit as u8 - b'1')],
                Input::Char('s') if view.drill.is_none() => view.sort = view.sort.next(),
                Input::Char('c') if view.drill.is_none() => view.preset = view.preset.next(),
                Input::Activate if view.drill.is_none() => { let Some(origin) = selected else { return true }; view.back_to = Some(origin.clone()); view.drill = Some(origin); reselect = true; }
                Input::Back if view.drill.is_some() => { view.drill = None; reselect = true; }
                Input::Back => return false,
                Input::Char(_) | Input::Activate | Input::Backspace => return true,
                _ => return false,
            }
        }
        if reselect { self.windows[index].pane.selected = 0; self.windows[index].pane.offset = 0; }
        self.sync_fleet(tui);
        true
    }
}

#[cfg(test)]
mod observation_tests {
    use super::*;

    #[test]
    fn fleet_row_lookup_keeps_the_first_exact_origin_across_snapshot_updates() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/📊️fleet/origin-lookup.json")).unwrap();
        let request = Request { range: Range::Minutes5, columns: 16, origin: None };
        let mut state = FleetState::default();
        for case in fixture.as_array().unwrap() {
            let snapshot = case["rows"].as_array().map(|origins| {
                let mut snapshot = dashboard_fleet::read_snapshot(None, &request, 1_800_000_000_000);
                snapshot.rows = origins.iter().map(|origin| Row::empty(origin.as_str().unwrap())).collect();
                snapshot
            });
            let original_order = snapshot.as_ref().map(|snapshot| snapshot.rows.clone());
            state.update(snapshot);
            assert_eq!(state.origin_order.is_some(), case["indexed"].as_bool().unwrap(), "{}", case["name"]);
            assert_eq!(state.snapshot.as_ref().map(|snapshot| &snapshot.rows), original_order.as_ref());
            for (origin, position) in case["positions"].as_object().unwrap() {
                let expected = position.as_u64().map(|index| &state.snapshot.as_ref().unwrap().rows[index as usize]);
                match (state.row(origin), expected) {
                    (Some(actual), Some(expected)) => assert!(std::ptr::eq(actual, expected), "{origin} in {}", case["name"]),
                    (None, None) => {}
                    _ => panic!("unexpected lookup for {origin} in {}", case["name"]),
                }
            }
        }
    }

    #[test]
    fn readiness_progress_names_its_scope_without_a_fleet_total_in_both_languages() {
        let view = FleetView::default();
        let request = Request { range: view.range, columns: 16, origin: None };
        let mut snapshot = dashboard_fleet::read_snapshot(None, &request, 1_800_000_000_000);
        snapshot.rows.push(Row::empty("g1-m01"));
        for (locale, expected) in [(Locale::En, "Worker readiness observed"), (Locale::De, "Bereitschaft der Arbeiter erfasst")] {
            let labels = dashboard_labels::labels(locale);
            for state in [StoreState::Observing, StoreState::Partial] {
                snapshot.store = state;
                let lines = overview_lines(Some(&snapshot), &view, &Filter::default(), labels, locale, GlyphSet::Unicode);
                assert!(lines.iter().any(|line| line.text.contains(expected)));
                assert!(lines.iter().any(|line| line.origin.as_deref() == Some("g1-m01")));
                assert_eq!(lines.len(), 5, "only the origin row follows the header");
            }
        }
    }
}
