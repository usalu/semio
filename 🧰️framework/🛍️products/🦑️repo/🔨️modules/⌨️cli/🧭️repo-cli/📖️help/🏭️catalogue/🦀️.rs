//! 📖️ Compiles the localized root, operation and subcommand help pages.
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::Path;

#[path = "../📊️table/🦀️.rs"]
mod layout;
use layout::*;
#[path = "../🧾️values/🦀️.rs"]
mod values;
use values::{rows, string};

fn render_root(catalogue: &Value, alternatives: &str, language: &str) -> String {
    let label = |key: &str| string(&catalogue["labels"][key][language]);
    let languages = rows(&catalogue["languages"]).iter().map(string).collect::<Vec<_>>().join("|");
    let mut lines = vec![
        format!("repo - {}", label("tagline")), String::new(), format!("{}:", label("usage")),
        format!("  repo [--tool={alternatives}] <command> [{}] [-- <arguments>]", label("options").to_lowercase()),
        format!("  repo <command> --help [--language={languages}]"), String::new(), format!("{}:", label("commands"))
    ];
    let operations = rows(&catalogue["operations"]);
    summary_table(&mut lines, operations, language);
    headings(&mut lines, label("options"));
    let flags = rows(&catalogue["flags"]).iter().filter(|flag| flag["operations"].is_array());
    table(&mut lines, flags.map(|flag| {
        let description = string(&flag["description"][language]);
        let uses = rows(&flag["operations"]).iter().map(string).collect::<Vec<_>>().join(", ");
        (flag_spelling(flag), format!("{description} ({}: {uses})", label("usedBy")))
    }).collect(), 46);
    global_options(&mut lines, catalogue, language);
    headings(&mut lines, label("examples"));
    example_lines(&mut lines, operations.iter().map(|operation| &operation["examples"][0]), language);
    lines.join("\n")
}


fn render_operation(catalogue: &Value, alternatives: &str, operation: &Value, subcommand: Option<&Value>, language: &str) -> String {
    let label = |key: &str| string(&catalogue["labels"][key][language]);
    let row = subcommand.unwrap_or(operation);
    let name = string(&operation["name"]);
    let synopsis = string(&row["synopsis"]);
    let command = subcommand.map_or_else(|| name.into(), |_| synopsis.split_whitespace().take(2).collect::<Vec<_>>().join(" "));
    let flags = rows(row.get("flags").unwrap_or(&operation["flags"]));
    let options = if flags.is_empty() { String::new() } else { format!(" [{}]", label("options").to_lowercase()) };
    let mut lines = vec![
        format!("repo {command} - {}", string(&row["summary"][language])),
        String::new(),
        format!("{}:", label("usage")),
        format!("  repo [--tool={alternatives}] {synopsis}{options}"),
    ];
    if let Some(subcommands) = operation.get("subcommands").filter(|_| subcommand.is_none()) {
        headings(&mut lines, label("subcommands"));
        summary_table(&mut lines, rows(subcommands), language);
    }
    if !flags.is_empty() {
        headings(&mut lines, label("options"));
        table(&mut lines, flags.iter().map(|key| {
            let candidates = rows(&catalogue["flags"]).iter().filter(|flag| &flag["name"] == key);
            let flag = candidates.clone().find(|flag| rows(&flag["operations"]).iter().any(|entry| entry == name))
                .or_else(|| candidates.into_iter().next()).expect("documented operation flag");
            (flag_spelling(flag), string(&flag["description"][language]).into())
        }).collect(), 46);
    }
    global_options(&mut lines, catalogue, language);
    headings(&mut lines, label("examples"));
    let examples = rows(row.get("examples").unwrap_or(&operation["examples"]));
    let prefix = synopsis.split_whitespace().take_while(|word| {
        word.starts_with(|character: char| character.is_ascii_lowercase())
            && word.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'-')
    }).collect::<Vec<_>>().join(" ");
    let prefix = format!("repo {prefix}");
    let scoped = examples.iter().filter(|example| string(&example["command"]).starts_with(&prefix));
    if subcommand.is_some_and(|row| row.get("examples").is_none()) && scoped.clone().next().is_some() {
        example_lines(&mut lines, scoped, language);
    } else {
        example_lines(&mut lines, examples, language);
    }
    let notes = rows(&operation["notes"]);
    if !notes.is_empty() {
        headings(&mut lines, label("notes"));
        lines.extend(notes.iter().map(|note| format!("  - {}", string(&note[language]))));
    }
    lines.join("\n")
}

fn store_page(data: &mut String, text: &str) -> String {
    let start = data.len();
    data.push_str(text);
    format!("page({start}, {})", data.len())
}

