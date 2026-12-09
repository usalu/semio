//! 📋️ Subject adapter of the panes case: the dashboard view is driven with real key and pointer events and the facts of its lists, footer, menus and usage text are asserted; the subject throws when a fact differs because no library draws these panes from this keymap and catalogue.
//!
//! @see ./🥒️.feature
//! @see ../../🖥️terminal/🧪️tests/🔬️unit/🦀️.rs — the unit harness these scenarios port to the shared adapter
//! @see ../../🔮️oracles/🔣️.json — the decision `dashboard-panes-view`

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_framework_repo_dashboard_launch::TaskLabel;
    use semio_framework_repo_dashboard_preferences::Preferences;
    use semio_framework_repo_dashboard_registry::{Facts, Registry};
    use semio_framework_repo_dashboard_terminal::testing::{connect, Body, Controls, Dashboard, Link, LinkState, RowAction};
    use semio_framework_repo_dashboard_terminal_keys::Flow;
    use semio_framework_repo_dashboard_wire::ipc::{ClientMsg, SessionCommand, SessionInfo, SessionStatus};
    use semio_framework_value::serde_json;
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_styling::appearance::AppearanceName;
    use semio_ui_tui_core::event::{mods, Event, Key, KeyEvent, MouseButton, MouseEvent, MouseKind};
    use semio_ui_tui_core::geometry::{Pos, Size};
    use semio_ui_tui_core::theme::{Status, Theme};
    use semio_ui_tui_engine::Tui;
    use semio_ui_tui_frame::scene::NodeContent;
    use semio_ui_tui_widgets::widget::WidgetState;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;
    use std::time::Duration;

    const LAUNCHER: &str = "shared://🔎️launcher/🔣️.json";
    const WORKSPACE: &str = "shared://🎮️registry/🏗️workspace.json";

    /// ✅️ A fact the view must hold.
    fn expect(holds: bool, message: impl FnOnce() -> String) -> Result<(), String> { if holds { Ok(()) } else { Err(message()) } }

    /// 🗂️ An object of members in the order given.
    fn object(members: Vec<(&str, Json)>) -> Json { Json::Object(members.into_iter().map(|(name, value)| (name.to_string(), value)).collect()) }

    /// 🔖️ A passed check.
    fn passed(facts: Vec<(&str, bool)>) -> Outcome { Outcome::projection(object(facts.into_iter().map(|(name, value)| (name, Json::Bool(value))).collect())) }

    /// 🏗️ The registry the launcher vectors describe.
    fn registry(ctx: &Context<'_>) -> Result<Arc<Registry>, String> {
        let facts: Facts = serde_json::from_str(&ctx.input_json(LAUNCHER)?.get("workspace").ok_or("no workspace")?.to_string()).map_err(|error| error.to_string())?;
        Ok(Arc::new(Registry::build(Path::new("workspace"), &facts)))
    }

    /// 🖥️ A connected dashboard of the given size and language below the work directory.
    fn view(ctx: &Context<'_>, size: Size, preferences: Preferences) -> Result<(Dashboard, Tui), String> {
        let mut tui = Tui::new(size, Theme::new(AppearanceName::Dark));
        let root = ctx.work_dir.join("workspace");
        std::fs::create_dir_all(&root).map_err(|error| error.to_string())?;
        let mut dashboard = Dashboard::new(&mut tui, root, preferences, ctx.work_dir.join("unused-dashboard-preferences"), false);
        connect(&mut dashboard);
        dashboard.link = Link::offline();
        dashboard.state = LinkState::Connected;
        dashboard.set_registry(&mut tui, registry(ctx)?);
        dashboard.frame(&mut tui);
        Ok((dashboard, tui))
    }

    /// 🌐️ The language of a preference.
    fn language(code: &str) -> Preferences { Preferences { language: Some(code.into()), ..Default::default() } }

    /// 🔑️ A typed character.
    fn key(character: char) -> Event { Event::Key(KeyEvent { key: Key::Char(character), mods: 0 }) }

    /// 🔑️ A named key.
    fn named(key: Key) -> Event { Event::Key(KeyEvent { key, mods: 0 }) }

    /// 🔑️ A character with Ctrl held.
    fn ctrl(character: char) -> Event { Event::Key(KeyEvent { key: Key::Char(character), mods: mods::CTRL }) }

    /// 🖱️ A button press at a position.
    fn click(button: MouseButton, pos: Pos) -> Event { Event::Mouse(MouseEvent { kind: MouseKind::Down(button), pos, mods: 0, clicks: 1 }) }

    /// ⌨️ Feeds the events one by one, painting after each.
    fn press(dashboard: &mut Dashboard, tui: &mut Tui, events: &[Event]) -> Flow {
        let mut flow = Flow::Continue;
        for event in events { flow = dashboard.handle(tui, event); dashboard.frame(tui); }
        flow
    }

    /// 📇️ A session of a task.
    fn session(id: &str, subject: &str, status: SessionStatus, code: Option<i32>) -> SessionInfo {
        let label = TaskLabel { verb: "test".into(), owner: vec!["quiz".into()], subject: subject.into(), qualifier: String::new(), parameters: Vec::new(), members: 0 };
        SessionInfo { session_id: id.into(), command: SessionCommand { cmd: "bun".into(), args: vec!["repo".into(), "run".into(), "x".into()], cwd: "workspace".into(), cols: 80, rows: 24, label, ..Default::default() }, status, pid: Some(42), code, ..Default::default() }
    }

    /// 🚀️ The processes the dashboard asked the daemon to start.
    fn spawned(dashboard: &Dashboard) -> usize {
        dashboard.link.pending.iter().map(|message| if let ClientMsg::SpawnGroup { members, requires, .. } = message { requires.len() + members.len() } else { 0 }).sum()
    }

    /// 📋️ The tasks list keeps its selection on the same task and shows a status per row.
    pub fn tasks_list_keeps_selection(ctx: &Context<'_>) -> Result<Outcome, String> {
        let (mut dashboard, mut tui) = view(ctx, Size { width: 160, height: 48 }, language("en"))?;
        dashboard.update_session(&mut tui, session("b", "hub", SessionStatus::Running, None));
        dashboard.update_session(&mut tui, session("d", "quiz", SessionStatus::Running, None));
        press(&mut dashboard, &mut tui, &[ctrl('b'), key('h')]);
        let overview = dashboard.focused_index(&tui);
        expect(matches!(dashboard.windows[overview].body, Body::Overview), || "the overview did not open".into())?;
        let rows: Vec<String> = dashboard.windows[overview].pane.rows.iter().map(|(text, _)| text.clone()).collect();
        expect(rows.iter().any(|row| row.contains("test hub")) && rows.iter().any(|row| row.contains("test quiz")), || format!("the overview lacks the tasks: {rows:?}"))?;
        dashboard.windows[overview].pane.selected = rows.len() - 1;
        dashboard.update_session(&mut tui, session("a", "aaa", SessionStatus::Running, None));
        dashboard.update_session(&mut tui, session("d", "quiz", SessionStatus::Exited, Some(0)));
        dashboard.frame(&mut tui);
        let window = &dashboard.windows[overview];
        let stays = matches!(window.pane.current(), Some(RowAction::Session(id)) if id == "d");
        let statuses = match &tui.scene.node(window.list).content { NodeContent::Widget(WidgetState::List(list)) => list.statuses.clone(), _ => Vec::new() };
        expect(stays, || "the selection left task d".into())?;
        expect(statuses.contains(&Some(Status::Success)) && statuses.contains(&Some(Status::Running)), || format!("{statuses:?}"))?;
        Ok(passed(vec![("selectionStays", stays), ("statusPerRow", true)]))
    }

    /// 📖️ The usage text lists the keys of the keymap in each language.
    pub fn usage_text_follows_keymap(_: &Context<'_>) -> Result<Outcome, String> {
        let english = semio_framework_repo_dashboard_terminal::help_text(&language("en"));
        let german = semio_framework_repo_dashboard_terminal::help_text(&language("de"));
        expect(english.contains("split right") && english.contains("Ctrl+B"), || "the English usage lacks the keymap".into())?;
        expect(german.contains("rechts teilen") && german.contains("Nach der Präfixtaste"), || "the German usage lacks the keymap".into())?;
        expect(english.lines().next() == german.lines().next(), || "the header differs between the languages".into())?;
        Ok(passed(vec![("english", true), ("german", true), ("sameHeader", true)]))
    }

    /// 📏️ The hints fit whole at eighty columns, armed and idle.
    pub fn hints_fit_eighty_columns(ctx: &Context<'_>) -> Result<Outcome, String> {
        for code in ["en", "de"] {
            let (mut dashboard, mut tui) = view(ctx, Size { width: 80, height: 24 }, language(code))?;
            for armed in [false, true] {
                dashboard.armed = armed;
                dashboard.frame(&mut tui);
                let hints = dashboard.footer_hints(&tui);
                expect(hints.len() >= 3, || format!("{code}: only {} hints", hints.len()))?;
                let rendered = tui.render_full().0;
                if let Some(cut) = hints.iter().find(|hint| !rendered.contains(&hint.label)) { return Err(format!("{code} armed={armed}: {} missing from the footer", cut.label)); }
            }
        }
        Ok(passed(vec![("wholeInBothLanguages", true)]))
    }

    /// 🖱️ The confirmation is operable with the mouse.
    pub fn confirmation_by_mouse(ctx: &Context<'_>) -> Result<Outcome, String> {
        let (mut dashboard, mut tui) = view(ctx, Size { width: 160, height: 48 }, language("en"))?;
        press(&mut dashboard, &mut tui, &[ctrl('b'), key('n')]);
        press(&mut dashboard, &mut tui, &"ticket.close".chars().map(key).collect::<Vec<_>>());
        press(&mut dashboard, &mut tui, &[named(Key::Enter), named(Key::PageDown), named(Key::Enter)]);
        let index = dashboard.focused_index(&tui);
        expect(matches!(&dashboard.windows[index].body, Body::Launcher(launcher) if launcher.stage() == semio_framework_repo_dashboard_launcher::Stage::Confirm), || "the launcher is not awaiting confirmation".into())?;
        expect(spawned(&dashboard) == 0, || "a command started before the confirmation".into())?;
        tui.render();
        let rect = tui.scene.rect(dashboard.windows[index].list);
        let at = |row: u16| click(MouseButton::Left, Pos { x: rect.x + 2, y: rect.y + row });
        press(&mut dashboard, &mut tui, &[at(0)]);
        expect(spawned(&dashboard) == 0, || "clicking a preview row started the command".into())?;
        let row = match &tui.scene.node(dashboard.windows[index].list).content { NodeContent::Widget(WidgetState::List(list)) => list.items.iter().position(|line| line.contains("[ Start ]")), _ => None }.ok_or("no visible start action")?;
        press(&mut dashboard, &mut tui, &[at(row as u16)]);
        let started = spawned(&dashboard);
        expect(started == 1, || format!("the confirmed command started {started} processes"))?;
        Ok(passed(vec![("previewClickStartsNothing", true), ("startClickStartsOnce", true)]))
    }

    /// 🎞️ Repainting is incremental and follows typing.
    pub fn repaint_is_incremental(ctx: &Context<'_>) -> Result<Outcome, String> {
        let (mut dashboard, mut tui) = view(ctx, Size { width: 160, height: 48 }, language("en"))?;
        expect(!tui.render().0.is_empty(), || "the first paint drew nothing".into())?;
        dashboard.frame(&mut tui);
        expect(tui.render().0.is_empty(), || "an unchanged screen painted".into())?;
        press(&mut dashboard, &mut tui, &[ctrl('b'), key('n')]);
        let _ = tui.render();
        press(&mut dashboard, &mut tui, &[key('z'), key('q')]);
        let patch = tui.render().0;
        expect(patch.contains("zq") && patch.len() < 4000, || format!("{} bytes painted", patch.len()))?;
        Ok(passed(vec![("firstPaint", true), ("unchangedIsEmpty", true), ("typingIsSmall", true)]))
    }

    /// 🖱️ The right button opens a context menu whose rows act on the window.
    pub fn right_button_menu(ctx: &Context<'_>) -> Result<Outcome, String> {
        let (mut dashboard, mut tui) = view(ctx, Size { width: 160, height: 48 }, language("en"))?;
        dashboard.update_session(&mut tui, session("task", "quiz", SessionStatus::Running, None));
        dashboard.focus_window(&mut tui, 1);
        dashboard.frame(&mut tui);
        let rect = tui.scene.rect(dashboard.windows[1].list);
        let at = Pos { x: rect.x + 2, y: rect.y + 2 };
        press(&mut dashboard, &mut tui, &[click(MouseButton::Right, at)]);
        expect(tui.overlays().len() == 1 && dashboard.menu.is_some(), || "the menu did not open".into())?;
        press(&mut dashboard, &mut tui, &[named(Key::Esc)]);
        expect(tui.overlays().is_empty() && dashboard.menu.is_none() && dashboard.input_mode, || "escape did not close the menu".into())?;
        press(&mut dashboard, &mut tui, &[click(MouseButton::Right, at), named(Key::Down), named(Key::Enter)]);
        expect(tui.overlays().is_empty() && !dashboard.input_mode, || "the second row did not toggle the terminal input".into())?;
        Ok(passed(vec![("opens", true), ("escapeCloses", true), ("secondRowTogglesInput", true)]))
    }

    /// 🏗️ Writes the files of the workspace vectors below a root.
    fn materialise(ctx: &Context<'_>, root: &Path) -> Result<(), String> {
        let document = ctx.input_json(WORKSPACE)?;
        for file in document.array("files") {
            let target = file.str("path").split('/').fold(root.to_path_buf(), |path, part| path.join(part));
            std::fs::create_dir_all(target.parent().ok_or("no parent")?).map_err(|error| error.to_string())?;
            let text = file.get("json").map_or_else(|| file.str("text"), |json| json.to_string());
            std::fs::write(target, text).map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    /// 🔎️ Discovery publishes the known commands first, finishes with the walk and a cancelled one returns nothing.
    pub fn discovery_does_not_block(ctx: &Context<'_>) -> Result<Outcome, String> {
        use semio_framework_repo_dashboard_inventory::{discover_with_catalog, start_at, Phase, Update};
        let root: PathBuf = ctx.work_dir.join("discovery");
        materialise(ctx, &root)?;
        let job = start_at(root.clone(), root.join(".snapshot/commands.json"), false);
        let (mut phases, mut known, mut finished) = (Vec::new(), Vec::<String>::new(), false);
        while let Ok(update) = job.receiver.recv_timeout(Duration::from_secs(30)) {
            match update {
                Update::Ready(rows, phase) => {
                    if phase == "known" && known.is_empty() { known = rows.iter().map(|row| row.leaf.id.clone()).collect(); }
                    phases.push(phase);
                }
                Update::Finished => { finished = true; break; }
                Update::Failed(error) => return Err(error),
            }
        }
        expect(finished, || "the discovery never finished".into())?;
        expect((phases.first().map(String::as_str), phases.last().map(String::as_str)) == (Some("known"), Some("complete")), || format!("{phases:?}"))?;
        expect(["workspace:dev", "workspace:build"].iter().all(|id| known.iter().any(|row| row == id)), || format!("{known:?}"))?;
        expect(!known.iter().any(|row| row == "hub:dev"), || "a child command did not wait for the walk".into())?;
        expect(job.progress.phase() == Phase::Complete && job.registry().is_some_and(|registry| registry.find("hub:dev").is_some()), || "the walk did not complete".into())?;
        let cancelled = AtomicBool::new(true);
        let seeded = discover_with_catalog(&root, &cancelled, Some(&root.join("catalog")));
        expect(seeded.find("workspace:build").is_some() && seeded.find("hub:dev").is_none(), || "a cancelled discovery did not fall back to the seed".into())?;
        Ok(passed(vec![("knownFirst", true), ("walkFollows", true), ("cancelledFallsBackToSeed", true)]))
    }

    /// ⚙️ Preferences pre-select only the parameters a command offers.
    pub fn preferences_preselect_parameters(ctx: &Context<'_>) -> Result<Outcome, String> {
        let registry = registry(ctx)?;
        let preferences = Preferences { language: Some("de".into()), renderer: "wgpu-wasm".into(), ..Default::default() };
        let playground = registry.find("playground:puzzle3d").ok_or("no playground")?;
        let defaults = preferences.launch_defaults(&registry.parameters(playground));
        expect(defaults.contains(&("renderer".to_string(), "wgpu-wasm".to_string())) && defaults.contains(&("language".to_string(), "de".to_string())), || format!("{defaults:?}"))?;
        let quiz = registry.find("@fx/quiz:test").ok_or("no quiz command")?;
        expect(preferences.launch_defaults(&registry.parameters(quiz)).is_empty(), || "a command without parameters got defaults".into())?;
        Ok(passed(vec![("offeredAreSelected", true), ("unofferedAreNot", true)]))
    }
}

/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("tasks-list-keeps-selection", subject::tasks_list_keeps_selection)
        .subject("usage-text-follows-keymap", subject::usage_text_follows_keymap)
        .subject("hints-fit-eighty-columns", subject::hints_fit_eighty_columns)
        .subject("confirmation-by-mouse", subject::confirmation_by_mouse)
        .subject("repaint-is-incremental", subject::repaint_is_incremental)
        .subject("right-button-menu", subject::right_button_menu)
        .subject("discovery-does-not-block", subject::discovery_does_not_block)
        .subject("preferences-preselect-parameters", subject::preferences_preselect_parameters);
    built
}
