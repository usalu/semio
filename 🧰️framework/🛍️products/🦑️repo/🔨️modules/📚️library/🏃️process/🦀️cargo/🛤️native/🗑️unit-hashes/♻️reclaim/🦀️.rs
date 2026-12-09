//! ♻️ The automatic reclaim of the Rust compiler image: the due rule, the cross-process claim with its join, cooldown, phase and stamp, and the collection and kick behind it.
//! @see ../🧬️schema/🔣️.json

use super::{policy, say};
use semio_framework_repo_cargo_lanes as lanes;
use std::any::Any;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

fn rule_of(name: &str) -> &'static serde_json::Value { &policy()["reclaim"][name] }
fn number(name: &str) -> u64 { rule_of(name).as_u64().expect("reclaim policy number") }
fn word(name: &str) -> &'static str { rule_of(name).as_str().expect("reclaim policy word") }
fn gib(bytes: u64) -> String { let tenths = (bytes as u128 * 10 + (1 << 29)) >> 30; format!("{}.{}", tenths / 10, tenths % 10) }

/// 🚰️ The free space below which the image is reclaimed and the free space the reclaim works up to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rule { pub soft_available_bytes: u64, pub target_available_bytes: u64 }

/// ⚖️ Whether the available space is below the soft threshold. Pure.
pub fn due(available: u64, rule: &Rule) -> bool { available < rule.soft_available_bytes }

/// 🎯️ The bytes a due reclaim must free to reach the target, none while not due. Pure.
pub fn demand(available: u64, rule: &Rule) -> u64 { if due(available, rule) { rule.target_available_bytes.saturating_sub(available) } else { 0 } }

/// 🛋️ Whether the image has room: at least `roomPercent` of the soft threshold is available. Pure.
pub fn has_room(available: u64, rule: &Rule) -> bool { available as u128 * 100 >= rule.soft_available_bytes as u128 * number("roomPercent") as u128 }

/// ⏲️ Whether a reclaim that left the image due ended recently enough that no process starts another: the long cooldown while the image has room, the short one while it is still due. Pure.
pub fn stamp_fresh(stamp: Option<u64>, at: u64, available: u64, rule: &Rule) -> bool {
    stamp.is_some_and(|stamped| (at as i128 - stamped as i128) < if has_room(available, rule) { number("roomyCooldownMilliseconds") } else { number("stillDueCooldownMilliseconds") } as i128)
}

/// 🔐️ The control directory of the claim, on the backing volume beyond the mounted image: `<partition>/.rust-reclaim/<store name>` for a unit root `<partition>/<store>/u`.
pub fn directory(unit_root: &Path) -> PathBuf {
    let store = unit_root.parent().unwrap_or(unit_root);
    store.parent().unwrap_or(store).join(word("controlDirectory")).join(store.file_name().unwrap_or_default())
}

/// 🪪️ The phase the claim holder publishes so a waiter can name it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phase { pub pid: u64, pub phase: String, pub at_ms: u64 }

/// 📖️ The published phase, `None` while none is readable.
pub fn read_phase(locks: &Path) -> Option<Phase> {
    let row: serde_json::Value = serde_json::from_slice(&std::fs::read(locks.join(word("phaseFile"))).ok()?).ok()?;
    Some(Phase { pid: row["pid"].as_u64()?, phase: row["phase"].as_str()?.to_owned(), at_ms: row["atMs"].as_u64()? })
}
fn write_phase(locks: &Path, phase: &str, at_ms: u64) { let _ = std::fs::write(locks.join(word("phaseFile")), serde_json::json!({"pid": std::process::id(), "phase": phase, "atMs": at_ms}).to_string()); }

/// ⏲️ When the last reclaim that left the image due ended, `None` when none is recorded.
pub fn read_stamp(locks: &Path) -> Option<u64> { std::fs::read_to_string(locks.join(word("stampFile"))).ok()?.trim().parse().ok() }
fn write_stamp(locks: &Path, at_ms: Option<u64>) { let _ = std::fs::write(locks.join(word("stampFile")), at_ms.map_or(String::new(), |at| at.to_string())); }

/// 🔭️ One measurement of the image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts { pub volume_bytes: u64, pub free_bytes: u64, pub unmeasured: bool }

/// 🏁️ How one request ended: nothing to do, space reclaimed, nothing reclaimable (all held), another agent's reclaim finished meanwhile, a recent reclaim that left the image due still cooling, or the wait ended because the image has room or the wait limit was reached (the build goes on without the reclaim).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome { NotDue, Reclaimed, Nothing, Joined, Cooling, Proceeded }

