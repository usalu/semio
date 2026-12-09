//! ⚖️ The fleet verdict of every origin from the attestations, the retirements, the published heads and the journal windows: the pure twin of `judgeFleetV1`, reduced to what `repo fleet status` shows (the verdict of each origin).
//!
//! @see ../../../../../../../../../🤝️shared-worktree/🩺️attest/🟦️.ts `judgeFleetV1`, `compareCheckpointsV1`, `separateOutliersV1`

use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::Q;
use std::collections::{BTreeMap, BTreeSet};

pub type Cursor = (f64, f64);
pub type Cut = BTreeMap<String, Cursor>;

const FRESH_SECONDS: f64 = 60.0;
const SKEW_SECONDS: f64 = 30.0;
const BUCKETS: usize = 256;
const START: Cursor = (0.0, 0.0);

/// 🪟️ The events of one origin between two cursors, in journal order, as `(end, path, ms)`.
pub struct Window { pub from: Cursor, pub to: Cursor, pub events: Vec<(Cursor, String, f64)> }

pub type Windows = BTreeMap<String, Window>;

pub fn cursor(value: &Json) -> Cursor { (value.at("segment").num(), value.at("bytes").num()) }

pub fn cut(value: &Json) -> Cut { value.entries().iter().map(|(origin, at)| (origin.clone(), cursor(at))).collect() }

fn behind(left: Cursor, right: Cursor) -> bool { left.0 < right.0 || left.0 == right.0 && left.1 < right.1 }

/// 🪣️ The bucket of a path: the low eight bits of the 32-bit FNV-1a hash over the NFC spelling in UTF-8.
pub fn bucket_of(path: &str) -> usize {
    let spelled = nfc(path);
    let mut hash: u32 = 0x811c9dc5;
    for byte in spelled.bytes() { hash ^= u32::from(byte); hash = hash.wrapping_mul(0x01000193); }
    (hash & (BUCKETS as u32 - 1)) as usize
}

fn nfc(raw: &str) -> String {
    if raw.chars().all(|character| matches!(character, '\u{0}'..='\u{ff}' | '\u{200d}' | '\u{fe0e}'..='\u{fe0f}' | '\u{1f000}'..='\u{1faff}')) { return raw.to_owned(); }
    platform_nfc(raw).unwrap_or_else(|| raw.to_owned())
}

#[cfg(target_os = "macos")]
fn platform_nfc(raw: &str) -> Option<String> {
    use std::ffi::c_void;
    type Cf = *mut c_void;
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringCreateWithCharacters(allocator: Cf, characters: *const u16, count: isize) -> Cf;
        fn CFStringCreateMutableCopy(allocator: Cf, maximum: isize, string: Cf) -> Cf;
        fn CFStringNormalize(string: Cf, form: isize);
        fn CFStringGetLength(string: Cf) -> isize;
        fn CFStringGetCharacterAtIndex(string: Cf, index: isize) -> u16;
        fn CFRelease(value: *const c_void);
    }
    let utf16: Vec<_> = raw.encode_utf16().collect();
    let default = std::ptr::null_mut();
    let copy = unsafe {
        let original = CFStringCreateWithCharacters(default, utf16.as_ptr(), utf16.len() as isize);
        if original.is_null() { return None; }
        let copy = CFStringCreateMutableCopy(default, 0, original);
        CFRelease(original);
        copy
    };
    if copy.is_null() { return None; }
    let text: Vec<_> = unsafe {
        CFStringNormalize(copy, 2);
        let text = (0..CFStringGetLength(copy)).map(|index| CFStringGetCharacterAtIndex(copy, index)).collect();
        CFRelease(copy);
        text
    };
    String::from_utf16(&text).ok()
}

#[cfg(windows)]
fn platform_nfc(raw: &str) -> Option<String> {
    #[link(name = "normaliz")]
    unsafe extern "system" {
        fn NormalizeString(form: i32, source: *const u16, length: i32, destination: *mut u16, capacity: i32) -> i32;
    }
    let source: Vec<_> = raw.encode_utf16().collect();
    let length = i32::try_from(source.len()).ok()?;
    let capacity = unsafe { NormalizeString(1, source.as_ptr(), length, std::ptr::null_mut(), 0) };
    if capacity <= 0 { return None; }
    let mut destination = vec![0; capacity as usize];
    let count = unsafe { NormalizeString(1, source.as_ptr(), length, destination.as_mut_ptr(), capacity) };
    if count <= 0 { return None; }
    String::from_utf16(&destination[..count as usize]).ok()
}

