//! 📖️ Compiles root help and indexes the operation pages independently.
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::Path;

#[path = "../📊️table/🦀️.rs"]
mod layout;
use layout::*;

fn render_root(catalogue: &Value, alternatives: &str, language: &str) -> String {
    let label = |key: &str| string(&catalogue["labels"][key][language]);
    let languages = rows(&catalogue["languages"]).iter().map(string).collect::<Vec<_>>().join("|");
    let mut lines = vec![
        format!("repo - {}", label("tagline")), String::new(), format!("{}:", label("usage")),
        format!("  repo [--tool={alternatives}] <command> [{}] [-- <arguments>]", label("options").to_lowercase()),
        format!("  repo <command> --help [--lang={languages}]"), String::new(), format!("{}:", label("commands"))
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


/// 🧾️ Writes localized root pages, request metadata and one descriptor per operation.
pub fn write(out: &Path) {
    const CATALOGUE: &str = include_str!("../../../../📚️library/🏗️build/⚙️operations/🔣️catalog.json");
    const BACKENDS: &str = include_str!("../../../../📚️library/🏗️build/🔌️backends/📋️registry/🔣️.json");
    let backends: Value = serde_json::from_str(BACKENDS).expect("parse backend registry");
    let alternatives = rows(&backends["backends"]).iter().map(|row| string(&row["id"])).collect::<Vec<_>>().join("|");
    let catalogue: Value = serde_json::from_str(&CATALOGUE.replace("{backends}", &alternatives)).expect("parse operation catalogue");
    let operations = rows(&catalogue["operations"]);
    let mut pages = String::from("fn render_root(language: &str) -> String {\n    match language {\n");
    for language in rows(&catalogue["languages"]).iter().map(string) {
        writeln!(pages, "        {language:?} => {:?}.to_owned(),", render_root(&catalogue, &alternatives, language)).unwrap();
    }
    pages.push_str("        _ => unreachable!(\"supported help language\"),\n    }\n}\n");
    pages.push_str("fn operation_help(name: &str) -> Option<&'static str> {\n    match name {\n");
    for operation in operations {
        let name = string(&operation["name"]);
        let mut page = serde_json::Map::new();
        for field in ["name","synopsis","flags","examples","summary","subcommands","notes"] {
            if let Some(value) = operation.get(field) { page.insert(field.into(), value.clone()); }
        }
        let text = Value::Object(page).to_string();
        writeln!(pages, "        {name:?} => Some({text:?}),").unwrap();
    }
    pages.push_str("        _ => None,\n    }\n}\n");
    let index = json!({"operations":operations.iter().map(|op| &op["name"]).collect::<Vec<_>>(),
        "languages":catalogue["languages"], "flags":catalogue["flags"], "labels":catalogue["labels"], "alternatives":alternatives});
    std::fs::write(out.join("build-help.rs"), pages).expect("write static build help");
    std::fs::write(out.join("build-help-index.json"), index.to_string()).expect("write build help index");
}