impl Outcome { pub fn name(self) -> &'static str { match self { Outcome::NotDue => "not-due", Outcome::Reclaimed => "reclaimed", Outcome::Nothing => "nothing", Outcome::Joined => "joined", Outcome::Cooling => "cooling", Outcome::Proceeded => "proceeded" } } }

/// 📦️ The outcome with the available and freed bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Result { pub outcome: Outcome, pub available_bytes: u64, pub freed_bytes: u64 }

/// 🛑️ The request was cancelled; the claim is released and the message said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cancelled;

/// 🔌️ What a request needs from outside: the measurement, the clock, the sleep, the claim, its holder, the collection (demand bytes and a progress callback, answering the logical bytes removed), the kick, cancellation and the report line.
pub struct Ports<'a> {
    pub measure: &'a dyn Fn() -> Facts,
    pub now: &'a dyn Fn() -> u64,
    pub sleep: &'a dyn Fn(u64),
    pub claim: &'a dyn Fn(&Path) -> Option<Box<dyn Any>>,
    pub holder: &'a dyn Fn(&Path) -> Option<lanes::HolderInfo>,
    pub collect: &'a dyn Fn(u64, &dyn Fn(&str, usize, usize)) -> u64,
    pub kick: &'a dyn Fn(),
    pub cancelled: &'a dyn Fn() -> bool,
    pub report: &'a dyn Fn(&str),
}

static COOLING: LazyLock<Mutex<HashMap<PathBuf, u64>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// 🪪️ The default claim of a cross-process reclaim: the lock `rust-image-reclaim` of the control directory.
pub fn claim_of(directory: &Path) -> Option<Box<dyn Any>> { lanes::try_claim(directory, word("claim"), None).map(|claim| Box::new(claim) as Box<dyn Any>) }

/// 🪪️ The default holder lookup of the claim.
pub fn holder_of(directory: &Path) -> Option<lanes::HolderInfo> { lanes::claim_info(directory, word("claim")) }

