//! 🚪️ The guard helper block every projected parser file carries: a refusal class and the typed readers of objects, arrays, strings, numbers, members and constants.
//! @see ../🟦️.ts
//! @see ../🚪️guard-helpers/🟦️.ts

use crate::json_text::{regex, trim_end, Failure};
use std::collections::HashMap;

/// 🧱️ The region marker that opens the helper block of a projected file.
pub const PARSER_REGION: &str = "//#region 🚪️Parsers";

/// 🔒️ The end marker of the helper block of a projected file.
pub const PARSER_REGION_END: &str = "//#endregion 🚪️Parsers";

const BLOCK: &str = include_str!("📜️helpers-block.txt");
const CLOSED: &str = include_str!("📜️closed-helper.txt");
const PLACEHOLDER: &str = "__HELPER__";

/// 📕️ `<prefix>Closed`: refuses every property of an object that the schema does not declare, where the schema states `additionalProperties: false`.
pub fn closed_helper(helper: &str) -> String { CLOSED.replace(PLACEHOLDER, helper) }

/// 🚧️ The helper block for one guard prefix.
pub fn helpers_block(helper: &str) -> String { BLOCK.replace(PLACEHOLDER, helper) }

/// ➕️ Adds `<prefix>Closed` to the helper block of a file that predates it, in front of the array reader (or at the end of the block); a file that has it is returned as it is.
pub fn with_closed_helper(source: &str, helper: &str) -> Result<String, Failure> {
    if regex(&format!(r"^export const {}Closed\b", crate::json_text::escape_regexp(helper)), "m").is_match(source) { return Ok(source.to_owned()); }
    let array = source.find(&format!("export const {helper}Array"));
    let end = source.find(PARSER_REGION_END);
    let at = match (array, end) { (Some(array), Some(end)) if array < end => Some(array), _ => end };
    let Some(at) = at else { return Err(Failure::new(format!("the helper block of the `{helper}` guards is missing"), format!("der Helferblock der `{helper}`-Wächter fehlt"))) };
    Ok(format!("{}{}{}", &source[..at], closed_helper(helper), &source[at..]))
}

struct Declaration { name: Option<String>, text: String }

fn mask_regex() -> std::rc::Rc<semio_framework_repo_js_regex::Regex> { regex(r#""(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|`(?:[^`\\]|\\.)*`|/\*[\s\S]*?\*/|//[^\n]*"#, "gu") }

fn helper_declarations(source: &str) -> Vec<Declaration> {
    let masked = mask_regex().replace_all(source, &mut |found| found.text(source).chars().map(|c| if c == '\n' { "\n".to_owned() } else { " ".repeat(c.len_utf8()) }).collect());
    let name_pattern = regex(r"^(?:(?:export|declare|async|abstract)\s+)*(?:const|let|var|function|class|interface|type|enum|namespace)\s+([A-Za-z_$][\w$]*)", "u");
    let mut rows: Vec<(Option<String>, usize)> = Vec::new();
    let mut stack: Vec<char> = Vec::new();
    let mut previous = '\0';
    for (at, c) in masked.char_indices() {
        if (at == 0 || previous == '\n') && stack.is_empty() && !crate::json_text::is_js_space(c) {
            let mut start = at;
            loop {
                let before = trim_end(&source[..start]);
                if !before.ends_with("*/") { break; }
                match before.rfind("/*") { Some(open) => start = open, None => break }
            }
            let name = name_pattern.find_at(&masked[at..], 0).and_then(|found| found.group(&masked[at..], 1).map(str::to_owned));
            rows.push((name, start));
        }
        if "{([".contains(c) { stack.push(c); } else if "})]".contains(c) { stack.pop(); }
        previous = c;
    }
    rows.iter().enumerate().map(|(index, (name, at))| Declaration { name: name.clone(), text: source[*at..rows.get(index + 1).map_or(source.len(), |next| next.1)].to_owned() }).collect()
}

fn trailing_space(text: &str) -> &str { &text[trim_end(text).len()..] }

/// 🔄️ Refreshes canonical helper declarations and preserves the current domain declarations sharing their region.
pub fn refresh_helpers(source: &str, helper: &str) -> Result<String, Failure> {
    let (Some(start), Some(_)) = (source.find(PARSER_REGION), source.find(PARSER_REGION)) else { return Err(Failure::new("The current helper region is absent or unclosed", "Der aktuelle Helferbereich fehlt oder ist nicht geschlossen")) };
    let Some(end) = source[start..].find(PARSER_REGION_END).map(|offset| offset + start) else { return Err(Failure::new("The current helper region is absent or unclosed", "Der aktuelle Helferbereich fehlt oder ist nicht geschlossen")) };
    let canonical = helpers_block(helper);
    let canonical_start = canonical.find(PARSER_REGION).unwrap_or(0) + PARSER_REGION.len();
    let canonical_end = canonical.find(PARSER_REGION_END).unwrap_or(canonical.len());
    let wanted = helper_declarations(&canonical[canonical_start..canonical_end]);
    let by_name: HashMap<&str, &str> = wanted.iter().filter_map(|row| row.name.as_deref().map(|name| (name, row.text.as_str()))).collect();
    let order: HashMap<Option<&str>, usize> = wanted.iter().enumerate().map(|(at, row)| (row.name.as_deref(), at)).collect();
    let current = helper_declarations(&source[start + PARSER_REGION.len()..end]);
    let present: std::collections::HashSet<Option<&str>> = current.iter().map(|row| row.name.as_deref()).collect();
    let pending: Vec<&Declaration> = wanted.iter().filter(|row| row.name.is_some() && !present.contains(&row.name.as_deref())).collect();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut output = String::new();
    for row in &current {
        let replacement = row.name.as_deref().and_then(|name| by_name.get(name).copied());
        if let Some(name) = &row.name {
            if !seen.insert(name.clone()) { return Err(Failure::new(format!("The current helper region repeats {name}"), format!("Der aktuelle Helferbereich wiederholt {name}"))); }
        }
        let before: Vec<&Declaration> = match replacement {
            None => Vec::new(),
            Some(_) => pending.iter().copied().filter(|item| !seen.contains(item.name.as_deref().unwrap_or("")) && order.get(&item.name.as_deref()).copied().unwrap_or(0) < order.get(&row.name.as_deref()).copied().unwrap_or(0)).collect(),
        };
        for item in &before { seen.insert(item.name.clone().unwrap_or_default()); }
        for item in &before { output.push_str(trim_end(&item.text)); output.push_str("\n\n"); }
        match replacement { None => output.push_str(&row.text), Some(text) => { output.push_str(trim_end(text)); output.push_str(trailing_space(&row.text)); } }
    }
    let added: Vec<&str> = wanted.iter().filter(|row| row.name.as_deref().is_some_and(|name| !seen.contains(name))).map(|row| trim_end(&row.text)).collect();
    let added_text = added.join("\n\n");
    Ok(format!("{}\n{}{}{}", &source[..start + PARSER_REGION.len()], output, if added_text.is_empty() { String::new() } else { format!("\n{added_text}\n") }, &source[end..]))
}
