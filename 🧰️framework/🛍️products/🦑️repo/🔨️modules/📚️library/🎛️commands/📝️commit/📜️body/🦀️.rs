//! 📜️ The bundle body an agent writes: emoji scopes, day sections and bullets.

use super::bullets::{bullet_emoji_validation_error, is_bullet};
use super::bundle_model::{is_date_section, wip_subject_epoch, Bundle, DateSection, METRIC, MERGE};
use super::dates::normalize_date_line;
use super::labels::{bundle_scope_label_error, is_bundle_scope_line, normalize_bundle_scope_label};
use super::texts::{plain, refuse, Outcome};

/// 🚫️ The refusal for a stdin that is a full commit message instead of a bundle body.
pub fn commit_bundle_body_error(text: &str) -> Option<String> {
    let first = text.trim().split('\n').find(|line| !line.trim().is_empty()).map_or("", str::trim);
    if wip_subject_epoch(first).is_some() {
        return Some(format!("commit: stdin must not include the bundle subject (…{MERGE}) — script adds it"));
    }
    if (first.starts_with("🐙\u{FE0F}") || first.starts_with("🧑\u{FE0F}")) && first.contains(super::bundle_model::FLAG) {
        return Some("commit: stdin must not include micro-commit subject lines".to_owned());
    }
    if text.split('\n').any(|line| line.starts_with(METRIC)) {
        return Some(format!("commit: stdin must not include the {METRIC} footer — script adds it"));
    }
    if text.split('\n').any(|line| super::bundle_model::day_len(line).is_some_and(|len| line[len..].starts_with(METRIC))) {
        return Some(format!("commit: stdin must not include per-day {METRIC} — script adds it to each \u{1F386}\u{FE0F} line"));
    }
    None
}

fn validate_bullet_line(bullet: &str) -> Outcome<()> {
    if !is_bullet(bullet) { return Err(refuse("invalid", "body.bullet-must-start-with-then", &[("bullet", bullet.to_owned())])); }
    if let Some(error) = bullet_emoji_validation_error(&[bullet.to_owned()]) { return Err(plain(error.replacen("micro-commit:", "commit:", 1))); }
    if is_date_section(bullet.trim()) { return Err(refuse("failed", "body.use-a-date-section-line", &[])); }
    Ok(())
}

fn scope(line: &str) -> Outcome<Bundle> {
    if let Some(error) = bundle_scope_label_error(line) { return Err(plain(error)); }
    Ok(Bundle { label: normalize_bundle_scope_label(line), dates: Vec::new() })
}

/// 📦️ Parses the agent bundle body into scopes, days and bullets.
pub fn parse_commit_bundle_body(text: &str) -> Outcome<Vec<Bundle>> {
    let mut bundles: Vec<Bundle> = Vec::new();
    let mut current: Option<Bundle> = None;
    let mut day: Option<DateSection> = None;
    for raw in text.split('\n') {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(METRIC) || line.starts_with("Signed-off-by:") { continue; }
        let candidate = normalize_date_line(line);
        if is_date_section(&candidate) {
            let Some(bundle) = current.as_mut() else { return Err(refuse("failed", "body.date-section-before-bundle-scope", &[("line", line.to_owned())])) };
            if let Some(section) = day.take() { bundle.dates.push(section); }
            day = Some(DateSection { date_line: candidate, bullets: Vec::new() });
            continue;
        }
        if let Some(section) = day.as_mut() {
            if is_bundle_scope_line(line) {
                let next = scope(line)?;
                if let Some(mut bundle) = current.take() {
                    bundle.dates.push(day.take().expect("open day"));
                    bundles.push(bundle);
                }
                current = Some(next);
                day = None;
                continue;
            }
            validate_bullet_line(line)?;
            section.bullets.push(line.to_owned());
            continue;
        }
        if is_bundle_scope_line(line) {
            let next = scope(line)?;
            if let Some(bundle) = current.take() { bundles.push(bundle); }
            current = Some(next);
            continue;
        }
        return Err(if current.is_none() { refuse("invalid", "body.expected-emoji-bundle-scope-got", &[("line", line.to_owned())]) } else { refuse("invalid", "body.expected-yy-mm-dd-date", &[("line", line.to_owned())]) });
    }
    if let Some(mut bundle) = current.take() {
        if let Some(section) = day.take() { bundle.dates.push(section); }
        bundles.push(bundle);
    }
    if bundles.is_empty() { return Err(refuse("missing", "body.at-least-one-emoji-bundle", &[])); }
    for bundle in &bundles {
        if bundle.dates.is_empty() { return Err(refuse("invalid", "body.bundle-needs-at-least-one", &[("label", bundle.label.clone())])); }
        for section in &bundle.dates {
            if section.bullets.is_empty() { return Err(refuse("invalid", "body.in-needs-at-least-one", &[("dateLine", section.date_line.clone()), ("label", bundle.label.clone())])); }
        }
    }
    Ok(bundles)
}
