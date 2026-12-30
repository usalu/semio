"""Wires the Builds and Blockers windows into the present tree by exact, single-anchor replacements. Without a target nothing is written: `--check` (the default) only reads, `--apply` writes the live tree, `--overlay DIR` writes copies there."""
import argparse, pathlib, sys

ROOT = pathlib.Path(__file__).resolve()
while not (ROOT / "Cargo.toml").is_file() or not (ROOT / "🧰️framework").is_dir():
    ROOT = ROOT.parent
D = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"
T = D / "🖥️terminal"
P = ROOT / "🧰️framework/🔨️modules/🏃️process/🪓️termination"
parser = argparse.ArgumentParser(allow_abbrev=False)
choice = parser.add_mutually_exclusive_group()
choice.add_argument("--check", action="store_true")
choice.add_argument("--apply", action="store_true")
choice.add_argument("--overlay", type=pathlib.Path, metavar="DIR")
args = parser.parse_args()
TARGET = ROOT if args.apply else args.overlay
pending, failures = {}, []


def edit(path, old, new, count=1):
    text = pending.get(path) or path.read_text(encoding="utf-8")
    if new in text and old not in text.replace(new, ""):
        return
    if text.count(old) != count:
        failures.append(f"{path.relative_to(ROOT)}: {text.count(old)}× {old[:90]!r}")
        return
    pending[path] = text.replace(old, new)


member = '    "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/{}📦️packages/🦀️rust",\n'
edit(ROOT / "Cargo.toml", member.format("🧱️core/"), member.format("🧱️core/") + "".join(member.format(name) for name in ("🏗️work/", "🏗️work/📥️read/", "🚧️blockers-view/")))

edit(T / "🧱️core/📦️packages/🦀️rust/Cargo.toml", "dashboard_terminal_keys = {", """dashboard_terminal_work = { path = "../../../🏗️work/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-terminal-work" }
dashboard_terminal_work_read = { path = "../../../🏗️work/📥️read/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-terminal-work-read" }
dashboard_terminal_blockers = { path = "../../../🚧️blockers-view/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-terminal-blockers" }
dashboard_terminal_keys = {""")
edit(T / "🧱️core/🦀️.rs", '#[path = "../📂️sources/🦀️.rs"]\npub mod sources;\n', '#[path = "../📂️sources/🦀️.rs"]\npub mod sources;\n#[path = "../🧭️views/🦀️.rs"]\npub mod views;\n')

w = T / "🪟️windows/🦀️.rs"
edit(w, "    Agents,\n    Launcher(Box<LauncherState>),", "    Agents,\n    Runs(Box<super::views::RunsView>),\n    Blockers(Box<super::views::BlockersView>),\n    Launcher(Box<LauncherState>),")
edit(w, "Agents, Launcher, Output }", "Agents, Runs, Blockers, Launcher, Output }")
edit(w, "| Kind::Agents | Kind::RunLookup => {", "| Kind::Agents | Kind::Runs | Kind::Blockers | Kind::RunLookup => {")
edit(w, "Kind::RunLookup => Body::RunLookup(Default::default()), _ => Body::Agents })", "Kind::RunLookup => Body::RunLookup(Default::default()), Kind::Runs => self.runs_body(), Kind::Blockers => self.blockers_body(), _ => Body::Agents })")
edit(w, "            Body::Agents => text.title_agents.as_str().into(),\n", "            Body::Agents => text.title_agents.as_str().into(),\n            Body::Runs(_) => text.title_builds.as_str().into(),\n            Body::Blockers(_) => text.title_blockers.as_str().into(),\n")
edit(w, "| (Body::Agents, Kind::Agents)));", "| (Body::Agents, Kind::Agents) | (Body::Runs(_), Kind::Runs) | (Body::Blockers(_), Kind::Blockers)));")