/// 🚰️ Reclaims the Rust image once when its available space fell below the soft threshold. Across processes the claim lets one reclaim run while the others wait for it and stop as soon as the space is back above the threshold; a reclaim that freed nothing cools for a few seconds, one that left the image due cools across processes through its stamp; a waiter is bounded. The collection is followed by one in-place kick when it removed anything logically, whatever the host free space says.
pub fn request(unit_root: &Path, rule_for: &dyn Fn(u64) -> Rule, language: &str, ports: &Ports<'_>) -> std::result::Result<Result, Cancelled> {
    if unit_root.file_name().is_none_or(|name| name != "u") { return Ok(Result { outcome: Outcome::NotDue, available_bytes: 0, freed_bytes: 0 }); }
    let first = (ports.measure)();
    let mut rule = Rule { soft_available_bytes: 0, target_available_bytes: 1 };
    if !first.unmeasured { rule = rule_for(first.volume_bytes); }
    let finish = |outcome: Outcome, available: u64| -> std::result::Result<Result, Cancelled> { Ok(Result { outcome, available_bytes: available, freed_bytes: 0 }) };
    if first.unmeasured || !due(first.free_bytes, &rule) { return finish(Outcome::NotDue, first.free_bytes); }
    let locks = directory(unit_root);
    let say_line = |name: &str, values: &[(&str, String)]| {
        let mut all = vec![("soft", gib(rule.soft_available_bytes)), ("target", gib(rule.target_available_bytes))];
        all.extend(values.iter().cloned());
        (ports.report)(&say(name, language, &all.iter().map(|(key, value)| (*key, value.clone())).collect::<Vec<_>>()));
    };
    let cooled = COOLING.lock().map_or(None, |map| map.get(unit_root).copied());
    if cooled.is_some_and(|at| (ports.now)().saturating_sub(at) < number("cooldownMilliseconds")) || stamp_fresh(read_stamp(&locks), (ports.now)(), first.free_bytes, &rule) { return finish(Outcome::Cooling, first.free_bytes); }
    say_line("reclaimDue", &[("free", gib(first.free_bytes))]);
    let mut announced = false;
    let mut last_waiting: Option<u64> = None;
    let cancel = || -> std::result::Result<(), Cancelled> { if (ports.cancelled)() { say_line("reclaimCancelled", &[]); Err(Cancelled) } else { Ok(()) } };
    let proceed = |reason: &str, free: u64| -> std::result::Result<Result, Cancelled> { say_line("reclaimProceeding", &[("reason", say(reason, language, &[])), ("free", gib(free))]); Ok(Result { outcome: Outcome::Proceeded, available_bytes: free, freed_bytes: 0 }) };
    let wait_start = (ports.now)();
    let claim = loop {
        cancel()?;
        if let Some(claim) = (ports.claim)(&locks) { break claim; }
        let waited = (ports.now)().saturating_sub(wait_start);
        let current = (ports.measure)();
        if !announced || last_waiting.is_none_or(|at| (ports.now)().saturating_sub(at) >= number("progressMilliseconds")) {
            announced = true;
            last_waiting = Some((ports.now)());
            let (holder, phase) = ((ports.holder)(&locks), read_phase(&locks));
            let command = holder.as_ref().and_then(|row| row.command.as_deref()).map(|text| text.split(' ').skip(1).take(2).collect::<Vec<_>>().join(" ")).filter(|text| !text.is_empty()).unwrap_or_else(|| "?".to_owned());
            let pid = holder.as_ref().map(|row| row.pid).or(phase.as_ref().map(|row| row.pid)).map_or("?".to_owned(), |pid| pid.to_string());
            let since = phase.as_ref().map(|row| row.at_ms).or(holder.as_ref().and_then(|row| row.at_ms)).unwrap_or_else(|| (ports.now)());
            say_line("reclaimWaiting", &[("holder", command), ("pid", pid), ("phase", phase.map_or("?".to_owned(), |row| row.phase)), ("held", (((ports.now)().saturating_sub(since) + 500) / 1000).to_string()), ("waited", ((waited + 500) / 1000).to_string()), ("maximum", ((number("joinMaximumMilliseconds") + 500) / 1000).to_string()), ("free", gib(current.free_bytes))]);
        }
        if has_room(current.free_bytes, &rule) { return proceed("reclaimReasonRoom", current.free_bytes); }
        if waited >= number("joinMaximumMilliseconds") { return proceed("reclaimReasonTimeout", current.free_bytes); }
        (ports.sleep)(number("joinPollMilliseconds"));
        let meanwhile = (ports.measure)();
        if !due(meanwhile.free_bytes, &rule) { return finish(Outcome::Joined, meanwhile.free_bytes); }
    };
    let _held = claim;
    let before = (ports.measure)();
    if !due(before.free_bytes, &rule) { return finish(if announced { Outcome::Joined } else { Outcome::NotDue }, before.free_bytes); }
    cancel()?;
    if stamp_fresh(read_stamp(&locks), (ports.now)(), before.free_bytes, &rule) { return finish(Outcome::Cooling, before.free_bytes); }
    let last_progress = std::cell::Cell::new(None::<u64>);
    let progress = |stage: &str, done: usize, total: usize| {
        let at = (ports.now)();
        write_phase(&locks, stage, at);
        if last_progress.get().is_some_and(|last| at.saturating_sub(last) < number("progressMilliseconds")) { return; }
        last_progress.set(Some(at));
        say_line("reclaimProgress", &[("stage", stage.to_owned()), ("done", done.to_string()), ("total", total.to_string())]);
    };
    let logical = (ports.collect)(demand(before.free_bytes, &rule), &progress);
    cancel()?;
    if logical > 0 { write_phase(&locks, "kick", (ports.now)()); (ports.kick)(); }
    let after = (ports.measure)();
    let freed = after.free_bytes.saturating_sub(before.free_bytes);
    write_stamp(&locks, if due(after.free_bytes, &rule) { Some((ports.now)()) } else { None });
    if freed > 0 { if let Ok(mut map) = COOLING.lock() { map.remove(unit_root); } say_line("reclaimDone", &[("freed", gib(freed)), ("free", gib(after.free_bytes))]); }
    else { if let Ok(mut map) = COOLING.lock() { map.insert(unit_root.to_owned(), (ports.now)()); } say_line("reclaimNothing", &[("free", gib(after.free_bytes))]); }
    Ok(Result { outcome: if freed > 0 { Outcome::Reclaimed } else { Outcome::Nothing }, available_bytes: after.free_bytes, freed_bytes: freed })
}

/// 🧮️ Gibibytes as the messages show them, exposed for the tests of the unit.
pub fn gibibytes(bytes: u64) -> String { gib(bytes) }


/// 🖼️ The image the unit root lives in: its backing file and the directory it is mounted at; the in-place kick needs both.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image { pub backing: PathBuf, pub mount: PathBuf }

/// 🙋️ What the caller measures: the facts of the image (its honest available space) and the rule of the ledger for its size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Answer { pub facts: Facts, pub rule: Rule }

