//! 🗣️ The one rule for German report and scene texts: no decimal point outside clause numbers, names and ids, a semicolon between decimal numbers, no English word.

use semio_s_plugin_norm_compliance::CheckReport;

const TABLE: &str = include_str!("🧪️tests/🔣️.json");

/// 📖️ The word lists of the rule, shared with the Python twin.
pub struct Rule {
    references: Vec<String>,
    links: Vec<String>,
    english: Vec<String>,
}

fn list(table: &serde_json::Value, key: &str) -> Vec<String> {
    table[key].as_array().expect("list").iter().map(|item| item.as_str().expect("text").to_owned()).collect()
}

fn bare(word: &str) -> &str {
    word.trim_matches(|c: char| "()[]{};:!?„“\"'".contains(c)).trim_end_matches(['.', ','])
}

fn decimal(word: &str, mark: char) -> bool {
    let number = bare(word).trim_start_matches(['-', '−', '+', '=', '≤', '≥', '<', '>', '≈']);
    let mut parts = number.splitn(2, mark);
    let (whole, rest) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    !whole.is_empty() && whole.chars().all(|c| c.is_ascii_digit()) && rest.starts_with(|c: char| c.is_ascii_digit()) && !rest.contains(['.', ','])
}

impl Rule {
    pub fn read() -> Self {
        let table: serde_json::Value = serde_json::from_str(TABLE).expect("table");
        Self { references: list(&table, "references"), links: list(&table, "links"), english: list(&table, "english") }
    }

    fn reference(&self, word: &str) -> bool {
        let word = word.trim_start_matches(['(', '[']);
        word.starts_with('§') || self.references.iter().any(|name| word.trim_end_matches([',', ':']) == name) || word.contains('-') && word.starts_with(|c: char| c.is_ascii_digit())
    }

    /// 🔎️ Every fault of `text`; `names` are entered names and ids, which the rule does not read.
    pub fn faults(&self, text: &str, names: &[&str]) -> Vec<String> {
        let text = names.iter().filter(|name| !name.is_empty()).fold(text.to_owned(), |text, name| text.replace(name, " "));
        let words: Vec<&str> = text.split_whitespace().flat_map(|word| word.split_inclusive(['=', '/'])).collect();
        let (mut faults, mut cited, mut listed) = (Vec::new(), false, false);
        for (index, word) in words.iter().enumerate() {
            let before = index.checked_sub(1).map_or("", |at| words[at]);
            let enclosed = word.starts_with('(') && word.trim_end_matches(['.', ',', ';', ':']).ends_with(')');
            let point = decimal(word, '.');
            let clause = point && (enclosed || self.reference(before) || cited && (before.ends_with(',') || self.links.iter().any(|link| link == before)));
            if point && !clause {
                faults.push(format!("point {}", bare(word)));
            }
            cited = clause || self.reference(word) || cited && self.links.iter().any(|link| link == word);
            let comma = decimal(word, ',');
            if comma && listed {
                faults.push(format!("list {}", bare(word)));
            }
            listed = comma && word.ends_with(',');
            let token = bare(word);
            let id = token.chars().any(|c| c.is_ascii_digit() || "._@[]#".contains(c)) || token.chars().zip(token.chars().skip(1)).any(|(a, b)| a.is_lowercase() && b.is_uppercase());
            if !id {
                faults.extend(token.split(|c: char| !c.is_alphabetic()).filter(|part| self.english.iter().any(|english| *english == part.to_lowercase())).map(|part| format!("english {part}")));
            }
        }
        faults
    }

    /// 🇩🇪️ Every fault in the German texts of `report`, as `check id: fault: text`.
    pub fn report_faults(&self, report: &CheckReport, names: &[&str]) -> Vec<String> {
        let mut found = Vec::new();
        for check in &report.checks {
            let remedies = check.remedies.iter().flat_map(|remedy| [&remedy.target.label, &remedy.action]);
            for text in [&check.title, &check.subject.label, &check.explanation].into_iter().chain(remedies) {
                found.extend(self.faults(&text.de, names).into_iter().map(|fault| format!("{}: {fault}: {}", check.id, text.de)));
            }
        }
        found
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