p = T / "📋️panes/🦀️.rs"
edit(p, "Claim(String, String), Conflict(usize), AgentSession(String) }", "Claim(String, String), Conflict(usize), AgentSession(String), Work(dashboard_terminal_work::Act), Blocker(dashboard_terminal_blockers::Act) }")
edit(p, "    fn set_painted_rows(&mut self, offset: usize, page: usize) {", "    pub fn typed_filter(&self) -> &str { &self.filter.query }\n\n    pub fn clear_filter(&mut self) { self.set_filter(String::new()) }\n\n    fn set_painted_rows(&mut self, offset: usize, page: usize) {")
edit(p, "Some(Body::Goals(_) | Body::Claims(_) | Body::Agents) => true, _ => false }", "Some(Body::Goals(_) | Body::Claims(_) | Body::Agents) => true, Some(Body::Blockers(view)) => view.typing, _ => false }")
edit(p, "        tui.set_focus(Some(window.list));\n        self.refresh_pane(tui, index);\n        true", "        tui.set_focus(Some(window.list));\n        self.close_view_input(tui, index, cancel);\n        self.refresh_pane(tui, index);\n        true")
edit(p, "            Body::Help => self.help_rows(),\n", "            Body::Help => self.help_rows(),\n            Body::Runs(_) | Body::Blockers(_) => self.view_rows(index, width),\n")
edit(p, "| Body::Claims(_) | Body::Agents) { return; }", "| Body::Claims(_) | Body::Agents | Body::Runs(_) | Body::Blockers(_)) { return; }")
edit(p, "Body::Agents => text.filter_agents, _ => text.filter_fleet }).as_str();\n", "Body::Agents => text.filter_agents, _ => text.filter_fleet }).as_str();\n            let resolution = matches!(window.body, Body::Blockers(_)).then(|| dashboard_terminal_blockers::message(\"resolvePlaceholder\", self.locale.as_str(), &[]));\n            let placeholder = resolution.as_deref().unwrap_or(placeholder);\n")
edit(p, "        if self.plane.any_loading() { return true; }\n", "        if self.plane.any_loading() || self.windows.iter().any(|window| matches!(window.body, Body::Runs(_))) { return true; }\n")

c = T / "⌨️controls/🦀️.rs"
edit(c, "| Body::Claims(_) | Body::Agents => Class::Pane,", "| Body::Claims(_) | Body::Agents | Body::Runs(_) | Body::Blockers(_) => Class::Pane,")
edit(c, "        if matches!(self.windows[index].body, Body::Fleet(_)) && self.fleet_input(tui, index, &input)", "        if input == Input::Back && self.view_back(tui, index) { return; }\n        if matches!(self.windows[index].body, Body::Fleet(_)) && self.fleet_input(tui, index, &input)")
edit(c, "Input::Last => self.windows[index].pane.select_last(overview && self.link.receiving_sessions),", "Input::Last => { let follow = overview && self.link.receiving_sessions || self.follows_log(index); self.windows[index].pane.select_last(follow) }")
edit(c, "RowAction::AgentJob(_) => self.notice = Some(self.text().agent_job_owner_controls.as_str().into()),", """RowAction::AgentJob(id) => if let Some(job) = self.agent_jobs.iter().map(|observed| &observed.job).find(|job| job.id == id) { self.notice = Some(self.text().agent_job_owner_controls.fill(&[("tool", &job.tool), ("agent", &job.agent)]).into_string()); },
            RowAction::Work(act) => self.activate_run_row(tui, index, act),
            RowAction::Blocker(act) => self.activate_blocker_row(tui, index, act),""")
edit(c, "            Action::ShowAgents => self.show(tui, Kind::Agents),\n", "            Action::ShowAgents => self.show(tui, Kind::Agents),\n            Action::ShowBuilds => self.show(tui, Kind::Runs),\n            Action::ShowBlockers => self.show(tui, Kind::Blockers),\n")
edit(c, ".chain(back).chain(fleet)\n", ".chain(back).chain(fleet).chain([(\"show-builds\", text.title_builds), (\"show-blockers\", text.title_blockers)].into_iter().filter(|_| overview).filter_map(|(action, label)| hint(Scope::Prefix, action).map(|found| KeyHint { label: label.as_str().into(), ..found })))\n")

edit(T / "⌨️keys/🦀️.rs", '    ShowAgents => "show-agents",\n', '    ShowAgents => "show-agents",\n    ShowBuilds => "show-builds",\n    ShowBlockers => "show-blockers",\n')