#[cfg(not(any(target_os = "macos", windows)))]
fn platform_nfc(_: &str) -> Option<String> { None }

fn git_path(path: &str) -> bool {
    path == ".cache/f/index-base" || path.starts_with(".cache/f/index/") || path == ".git/HEAD" || path == ".git/packed-refs" || path.starts_with(".git/refs/heads/")
        || [".gitignore", ".gitattributes", ".gitmodules"].iter().any(|name| path.strip_suffix(name).is_some_and(|rest| rest.is_empty() || rest.ends_with('/')))
}

/// 🕳️ The events that lie between two spans: how many, the buckets they touch and whether one touches the git state.
pub struct Gap { pub events: usize, pub buckets: BTreeSet<usize>, pub git: bool }

pub struct Span { pub from: Cut, pub to: Cut }

/// 🕳️ The events two spans do not certainly share; `None` when a window does not cover a difference.
pub fn gap_between(left: &Span, right: &Span, windows: &Windows) -> Option<Gap> {
    let mut gap = Gap { events: 0, buckets: BTreeSet::new(), git: false };
    let origins: BTreeSet<&String> = left.from.keys().chain(left.to.keys()).chain(right.from.keys()).chain(right.to.keys()).collect();
    for origin in origins {
        let at = |cut: &Cut| cut.get(origin).copied().unwrap_or(START);
        let (lows, highs) = ([at(&left.from), at(&right.from)], [at(&left.to), at(&right.to)]);
        let low = if behind(lows[0], lows[1]) { lows[0] } else { lows[1] };
        let high = if behind(highs[0], highs[1]) { highs[1] } else { highs[0] };
        if !behind(low, high) { continue; }
        let window = windows.get(origin)?;
        if behind(low, window.from) || behind(window.to, high) { return None; }
        for (end, path, _) in &window.events {
            if behind(low, *end) && !behind(high, *end) { gap.events += 1; gap.buckets.insert(bucket_of(path)); if git_path(path) { gap.git = true; } }
        }
    }
    Some(gap)
}

/// ⏱️ The time of the oldest event behind the heads but not below the cut: `Some(None)` when the cut has seen everything, `None` when the windows do not cover the difference.
pub fn oldest_unseen(cut: &Cut, heads: &Cut, windows: &Windows) -> Option<Option<f64>> {
    let mut oldest: Option<f64> = None;
    for (origin, head) in heads {
        let at = cut.get(origin).copied().unwrap_or(START);
        if !behind(at, *head) { continue; }
        let window = windows.get(origin)?;
        if behind(at, window.from) || behind(window.to, *head) { return None; }
        for (end, _, ms) in &window.events { if behind(at, *end) && !behind(*head, *end) { oldest = Some(oldest.map_or(*ms, |old| old.min(*ms))); } }
    }
    Some(oldest)
}

fn recent_at(now: f64, wall: f64) -> bool { let raw = ((now - wall) / 1000.0).floor(); raw <= FRESH_SECONDS && raw >= -SKEW_SECONDS }

fn slice_of(buckets: &str, bucket: usize) -> &str { buckets.get(bucket * 4..bucket * 4 + 4).unwrap_or("") }

fn mask_buckets(mask: &str) -> BTreeSet<usize> {
    let digits: Vec<u32> = mask.chars().rev().map(|digit| digit.to_digit(16).unwrap_or(0)).collect();
    (0..BUCKETS).filter(|bucket| digits.get(bucket / 4).is_some_and(|digit| digit >> (bucket % 4) & 1 == 1)).collect()
}

