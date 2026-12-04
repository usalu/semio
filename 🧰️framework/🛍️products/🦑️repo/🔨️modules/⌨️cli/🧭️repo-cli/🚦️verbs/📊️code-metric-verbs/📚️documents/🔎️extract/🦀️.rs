//! 📚 Documentation and requirements extracted from authored source and Markdown.

use semio_framework_repo_languages as languages;
use semio_framework_repo_model::{build_definition_id, build_section_id, Section};
use semio_framework_repo_statutes::is_spec_text;
use std::fmt::Write as _;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Docs,
    Requirements,
}

impl Kind {
    pub(super) fn heading(self) -> &'static str {
        match self {
            Self::Docs => "Docs",
            Self::Requirements => "Requirements",
        }
    }

    fn accepts(self, text: &str) -> bool {
        (self == Self::Requirements) == is_spec_text(text)
    }
}

pub(super) fn entry(out: &mut String, kind: &str, id: &str, text: &str) {
    if !text.trim().is_empty() {
        writeln!(out, "\n## [{id}](repo://{kind}/{id})\n\n{}", text.trim()).unwrap();
    }
}

pub(super) fn markdown(content: &str, kind: Kind) -> String {
    let mut found = false;
    let mut lines = Vec::new();
    let mut headings = languages::MarkdownHeadingScan::default();
    for line in content.lines() {
        if let Some(title) = headings.heading_line(line).and_then(|heading| heading.strip_prefix('#')).filter(|rest| rest.starts_with(char::is_whitespace)) {
            if found {
                break;
            }
            let title = title
                .trim()
                .trim_start_matches(|c: char| matches!(c as u32, 0x1F000..=0x1FFFF | 0x2600..=0x27FF | 0xFE00..=0xFE0F))
                .trim_start();
            found = title == kind.heading();
        } else if found {
            lines.push(line);
        }
    }
    lines.join("\n")
}

fn meta(text: &str) -> bool {
    (text.starts_with('[') && text.contains("]("))
        || text.starts_with(|c: char| c.is_ascii_digit())
        || ["#region", "#endregion", "region ", "endregion", "💻", "🧰", "🔬"].iter().any(|prefix| text.starts_with(prefix))
        || text == "region"
}

fn license(text: &str) -> bool {
    let lower = text.to_lowercase();
    ["gnu", "license", "free software", "warranty", "redistribute", "copyright"].iter().any(|term| lower.contains(term))
}

fn header(lines: &[&str], prefix: &str, kind: Kind) -> String {
    let mut picked = Vec::new();
    for block in lines.split(|line| line.trim().is_empty()) {
        let comments: Vec<_> = block.iter().filter_map(|line| line.trim().strip_prefix(prefix).map(str::trim)).collect();
        let spec = comments.iter().any(|line| is_spec_text(line));
        if kind == Kind::Requirements && spec {
            picked.extend(comments);
        } else if kind == Kind::Docs && !spec && comments.iter().any(|line| !meta(line)) && !comments.iter().any(|line| license(line)) {
            return comments.join("\n");
        }
    }
    picked.join("\n")
}

fn section_entries(
    out: &mut String,
    lines: &[&str],
    prefix: &str,
    file: &str,
    sections: &[Section],
    kind: Kind,
    parents: &mut Vec<String>,
) {
    for s in sections {
        let start = s.start_line.saturating_sub(1).max(0) as usize;
        let end = (s.end_line.saturating_sub(1).max(0) as usize).min(lines.len());
        let block = lines.get(start..end).unwrap_or_default();
        parents.push(format!("{}{}", s.emoji, s.name));
        if s.name.eq_ignore_ascii_case("header") {
            entry(out, "file", file, &header(block, prefix, kind));
        } else if !s.name.eq_ignore_ascii_case("license") {
            let remarks: Vec<_> = block
                .iter()
                .map(|line| line.trim())
                .filter(|line| !line.is_empty())
                .map_while(|line| line.strip_prefix(prefix))
                .map(str::trim)
                .filter(|text| !meta(text) && !license(text) && kind.accepts(text))
                .collect();
            entry(out, "section", &build_section_id(file, parents), &remarks.join("\n"));
        }
        section_entries(out, lines, prefix, file, &s.children, kind, parents);
        parents.pop();
    }
}

pub(super) fn source(out: &mut String, content: &str, path: &str, file: &str, kind: Kind) {
    let Some(language) = languages::language_for_path(path) else {
        return;
    };
    let prefix = language.comment_prefix.as_str();
    if prefix.is_empty() {
        return;
    }
    let lines: Vec<_> = content.lines().collect();
    let rust = language.name == "rust";
    if rust {
        let docs: Vec<_> = lines
            .iter()
            .map(|line| line.trim())
            .skip_while(|line| line.is_empty())
            .map_while(|line| line.strip_prefix("//!"))
            .map(str::trim)
            .filter(|text| kind.accepts(text))
            .collect();
        entry(out, "file", file, &docs.join("\n"));
    }
    section_entries(out, &lines, prefix, file, &languages::parse_sections_with(language, content), kind, &mut Vec::new());
    for def in languages::parse_definitions(content, path) {
        let before = (def.start_line.saturating_sub(1).max(0) as usize).min(lines.len());
        let mut comments: Vec<_> = lines[..before]
            .iter()
            .rev()
            .map(|line| line.trim())
            .skip_while(|line| rust && line.starts_with("#[") && line.ends_with(']'))
            .map_while(|line| {
                if rust && line.starts_with("//!") {
                    return None;
                }
                if rust && !line.starts_with("////") {
                    if let Some(text) = line.strip_prefix("///") {
                        return Some(text);
                    }
                }
                line.strip_prefix(prefix)
            })
            .map(str::trim)
            .filter(|text| !meta(text) && kind.accepts(text))
            .collect();
        comments.reverse();
        entry(out, "definition", &build_definition_id(file, &[], &def.name, def.kind), &comments.join("\n"));
    }
}