fn write_root(pages: &mut String, data: &mut String, catalogue: &Value, alternatives: &str, command_tree: &str, launcher_registry: &str) {
    let commands: Value = serde_json::from_str(command_tree).expect("native command catalogue");
    let launcher: Value = serde_json::from_str(launcher_registry).expect("launcher registry");
    let messages = &launcher["messages"];
    pages.push_str("pub fn root_help(language: &str) -> (&'static str, usize, &'static str) {\n    match language {\n");
    for language in rows(&catalogue["languages"]).iter().map(string) {
        let mut summaries: Vec<_> = rows(&commands).iter()
            .map(|row| (string(&row["usage"]).to_owned(), string(&row["summary"][language]).to_owned())).collect();
        for key in ["helpDashboard", "helpOsMcp"] {
            let (usage, summary) = string(&messages[key][language]).split_once("   ").expect("launcher help row");
            summaries.push((usage.to_owned(), summary.trim_start().to_owned()));
        }
        let words = rows(&catalogue["operations"]).iter().map(|row| string(&row["name"]))
            .chain(summaries.iter().filter_map(|(usage, _)| usage.split_ascii_whitespace().next()))
            .collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(", ");
        let mut lines = vec![string(&messages["helpNative"][language]).to_owned()];
        table(&mut lines, summaries, usize::MAX);
        let base = render_root(catalogue, alternatives, language);
        let full = format!("{base}\n\n{}", lines.join("\n"));
        let full = store_page(data, &full);
        let words = store_page(data, &words);
        writeln!(pages, "        {language:?} => ({full}, {}, {words}),", base.len()).unwrap();
    }
    pages.push_str("        _ => unreachable!(\"supported help language\"),\n    }\n}\n");
}

fn write_flag_dispatch(pages: &mut String, flags: &[Value]) {
    let mut selected = std::collections::BTreeMap::new();
    for flag in flags {
        let name = string(&flag["name"]);
        let required = flag["value"] == "required";
        let descriptor = (name, required, flag.get("operations").is_none());
        for spelling in std::iter::once(name).chain(rows(&flag["aliases"]).iter().map(string)) {
            let previous = selected.entry(spelling).or_insert(descriptor);
            if required || !previous.1 { *previous = descriptor; }
        }
    }
    let mut groups = std::collections::BTreeMap::<_, Vec<_>>::new();
    pages.push_str("pub fn help_flag(spelling: &str) -> Option<(&str, bool, bool)> {\n    let name = match spelling {\n");
    for (spelling, (name, required, global)) in selected {
        if spelling != name {
            writeln!(pages, "        {spelling:?} => {name:?},").unwrap();
        }
        groups.entry((required, global)).or_default().push(format!("{spelling:?}"));
    }
    pages.push_str("        name => name,\n    };\n    match spelling {\n");
    for ((required, global), spellings) in groups {
        writeln!(pages, "        {} => Some((name, {required}, {global})),", spellings.join(" | ")).unwrap();
    }
    pages.push_str("        _ => None,\n    }\n}\n");
}

/// 🧾️ Writes localized help pages and request metadata from the authored catalogue.
pub fn write(out: &Path, command_tree: &str, launcher_registry: &str) {
    const CATALOGUE: &str = include_str!("../../../../📚️library/🏗️build/⚙️operations/📖️help/🗜️runtime/🔣️.json");
    const BACKENDS: &str = include_str!("../../../../📚️library/🏗️build/🔌️backends/📋️registry/🔣️.json");
    let backends: Value = serde_json::from_str(BACKENDS).expect("parse backend registry");
    let alternatives = rows(&backends["backends"]).iter().map(|row| string(&row["id"])).collect::<Vec<_>>().join("|");
    let catalogue: Value = serde_json::from_str(&CATALOGUE.replace("{backends}", &alternatives)).expect("parse operation catalogue");
    let operations = rows(&catalogue["operations"]);
    let (mut pages, mut data) = (String::new(), String::new());
    write_root(&mut pages, &mut data, &catalogue, &alternatives, command_tree, launcher_registry);
    write_flag_dispatch(&mut pages, rows(&catalogue["flags"]));
    writeln!(pages, "pub const HELP_LANGUAGES: &str = {:?};", catalogue["languages"].to_string()).unwrap();
    writeln!(pages, "pub const HELP_BACKENDS: &str = {alternatives:?};").unwrap();
    pages.push_str("pub fn operation_help(name: &str, subcommand: Option<&str>, language: &str) -> Option<&'static str> {\n    match (name, subcommand, language) {\n");
    for operation in operations {
        let name = string(&operation["name"]);
        for language in rows(&catalogue["languages"]).iter().map(string) {
            for subcommand in rows(&operation["subcommands"]) {
                let sub = string(&subcommand["name"]);
                let text = render_operation(&catalogue, &alternatives, operation, Some(subcommand), language);
                let text = store_page(&mut data, &text);
                writeln!(pages, "        ({name:?}, Some({sub:?}), {language:?}) => Some({text}),").unwrap();
            }
            let text = render_operation(&catalogue, &alternatives, operation, None, language);
            let text = store_page(&mut data, &text);
            writeln!(pages, "        ({name:?}, _, {language:?}) => Some({text}),").unwrap();
        }
    }
    pages.push_str("        _ => None,\n    }\n}\n");
    let index = json!({"flags":catalogue["flags"], "labels":catalogue["labels"]});
    std::fs::write(out.join("build-help.rs"), pages).expect("write static build help");
    std::fs::write(out.join("build-help.txt"), data).expect("write UTF-8 build help");
    std::fs::write(out.join("build-help-index.json"), index.to_string()).expect("write build help index");
}
