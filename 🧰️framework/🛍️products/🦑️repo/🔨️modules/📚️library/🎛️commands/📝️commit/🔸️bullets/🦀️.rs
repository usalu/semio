//! 🔸️ Micro-commit bullets: `{emoji}{description}` lines, their validation and the staged area coverage.

use super::bundle_model::{day_len, FIREWORK, FLAG, METRIC, MOON, SUN};
use super::emoji_presentation::{cluster_len, is_pictographic};
use super::git::Git;
use super::texts::{plain, refuse, Outcome};

const RESERVED_LEADS: [&str; 4] = ["🎆\u{FE0F}", "📊\u{FE0F}", "🔢\u{FE0F}", FLAG];
const TICKETS_DIR: &str = "🎫\u{FE0F}tickets/";

fn space(c: char) -> bool {
    c.is_whitespace() || c == '\u{FEFF}'
}

/// 🔸️ Whether a bullet is an emoji directly followed by text.
pub fn is_bullet(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(is_pictographic) && chars.next().is_some_and(|c| !space(c))
}

/// 🏷️ The leading emoji clusters of a bullet line.
pub fn bullet_lead_emoji(line: &str) -> String {
    let line = line.trim();
    let mut end = 0;
    while let Some(len) = cluster_len(&line[end..]) { end += len; }
    line[..end].to_owned()
}

/// 🔸️ Formats one bullet as `{emoji}{description}`.
pub fn format_bullet_line(line: &str) -> String {
    let body = line.trim().trim_start_matches('-').trim_start_matches(space);
    let lead = bullet_lead_emoji(body);
    if lead.is_empty() || body.len() == lead.len() { return body.to_owned(); }
    let rest = &body[lead.len()..];
    let stripped = rest.trim_start_matches(space);
    if stripped.len() == rest.len() { body.to_owned() } else { format!("{lead}{stripped}") }
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// 📝️ Normalizes authored bullet lines to `{emoji}{description}`, at most eight.
pub fn normalize_bullet_lines(text: &str) -> Vec<String> {
    text.split('\n').map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#') && !line.starts_with(METRIC)).map(format_bullet_line).filter(|line| utf16_len(line) > 1).take(8).collect()
}

/// 🚫️ The refusal for a bullet that spells a reserved or timestamp emoji.
pub fn bullet_emoji_validation_error(bullets: &[String]) -> Option<String> {
    for bullet in bullets {
        let lead = bullet_lead_emoji(bullet);
        if RESERVED_LEADS.contains(&lead.as_str()) {
            return Some(format!("micro-commit: {lead} is reserved for subject/timestamp/uloc — start each bullet with the emoji that best matches that line's description"));
        }
        if day_len(bullet.trim()).is_some() {
            return Some(format!("micro-commit: bullet must not copy the {FIREWORK}YY{MOON}MM{SUN}DD timestamp pattern — use one leading emoji that fits the change, not the calendar line"));
        }
    }
    None
}

/// 🚫️ Refuses a bullet that is not an emoji directly followed by text.
pub fn validate_bullet_spacing(bullets: &[String]) -> Outcome<()> {
    bullets.iter().find(|bullet| !is_bullet(bullet)).map_or(Ok(()), |bullet| Err(refuse("invalid", "bullets.bullet-must-start-with-then", &[("bullet", bullet.clone())])))
}

/// 🚫️ Refuses reserved and timestamp lead emojis.
pub fn validate_bullet_emojis(bullets: &[String]) -> Outcome<()> {
    bullet_emoji_validation_error(bullets).map_or(Ok(()), |error| Err(plain(error)))
}

fn prepared_path(git: &Git) -> std::path::PathBuf {
    git.git_dir().join("compose-micro-commit-bullets")
}

/// 💾️ Stores the prepared bullets in the git directory.
pub fn write_prepared_bullets(git: &Git, bullets: &[String]) {
    let _ = std::fs::write(prepared_path(git), format!("{}\n", bullets.join("\n")));
}

/// 📖️ Reads the prepared bullets.
pub fn read_prepared_bullets(git: &Git) -> Vec<String> {
    std::fs::read_to_string(prepared_path(git)).map(|text| normalize_bullet_lines(&text)).unwrap_or_default()
}

fn is_product(path: &str) -> bool {
    let trimmed = path.trim_start_matches(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '/' || c == '-'));
    ["framework", "puzzle", "compose", "cad", "ui", "mathematical", "infinite", "elements", "coda", "reuse", "s"].iter().any(|name| trimmed.match_indices(name).any(|(at, _)| (at == 0 || trimmed[..at].ends_with('/')) && trimmed[at + name.len()..].starts_with('/')))
}

struct Area {
    id: &'static str,
    matches: fn(&str) -> bool,
    keywords: &'static [&'static str],
}