keymap = D / "⚙️preferences/⌨️keymap/🔣️.json"
bindings = "".join(',\n    {\n      "scope": "prefix",\n      "action": "%s",\n      "keys": [\n        "%s"\n      ]\n    }' % pair for pair in (("show-builds", "b"), ("show-blockers", "g")))
tail = '"action": "test-on-worker",\n      "keys": [\n        "Y"\n      ]\n    }'
edit(keymap, tail, tail + bindings)

l = T / "🌐️labels/🦀️.rs"
edit(l, '    title_agents: "Agent sessions", "Agentensitzungen";\n', '    title_agents: "Agent sessions", "Agentensitzungen";\n    title_builds: "Builds", "Builds";\n    title_blockers: "Blockers", "Hindernisse";\n    action_show_builds: "show builds, tests and logs", "Builds, Tests und Protokolle anzeigen";\n    action_show_blockers: "show blockers", "Hindernisse anzeigen";\n')
edit(l, '"show-agents" => self.action_show_agents, ', '"show-agents" => self.action_show_agents, "show-builds" => self.action_show_builds, "show-blockers" => self.action_show_blockers, ')
edit(l, '"The agent client owns this task\'s controls.", "Der Agent-Client steuert diese Aufgabe."', '"Only its agent client can stop it: cancel it in the {tool} session of {agent}, or end that session.", "Nur der Agent-Client kann sie beenden: in der {tool}-Sitzung von {agent} abbrechen oder diese Sitzung beenden."')

s = T / "📡️sessions/🦀️.rs"
edit(s, """        if !registry.ticket_command_is_current(&request.id) {
            self.refresh_ticket_commands();
            return Err(self.text().start_ticket_changed.as_str().to_string());
        }
        let launch = registry.resolve_with(&request.id, &request.request(), dashboard_registry::RunPolicy::default())?;
        let mut group = SpawnGroup::from_host_launch(&launch, &[task_language(self.locale.as_str())]);
        let Some(primary) = group.members.first() else { return Err(format!("{} starts nothing", request.id)) };""", """        let launch = registry.resolve_with(&request.id, &request.request(), dashboard_registry::RunPolicy::default())?;
        if registry.reads_ticket_files(&request.id) {
            self.preflight(index, &launch, &request.id, Some(registry));
            return Ok(());
        }
        self.start_launch(tui, index, &launch, &request.id)
    }

    /// 🎬️ Starts a resolved launch in the window `index`; a live task that may be the same is compared off the interface thread first.
    pub fn start_launch(&mut self, tui: &mut Tui, index: usize, launch: &dashboard_launch::Launch, id: &str) -> Result<(), String> {
        if self.unbound(launch).is_some() {
            self.preflight(index, launch, id, None);
            return Ok(());
        }
        self.commit_launch(tui, index, launch, id, None)
    }

    /// 🔍️ The command of a single-task launch that only its bound build tool and directory can tell apart from a live task.
    fn unbound(&self, launch: &dashboard_launch::Launch) -> Option<SessionCommand> {
        if !self.online() || self.link.restoring { return None; }
        let group = SpawnGroup::from_host_launch(launch, &[task_language(self.locale.as_str())]);
        let [primary] = group.members.as_slice() else { return None };
        if !group.requires.is_empty() || primary.command.group.is_some() { return None; }
        let task = without_graph_reuse(&primary.command);
        let mut alike = self.sessions.values().filter(|session| session.status.live() && session.command.cmd == task.cmd && session.command.args == task.args).peekable();
        alike.peek()?;
        (!alike.any(|session| without_graph_reuse(&session.command).same_task(&task))).then_some(task)
    }

    /// 🛫️ Reads what a start depends on in a background thread; [`Dashboard::poll_preflight`] finishes the start.
    fn preflight(&mut self, index: usize, launch: &dashboard_launch::Launch, id: &str, ticket: Option<std::sync::Arc<dashboard_registry::Registry>>) {
        let task = self.unbound(launch);
        let inherited = self.link.connection.as_ref().and_then(Connection::build_tool).map(str::to_string);
        let (sender, receiver) = std::sync::mpsc::sync_channel(1);
        let (root, waker, key) = (self.root.clone(), self.waker.clone(), id.to_string());
        std::thread::spawn(move || {
            let current = ticket.is_none_or(|registry| registry.ticket_command_is_current(&key));
            let bound = task.and_then(|mut task| {
                ipc::bind_build_tools(&root, inherited.as_deref(), std::iter::once(&mut task)).ok()?;
                task.cwd = ipc::canonical_path(&root.join(&task.cwd)).display().to_string();
                Some(task)
            });
            let _ = sender.send((current, bound));
            if let Some(waker) = waker { waker.wake(); }
        });
        self.preflight = Some(Preflight { window: self.windows[index].id.clone(), id: id.to_string(), launch: launch.clone(), receiver });
        self.notice = Some(self.text().start_checking.as_str().to_string());
    }

    /// 📬️ Finishes a checked start in the window that asked for it; true when something changed.
    pub fn poll_preflight(&mut self, tui: &mut Tui) -> bool {
        let Some((current, bound)) = self.preflight.as_ref().and_then(|job| job.receiver.try_recv().ok()) else { return false };
        let Some(job) = self.preflight.take() else { return false };
        self.notice = None;
        let Some(index) = self.windows.iter().position(|window| window.id == job.window) else { return true };
        let started = if current {
            self.commit_launch(tui, index, &job.launch, &job.id, bound)
        } else {
            self.refresh_ticket_commands();
            Err(self.text().start_ticket_changed.as_str().to_string())
        };
        if let Err(error) = started { self.notice = Some(self.text().form_problem.fill(&[("problem", &error)]).into_string()); }
        true
    }

    #[cfg(feature = "testkit")]
    pub fn settle_start(&mut self, tui: &mut Tui) {
        while self.preflight.is_some() && !self.poll_preflight(tui) { std::thread::yield_now(); }
    }

    fn commit_launch(&mut self, tui: &mut Tui, index: usize, launch: &dashboard_launch::Launch, id: &str, bound: Option<SessionCommand>) -> Result<(), String> {
        let mut group = SpawnGroup::from_host_launch(launch, &[task_language(self.locale.as_str())]);
        let Some(primary) = group.members.first() else { return Err(format!("{id} starts nothing")) };""")