struct Item { field: &'static str, bucket: i64, left: String, right: String, same: bool }

fn span_of(checkpoint: &Json) -> Span {
    let from = cut(checkpoint.at("cursors"));
    let to = if checkpoint.is_defined("until") { cut(checkpoint.at("until")) } else { from.clone() };
    Span { from, to }
}

fn compare(left: &Json, right: &Json, now: f64, windows: &Windows) -> (Vec<Item>, BTreeSet<&'static str>) {
    let (mut items, mut known) = (Vec::new(), BTreeSet::new());
    let mut spread = |items: &mut Vec<Item>, field: &'static str, skip: &BTreeSet<usize>, one: &str, two: &str| {
        for bucket in 0..BUCKETS { if !skip.contains(&bucket) { let (a, b) = (slice_of(one, bucket), slice_of(two, bucket)); items.push(Item { field, bucket: bucket as i64, left: a.to_owned(), right: b.to_owned(), same: a == b }); } }
    };
    let (one, two) = (left.at("manifest"), right.at("manifest"));
    if left.is_defined("manifest") && right.is_defined("manifest") && recent_at(now, one.at("wallMs").num()) && recent_at(now, two.at("wallMs").num()) {
        if let Some(gap) = gap_between(&span_of(one), &span_of(two), windows).filter(|gap| gap.events == 0 || gap.buckets.len() < BUCKETS) {
            known.insert("manifest");
            spread(&mut items, "manifest", &gap.buckets, one.at("buckets").text(), two.at("buckets").text());
        }
    }
    let (first, second) = (left.at("git"), right.at("git"));
    if left.is_defined("git") && right.is_defined("git") && recent_at(now, first.at("wallMs").num()) && recent_at(now, second.at("wallMs").num()) {
        if let Some(gap) = gap_between(&span_of(first), &span_of(second), windows).filter(|gap| !gap.git) {
            let dash = |value: &Json| if value.is_null() { "-".to_owned() } else { value.text().to_owned() };
            items.push(Item { field: "head.commit", bucket: -1, left: dash(first.at("head")), right: dash(second.at("head")), same: first.at("head") == second.at("head") });
            if (!first.at("indexTree").is_null() || first.at("head").is_null()) && (!second.at("indexTree").is_null() || second.at("head").is_null()) {
                known.insert("git");
                items.push(Item { field: "indexTree", bucket: -1, left: dash(first.at("indexTree")), right: dash(second.at("indexTree")), same: first.at("indexTree") == second.at("indexTree") });
            }
        }
    }
    let (above, below) = (left.at("view"), right.at("view"));
    if !left.is_defined("view") || !right.is_defined("view") { known.insert("view"); }
    else if recent_at(now, above.at("wallMs").num()) && recent_at(now, below.at("wallMs").num()) {
        if let Some(gap) = gap_between(&span_of(above), &span_of(below), windows).filter(|gap| !gap.git) {
            let mut skip = gap.buckets;
            skip.extend(mask_buckets(above.at("pending").text()));
            skip.extend(mask_buckets(below.at("pending").text()));
            if skip.len() < BUCKETS { known.insert("view"); spread(&mut items, "view.digest", &skip, above.at("buckets").text(), below.at("buckets").text()); }
        }
    }
    (items, known)
}

struct Pair { one: String, two: String, left: String, right: String }

fn separate(apart: &[Pair], alike: &[(String, String)], pointed: usize) -> (Vec<(String, String, String)>, BTreeSet<String>) {
    let (mut victims, mut ambiguous, mut removed) = (Vec::new(), BTreeSet::new(), BTreeSet::new());
    let mut rest: Vec<&Pair> = apart.iter().collect();
    while !rest.is_empty() {
        let mut score: BTreeMap<&str, i64> = BTreeMap::new();
        for item in &rest { *score.entry(&item.one).or_default() += 1; *score.entry(&item.two).or_default() += 1; }
        for (one, two) in alike {
            if removed.contains(one) || removed.contains(two) { continue; }
            if let Some(value) = score.get_mut(one.as_str()) { *value -= 1; }
            if let Some(value) = score.get_mut(two.as_str()) { *value -= 1; }
        }
        let (mut most, mut tied): (i64, Vec<&str>) = (i64::MIN, Vec::new());
        for (origin, value) in &score { if *value > most { most = *value; tied = vec![origin]; } else if *value == most { tied.push(origin); } }
        if tied.len() > 1 && pointed >= 3 {
            let kept: Vec<&Pair> = rest.iter().copied().filter(|item| !(tied.contains(&item.one.as_str()) && tied.contains(&item.two.as_str()))).collect();
            if kept.len() < rest.len() { for origin in &tied { ambiguous.insert((*origin).to_owned()); } rest = kept; continue; }
        }
        let victim = (*tied.last().expect("a scored origin")).to_owned();
        let first = rest.iter().find(|item| item.one == victim || item.two == victim).expect("a pair of the victim");
        let (value, expected) = if first.one == victim { (first.left.clone(), first.right.clone()) } else { (first.right.clone(), first.left.clone()) };
        removed.insert(victim.clone());
        rest.retain(|item| item.one != victim && item.two != victim);
        victims.push((victim, value, expected));
    }
    (victims, ambiguous)
}