fn areas() -> [Area; 5] {
    [
        Area { id: "ticket plans", matches: |p| p.contains(TICKETS_DIR) && p.ends_with(".plan.md"), keywords: &["plan"] },
        Area { id: ".agents", matches: |p| p.contains(".agents") && !p.ends_with("SKILL.md"), keywords: &["skill", "agent"] },
        Area { id: "repo", matches: |p| p.contains("repo/"), keywords: &["hook", "micro-commit"] },
        Area { id: ".devcontainer", matches: |p| p.contains(".devcontainer"), keywords: &["devcontainer"] },
        Area { id: "product", matches: is_product, keywords: &[] },
    ]
}

fn insignificant(path: &str) -> bool {
    path.ends_with("/micro-commit.ts") || path.ends_with("/index.test.ts") || path.ends_with("SKILL.md")
}

/// 🔤️ The path tokens used to check whether bullets mention a staged file.
pub fn path_tokens_for_bullet_coverage(path: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    for token in path.to_lowercase().split(['/', '.', '_', '-']).filter(|token| utf16_len(token) >= 4) {
        if !tokens.iter().any(|seen| seen == token) { tokens.push(token.to_owned()); }
    }
    tokens
}

fn mentions(text: &str, paths: &[&String]) -> bool {
    let mut tokens: std::collections::HashSet<String> = std::collections::HashSet::new();
    paths.iter().flat_map(|path| path_tokens_for_bullet_coverage(path)).filter(|token| tokens.insert(token.clone())).any(|token| text.contains(&token))
}

const OTHER_AREA: &str = "other staged paths";

fn partition<'a>(staged: &'a [String]) -> Vec<(&'static str, &'static [&'static str], Vec<&'a String>)> {
    let significant: Vec<&String> = staged.iter().filter(|path| !insignificant(path)).collect();
    let mut matched = vec![false; significant.len()];
    let mut parts: Vec<(&'static str, &'static [&'static str], Vec<&String>)> = areas()
        .into_iter()
        .map(|area| {
            let files = significant.iter().enumerate().filter(|(_, path)| (area.matches)(path)).map(|(index, path)| {
                matched[index] = true;
                *path
            });
            (area.id, area.keywords, files.collect())
        })
        .collect();
    parts.push((OTHER_AREA, &[], significant.iter().zip(&matched).filter(|(_, hit)| !**hit).map(|(path, _)| *path).collect()));
    parts
}

/// 🗺️ The staged areas the bullets must cover and how many significant paths each holds, in check order.
pub fn staged_area_counts(staged: &[String]) -> Vec<(String, usize)> {
    partition(staged).into_iter().filter(|(_, _, files)| !files.is_empty()).map(|(id, _, files)| (id.to_owned(), files.len())).collect()
}

/// 🧪️ The staged area ids that the bullets do not reflect.
pub fn uncovered_staged_areas(bullets: &[String], staged: &[String]) -> Vec<String> {
    let text = bullets.join("\n").to_lowercase();
    partition(staged)
        .into_iter()
        .filter(|(_, keywords, files)| !files.is_empty() && !(keywords.iter().any(|keyword| text.contains(keyword)) || mentions(&text, files)))
        .map(|(id, _, _)| id.to_owned())
        .collect()
}

/// 🚫️ Refuses bullets that skip a staged area.
pub fn validate_bullets_against_staged(bullets: &[String], staged: &[String]) -> Outcome<()> {
    let missed = uncovered_staged_areas(bullets, staged);
    if missed.is_empty() { Ok(()) } else { Err(refuse("failed", "bullets.must-cover-every-staged-area", &[("missing", missed.join(", "))])) }
}

/// 🗂️ The staged paths.
pub fn list_cached_paths(git: &Git) -> Vec<String> {
    git.cached_names(&[])
}

fn is_ticket_json(path: &str) -> bool {
    let prefix = format!(".\u{1F9EC}semio/\u{1F991}\u{FE0F}repo/{TICKETS_DIR}");
    let suffix = "/\u{1F3AB}\u{FE0F}ticket.json";
    path.strip_prefix(prefix.as_str()).and_then(|rest| rest.strip_suffix(suffix)).is_some_and(|middle| !middle.is_empty())
}

/// 🎫️ The staged added ticket documents.
pub fn list_added_ticket_paths(git: &Git) -> Vec<String> {
    git.cached_names(&["--diff-filter=A"]).into_iter().filter(|path| is_ticket_json(path)).collect()
}

/// 🎫️ The `{emoji}{title}` bullets of the staged added tickets.
pub fn ticket_bullets(git: &Git) -> Vec<String> {
    list_added_ticket_paths(git)
        .iter()
        .filter_map(|rel| serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(git.root.join(rel)).ok()?).ok())
        .filter_map(|ticket| Some(format!("{}{}", ticket["emoji"].as_str().filter(|e| !e.is_empty())?, ticket["title"].as_str().filter(|t| !t.is_empty())?)))
        .collect()
}