edit(s, "            let bound = std::cell::OnceCell::new();\n", "")
edit(s, """                if !self.online() || self.link.restoring { return false; }
                let normalized = bound.get_or_init(|| {
                    let mut normalized = task.clone();
                    let inherited = self.link.connection.as_ref().and_then(Connection::build_tool);
                    ipc::bind_build_tools(&self.root, inherited, std::iter::once(&mut normalized)).ok()?;
                    normalized.cwd = ipc::canonical_path(&self.root.join(&normalized.cwd)).display().to_string();
                    Some(normalized)
                });
                normalized.as_ref().is_some_and(|normalized| observed.same_task(normalized))""", """                self.online() && !self.link.restoring && bound.as_ref().is_some_and(|bound| observed.same_task(bound))""")
edit(s, "// #region 🔖️Starts\n", """// #region 🔖️Starts
/// 🛫️ A start that waits for what is read from files: whether the ticket's commands are unchanged and the task's bound identity.
pub struct Preflight { window: String, id: String, launch: dashboard_launch::Launch, receiver: std::sync::mpsc::Receiver<(bool, Option<SessionCommand>)> }

""")
edit(s, "        changed |= self.poll_plane(tui);\n", "        changed |= self.poll_plane(tui);\n        changed |= self.poll_views(tui);\n        changed |= self.poll_preflight(tui);\n")
edit(w, "    pub pending_worker_test: Option<(String, String)>,\n", "    pub pending_worker_test: Option<(String, String)>,\n    pub preflight: Option<super::sessions::Preflight>,\n")
edit(w, "pending_worker_test: None, phase: None,", "pending_worker_test: None, preflight: None, phase: None,")
edit(l, '    start_unavailable: "commands are still being discovered", "Befehle werden noch gesucht";\n', '    start_unavailable: "commands are still being discovered", "Befehle werden noch gesucht";\n    start_checking: "Checking before the start…", "Prüfung vor dem Start …";\n')
edit(D / "🎮️registry/🔍️lookup-and-search/🦀️.rs", "    pub fn ticket_command_is_current(&self, id: &str) -> bool {", """    pub fn reads_ticket_files(&self, id: &str) -> bool { self.find(id).is_some_and(|entry| self.ticket_sources.contains_key(&entry.source)) }

    /// 🎫️ Whether the ticket files behind a command are unchanged; reads file facts.
    pub fn ticket_command_is_current(&self, id: &str) -> bool {""")