const FIELDS: [&str; 12] = ["code", "manifest", "head.commit", "indexTree", "view.digest", "guards.pins", "guards.infoExclude", "guards.caseIgnore", "guards.caseMismatch", "guards.trackedIgnored", "guards.trackedRefused", "guards.modeMismatch"];
const COMPARED: [&str; 4] = ["manifest", "head.commit", "indexTree", "view.digest"];
const BROKEN_WINDOW: f64 = 120_000.0;

fn value_of(attestation: &Json, field: &str) -> Option<String> {
    let found = match field {
        "code" => attestation.at("code"),
        "manifest" => attestation.at("manifest"),
        "head.commit" => attestation.at("head").at("commit"),
        "indexTree" => attestation.at("indexTree"),
        "view.digest" => attestation.at("view").at("digest"),
        other => { let guards = attestation.at("guards"); if guards.is_null() { return None; } guards.at(&other[7..]) }
    };
    if found.is_null() { None } else { Some(found.show()) }
}

fn failure<'a>(attestation: &'a Json, prefix: &str, usable: impl Fn(&str) -> bool) -> Option<&'a str> {
    attestation.at("failures").list().iter().find(|row| row.at("kind").text().starts_with(prefix) && usable(row.at("kind").text()) && attestation.at("wallMs").num() - row.at("lastMs").num() < BROKEN_WINDOW).map(|row| &row.at("kind").text()[prefix.len()..])
}

struct State { fresh: bool, live: bool, checkpoint: bool }

