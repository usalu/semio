//! 🌐️ Subject adapter of the labels case: the compiled catalogue, the keymap texts, the command line messages and the fitted document caption of the dashboard labels crate answer in the projection shapes of the Python oracle.
//!
//! @see ./🥒️.feature
//! @see ./🐍️.py — the oracle adapter, whose projections these are
//! @see ../../🖥️terminal/🌐️labels/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_framework_repo_dashboard_labels::{labels, DashboardLabels};
    use semio_framework_repo_dashboard_preferences::keymap::{Keymap, Scope};
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_locale::Locale;
    use std::collections::BTreeMap;
    use std::sync::atomic::AtomicBool;

    const VIEW_SOURCES: [&str; 4] = ["⌨️controls", "📡️sessions", "📋️panes", "🪟️windows"];
    const TERMINAL: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal";

    /// 🔤️ A text value.
    fn text(value: &str) -> Json { Json::String(value.to_string()) }

    /// 🗂️ An object of members in the order given.
    fn object(members: Vec<(String, Json)>) -> Json { Json::Object(members) }

    /// 📚️ A list of texts.
    fn texts(values: impl IntoIterator<Item = String>) -> Json { Json::Array(values.into_iter().map(|value| Json::String(value)).collect()) }

    /// 📖️ Every label of a catalogue as name and text.
    fn collect(catalogue: &DashboardLabels) -> Vec<(&'static str, &'static str)> {
        let mut rows = Vec::new();
        catalogue.for_each_label(|name, label| rows.push((name, label.as_str())));
        rows
    }

    /// 🧩️ The placeholder names of a text, sorted.
    fn placeholders(label: &str) -> Vec<String> {
        let mut found: Vec<String> = label.split('{').skip(1).filter_map(|rest| rest.split_once('}').map(|(name, _)| name.to_string())).collect();
        found.sort();
        found
    }

    /// 📏️ The cells a text takes on a terminal row.
    fn cells(value: &str) -> usize { usize::from(semio_ui_tui_core::text::display_width(value)) }

    /// ✅️ Every label is complete in English and German and names the same placeholders.
    pub fn labels_complete(_ctx: &Context<'_>) -> Result<Outcome, String> {
        let (english, german) = (collect(&DashboardLabels::NATIVE_EN), collect(&DashboardLabels::NATIVE_DE));
        let translated = english.iter().zip(&german).filter(|((_, en), (_, de))| en != de).count();
        let rows = english.iter().zip(&german).map(|((name, en), (_, de))| {
            let (first, second) = (placeholders(en), placeholders(de));
            ((*name).to_string(), object(vec![("complete".into(), Json::Bool(!en.is_empty() && !de.is_empty())), ("aligned".into(), Json::Bool(first == second)), ("placeholders".into(), texts(first))]))
        }).collect();
        Ok(Outcome::projection(object(vec![("count".into(), Json::Number(english.len() as f64)), ("sameCount".into(), Json::Bool(english.len() == german.len())), ("mostlyTranslated".into(), Json::Bool(translated * 10 > english.len() * 9)), ("labels".into(), object(rows))])))
    }

    /// 🕹️ Every action id of the shipped keymap has a text in both languages.
    pub fn actions_have_text(_ctx: &Context<'_>) -> Result<Outcome, String> {
        let keymap = Keymap::defaults();
        let mut rows: BTreeMap<String, (bool, bool)> = BTreeMap::new();
        for scope in Scope::ALL {
            for action in keymap.actions(scope) {
                let has = |locale: Locale| labels(locale).try_action(&action).is_some_and(|label| !label.is_empty());
                rows.insert(action.clone(), (has(Locale::En), has(Locale::De)));
            }
        }
        Ok(Outcome::projection(object(rows.into_iter().map(|(action, (en, de))| (action, object(vec![("en".into(), Json::Bool(en)), ("de".into(), Json::Bool(de))]))).collect())))
    }

    /// 🗣️ The catalogue of each chosen language.
    pub fn catalogue_follows_language(_ctx: &Context<'_>) -> Result<Outcome, String> {
        let row = |locale: Locale| object(vec![("titleTasks".into(), text(labels(locale).title_tasks.as_str())), ("exitCode".into(), text(labels(locale).exit_code.fill(&[("code", "3")]).as_str()))]);
        Ok(Outcome::projection(object(vec![("en".into(), row(Locale::En)), ("de".into(), row(Locale::De))])))
    }

    /// 🔍️ The English texts that a source of the view spells out itself instead of reading them from the catalogue.
    pub fn no_hard_coded_text(ctx: &Context<'_>) -> Result<Outcome, String> {
        let candidates: Vec<&str> = collect(&DashboardLabels::NATIVE_EN).into_iter().map(|(_, label)| label).filter(|label| label.chars().count() >= 10 && label.contains(' ') && !label.contains('{') && !label.contains('\\') && !label.contains('"')).collect();
        let mut rows = Vec::new();
        let mut leaked = 0;
        for folder in VIEW_SOURCES {
            let path = ctx.repo_root.join(TERMINAL).join(folder).join("🦀️.rs");
            let source = std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
            let mut found: Vec<String> = candidates.iter().filter(|label| source.contains(&format!("\"{label}\""))).map(|label| (*label).to_string()).collect();
            found.sort();
            found.dedup();
            leaked += found.len();
            rows.push((folder.to_string(), texts(found)));
        }
        if leaked > 0 { return Err(format!("{leaked} catalogue texts are spelled out in the sources of the view")); }
        Ok(Outcome::projection(object(rows)))
    }

    /// 💬️ The daemon command messages in the language an explicit flag chose.
    pub fn command_line_follows_preference(ctx: &Context<'_>) -> Result<Outcome, String> {
        let root = ctx.work_dir.join("workspace-without-preferences");
        let config = ctx.work_dir.join("no-local-preferences.jsonl").display().to_string();
        let none = |_: &str| None::<String>;
        let mut rows = Vec::new();
        for language in ["en", "de"] {
            let parsed = semio_framework_repo_dashboard_core::args::parse(&["daemon".into(), "--language".into(), language.into(), "--config".into(), config.clone()]);
            let locale = semio_framework_repo_dashboard_preferences::cli_locale_in(&root, &parsed, &none).ok_or("the explicit language was not chosen")?;
            let catalogue = labels(locale);
            rows.push((language.to_string(), object(vec![
                ("usage".into(), text(catalogue.cli_daemon_usage.as_str())),
                ("stopped".into(), text(catalogue.cli_daemon_stopped.as_str())),
                ("unknownVerb".into(), text(catalogue.cli_unknown_verb.fill(&[("verb", "x")]).as_str())),
                ("status".into(), text(catalogue.cli_daemon_status.fill(&[("pid", "7"), ("build", "b"), ("count", "2"), ("endpoint", "e")]).as_str())),
            ])));
        }
        Ok(Outcome::projection(object(rows)))
    }

    /// 🏷️ A long document path gives way in its middle while the state and the position stay readable.
    pub fn caption_keeps_state(ctx: &Context<'_>) -> Result<Outcome, String> {
        let root = ctx.work_dir.join("caption");
        let folders = ["a".repeat(30), "b".repeat(30), "c".repeat(30), "d".repeat(30)].join("/");
        std::fs::create_dir_all(root.join(&folders)).map_err(|error| error.to_string())?;
        let path = format!("{folders}/ende.txt");
        std::fs::write(root.join(&path), "x").map_err(|error| error.to_string())?;
        let workspace = semio_framework_filesystem_workspace::Workspace::new(&root).map_err(|error| format!("{error:?}"))?;
        let document = workspace.load(&path, &AtomicBool::new(false), &mut |_| {}).map_err(|error| format!("{error:?}"))?;
        let buffer = semio_framework_filesystem_workspace::commands::DocumentBuffer::new(document, false);
        let mut rows = Vec::new();
        for (language, locale, state, position) in [("en", Locale::En, "saved", "line 1 · column 1"), ("de", Locale::De, "gespeichert", "Zeile 1 · Spalte 1")] {
            let catalogue = labels(locale);
            let tail = format!(" · {state} · {position}");
            let mut widths = Vec::new();
            for width in [40u16, 60, 100] {
                let fitted = catalogue.source_document_caption(&buffer, position, width);
                let kept = cells(&fitted) <= usize::from(width) && fitted.ends_with(&tail) && fitted.contains('…') && fitted.starts_with('a');
                widths.push((width.to_string(), object(vec![("fitted".into(), Json::Bool(kept))])));
            }
            rows.push((language.to_string(), object(vec![
                ("full".into(), text(&catalogue.source_document_caption(&buffer, position, 0))),
                ("unlimited".into(), text(&catalogue.source_document_caption(&buffer, position, 400))),
                ("widths".into(), object(widths)),
            ])));
        }
        Ok(Outcome::projection(object(rows)))
    }
}

/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("labels-complete", subject::labels_complete)
        .subject("actions-have-text", subject::actions_have_text)
        .subject("catalogue-follows-language", subject::catalogue_follows_language)
        .subject("no-hard-coded-text", subject::no_hard_coded_text)
        .subject("command-line-follows-preference", subject::command_line_follows_preference)
        .subject("caption-keeps-state", subject::caption_keeps_state);
    built
}