focus = T / "🧪️tests/🔬️unit/🖼️window-focus-and-sessions/🦀️.rs"
edit(focus, """            start_through_the_launcher(&mut dashboard, &mut tui, "quiz test");
        }
        let count = """, """            start_through_the_launcher(&mut dashboard, &mut tui, "quiz test");
        }
        dashboard.settle_start(&mut tui);
        let count = """)

g = T / "🗂️plane/🦀️.rs"
edit(g, "    agents: Slot<IndexedAgents>,\n    watches: Watches,", "    agents: Slot<IndexedAgents>,\n    files: std::collections::BTreeMap<String, Slot<Vec<String>>>,\n    files_revision: u64,\n    watches: Watches,")
edit(g, "agents: Slot::default(), watches: Watches::new(), enabled: true } }", "agents: Slot::default(), files: Default::default(), files_revision: 0, watches: Watches::new(), enabled: true } }")
edit(g, "Domain::Work => self.work.revision, Domain::Claims", "Domain::Work => self.work.revision.wrapping_add(self.files_revision << 32), Domain::Claims")
edit(g, "Domain::ALL.into_iter().any(|domain| self.loading(domain)) }", "Domain::ALL.into_iter().any(|domain| self.loading(domain)) || self.files.values().any(|slot| slot.job.is_some()) }")
edit(g, "Domain::Work => self.work.stale = true, Domain::Claims => self.claims.stale = true,", "Domain::Work => { self.work.stale = true; self.files.values_mut().for_each(|slot| slot.stale = true); } Domain::Claims => self.claims.stale = true,")
edit(g, "        sync!(plane.work, Domain::Work,", """        let folders: BTreeSet<String> = self.windows.iter().filter_map(|window| match &window.body { Body::Tickets(view) => view.detail.as_ref(), _ => None })
            .filter_map(|id| plane.work.value.as_ref()?.value.tickets.iter().find(|ticket| ticket.id == *id)).map(|ticket| ticket.folder_path.clone()).collect();
        plane.files.retain(|folder, slot| { let wanted = folders.contains(folder); if !wanted { slot.cancel(); } wanted });
        for folder in folders {
            let slot = plane.files.entry(folder.clone()).or_default();
            if slot.job.is_none() && (slot.stale || slot.value.is_none() && slot.error.is_none()) { slot.start(waker.clone(), move |_| Ok(read::ticket_folder_files(&folder))); }
        }
        sync!(plane.work, Domain::Work,""")
edit(g, "changed |= self.plane.work.poll() | self.plane.claims.poll() | self.plane.agents.poll();", "changed |= self.plane.work.poll() | self.plane.claims.poll() | self.plane.agents.poll();\n        let listed = self.plane.files.values_mut().fold(false, |found, slot| slot.poll() | found);\n        if listed { self.plane.files_revision += 1; changed = true; }")
edit(g, """        let files = read::ticket_folder_files(&ticket.folder_path);
        if files.is_empty() { rows.push((format!("  {}", text.plane_no_files.as_str()), RowAction::None)); }
        rows.extend(files.into_iter().map(|name| (format!("  {name}"), RowAction::None)));""", """        let slot = self.plane.files.get(&ticket.folder_path);
        match slot.and_then(|slot| slot.value.as_ref()) {
            None => rows.push((format!("  {}", text.plane_loading.fill(&[("what", text.plane_field_files.as_str()), ("seconds", &slot.and_then(Slot::seconds).unwrap_or_default().to_string())]).into_string()), RowAction::None)),
            Some(files) if files.is_empty() => rows.push((format!("  {}", text.plane_no_files.as_str()), RowAction::None)),
            Some(files) => rows.extend(files.iter().map(|name| (format!("  {name}"), RowAction::None))),
        }""")