/// 🧮️ One value that deviates from the value most settled workers hold (`value` is `None` for a missing one).
#[derive(Debug, PartialEq)]
pub struct Difference { pub origin: String, pub field: &'static str, pub value: Option<String>, pub expected: Option<String> }

/// ⚠️ A finding that never changes a verdict: the kind (`git-version`, `volume`, `over-budget`, `symlinks`, `code-fallback`, `guards-unknown`, `blobs`, `no-checkpoints`, `git-broken`, `stage`, `never-attested`, `view`) and its detail.
#[derive(Debug, PartialEq)]
pub struct Warning { pub origin: String, pub kind: &'static str, pub detail: String }

/// 🗒️ The fleet report as far as the facts and the table need it: `ok`, the verdict of every origin, the fields in which a diverged origin differs, the deviating values and the warnings.
#[derive(Debug, PartialEq)]
pub struct Report { pub ok: bool, pub verdicts: BTreeMap<String, String>, pub differs: BTreeMap<String, Vec<String>>, pub differing: Vec<Difference>, pub warnings: Vec<Warning> }

fn majority(values: impl Iterator<Item = String>) -> Option<String> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for value in values { *counts.entry(value).or_default() += 1; }
    let (mut best, mut most) = (None, 0);
    for (value, count) in counts { if count > most { most = count; best = Some(value); } }
    best
}

fn units(text: &str, maximum: usize) -> String { String::from_utf16_lossy(&text.encode_utf16().take(maximum).collect::<Vec<_>>()) }

fn version_of(guards: &Json) -> String { if guards.at("version").is_null() { "-".to_owned() } else { guards.at("version").show() } }

fn volume_of(guards: &Json) -> String {
    let found = guards.at("volume");
    let word = |insensitive: bool| if insensitive { "insensitive" } else { "sensitive" };
    format!("case={} normalisation={}", word(found.at("caseInsensitive").flag()), word(found.at("normalisationInsensitive").flag()))
}

/// ⚠️ The differences of capability of the live origins (git version, volume behaviour, paths over the budget, links without link support), the legacy attestations, the blobs a worker waits for and the code fallbacks.
fn capabilities(origins: &[&String], attestations: &BTreeMap<String, Json>) -> Vec<Warning> {
    let mut warnings = Vec::new();
    let measured: Vec<&&String> = origins.iter().filter(|origin| !attestations[origin.as_str()].at("guards").is_null()).collect();
    let usual = majority(measured.iter().map(|origin| version_of(attestations[origin.as_str()].at("guards"))));
    let common = majority(measured.iter().map(|origin| volume_of(attestations[origin.as_str()].at("guards"))));
    let warn = |origin: &String, kind: &'static str, detail: String| Warning { origin: origin.clone(), kind, detail };
    for origin in measured {
        let guards = attestations[origin.as_str()].at("guards");
        if Some(version_of(guards)) != usual { warnings.push(warn(origin, "git-version", version_of(guards))); }
        if Some(volume_of(guards)) != common { warnings.push(warn(origin, "volume", volume_of(guards))); }
        if guards.at("overBudget").num() > 0.0 { warnings.push(warn(origin, "over-budget", guards.at("overBudget").show())); }
        if !guards.at("volume").at("symlinks").flag() && guards.at("links").num() > 0.0 { warnings.push(warn(origin, "symlinks", guards.at("links").show())); }
    }
    for origin in origins { let item = &attestations[origin.as_str()]; if item.at("legacy").flag() { warnings.push(warn(origin, "guards-unknown", units(item.at("code").text(), 12))); } }
    for origin in origins {
        let item = &attestations[origin.as_str()];
        let wanted = item.at("failures").list().iter().find(|row| row.at("kind").text() == "blob-wanted" && item.at("wallMs").num() - row.at("lastMs").num() < BROKEN_WINDOW);
        if let Some(row) = wanted { warnings.push(warn(origin, "blobs", row.at("count").show())); }
    }
    for origin in origins {
        let fallback = attestations[origin.as_str()].at("fallback");
        if !fallback.is_null() { warnings.push(warn(origin, "code-fallback", units(&format!("{}: {}", fallback.at("source").text(), fallback.at("reason").text()), 200))); }
    }
    warnings
}

/// ⚖️ The verdict of every origin (`ok`, `off`, `retired`, `missing`, `stale`, `lagging`, `diverged`).
pub fn verdicts(now: f64, heads: &Cut, attestations: &BTreeMap<String, Json>, retired: &BTreeSet<String>, windows: &Windows) -> BTreeMap<String, String> {
    judge(now, heads, attestations, retired, &BTreeSet::new(), windows).verdicts
}

/// ⚖️ The whole fleet report of `judgeFleetV1` (`registered` are the origins that hold a `fleet-auth.json`, the ones that never attested are named).
pub fn judge(now: f64, heads: &Cut, attestations: &BTreeMap<String, Json>, retired: &BTreeSet<String>, registered: &BTreeSet<String>, windows: &Windows) -> Report {
    let origins: Vec<String> = heads.keys().chain(attestations.keys()).chain(retired.iter()).cloned().collect::<BTreeSet<_>>().into_iter().collect();
    let live_heads: Cut = heads.iter().filter(|(origin, _)| !retired.contains(*origin)).map(|(origin, head)| (origin.clone(), *head)).collect();
    let (mut rows, mut state): (BTreeMap<&str, &'static str>, BTreeMap<&str, State>) = (BTreeMap::new(), BTreeMap::new());
    for origin in &origins {
        let Some(attestation) = attestations.get(origin) else {
            rows.insert(origin, if retired.contains(origin) { "retired" } else { "missing" });
            state.insert(origin, State { fresh: false, live: false, checkpoint: false });
            continue;
        };
        let raw = ((now - attestation.at("wallMs").num()) / 1000.0).floor();
        let behind_count = live_heads.iter().filter(|(other, head)| attestation.at("cursors").get(other).is_none_or(|at| cursor(at) != **head)).count();
        let checkpoint = attestation.is_defined("checkpoints");
        let taken = attestation.at("checkpoints").at("manifest");
        let fresh = raw <= FRESH_SECONDS && raw >= -SKEW_SECONDS;
        let settled = if checkpoint {
            attestation.at("checkpoints").is_defined("manifest") && recent_at(now, taken.at("wallMs").num())
                && oldest_unseen(&cut(taken.at("cursors")), &live_heads, windows).is_some_and(|unseen| unseen.is_none_or(|ms| now - ms <= FRESH_SECONDS * 1000.0))
        } else { behind_count == 0 && attestation.at("queue").at("incoming").num() == 0.0 && !attestation.at("view").at("stale").flag() };
        let sync = attestation.at("sync").flag();
        state.insert(origin, State { fresh, live: sync && fresh && settled && !retired.contains(origin), checkpoint });
        rows.insert(origin, if retired.contains(origin) { "retired" } else if !sync { "off" } else if !fresh { "stale" } else if !settled { "lagging" } else { "ok" });
    }
    let mut diverged: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut differing: Vec<Difference> = Vec::new();
    let live: Vec<&String> = origins.iter().filter(|origin| state[origin.as_str()].live).collect();
    let counted: Vec<&String> = live.iter().copied().filter(|origin| !state[origin.as_str()].checkpoint).collect();
    let pointed: Vec<&String> = live.iter().copied().filter(|origin| state[origin.as_str()].checkpoint).collect();
    for field in FIELDS {
        let pool = if field == "code" || field.starts_with("guards.") { &live } else { &counted };
        let voters: Vec<&String> = pool.iter().copied().filter(|origin| matches!(field, "manifest" | "head.commit" | "indexTree") || value_of(&attestations[*origin], field).is_some()).collect();
        let mut counts: BTreeMap<Option<String>, usize> = BTreeMap::new();
        for origin in &voters { *counts.entry(value_of(&attestations[*origin], field)).or_default() += 1; }
        let (mut expected, mut best) = (None, 0);
        for (value, count) in &counts { if *count > best { best = *count; expected = value.clone(); } }
        for origin in &voters {
            let value = value_of(&attestations[*origin], field);
            if value != expected { differing.push(Difference { origin: (*origin).clone(), field, value, expected: expected.clone() }); diverged.entry(origin).or_default().push(field); }
        }
    }
    let mut known: BTreeMap<&str, BTreeSet<&str>> = pointed.iter().map(|origin| (origin.as_str(), BTreeSet::new())).collect();
    let mut keys: BTreeMap<i64, (&'static str, Vec<Pair>, Vec<(String, String)>)> = BTreeMap::new();
    for (index, one) in pointed.iter().enumerate() {
        for two in &pointed[index + 1..] {
            let (items, tracks) = compare(attestations[*one].at("checkpoints"), attestations[*two].at("checkpoints"), now, windows);
            for track in tracks { known.get_mut(one.as_str()).expect("pointed").insert(track); known.get_mut(two.as_str()).expect("pointed").insert(track); }
            for item in items {
                let rank = COMPARED.iter().position(|name| *name == item.field).expect("compared field") as i64 * 1000 + item.bucket + 1;
                let entry = keys.entry(rank).or_insert_with(|| (item.field, Vec::new(), Vec::new()));
                let spell = |value: &str| if item.bucket < 0 { value.to_owned() } else { format!("#{}={value}", item.bucket) };
                if item.same { entry.2.push(((*one).clone(), (*two).clone())); }
                else { entry.1.push(Pair { one: (*one).clone(), two: (*two).clone(), left: spell(&item.left), right: spell(&item.right) }); }
            }
        }
    }
    let mut flagged: BTreeMap<String, Vec<(&'static str, Vec<String>, Vec<String>)>> = BTreeMap::new();
    let mut ambiguous: BTreeSet<String> = BTreeSet::new();
    for (field, apart, alike) in keys.values() {
        let (victims, unclear) = separate(apart, alike, pointed.len());
        ambiguous.extend(unclear);
        for (victim, value, expected) in victims {
            let fields = flagged.entry(victim).or_default();
            let at = fields.iter().position(|row| row.0 == *field).unwrap_or_else(|| { fields.push((field, Vec::new(), Vec::new())); fields.len() - 1 });
            fields[at].1.push(value);
            fields[at].2.push(expected);
        }
    }
    for (origin, fields) in &flagged {
        for (field, values, expected) in fields {
            differing.push(Difference { origin: origin.clone(), field, value: Some(values.join(",")), expected: Some(expected.join(",")) });
            diverged.entry(origin).or_default().push(field);
        }
    }
    let headed = origins.iter().any(|origin| attestations.get(origin).is_some_and(|item| !retired.contains(origin) && state[origin.as_str()].fresh && item.at("sync").flag() && !item.at("head").is_null()));
    let mut broken: Vec<(&String, String)> = Vec::new();
    for origin in &origins {
        let Some(item) = attestations.get(origin) else { continue };
        if retired.contains(origin) || !state[origin.as_str()].fresh || !item.at("sync").flag() { continue; }
        let reason = failure(item, "git-broken-", |_| true).map(str::to_owned).or_else(|| (headed && item.at("head").is_null() && !item.at("indexTree").is_null()).then(|| "head-null".to_owned()));
        if let Some(reason) = reason { broken.push((origin, reason)); }
    }
    for (origin, _) in &broken {
        if diverged.get(origin.as_str()).is_some_and(|fields| fields.contains(&"head.commit")) { continue; }
        let commit = origins.iter().find_map(|other| attestations.get(other).map(|item| item.at("head")).filter(|head| !head.is_null()).map(|head| head.at("commit").show()));
        differing.push(Difference { origin: (*origin).clone(), field: "head.commit", value: None, expected: commit });
        diverged.entry(origin).or_default().push("head.commit");
    }
    let view_only: BTreeSet<&str> = diverged.iter().filter(|(_, names)| names.len() == 1 && names[0] == "view.digest").map(|(origin, _)| *origin).collect();
    diverged.retain(|origin, _| !view_only.contains(origin));
    let undecided = |origin: &str| pointed.iter().any(|other| other.as_str() != origin) && !(known[origin].contains("manifest") && known[origin].contains("git"));
    let verdicts: BTreeMap<String, String> = origins.iter().map(|origin| {
        let row = rows[origin.as_str()];
        let verdict = if diverged.contains_key(origin.as_str()) { "diverged" } else if row == "ok" && state[origin.as_str()].checkpoint && (ambiguous.contains(origin) || undecided(origin)) { "lagging" } else { row };
        (origin.clone(), verdict.to_owned())
    }).collect();
    let warn = |origin: &String, kind: &'static str, detail: String| Warning { origin: origin.clone(), kind, detail };
    let mut warnings = capabilities(&live, attestations);
    if !pointed.is_empty() {
        for origin in &origins {
            if let Some(item) = attestations.get(origin) { if !state[origin.as_str()].checkpoint && item.at("sync").flag() && !retired.contains(origin) { warnings.push(warn(origin, "no-checkpoints", units(item.at("code").text(), 12))); } }
        }
    }
    warnings.extend(broken.iter().map(|(origin, reason)| warn(origin, "git-broken", reason.clone())));
    for origin in &origins {
        let Some(item) = attestations.get(origin) else { continue };
        if retired.contains(origin) || !state[origin.as_str()].fresh || !item.at("sync").flag() { continue; }
        if let Some(reason) = failure(item, "stage-", |kind| item.at("indexTree").is_null() || !kind.starts_with("stage-observe-")) { warnings.push(warn(origin, "stage", reason.to_owned())); }
    }
    warnings.extend(differing.iter().filter(|item| view_only.contains(item.origin.as_str())).map(|item| warn(&item.origin, "view", item.value.clone().unwrap_or_else(|| "-".to_owned()))));
    warnings.extend(registered.iter().filter(|origin| !heads.contains_key(*origin) && !attestations.contains_key(*origin) && !retired.contains(*origin)).map(|origin| warn(origin, "never-attested", "fleet-auth.json".to_owned())));
    differing.retain(|item| !view_only.contains(item.origin.as_str()));
    let ok = verdicts.values().all(|verdict| matches!(verdict.as_str(), "ok" | "off" | "retired")) && verdicts.values().any(|verdict| verdict == "ok");
    let differs = diverged.iter().map(|(origin, names)| ((*origin).to_owned(), names.iter().map(|name| (*name).to_owned()).collect())).collect();
    Report { ok, verdicts, differs, differing, warnings }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
