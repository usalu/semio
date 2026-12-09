//! 🔢️ The micro-commit counter `…🚩️NNN`, its WIP epoch and the second stamp.

use super::bundle_model::{FIREWORK, FLAG, MOON, SUN, CLOCK, WATCH, TIMER};
use super::clock::Moment;
use super::contributor::Contributor;
use super::emoji_presentation::normalize;
use super::git::Git;
use super::texts::{refuse, Outcome};

fn is_selector(c: char) -> bool {
    matches!(c, '\u{FE0E}' | '\u{FE0F}')
}

fn peel<'a>(text: &'a str, marker: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    if let Some(rest) = text.strip_suffix(is_selector).and_then(|t| t.strip_suffix(marker)) { out.push(rest); }
    if let Some(rest) = text.strip_suffix(marker) { out.push(rest); }
    out
}

fn without_two_digits(text: &str) -> Option<&str> {
    let cut = text.len().checked_sub(2)?;
    (text.is_char_boundary(cut) && text[cut..].bytes().all(|b| b.is_ascii_digit())).then(|| &text[..cut])
}

fn ends_with_epoch(group: &str) -> bool {
    let Some(rest) = without_two_digits(group) else { return false };
    peel(rest, SUN).into_iter().filter_map(without_two_digits).flat_map(|r| peel(r, MOON)).filter_map(without_two_digits).flat_map(|r| peel(r, FIREWORK)).any(|r| !r.is_empty())
}

fn two_digits(n: i32) -> String {
    format!("{n:02}")
}

/// ⛏️ Reads the counter and epoch from a subject `…🚩️NNN`.
pub fn extract_counter(subject: &str) -> Option<(u64, String)> {
    let s = subject.trim();
    let digits = s.bytes().rev().take_while(u8::is_ascii_digit).count();
    if digits == 0 { return None; }
    let (head, number) = s.split_at(s.len() - digits);
    let group = peel_flag(head)?;
    ends_with_epoch(group).then(|| (number.parse().unwrap_or(u64::MAX), group.to_owned()))
}

fn peel_flag(head: &str) -> Option<&str> {
    head.strip_suffix(is_selector).and_then(|t| t.strip_suffix(FLAG)).or_else(|| head.strip_suffix(FLAG))
}

/// 🔢️ Reads GitKraken numeric-only subjects.
pub fn extract_numeric_counter(subject: &str) -> Option<u64> {
    let s = subject.trim();
    (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<u64>().ok()).flatten().filter(|n| *n > 0)
}

/// 🏷️ Reads the WIP epoch from a bundle squash tag `…🎆️YY🌙️MM☀️DD🚩️`.
pub fn line1_base_from_bundle_tag(tag: &str) -> Option<String> {
    let group = peel_flag(tag.trim())?;
    ends_with_epoch(group).then(|| group.to_owned())
}

/// 🧭️ The historical WIP epoch; the reference spelling never rewrites the contributor prefix.
pub fn canonical_wip_line1_base(line1_base: &str, _contributor: &Contributor) -> String {
    line1_base.to_owned()
}

/// 🕰️ Bumps the counter from recent subjects, newest first.
pub fn bump_counter_from_history(subjects: &[String], contributor: &Contributor, now: &Moment, wip_line1_base: Option<&str>) -> Outcome<(String, String)> {
    let fresh = format!("{}{}{FIREWORK}{}{MOON}{}{SUN}{}", contributor.emoji, contributor.alias, two_digits(now.year % 100), two_digits(now.month as i32), two_digits(now.day as i32));
    let prefix = normalize(&format!("{}{}", contributor.emoji, contributor.alias));
    let (mut max, mut base): (u64, Option<String>) = (0, None);
    for subject in subjects {
        if let Some((nnn, line1)) = extract_counter(subject) {
            if !normalize(&line1).starts_with(&prefix) { continue; }
            max = max.max(nnn);
            if base.is_none() { base = Some(line1); }
        } else if let Some(n) = extract_numeric_counter(subject) {
            max = max.max(n);
        }
    }
    let epoch = canonical_wip_line1_base(&base.or_else(|| wip_line1_base.map(str::to_owned)).unwrap_or(fresh), contributor);
    if max > 0 { return Ok((epoch, format!("{:03}", max + 1))); }
    let epoch_prefix = normalize(&format!("{}{}{FIREWORK}", contributor.emoji, contributor.alias));
    let unparsed = subjects.iter().find(|subject| {
        let normalized = normalize(subject.trim());
        let digits = normalized.bytes().rev().take_while(u8::is_ascii_digit).count();
        normalized.starts_with(&epoch_prefix) && digits > 0 && normalized[..normalized.len() - digits].ends_with('🚩') && extract_counter(subject).is_none()
    });
    if let Some(subject) = unparsed { return Err(refuse("failed", "counter.refusing-to-reset-to-because", &[("subject", subject.clone())])); }
    Ok((epoch, "001".to_owned()))
}

/// 🎆️ The persisted WIP epoch from formatted history or the latest bundle tag.
pub fn contributor_wip_line1_base(git: &Git, contributor: &Contributor) -> Option<String> {
    let prefix = normalize(&format!("{}{}", contributor.emoji, contributor.alias));
    let log = git.git(&["log", "--format=%s", "-1000"]).out;
    if let Some((_, base)) = log.split('\n').filter_map(extract_counter).find(|(_, base)| normalize(base).starts_with(&prefix)) { return Some(base); }
    let tags = git.git(&["tag", "-l", "--sort=-creatordate"]).out;
    tags.split('\n').filter_map(line1_base_from_bundle_tag).find(|base| normalize(base).starts_with(&prefix))
}

/// ⏭️ The next epoch and counter of the contributor.
pub fn next_counter(git: &Git, contributor: &Contributor, now: &Moment) -> Outcome<(String, String)> {
    let log = git.git(&["log", "--format=%s", "-40"]).out;
    let subjects: Vec<String> = log.split('\n').filter(|line| !line.is_empty()).map(str::to_owned).collect();
    bump_counter_from_history(&subjects, contributor, now, contributor_wip_line1_base(git, contributor).as_deref())
}

/// ⏱️ The `🎆️YY🌙️MM☀️DD⏰️HH⌚️mm⏱️ss` stamp.
pub fn format_second(now: &Moment) -> String {
    format!("{FIREWORK}{}{MOON}{}{SUN}{}{CLOCK}{}{WATCH}{}{TIMER}{}", two_digits(now.year % 100), two_digits(now.month as i32), two_digits(now.day as i32), two_digits(now.hour as i32), two_digits(now.minute as i32), two_digits(now.second as i32))
}