edit(g, """pub struct Watches { running: [Option<folder_watch::Watch>; 3], changes: Arc<AtomicU8> }""", """pub struct Watches { wanted: u8, keeper: Option<std::sync::mpsc::Sender<(u8, std::path::PathBuf)>>, changes: Arc<AtomicU8> }""")
edit(g, "fn new() -> Self { Self { running: [None, None, None], changes: Arc::new(AtomicU8::new(0)) } }", "fn new() -> Self { Self { wanted: 0, keeper: None, changes: Arc::new(AtomicU8::new(0)) } }")
edit(g, """        for domain in Domain::ALL {
            let slot = &mut self.running[domain as usize];
            if wanted & domain.bit() == 0 { *slot = None; continue; }
            if slot.is_some() { continue; }
            let (changes, waker) = (Arc::downgrade(&self.changes), waker.clone());
            *slot = Some(read::watch(domain, root, move || {
                if changes.upgrade().is_some_and(|pending| pending.fetch_or(domain.bit(), Ordering::Release) == 0) {
                    if let Some(waker) = &waker { waker.wake(); }
                }
            }));
        }
    }""", """        if wanted == self.wanted { return; }
        self.wanted = wanted;
        let keeper = self.keeper.get_or_insert_with(|| keep(Arc::downgrade(&self.changes), waker.clone()));
        let _ = keeper.send((wanted, root.to_path_buf()));
    }""")
edit(g, "/// 🔎️ Record positions ordered by identity", """/// 🧺️ Owns the watches on its own thread, because starting and dropping one reads folders and joins threads.
fn keep(changes: std::sync::Weak<AtomicU8>, waker: Option<Waker>) -> std::sync::mpsc::Sender<(u8, std::path::PathBuf)> {
    let (sender, orders) = std::sync::mpsc::channel::<(u8, std::path::PathBuf)>();
    std::thread::spawn(move || {
        let mut running: [Option<folder_watch::Watch>; 3] = [None, None, None];
        for (wanted, root) in orders {
            for domain in Domain::ALL {
                let slot = &mut running[domain as usize];
                if wanted & domain.bit() == 0 { *slot = None; continue; }
                if slot.is_some() { continue; }
                let (pending, wake) = (changes.clone(), waker.clone());
                let mark = move || {
                    if pending.upgrade().is_some_and(|pending| pending.fetch_or(domain.bit(), Ordering::Release) == 0) {
                        if let Some(waker) = &wake { waker.wake(); }
                    }
                };
                *slot = Some(read::watch(domain, &root, mark.clone()));
                mark();
            }
        }
    });
    sender
}

/// 🔎️ Record positions ordered by identity""")

edit(P / "🦀️.rs", '#[path = "🧹️session/🦀️.rs"]\npub mod session;\n', '#[path = "🧹️session/🦀️.rs"]\npub mod session;\n\n#[path = "🤝️ask-first/🦀️.rs"]\npub mod ask_first;\n')

edit(T / "🦀️.rs", 'std::io::Error::other("Preference reader exited before returning its result")', 'std::io::Error::other("Preference reader exited before returning its result / Der Einstellungsleser endete ohne Ergebnis")')

edit(T / "🦀️.rs", "    pub use dashboard_terminal_core::sessions::Link;\n", "    pub use dashboard_terminal_core::sessions::Link;\n    pub use dashboard_terminal_core::views::{blockers, work};\n")
edit(T / "🧪️tests/🔬️unit/🦀️.rs", 'include!("🗂️plane/🦀️.rs");\n', 'include!("🗂️plane/🦀️.rs");\n\ninclude!("🧭️views/🦀️.rs");\n')

k = T / "⌨️keys/🦀️.rs"
edit(k, "// #endregion 🔖️Keys\n", '// #endregion 🔖️Keys\n\n#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]\nmod tests;\n')
edit(T / "⌨️keys/📦️packages/🦀️rust/Cargo.toml", 'semio-ui-tui-frame = { path = "../../../../../../../../🔨️modules/🖱️ui/⌨️tui/🏛️frame/📦️packages/🦀️rust" }\n', 'semio-ui-tui-frame = { path = "../../../../../../../../🔨️modules/🖱️ui/⌨️tui/🏛️frame/📦️packages/🦀️rust" }\n\n[dev-dependencies]\nserde_json = { workspace = true }\n')

