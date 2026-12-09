//! ⚙️ Subject adapter of the preferences case: the preferences crate of the dashboard and its language chooser answer in the projection shapes of the TypeScript oracle.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the oracle adapter (Ajv, an independent journal and an independent language resolver), whose projections these are
//! @see ../../⚙️preferences/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_framework_repo_dashboard_core::args::parse as arguments;
    use semio_framework_repo_dashboard_preferences::{append, append_cancellable, apply_arguments, language, load_in, local_path, replay, Change, Preferences};
    use semio_repo_test_host::{parse_json, Context, Json, Outcome};
    use semio_ui_tui_core::event::{Event, Key, KeyEvent};
    use semio_ui_tui_core::geometry::Size;
    use semio_ui_tui_core::theme::Theme;
    use semio_ui_tui_terminal::ansi::AnsiPatch;
    use semio_ui_tui_terminal::backend::{detect_capabilities, Capabilities, TerminalBackend, Waker};
    use std::collections::VecDeque;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::AtomicBool;
    use semio_ui_styling::appearance::AppearanceName;

    const PREFERENCES: &str = "shared://⚙️preferences/🔣️.json";
    const LANGUAGE_CHOICE: &str = "shared://🌐️language/🔣️.json";
    const LANGUAGE_VECTORS: &str = "🧰️framework/🔨️modules/⚙️runtime/🗣️language/🧪️tests/🔣️.json";
    const LIMIT: u64 = 1024 * 1024;

    /// 🔤️ A text value.
    fn text(value: &str) -> Json { Json::String(value.to_string()) }

    /// 🗂️ An object of members in the order given.
    fn object(members: Vec<(&str, Json)>) -> Json { Json::Object(members.into_iter().map(|(name, value)| (name.to_string(), value)).collect()) }

    /// 🔤️ A text or null.
    fn optional(value: Option<&str>) -> Json { value.map_or(Json::Null, text) }

    /// 🧮️ The members of an array value.
    fn list(value: Option<&Json>) -> Vec<Json> { if let Some(Json::Array(items)) = value { items.clone() } else { Vec::new() } }

    /// 🔡️ The string a JSON value holds.
    fn string(value: &Json) -> String { if let Json::String(text) = value { text.clone() } else { String::new() } }

    /// 📦️ Preferences in the order the vectors state them, binding ids sorted.
    fn shape(preferences: &Preferences) -> Json {
        object(vec![
            ("language", optional(preferences.language.as_deref())),
            ("appearance", text(&preferences.appearance)),
            ("terminology", text(&preferences.terminology)),
            ("renderer", text(&preferences.renderer)),
            ("layout", text(&preferences.layout)),
            ("prefix", text(&preferences.prefix)),
            ("bindings", Json::Object(preferences.bindings.iter().map(|(id, keys)| (id.clone(), Json::Array(keys.iter().map(|key| text(key)).collect()))).collect())),
        ])
    }

    /// 🧭️ A fresh scratch directory below the work directory.
    fn scratch(ctx: &Context<'_>, name: &str) -> Result<PathBuf, String> {
        let path = ctx.work_dir.join(name);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        Ok(path)
    }

    /// ✉️ A change from JSON text.
    fn change(source: &str) -> Result<Change, String> { Change::parse(source).map_err(|error| error.to_string()) }

    /// 🧪️ Whether an operation refuses.
    fn refused<T>(result: std::io::Result<T>) -> Json { Json::Bool(result.is_err()) }

    /// 🏁️ The preferences a journal projects over the defaults.
    fn replayed(path: &Path) -> Result<(u64, Preferences), String> {
        let mut preferences = Preferences::default();
        let revision = replay(path, &mut preferences).map_err(|error| error.to_string())?;
        Ok((revision, preferences))
    }

    /// 🥇️ The command line of flags as the arguments parser reads it.
    fn flags(words: &[&str]) -> semio_framework_repo_dashboard_core::args::ParsedArgs {
        arguments(&std::iter::once("dashboard").chain(words.iter().copied()).map(String::from).collect::<Vec<_>>())
    }

    /// 🚀️ Starting without preferences: the opinionated defaults, the system language of each shared environment and the offered choices.
    pub fn starting_without_preferences(ctx: &Context<'_>) -> Result<Outcome, String> {
        let defaults = shape(&Preferences::default());
        let vectors = parse_json(&std::fs::read_to_string(ctx.repo_root.join(LANGUAGE_VECTORS)).map_err(|error| error.to_string())?)?;
        let mut system = Vec::new();
        for row in list(vectors.get("resolve")) {
            if !list(row.get("args")).is_empty() || !list(row.get("os")).is_empty() { continue; }
            let environment: Vec<(String, String)> = if let Some(Json::Object(members)) = row.get("environment") { members.iter().map(|(name, value)| (name.clone(), string(value))).collect() } else { Vec::new() };
            let lookup = |name: &str| environment.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone());
            system.push((row.str("name"), optional(Preferences::baseline(&lookup).language.as_deref())));
        }
        let checked = ctx.input_json(PREFERENCES)?;
        if checked.get("defaults").map(Json::to_string) != Some(defaults.to_string()) { return Err("the defaults of the crate differ from the shared vectors".into()); }
        let choices = language::declared().choices().iter().map(|choice| text(&choice.name)).collect();
        Ok(Outcome::projection(Json::Object(vec![("defaults".into(), defaults), ("system".into(), Json::Object(system)), ("choices".into(), Json::Array(choices))])))
    }

    /// 🥞️ Layered preferences: valid and invalid changes, the layers of every vector case and the explicit arguments.
    pub fn layered_preferences(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vectors = ctx.input_json(PREFERENCES)?;
        let accepted = |source: &Json| Json::Bool(Change::parse(&source.to_string()).is_ok());
        let mut effective = Vec::new();
        for case in list(vectors.get("cases")) {
            let mut preferences = Preferences::default();
            for layer in list(case.get("layers")) { preferences.apply(&change(&layer.to_string())?); }
            effective.push(shape(&preferences));
        }
        let mut base = Preferences::default();
        base.apply(&change(r#"{"language":"de","renderer":"wgpu-native"}"#)?);
        let mut overridden = base.clone();
        apply_arguments(&mut overridden, &flags(&["--language", "en", "--layout", "rows"])).map_err(|error| error.to_string())?;
        let mistakes = [vec!["--language", "xx"], vec!["--unknown", "yes"], vec!["--root"], vec!["--config", ""], vec!["--workspace", "yes"]].iter().map(|words| refused(apply_arguments(&mut base.clone(), &flags(words)))).collect();
        Ok(Outcome::projection(Json::Object(vec![
            ("valid".into(), Json::Array(list(vectors.get("valid")).iter().map(accepted).collect())),
            ("invalid".into(), Json::Array(list(vectors.get("invalid")).iter().map(accepted).collect())),
            ("effective".into(), Json::Array(effective)),
            ("arguments".into(), shape(&overridden)),
            ("mistakes".into(), Json::Array(mistakes)),
        ])))
    }

    /// 💾️ Customization survives reopening: eight concurrent writers commit consecutive revisions and a new view replays them.
    pub fn customization_survives_reopening(ctx: &Context<'_>) -> Result<Outcome, String> {
        let root = scratch(ctx, "reopening")?;
        let path = root.join("preferences.jsonl");
        let writers: Vec<_> = (0..8).map(|_| { let path = path.clone(); std::thread::spawn(move || Change::parse(r#"{"language":"de","terminology":"reuse"}"#).and_then(|change| append(&path, &change))) }).collect();
        let mut revisions = Vec::new();
        for writer in writers { revisions.push(writer.join().map_err(|_| "a writer panicked".to_string())?.map_err(|error| error.to_string())?); }
        revisions.sort_unstable();
        let (revision, preferences) = replayed(&path)?;
        let torn = scratch(ctx, "torn")?.join("preferences.jsonl");
        std::fs::write(&torn, "{\"version\":1,\"revision\":2,\"change\":{\"language\":\"de\"}}\n").map_err(|error| error.to_string())?;
        let wrong_revision = refused(replayed(&torn).map_err(std::io::Error::other));
        std::fs::write(&torn, "{\"version\":1,\"revision\":1,\"change\":{\"language\":\"de\",\"appearance\":null}}\n").map_err(|error| error.to_string())?;
        let null_field = refused(replayed(&torn).map_err(std::io::Error::other));
        Ok(Outcome::projection(Json::Object(vec![
            ("revisions".into(), Json::Array(revisions.into_iter().map(|number| Json::Number(number as f64)).collect())),
            ("replayed".into(), object(vec![("revision", Json::Number(revision as f64)), ("preferences", shape(&preferences))])),
            ("wrongRevisionRefused".into(), wrong_revision),
            ("nullFieldRefused".into(), null_field),
        ])))
    }

    /// ⌨️ The prefix key and single bindings travel as events, the later layer wins per binding, and unusable customizations are rejected before publication.
    pub fn prefix_and_bindings_by_events(ctx: &Context<'_>) -> Result<Outcome, String> {
        let root = scratch(ctx, "layers")?;
        let (shared, local, rejected_path) = (root.join("shared.jsonl"), root.join("local.jsonl"), root.join("rejected.jsonl"));
        append(&shared, &change(r#"{"prefix":"ctrl+a","bindings":{"prefix.split-right":["w"],"prefix.detach":["q"]}}"#)?).map_err(|error| error.to_string())?;
        append(&local, &change(r#"{"bindings":{"prefix.split-right":["v"]}}"#)?).map_err(|error| error.to_string())?;
        let mut folded = Preferences::default();
        replay(&shared, &mut folded).map_err(|error| error.to_string())?;
        replay(&local, &mut folded).map_err(|error| error.to_string())?;
        let (keymap, problems) = folded.keymap();
        if !problems.is_empty() { return Err(format!("the customized keymap has problems: {problems:?}")); }
        let holder = |key: &str| {
            let spec = semio_framework_repo_dashboard_preferences::keymap::KeySpec::parse(key)?;
            Ok::<Json, String>(optional(keymap.resolve(semio_framework_repo_dashboard_preferences::keymap::Scope::Prefix, &spec)))
        };
        let texts = [r#"{"prefix":"x"}"#, r#"{"prefix":"ctrl+i"}"#, r#"{"bindings":{}}"#, r#"{"bindings":{"prefix.teleport":["t"]}}"#, r#"{"bindings":{"prefix.detach":[]}}"#, r#"{"bindings":{"view.back":["q"]}}"#, r#"{"bindings":{"prefix.detach":["d","d"]}}"#, r#"{"bindings":null}"#, r#"{"bindings":{"prefix.detach":"d"}}"#];
        let rejected: Vec<Json> = texts.iter().map(|source| match Change::parse(source) { Err(_) => Json::Bool(true), Ok(parsed) => refused(append(&rejected_path, &parsed)) }).collect();
        let refused_prefix = append(&rejected_path, &Change { prefix: Some("q".into()), ..Default::default() }).is_err();
        if !refused_prefix { return Err("a prefix that only types was published".into()); }
        let mut by_arguments = Preferences::default();
        apply_arguments(&mut by_arguments, &flags(&["--prefix", "alt+x", "--bindings", r#"{"prefix.detach":["q"]}"#])).map_err(|error| error.to_string())?;
        let mistakes = [vec!["--prefix", "x"], vec!["--bindings", "not-json"], vec!["--bindings", r#"{"prefix.nothing":["x"]}"#]].iter().map(|words| refused(apply_arguments(&mut Preferences::default(), &flags(words)))).collect();
        Ok(Outcome::projection(object(vec![
            ("prefix", text(&folded.prefix)),
            ("bindings", shape(&folded).get("bindings").cloned().unwrap_or(Json::Null)),
            ("resolved", object(vec![("v", holder("v")?), ("q", holder("q")?), ("ctrl+a", holder("ctrl+a")?)])),
            ("rejected", Json::Array(rejected)),
            ("rejectedPublishedNothing", Json::Bool(!rejected_path.exists())),
            ("arguments", object(vec![("prefix", text(&by_arguments.prefix)), ("detach", Json::Array(by_arguments.bindings.get("prefix.detach").map(|keys| keys.iter().map(|key| text(key)).collect()).unwrap_or_default())), ("mistakes", Json::Array(mistakes))])),
        ])))
    }

    /// 🎛️ A terminal that replays the batches of events it was given and then waits out the chooser.
    struct Scripted { batches: VecDeque<Vec<Event>>, idle: usize }

    impl TerminalBackend for Scripted {
        fn enter(&mut self) -> std::io::Result<()> { Ok(()) }
        fn leave(&mut self) -> std::io::Result<()> { Ok(()) }
        fn size(&self) -> std::io::Result<Size> { Ok(Size { width: 80, height: 24 }) }
        fn capabilities(&self) -> Capabilities { detect_capabilities(&|_| None, false) }
        fn present(&mut self, _: &AnsiPatch, _: Option<semio_ui_tui_core::signal::CursorSpec>) -> std::io::Result<()> { Ok(()) }
        fn wait(&mut self, _: Option<std::time::Instant>) -> std::io::Result<Vec<Event>> {
            if let Some(batch) = self.batches.pop_front() { return Ok(batch); }
            self.idle += 1;
            if self.idle > 100 { return Err(std::io::Error::other("the chooser kept waiting")); }
            std::thread::sleep(std::time::Duration::from_millis(10));
            Ok(Vec::new())
        }
        fn waker(&self) -> Waker { Waker::new(|| {}) }
        fn copy(&mut self, _: &str) -> std::io::Result<()> { Ok(()) }
    }

    /// 🔑️ The key event of a chooser action of the shared vectors.
    fn event_of(action: &str) -> Event {
        let key = match action { "1" => Key::Char('1'), "2" => Key::Char('2'), "enter" => Key::Enter, "escape" => Key::Esc, "up" => Key::Up, "down" => Key::Down, _ => Key::Tab };
        Event::Key(KeyEvent { key, mods: 0 })
    }

    /// 🌐️ What the language chooser does with the actions of one shared vector.
    fn chosen(ctx: &Context<'_>, index: usize, actions: &[Json]) -> Result<Json, String> {
        let path = scratch(ctx, &format!("chooser-{index}"))?.join("preferences.jsonl");
        let mut terminal = Scripted { batches: actions.iter().map(|action| vec![event_of(&string(action))]).collect(), idle: 0 };
        let theme = Theme::new(AppearanceName::Dark);
        Ok(match semio_framework_repo_dashboard_language_choice::run(&mut terminal, &path, theme) {
            Ok(Some(locale)) => object(vec![("outcome", text("accepted")), ("language", text(locale.as_str()))]),
            Ok(None) => object(vec![("outcome", text("cancelled")), ("language", Json::Null)]),
            Err(_) => object(vec![("outcome", text("pending")), ("language", Json::Null)]),
        })
    }

    /// 🗜️ Fills a journal with layout events up to the limit.
    fn fill(path: &Path) -> Result<(), String> {
        use std::io::Write;
        let mut revision = std::fs::read_to_string(path).map_err(|error| error.to_string())?.lines().count() as u64;
        let mut file = std::fs::OpenOptions::new().append(true).open(path).map_err(|error| error.to_string())?;
        while std::fs::metadata(path).map_err(|error| error.to_string())?.len() < LIMIT - 40 && revision <= 40_000 {
            revision += 1;
            file.write_all(format!("{{\"version\":1,\"revision\":{revision},\"change\":{{\"layout\":\"rows\"}}}}\n").as_bytes()).map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    /// 🗜️ A journal that is almost full is compacted by the next event; a language the journal never chose stays free.
    fn compacted(ctx: &Context<'_>, chooses: bool) -> Result<Json, String> {
        let path = scratch(ctx, if chooses { "compact-chosen" } else { "compact-free" })?.join("preferences.jsonl");
        append(&path, &change(if chooses { r#"{"language":"de","prefix":"ctrl+a","bindings":{"prefix.detach":["q"]}}"# } else { r#"{"prefix":"ctrl+a","bindings":{"prefix.detach":["q"]}}"# })?).map_err(|error| error.to_string())?;
        fill(&path)?;
        let revision = append(&path, &change(r#"{"appearance":"light"}"#)?).map_err(|error| error.to_string())?;
        let (replayed_revision, preferences) = replayed(&path)?;
        let small = std::fs::metadata(&path).map_err(|error| error.to_string())?.len() < 2000;
        Ok(object(vec![
            ("revision", Json::Number(revision as f64)),
            ("replayed", Json::Number(replayed_revision as f64)),
            ("language", optional(preferences.language.as_deref())),
            ("appearance", text(&preferences.appearance)),
            ("layout", text(&preferences.layout)),
            ("prefix", text(&preferences.prefix)),
            ("detach", Json::Array(preferences.bindings.get("prefix.detach").map(|keys| keys.iter().map(|key| text(key)).collect()).unwrap_or_default())),
            ("small", Json::Bool(small)),
        ]))
    }

    /// 🌍️ The language chain: system, stored choice and environment override, the chooser, cancellation and compaction.
    pub fn language_chain(ctx: &Context<'_>) -> Result<Outcome, String> {
        let root = scratch(ctx, "chain")?;
        let parsed = arguments(&["dashboard".into(), "--config".into(), root.join("local.jsonl").display().to_string()]);
        let system = |name: &str| (name == "LANG").then(|| "de_DE.UTF-8".to_string());
        let nothing = |_: &str| None::<String>;
        let load = |lookup: &dyn Fn(&str) -> Option<String>| load_in(&root, &parsed, lookup);
        let language_of = |result: std::io::Result<Preferences>| optional(result.ok().and_then(|preferences| preferences.language).as_deref());
        let (on_system, unresolved) = (language_of(load(&system)), language_of(load(&nothing)));
        append(&local_path(&root, &parsed), &change(r#"{"language":"en"}"#)?).map_err(|error| error.to_string())?;
        let stored = language_of(load(&system));
        let overridden = language_of(load(&|name: &str| (name == "SEMIO_LANGUAGE").then(|| "de".to_string())));
        let strict = refused(load(&|name: &str| (name == "SEMIO_LANGUAGE").then(|| "xx".to_string())));
        let vectors = ctx.input_json(LANGUAGE_CHOICE)?;
        let mut chooser = Vec::new();
        for (index, row) in list(vectors.get("selection")).iter().enumerate() { chooser.push(chosen(ctx, index, &list(row.get("actions")))?); }
        let cancelled = scratch(ctx, "cancelled")?.join("preferences.jsonl");
        let cancel_refused = refused(append_cancellable(&cancelled, &change(r#"{"language":"de"}"#)?, &AtomicBool::new(true)));
        Ok(Outcome::projection(object(vec![
            ("chain", object(vec![("system", on_system), ("unresolved", unresolved), ("storedBeatsSystem", stored), ("overrideBeatsStored", overridden), ("overrideStaysStrict", strict)])),
            ("chooser", Json::Array(chooser)),
            ("cancelRefused", cancel_refused),
            ("cancelPublishedNothing", Json::Bool(!cancelled.exists())),
            ("compaction", object(vec![("free", compacted(ctx, false)?), ("chosen", compacted(ctx, true)?)])),
        ])))
    }
}

/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("starting-without-preferences", subject::starting_without_preferences)
        .subject("layered-preferences", subject::layered_preferences)
        .subject("customization-survives-reopening", subject::customization_survives_reopening)
        .subject("prefix-and-bindings-by-events", subject::prefix_and_bindings_by_events)
        .subject("language-chain", subject::language_chain);
    built
}
