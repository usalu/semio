//! 🔎️ Rust side of the dashboard source-discovery case: the subject half drives the real registry crate (owner index, bounded suggestions, cancellation, refresh) and the real launcher state machine (accepting suggestions, adopting a replaced registry) over a materialised copy of the shared vector.
//! The subject half is gated behind the `sut` feature so the oracle role never compiles the implementation under test.
//! The Windows reparse-point attribute table of the vector has no public seam in the crate and stays covered by the crate's unit tests.
//!
//! @see ./🥒️.feature
//! @see ../../🎮️registry/🔎️source-discovery/🦀️.rs
//! @see ../../🖥️terminal/🚀️launcher/🦀️.rs

use semio_repo_test_host::Adapter;

//#region 🔖️Vocabulary

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_framework_repo_dashboard_launcher::{Input, LauncherState, Stage};
    use semio_framework_repo_dashboard_preferences::Preferences;
    use semio_framework_repo_dashboard_registry::{Facts, Locale, Parameter, ProjectFacts, Registry, Suggestions};
    use semio_ui_tui_widgets::widget::WidgetState;
    use std::path::{Path, PathBuf};
    use std::sync::{atomic::AtomicBool, Arc};
    use std::time::{Duration, Instant};

    const VECTOR: &str = "shared://🔎️source-discovery/🔣️.json";
    const SCHEMA: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/🔎️source-discovery/🔣️.json";

    fn text(value: &Json) -> String { if let Json::String(text) = value { text.clone() } else { String::new() } }
    fn flag(value: &Json, key: &str) -> bool { matches!(value.get(key), Some(Json::Bool(true))) }
    fn option(value: &Json, key: &str) -> Option<String> { if let Some(Json::String(text)) = value.get(key) { Some(text.clone()) } else { None } }
    fn strings(value: &Json, key: &str) -> Vec<String> { value.array(key).iter().map(text).collect() }
    fn list(items: Vec<String>) -> Json { Json::Array(items.into_iter().map(Json::String).collect()) }
    fn maybe(value: Option<String>) -> Json { value.map_or(Json::Null, Json::String) }
    fn object(entries: Vec<(&str, Json)>) -> Json { Json::Object(entries.into_iter().map(|(key, value)| (key.to_string(), value)).collect()) }
    fn number(value: &Json, key: &str) -> usize { if let Some(Json::Number(number)) = value.get(key) { *number as usize } else { 0 } }

    fn policy(ctx: &Context) -> Result<Json, String> {
        let schema = semio_repo_test_host::parse_json(&std::fs::read_to_string(ctx.repo_root.join(SCHEMA)).map_err(|error| error.to_string())?)?;
        schema.get("$defs").and_then(|defs| defs.get("Policy")).and_then(|policy| policy.get("const")).cloned().ok_or_else(|| "the source discovery schema has no policy".to_string())
    }

    fn tools(source: &str) -> String {
        let script = format!(r#"{{"id":"script","kind":"text","required":true,"suggestions":{{"source":"{source}","projectParameter":"project","directoryParameter":"directory"}}}}"#);
        format!(r#"{{"id":"{source}","command":["bun","{{script}}","{{project}}","{{directory}}"],"parameters":[{{"id":"project","kind":"text","suggestions":{{"source":"projects"}}}},{script},{{"id":"directory","kind":"text"}}]}}"#)
    }

    fn manifest(name: &str, tools: Option<&str>) -> String {
        match tools {
            Some(tools) => format!(r#"{{"name":"{name}","targets":{{}},"metadata":{{"semio":{{"dashboard":{{"tools":[{tools}]}}}}}}}}"#),
            None => format!(r#"{{"name":"{name}","targets":{{}}}}"#),
        }
    }

    fn write(path: &Path, content: &str) -> Result<(), String> {
        if path.as_os_str().to_string_lossy().encode_utf16().count() > 256 { return Err(format!("portable fixture path capacity exceeded: {}", path.display())); }
        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|error| format!("cannot create {}: {error}", parent.display()))?; }
        std::fs::write(path, content).map_err(|error| format!("cannot write {}: {error}", path.display()))
    }

    #[cfg(unix)]
    fn link(target: &Path, at: &Path) -> Result<(), String> { std::os::unix::fs::symlink(target, at).map_err(|error| error.to_string()) }
    #[cfg(windows)]
    fn link(target: &Path, at: &Path) -> Result<(), String> { std::os::windows::fs::symlink_dir(target, at).map_err(|error| error.to_string()) }

    fn workspace(ctx: &Context, corpus: &Json, name: &str, tools: &str, extra: &[String]) -> Result<PathBuf, String> {
        let root = ctx.work_dir.join(name);
        let outside = ctx.work_dir.join(format!("{name}-outside"));
        for path in [&root, &outside] { let _ = std::fs::remove_dir_all(path); }
        for row in corpus.array("files") { write(&root.join(row.str("path")), &row.str("text"))?; }
        for path in extra { write(&root.join(path), "console.log(\"extra\");")?; }
        for project in corpus.array("projects") {
            let (id, directory) = (project.str("id"), project.str("root"));
            if id != "linked" { write(&root.join(&directory).join("📋️project.json"), &manifest(&id, if id == "workspace" { Some(tools) } else { None }))?; }
        }
        write(&outside.join("📜️script.ts"), "outside")?;
        write(&outside.join("nested").join("📜️script.ts"), "outside nested owner")?;
        write(&outside.join("nested").join("📋️project.json"), &manifest("linked", None))?;
        link(&outside, &root.join("app").join("junction"))?;
        Ok(root)
    }

    fn discover(root: &Path) -> Registry { semio_framework_repo_dashboard_inventory::discover_with_catalog(root, &AtomicBool::new(false), Some(&root.join("catalog"))) }

    fn parameter(registry: &Registry, tool: &str, id: &str) -> Result<Parameter, String> {
        let entry = registry.entries().iter().find(|entry| entry.id == format!("tool:workspace/{tool}")).ok_or_else(|| format!("no tool {tool}"))?;
        registry.parameters(entry).into_iter().find(|parameter| parameter.id == id).ok_or_else(|| format!("no parameter {id} on {tool}"))
    }

    fn settled(registry: &Registry, parameter: &Parameter, project: Option<&str>, query: &str, session: u64) -> Result<Suggestions, String> {
        let chosen: Vec<(String, String)> = project.map(|project| ("project".to_string(), project.to_string())).into_iter().collect();
        let until = Instant::now() + Duration::from_secs(120);
        loop {
            let page = registry.suggestions(parameter, &chosen, query, session);
            if !page.scanning { return Ok(page); }
            if Instant::now() > until { return Err("the source index did not settle".to_string()); }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn values(page: &Suggestions) -> Vec<String> { page.values.iter().map(|row| row.value.clone()).collect() }

    pub fn search(ctx: &Context) -> Result<Outcome, String> {
        let corpus = ctx.input_json(VECTOR)?;
        let tool = |source: &str| tools(source);
        let root = workspace(ctx, &corpus, "search", &["scripts", "tests", "configs"].map(tool).join(","), &[])?;
        let registry = discover(&root);
        let mut rows = Vec::new();
        for (index, row) in corpus.array("cases").iter().enumerate() {
            let source = row.str("source");
            let id = if source == "projects" { "project" } else { "script" };
            let page = settled(&registry, &parameter(&registry, if source == "projects" { "scripts" } else { &source }, id)?, option(row, "project").as_deref(), &row.str("query"), index as u64 + 1)?;
            registry.release_suggestions(index as u64 + 1);
            let got = (values(&page), page.values.iter().map(|row| row.project.clone()).collect::<Vec<_>>(), page.values.iter().map(|row| row.directory.clone()).collect::<Vec<_>>());
            rows.push(object(vec![("index", Json::Number(index as f64)), ("source", Json::String(source)), ("project", maybe(option(row, "project"))), ("query", Json::String(row.str("query"))), ("values", list(got.0)), ("projects", list(got.1)), ("directories", list(got.2))]));
        }
        let tests = settled(&registry, &parameter(&registry, "tests", "script")?, None, "", 90)?;
        registry.release_suggestions(90);
        Ok(Outcome::projection(object(vec![("cases", Json::Array(rows)), ("tests", list(values(&tests)))])))
    }

    pub fn boundaries(ctx: &Context) -> Result<Outcome, String> {
        let corpus = ctx.input_json(VECTOR)?;
        let limits = policy(ctx)?;
        let root = workspace(ctx, &corpus, "boundaries", &tools("scripts"), &[])?;
        let registry = discover(&root);
        let scripts = parameter(&registry, "scripts", "script")?;
        let everything = settled(&registry, &scripts, None, "", 1)?;
        let linked = settled(&registry, &scripts, Some("linked"), "", 2)?;
        let app = settled(&registry, &scripts, Some("app"), "", 3)?;
        for session in 1..=3 { registry.release_suggestions(session); }
        let paths = corpus.array("rootPaths");
        let facts = Facts { projects: paths.iter().enumerate().map(|(index, row)| ProjectFacts { name: format!("p{index}"), root: row.str("path"), ..Default::default() }).collect(), ..Default::default() };
        let rooted = Registry::build(&root, &facts);
        let named = settled(&rooted, &parameter(&registry, "scripts", "project")?, None, "", 4)?;
        rooted.release_suggestions(4);
        let accepted: Vec<Json> = paths.iter().enumerate().map(|(index, row)| object(vec![("path", Json::String(row.str("path"))), ("accepted", Json::Bool(named.values.iter().any(|name| name.value == format!("p{index}"))))])).collect();
        let big = format!("{}import {{test}} from 'bun:test';", " ".repeat(number(&limits, "maximumSourceBytes") + 1));
        write(&root.join("app").join("late.ts"), &big)?;
        let late = settled(&registry, &parameter(&registry, "tests", "script")?, Some("app"), "", 5)?;
        registry.release_suggestions(5);
        let capped = workspace(ctx, &corpus, "capped", &tools("scripts"), &(0..number(&limits, "maximumResults") + 8).map(|index| format!("app/many/n{index:03}/📜️script.ts")).collect::<Vec<_>>())?;
        let many = discover(&capped);
        let page = settled(&many, &parameter(&many, "scripts", "script")?, Some("app"), "many", 6)?;
        many.release_suggestions(6);
        let long = settled(&registry, &scripts, None, &"app ".repeat(10000), 7)?;
        registry.release_suggestions(7);
        Ok(Outcome::projection(object(vec![
            ("scripts", list(values(&everything))),
            ("linkedValues", list(values(&linked))),
            ("appScripts", list(values(&app))),
            ("rootPaths", Json::Array(accepted)),
            ("oversizedSourceTruncated", Json::Bool(late.truncated)),
            ("resultCap", Json::Number(page.values.len() as f64)),
            ("resultsTruncated", Json::Bool(page.truncated)),
            ("queryTruncated", Json::Bool(long.truncated)),
        ])))
    }

    pub fn sharing(ctx: &Context) -> Result<Outcome, String> {
        let corpus = ctx.input_json(VECTOR)?;
        let root = workspace(ctx, &corpus, "sharing", &tools("scripts"), &[])?;
        let registry = discover(&root);
        let script = parameter(&registry, "scripts", "script")?;
        let chosen = vec![("project".to_string(), "app".to_string())];
        let _ = settled(&registry, &script, Some("app"), "", 100)?;
        let _ = registry.suggestions(&script, &chosen, "", 101);
        registry.cancel_suggestions(100);
        let cancelled = registry.suggestions(&script, &chosen, "", 100).cancelled;
        let other = registry.suggestions(&script, &chosen, "", 101).cancelled;
        registry.release_suggestions(100);
        let later = registry.suggestions(&script, &chosen, "", 102).cancelled;
        registry.refresh_suggestions(&script, &chosen, 101);
        let refreshed = settled(&registry, &script, Some("app"), "", 101)?;
        write(&root.join("app").join("new").join("📜️script.ts"), "new")?;
        let until = Instant::now() + Duration::from_secs(120);
        let observed = loop {
            let page = registry.suggestions(&script, &chosen, "new", 101);
            if page.values.iter().any(|row| row.value == "app/new/📜️script.ts") { break true; }
            if Instant::now() > until { break false; }
            std::thread::sleep(Duration::from_millis(20));
        };
        for session in [100, 101, 102] { registry.release_suggestions(session); }
        let fresh = settled(&registry, &script, Some("app"), "", 103)?;
        registry.release_suggestions(103);
        Ok(Outcome::projection(object(vec![
            ("cancelledFormSeesCancellation", Json::Bool(cancelled)),
            ("otherFormKeepsDiscovering", Json::Bool(!other && !refreshed.cancelled)),
            ("laterFormInheritsNothing", Json::Bool(!later && !fresh.cancelled)),
            ("changeInvalidatesIndex", Json::Bool(observed)),
        ])))
    }

    struct Drive { state: LauncherState, widget: WidgetState }

    impl Drive {
        fn open(registry: Arc<Registry>, tool: &str) -> Drive {
            let mut state = LauncherState::new(Preferences { language: Some("en".into()), ..Default::default() }, Locale::En);
            state.set_registry(registry);
            state.set_page(40);
            let widget = WidgetState::Tree(state.rebuild_tree(None));
            let mut drive = Drive { state, widget };
            drive.state.open_with(&format!("tool:workspace/{tool}"), "script", String::new());
            drive
        }
        fn key(&mut self, input: Input) { self.state.apply(&mut self.widget, input); }
        fn typed(&mut self, text: &str) { for character in text.chars() { self.key(Input::Char(character)); } }
        fn goto(&mut self, slot: usize) { self.key(Input::First); for _ in 0..slot { self.key(Input::Down); } }
        fn replace(&mut self, slot: usize, text: &str) { self.goto(slot); self.key(Input::Clear); self.typed(text); }
        fn lines(&self) -> Vec<(bool, String, Option<String>)> {
            self.state.screen().items.iter().filter_map(|line| {
                let focused = line.starts_with('▸');
                let line = line.trim_start_matches(|character| character == '▸' || character == ' ');
                if let Some(rest) = line.strip_prefix("[x] ").map(|rest| (rest, true)).or_else(|| line.strip_prefix("[ ] ").map(|rest| (rest, false))) {
                    return Some((focused, rest.0.split_whitespace().next()?.to_string(), rest.1.then(|| "true".to_string())));
                }
                let (id, rest) = line.split_once(": ")?;
                if id.is_empty() || !id.chars().all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '-') { return None; }
                let rest = if rest.ends_with(')') && rest.contains(" (") && !rest.starts_with('‹') { rest.rsplit_once(" (").map_or(rest, |split| split.0) } else { rest };
                let value = if let Some(inner) = rest.strip_prefix('‹') { inner.split('›').next().map(str::to_string) } else if rest.starts_with('(') && rest.ends_with(')') { None } else { Some(rest.to_string()) };
                Some((focused, id.to_string(), value))
            }).collect()
        }
        fn field(&self, id: &str) -> Option<String> { self.lines().into_iter().find(|line| line.1 == id).and_then(|line| line.2) }
        fn focused(&self) -> Option<String> { self.lines().into_iter().find(|line| line.0).map(|line| line.1) }
        fn accept(&mut self, slot: usize, query: &str) -> Result<(), String> {
            self.replace(slot, query);
            let from = self.focused();
            let until = Instant::now() + Duration::from_secs(120);
            while self.focused() == from {
                self.key(Input::SuggestAccept);
                if Instant::now() > until { return Err(format!("no suggestion accepted for {query}")); }
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(())
        }
    }

    pub fn choosing(ctx: &Context) -> Result<Outcome, String> {
        let corpus = ctx.input_json(VECTOR)?;
        let selections = corpus.array("selectionCases");
        let extra: Vec<String> = selections.iter().flat_map(|row| [row.str("first"), row.str("second")]).collect();
        let root = workspace(ctx, &corpus, "choosing", &tools("scripts"), &extra)?;
        let registry = Arc::new(discover(&root));
        let mut chosen = Vec::new();
        for (index, row) in selections.iter().enumerate() {
            let mut drive = Drive::open(registry.clone(), "scripts");
            drive.accept(1, &row.str("first"))?;
            if let Some(manual) = option(row, "manual") { drive.replace(2, &manual); }
            drive.accept(1, &row.str("second"))?;
            chosen.push(object(vec![("index", Json::Number(index as f64)), ("project", maybe(drive.field("project"))), ("directory", maybe(drive.field("directory")))]));
        }
        let mut changed = Vec::new();
        for (index, row) in corpus.array("projectChanges").iter().enumerate() {
            let mut drive = Drive::open(registry.clone(), "scripts");
            drive.accept(1, "app/📜️script.ts")?;
            if let Some(manual) = option(row, "manualDirectory") { drive.replace(2, &manual); }
            if let Some(manual) = option(row, "manualScript") { drive.replace(1, &manual); }
            drive.replace(0, "nested");
            let (script, directory) = (drive.field("script"), drive.field("directory"));
            drive.accept(1, "app/nested/📜️script.ts")?;
            changed.push(object(vec![("index", Json::Number(index as f64)), ("scriptAfterProject", maybe(script)), ("directoryAfterProject", maybe(directory)), ("directoryAfterSelection", maybe(drive.field("directory")))]));
        }
        Ok(Outcome::projection(object(vec![("selections", Json::Array(chosen)), ("projectChanges", Json::Array(changed))])))
    }

    fn declared(entry: &Json) -> String {
        let parameters: Vec<String> = entry.array("parameters").iter().map(|parameter| {
            let id = parameter.str("id");
            let suggestions = match id.as_str() {
                "project" => r#","suggestions":{"source":"projects"}"#.to_string(),
                "script" => r#","suggestions":{"source":"scripts","projectParameter":"project","directoryParameter":"directory"}"#.to_string(),
                _ => String::new(),
            };
            let values: Vec<String> = parameter.array("values").iter().map(|value| format!(r#"{{"id":"{}"}}"#, text(value))).collect();
            let values = if values.is_empty() { String::new() } else { format!(r#","values":[{}]"#, values.join(",")) };
            format!(r#"{{"id":"{id}","kind":"{}","required":{}{suggestions}{values}}}"#, parameter.str("kind"), flag(parameter, "required"))
        }).collect();
        let placeholders: Vec<String> = entry.array("parameters").iter().map(|parameter| format!("\"{{{}}}\"", parameter.str("id"))).collect();
        format!(r#"{{"id":"{}","command":["bun"{}],"parameters":[{}]}}"#, entry.str("id"), placeholders.iter().map(|word| format!(",{word}")).collect::<String>(), parameters.join(","))
    }

    pub fn adopting(ctx: &Context) -> Result<Outcome, String> {
        let corpus = ctx.input_json(VECTOR)?;
        let mut rows = Vec::new();
        for (index, row) in corpus.array("registryChanges").iter().enumerate() {
            let (before, after) = (row.get("before").cloned().unwrap_or(Json::Null), row.array("after"));
            let fields = before.array("fields");
            let current = object(vec![("id", Json::String(before.str("id"))), ("parameters", Json::Array(fields.iter().map(|field| field.get("parameter").cloned().unwrap_or(Json::Null)).collect()))]);
            let (first, second) = (workspace(ctx, &corpus, &format!("before-{index}"), &declared(&current), &[])?, workspace(ctx, &corpus, &format!("after-{index}"), &after.iter().map(declared).collect::<Vec<_>>().join(","), &[])?);
            let (previous, next) = (Arc::new(discover(&first)), Arc::new(discover(&second)));
            let mut drive = Drive::open(previous.clone(), &before.str("id"));
            for (slot, field) in fields.iter().enumerate() {
                let (parameter, value, suggested) = (field.get("parameter").cloned().unwrap_or(Json::Null), option(field, "value"), flag(field, "suggested"));
                let id = parameter.str("id");
                match (value, suggested, id.as_str()) {
                    (Some(value), true, "project" | "script") => drive.accept(slot, &value)?,
                    (Some(value), false, _) if parameter.str("kind") == "text" => drive.replace(slot, &value),
                    (Some(value), false, _) if parameter.str("kind") == "choice" => { drive.goto(slot); for _ in 0..=parameter.array("values").len() { if drive.field(&id).as_deref() == Some(value.as_str()) { break; } drive.key(Input::Right); } }
                    _ => {}
                }
            }
            if flag(row, "sameRegistry") { drive.state.set_locale(Locale::De); drive.state.set_registry(previous); } else { drive.state.set_registry(next); }
            let open = drive.state.stage() != Stage::Browse;
            let shown = if open { drive.lines().into_iter().map(|line| object(vec![("id", Json::String(line.1)), ("value", maybe(line.2))])).collect() } else { Vec::new() };
            rows.push(object(vec![("id", Json::String(row.str("id"))), ("open", Json::Bool(open)), ("stage", Json::String(format!("{:?}", drive.state.stage()))), ("fields", Json::Array(shown))]));
        }
        Ok(Outcome::projection(Json::Array(rows)))
    }
}

//#endregion 🔖️Vocabulary

//#region 🔖️Registration

/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    let adapter = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let adapter = adapter
        .subject("search-current-owners-and-source-files", subject::search)
        .subject("physical-source-boundaries-and-bounded-discovery", subject::boundaries)
        .subject("shared-index-keeps-cancellation-private", subject::sharing)
        .subject("choosing-a-source-keeps-working-directory-control", subject::choosing)
        .subject("open-form-adopts-the-current-registry", subject::adopting);
    adapter
}

//#endregion 🔖️Registration
