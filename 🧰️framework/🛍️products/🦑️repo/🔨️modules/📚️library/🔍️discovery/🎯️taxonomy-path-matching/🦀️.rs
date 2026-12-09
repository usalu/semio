//! 🎯️ Taxonomy path patterns: the contract glob grammar (`**/`, `**`, `*`, `?`, `[...]`) matched against NFC workspace-relative POSIX paths,
//! compiled to the same regular expression the TypeScript builds, plus the exact filename a fixed contract owns.
//! @see 🎯️taxonomy-path-matching/🟦️.ts

use crate::emoji_identity::nfc;
use semio_framework_repo_js_regex::Regex;
use std::collections::HashMap;

/// 🔨️ The regular expression source a glob pattern compiles to.
pub fn pattern_expression(pattern: &str) -> Result<String, String> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut expression = String::from("^");
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index..].starts_with(&['*', '*', '/']) { expression.push_str("(?:[^/]+/)*"); index += 3; continue; }
        let character = chars[index];
        if character == '*' && chars.get(index + 1) == Some(&'*') { expression.push_str(".*"); index += 2; continue; }
        match character {
            '*' => expression.push_str("[^/]*"),
            '?' => expression.push_str("[^/]"),
            '[' => {
                let end = (index + 1..chars.len()).find(|at| chars[*at] == ']').ok_or_else(|| format!("Invalid taxonomy path pattern {}.", serde_json::json!(pattern)))?;
                expression.extend(&chars[index..=end]);
                index = end;
            }
            other => { if "\\^$.*+?()[]{}|".contains(other) { expression.push('\\'); } expression.push(other); }
        }
        index += 1;
    }
    expression.push('$');
    Ok(expression)
}

fn normalized_path(path: &str) -> String {
    let slashed = path.replace('\\', "/");
    nfc(slashed.strip_prefix("./").unwrap_or(&slashed))
}

/// 🪢 Matches one workspace-relative path against a pattern; an invalid pattern is an error like the TypeScript throw.
pub fn path_pattern_matches(path: &str, pattern: &str) -> Result<bool, String> {
    let expression = Regex::new(&pattern_expression(&nfc(pattern))?, "u")?;
    Ok(expression.is_match(&normalized_path(path)))
}

/// 🧮️ A matcher that compiles each pattern once for the lifetime of one scan.
#[derive(Default)]
pub struct PathMatcher { compiled: HashMap<String, Result<Regex, String>> }

impl PathMatcher {
    /// 🪢 Matches `path` against `pattern`, compiling the pattern on first use.
    pub fn matches(&mut self, path: &str, pattern: &str) -> Result<bool, String> {
        if !self.compiled.contains_key(pattern) { self.compiled.insert(pattern.to_owned(), pattern_expression(&nfc(pattern)).and_then(|source| Regex::new(&source, "u"))); }
        match &self.compiled[pattern] { Ok(expression) => Ok(expression.is_match(&normalized_path(path))), Err(message) => Err(message.clone()) }
    }
}

/// 📄️ The exact literal basename owned by a fixed filename contract pattern.
pub fn fixed_contract_filename(path_pattern: &str) -> String { path_pattern[path_pattern.rfind('/').map_or(0, |index| index + 1)..].to_owned() }
