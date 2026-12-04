//! 📊️ Formats aligned command descriptions and reads their authored fields.
use serde_json::Value;

pub(super) fn rows(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

pub(super) fn string(value: &Value) -> &str {
    value.as_str().expect("catalogue text")
}

pub(super) fn table(lines: &mut Vec<String>, pairs: Vec<(String, String)>, maximum: usize) {
    let width = pairs.iter().map(|(left, _)| left.chars().count()).max().unwrap_or(0).min(maximum);
    for (left, right) in pairs {
        if left.chars().count() > width {
            lines.push(format!("  {left}"));
            lines.push(format!("  {:width$}  {right}", ""));
        } else {
            lines.push(format!("  {left:width$}  {right}"));
        }
    }
}

pub(super) fn flag_spelling(flag: &Value) -> String {
    let name = string(&flag["name"]);
    let value = flag["valueName"].as_str().unwrap_or_default();
    let main = match string(&flag["value"]) {
        "none" => name.to_owned(),
        "optional" => format!("{name}[=<{value}>]"),
        "separate" => format!("{name} <{value}>"),
        "required" => format!("{name}=<{value}>"),
        other => panic!("unknown catalogue flag value {other}"),
    };
    let aliases = rows(&flag["aliases"]).iter().map(string);
    aliases.clone().filter(|alias| !alias.starts_with("--")).chain(std::iter::once(main.as_str()))
        .chain(aliases.filter(|alias| alias.starts_with("--"))).collect::<Vec<_>>().join(", ")
}

pub(super) fn headings(lines: &mut Vec<String>, title: &str) {
    lines.extend([String::new(), format!("{title}:")]);
}

pub(super) fn summary_table(lines: &mut Vec<String>, commands: &[Value], language: &str) {
    table(lines, commands.iter().map(|row| (string(&row["synopsis"]).into(), string(&row["summary"][language]).into())).collect(), 46);
}

pub(super) fn example_lines<'a>(lines: &mut Vec<String>, examples: impl IntoIterator<Item = &'a Value>, language: &str) {
    for example in examples {
        lines.extend([format!("  {}", string(&example["command"])), format!("      {}", string(&example["description"][language]))]);
    }
}

pub(super) fn global_options(lines: &mut Vec<String>, catalogue: &Value, language: &str) {
    headings(lines, string(&catalogue["labels"]["globalOptions"][language]));
    let globals = rows(&catalogue["flags"]).iter().filter(|flag| flag.get("operations").is_none());
    table(lines, globals.map(|flag| (flag_spelling(flag), string(&flag["description"][language]).into())).collect(), 46);
}