reg = D / "🎮️registry"
edit(reg / "🦀️.rs", '#[path = "📋️facts/🦀️.rs"]\nmod facts;\npub use facts::*;\n', '#[path = "📋️facts/🦀️.rs"]\nmod facts;\npub use facts::*;\n\n#[path = "📇️operations/🦀️.rs"]\nmod operations;\npub use operations::*;\n')
edit(reg / "📋️facts/🦀️.rs", "    pub problems: Vec<Problem>,\n    /// 📇️ Whether", "    pub problems: Vec<Problem>,\n    /// 🧩️ The declared `repo` commands; empty for a caller that supplies none.\n    #[serde(default)]\n    pub operations: Vec<OperationFacts>,\n    /// 📇️ Whether")
edit(reg / "🧶️build-and-derive/🦀️.rs", "        entries.sort_by(|left, right| verb_rank(&left.verb)", "        Self::operations(&mut entries, &facts.operations);\n        entries.sort_by(|left, right| verb_rank(&left.verb)")
inventory = D / "📚️inventory"
edit(inventory / "🦀️.rs", "catalog_configured: self.catalog_path.is_some(), graph_unpublished: self.graph.fingerprint.is_none() }", "catalog_configured: self.catalog_path.is_some(), graph_unpublished: self.graph.fingerprint.is_none(), operations: dashboard_registry::declared_operations(&semio_framework_repo_commands::commands()) }")
edit(inventory / "📦️packages/🦀️rust/Cargo.toml", 'dashboard_registry = { path = "../../../🎮️registry/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-registry" }\n', 'dashboard_registry = { path = "../../../🎮️registry/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-registry" }\nsemio-framework-repo-commands = { path = "../../../../⌨️cli/📇️commands/📦️packages/🦀️rust" }\n')

edit(T / "🧪️tests/🔬️unit/🦀️.rs", 'include!("🧭️views/🦀️.rs");\n', 'include!("🧭️views/🦀️.rs");\n\ninclude!("../🚦️blocking/🦀️.rs");\n')
wire = D / "🌀️daemon/🧵️wire/🦀️.rs"
edit(wire, '#[path = "../../📎️connection/🦀️.rs"]\npub mod client;\n', '#[path = "../../📎️connection/🦀️.rs"]\npub mod client;\n\n#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]\nmod tests;\n')

edit(p, "    opening_url: bool,\n    locale: ui_locale::Locale,", "    opening_url: bool,\n    glance: u64,\n    locale: ui_locale::Locale,")
edit(p, "            opening_url: self.opening_url.is_some(),\n            locale: self.locale,", "            opening_url: self.opening_url.is_some(),\n            glance: self.glance.revision,\n            locale: self.locale,")
edit(p, "                let filter = &self.windows[index].pane.filter;\n                if filter.active() { rows.clear(); }", "                rows.splice(0..0, self.glance_rows(width));\n                let filter = &self.windows[index].pane.filter;\n                if filter.active() { rows.clear(); }")
edit(w, "    pub preflight: Option<super::sessions::Preflight>,\n", "    pub preflight: Option<super::sessions::Preflight>,\n    pub glance: super::views::Glance,\n")
edit(w, "preflight: None, phase: None,", "preflight: None, glance: Default::default(), phase: None,")
edit(T / "🦀️.rs", """    let mut dash = Dashboard::new(&mut tui, root.clone(), preferences, dashboard_preferences::local_path(&root, parsed), parsed.has_flag("workspace"));\n""", """    let mut dash = Dashboard::new(&mut tui, root.clone(), preferences, dashboard_preferences::local_path(&root, parsed), parsed.has_flag("workspace"));\n    dash.start_glance();\n""")

if failures:
    print("\n".join(failures))
    sys.exit(1)
if TARGET:
    for path, text in pending.items():
        target = TARGET / path.relative_to(ROOT)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
print(f"{'changed' if TARGET else 'would change'} {len(pending)} files")