/// 👟️ Returns the blocks the collection freed inside the mounted image to the host: one kick, never twice within `ineffectiveBackoffMilliseconds` of a kick that provably returned nothing (a test file written into the image did not come back), which is then named once in both languages. A platform without an in-place return, a failing command and a cancellation leave the collection as it was.
pub fn kick_image(image: &Image, locks: &Path, language: &str, cancelled: &dyn Fn() -> bool, report: &dyn Fn(&str)) {
    use super::kick;
    let platform = match std::env::consts::OS { "macos" => "darwin", other => other };
    if !kick::supported(platform) { return; }
    let marker = locks.join(policy()["kick"]["markerFile"].as_str().expect("kick marker"));
    let now = lanes::now_ms();
    if std::fs::read_to_string(&marker).ok().and_then(|text| text.trim().parse::<u64>().ok()).is_some_and(|at| now < kick::backoff_until(at)) { return; }
    let run = kick::system_runner(cancelled);
    let hooks = kick::Hooks { cancelled, progress: &|_, _| {}, sleep: &|ms| std::thread::sleep(std::time::Duration::from_millis(ms)) };
    let outcome = if platform == "darwin" { kick::kick(&mut kick::Darwin::new(&image.backing, &image.mount, &run, &run), &hooks) } else { kick::kick(&mut kick::Linux { image: image.backing.clone(), mount_point: image.mount.clone(), run: &run, allocated: None }, &hooks) };
    if let Ok(done) = outcome {
        if let (false, Some(written), Some(returned)) = (done.effective, done.canary_bytes, done.canary_returned_bytes) {
            let _ = std::fs::write(&marker, now.to_string());
            report(&kick::ineffective(language, &image.backing.to_string_lossy(), &format!("{} GiB", gib(returned)), &format!("{} GiB", gib(written))));
        }
    }
}

/// 🚰️ One request of the automatic reclaim as the command serves it: the measurement and the rule come from `ask` (the caller owns the honest measure of the image and the ledger), the collection is the native one of this area, the kick follows it when an image is named.
pub fn serve(unit_root: &Path, image: Option<&Image>, language: &str, cancelled: &dyn Fn() -> bool, ask: &dyn Fn() -> Option<Answer>, report: &dyn Fn(&str)) -> std::result::Result<Result, Cancelled> {
    let rule = std::cell::Cell::new(RULE_UNSET);
    let measure = || match ask() { Some(answer) => { rule.set(answer.rule); answer.facts } None => Facts { volume_bytes: 1, free_bytes: u64::MAX, unmeasured: true } };
    let locks = directory(unit_root);
    let collect = |demand: u64, progress: &dyn Fn(&str, usize, usize)| -> u64 {
        let done = |done: usize, total: usize, phase: &str| progress(phase, done + 1, total);
        let options = super::Options { dry_run: false, now_ms: lanes::now_ms(), cancelled, progress: &done };
        let collection = super::collect(unit_root, demand, 0, &options);
        for line in super::render_collection(&collection, language).lines() { report(line); }
        super::collected_bytes(&collection)
    };
    let kick = || if let Some(image) = image { kick_image(image, &locks, language, cancelled, report); };
    let ports = Ports { measure: &measure, now: &lanes::now_ms, sleep: &|ms| std::thread::sleep(std::time::Duration::from_millis(ms)), claim: &claim_of, holder: &holder_of, collect: &collect, kick: &kick, cancelled, report };
    request(unit_root, &|_| rule.get(), language, &ports)
}

const RULE_UNSET: Rule = Rule { soft_available_bytes: 0, target_available_bytes: 1 };

/// 🙋️ The line the command writes to standard output to ask the caller for a measurement.
pub fn ask_line() -> &'static str { word("askPrefix") }

/// 📥️ Reads the caller's answer: one JSON line with the facts of the image and the rule of the ledger for its size.
pub fn parse_answer(line: &str) -> Option<Answer> {
    let row: serde_json::Value = serde_json::from_str(line).ok()?;
    Some(Answer {
        facts: Facts { volume_bytes: row["volumeBytes"].as_u64()?, free_bytes: row["freeBytes"].as_u64()?, unmeasured: row["unmeasured"].as_bool().unwrap_or(false) },
        rule: Rule { soft_available_bytes: row["softAvailableBytes"].as_u64()?, target_available_bytes: row["targetAvailableBytes"].as_u64()? },
    })
}

/// 📤️ The machine-readable last line of a request: the schema's `resultPrefix` and the outcome with the available and freed bytes.
pub fn result_line(done: &Result) -> String { format!("{}{}", word("resultPrefix"), serde_json::json!({"outcome": done.outcome.name(), "availableBytes": done.available_bytes, "freedBytes": done.freed_bytes})) }
