//! 🛟️ The supervision rules of the replica daemon, byte-compatible with the TypeScript supervisor: the boot limits of the environment, the stall rule, the log stamp, the restart jitter, the decision when the daemon restarts for new code, the end rule of the service shim and the run history. `🔏️code` holds the sealed code snapshots a machine falls back to.
//! @see ./🧬️schema/🔣️.json

use semio_framework_hash::Sha256;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::{fs, path::{Path, PathBuf}, sync::LazyLock};

#[path = "🔏️code/🦀️.rs"]
pub mod code;

#[path = "🐕️activity-watchdog/🦀️.rs"]
pub mod watchdog;

#[path = "🩺️ready-watchdog/🦀️.rs"]
pub mod ready_watchdog;

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const RESILIENCE: &str = include_str!("../../🛡️resilience/🧬️schema/🔣️.json");

static ROOT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("supervisor schema"));

/// 📐️ One constant of the supervisor policy (`Policy` of the schema).
pub fn policy(key: &str) -> u64 { ROOT["definitions"]["Policy"]["const"][key].as_u64().expect("supervisor policy key") }

/// ⏳️ How old the newest code snapshot of a store may be before a daemon publishes the code it runs even though that code keeps changing (`CodeSnapshotPublicationPolicy.staleMilliseconds` of the resilience schema, the one source of the TypeScript twin).
pub fn code_stale_milliseconds() -> u64 { serde_json::from_str::<Value>(RESILIENCE).expect("resilience schema")["definitions"]["CodeSnapshotPublicationPolicy"]["const"]["staleMilliseconds"].as_u64().expect("stale milliseconds") }

/// 🛡️ A validator of one definition of the resilience schema.
pub fn resilience(definition: &str) -> OwnedJsonSchemaValidator {
    let mut schema: Value = serde_json::from_str(RESILIENCE).expect("resilience schema");
    schema["$ref"] = json!(format!("#/definitions/{definition}"));
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("resilience definition")
}

/// ⏱️ The limits of the boot stage in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits { pub early: u64, pub ready: u64, pub block: u64, pub kill: u64, pub grace: u64, pub beat: u64, pub store: u64, pub stall: u64 }

/// ⏱️ Reads the limits from the environment (`SEMIO_FLEET_BOOT_<NAME>_MS`); a missing, empty, negative or unreadable value keeps the default.
pub fn limits(environment: &dyn Fn(&str) -> Option<String>) -> Limits {
    let number = |name: &str, key: &str| environment(&format!("SEMIO_FLEET_BOOT_{name}")).filter(|raw| !raw.is_empty()).and_then(|raw| raw.parse::<f64>().ok()).filter(|value| value.is_finite() && *value >= 0.0).map_or_else(|| policy(key), |value| value as u64);
    Limits { early: number("EARLY_MS", "earlyMs"), ready: number("READY_MS", "readyMs"), block: number("BLOCK_MS", "blockMs"), kill: number("KILL_MS", "killMs"), grace: number("GRACE_MS", "graceMs"), beat: number("BEAT_MS", "beatMs"), store: number("STORE_MS", "storeMs"), stall: number("STALL_MS", "stallMs") }
}

/// 🐌️ Whether a daemon in the run phase completed no turn for `stall` milliseconds.
pub fn stall_due(phase: &str, progress_ms: u64, now: u64, stall: u64) -> bool { phase == "run" && stall > 0 && now.saturating_sub(progress_ms) >= stall }

/// 🔁️ How many blocked ends in a row the record of the last one stands for: its `streak` while it is younger than the window (`blockStreakWindowMs` of the policy), else 0; a record without a whole positive streak counts one, one without a wall time or from the future counts none.
pub fn blocked_streak(record: Option<&Value>, now: u64) -> u64 {
    let Some(wall) = record.and_then(|row| row["wallMs"].as_u64()) else { return 0 };
    if wall > now || now - wall >= policy("blockStreakWindowMs") { return 0 }
    record.and_then(|row| row["streak"].as_u64()).filter(|streak| *streak > 0).unwrap_or(1)
}

/// 📈️ The lag of the event loop at which the boot stage ends a running daemon: `kill` doubled once per blocked end in a row, at most `blockMaximumDoublings` times of the policy and never above `ready` (a limit that is already above `ready` stays); 0 stays 0.
pub fn block_kill_limit(kill: u64, ready: u64, streak: u64) -> u64 {
    if kill == 0 { return 0 }
    kill.max(ready).min(kill.saturating_mul(1u64 << streak.min(policy("blockMaximumDoublings"))))
}

/// 🕰️ The ISO 8601 UTC text of an epoch time in milliseconds.
pub fn iso(ms: u64) -> String {
    let (days, rest) = ((ms / 86_400_000) as i64, ms % 86_400_000);
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_part + 2) / 5 + 1;
    let month = if month_part < 10 { month_part + 3 } else { month_part - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z", rest / 3_600_000, rest / 60_000 % 60, rest / 1000 % 60, rest % 1000)
}

/// 🕰️ One log line with its wall time: a JSON event line gets `"at":"<ISO>"` right after the opening brace, any other line gets the time and a space in front; an empty line stays empty.
pub fn stamp_line(line: &str, at_ms: u64) -> String {
    if line.is_empty() { return String::new(); }
    if line.starts_with('{') && line.ends_with('}') { format!("{{\"at\":\"{}\",{}", iso(at_ms), &line[1..]) } else { format!("{} {line}", iso(at_ms)) }
}

/// 🎲️ The deterministic restart delay of one origin for one code digest in `[0, span)` milliseconds: the first four bytes of `sha256(origin \0 digest)` big-endian modulo `span`.
pub fn restart_jitter(origin: &str, digest: &str, span: u64) -> u64 {
    if span == 0 { return 0; }
    let sum = Sha256::digest(format!("{origin}\0{digest}").as_bytes());
    u64::from(u32::from_be_bytes([sum[0], sum[1], sum[2], sum[3]])) % span
}

/// 🛰️ The verdict on the content of an order file of the boot stage (`SupervisorDirective` of the schema), byte-compatible with `directiveVerdictV1` of the TypeScript supervisor: no file or a handled sequence is `Idle`, a closed order of this origin with a newer sequence is `Due`, anything else is refused as `RefusedShape` or `RefusedOrigin`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Directive { Idle, Due, RefusedShape, RefusedOrigin }

/// 🛰️ Judges one order file (`None` when the file is absent).
pub fn directive_verdict(content: Option<&Value>, origin: &str, handled: u64) -> Directive {
    let Some(value) = content else { return Directive::Idle };
    let Some(map) = value.as_object() else { return Directive::RefusedShape };
    let whole = |key: &str, low: u64, high: u64| map.get(key).and_then(Value::as_u64).is_some_and(|number| (low..=high).contains(&number));
    let by = map.get("by").and_then(Value::as_str).is_some_and(|text| (1..=64).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-')));
    let closed = map.keys().all(|key| ["version", "originId", "by", "sequence", "wallMs", "reason", "drainMs", "mode"].contains(&key.as_str()))
        && map.get("version").and_then(Value::as_u64) == Some(1) && map.get("originId").is_some_and(Value::is_string) && by
        && whole("sequence", 1, 9_007_199_254_740_991) && whole("wallMs", 0, 9_007_199_254_740_991)
        && map.get("reason").and_then(Value::as_str).is_some_and(|text| text.encode_utf16().count() <= 500)
        && (!map.contains_key("drainMs") || whole("drainMs", 1000, 300_000))
        && map.get("mode").is_none_or(|mode| matches!(mode.as_str(), Some("restart" | "rebaseline" | "adopt-store")));
    if !closed { Directive::RefusedShape }
    else if map["originId"].as_str() != Some(origin) { Directive::RefusedOrigin }
    else if map["sequence"].as_u64().is_some_and(|sequence| sequence <= handled) { Directive::Idle }
    else { Directive::Due }
}

/// 🚪️ What the service shim does after the daemon ended: stop with its code, try again, or wait until the live daemon that holds the worktree lock (exit 74) has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next { Stop(i32), Retry, Wait }

/// 🚪️ The end rule of the service shim: it ends on a stop request, on exit 0 or 75, or after the daemon ran 20 s; exit 74 (a live daemon holds the lock or the origin) waits for the holder instead of starting again; any other early end is tried again.
pub fn after_exit(code: i32, ran_seconds: u64, stopping: bool) -> Next { if stopping { Next::Stop(code) } else if code == 74 { Next::Wait } else if code == 0 || code == 75 || ran_seconds >= policy("shimStableSeconds") { Next::Stop(code) } else { Next::Retry } }

/// 🧭️ One generation of the store as the boot stage sees it (`CodeSourceOffer` of the schema).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer { pub digest: String, pub created_ms: u64, pub healthy: u64, pub pinned: bool }

/// 🧭️ One sealed snapshot of this machine (`CodeSourceLocal` of the schema).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Local { pub digest: String, pub created_ms: u64 }

/// 🌿️ Whether a store generation is green: pinned by the event pins or attested by at least `provenOrigins` origins.
pub fn green(offer: &Offer) -> bool { offer.pinned || offer.healthy >= policy("provenOrigins") }

/// 🧭️ The order in which a boot stage whose worktree code fails its self-check tries code (`CodeSourceCase` of the schema), byte-compatible with `codeSourcePlanV1` of the TypeScript supervisor: the green generations sealed after the newest local snapshot (pinned first, then more attestations, then newer, then digest), the local snapshots newest first, every other offer by attestations, age, digest. Each step is `store:<digest>` or `snapshot:<digest>`.
pub fn code_source_plan(locals: &[Local], offers: &[Offer]) -> Vec<String> {
    let newest = locals.iter().map(|local| local.created_ms as i128).max().unwrap_or(-1);
    let mut first: Vec<&Offer> = offers.iter().filter(|offer| green(offer) && offer.created_ms as i128 > newest).collect();
    first.sort_by(|left, right| right.pinned.cmp(&left.pinned).then(right.healthy.cmp(&left.healthy)).then(right.created_ms.cmp(&left.created_ms)).then_with(|| left.digest.cmp(&right.digest)));
    let mut sorted: Vec<&Local> = locals.iter().collect();
    sorted.sort_by(|left, right| right.created_ms.cmp(&left.created_ms).then_with(|| left.digest.cmp(&right.digest)));
    let mut rest: Vec<&Offer> = offers.iter().filter(|offer| !first.iter().any(|taken| taken.digest == offer.digest)).collect();
    rest.sort_by(|left, right| right.healthy.cmp(&left.healthy).then(right.created_ms.cmp(&left.created_ms)).then_with(|| left.digest.cmp(&right.digest)));
    first.iter().map(|offer| format!("store:{}", offer.digest)).chain(sorted.iter().map(|local| format!("snapshot:{}", local.digest))).chain(rest.iter().map(|offer| format!("store:{}", offer.digest))).collect()
}

/// 🛰️ The first snapshot of the store (list order: pinned, then newest) a running daemon moves to (`UpgradeBaselineCase` of the schema), byte-compatible with `upgradeCandidateV1` of the TypeScript daemon: not the running digest and sealed after the baseline; the baseline is the start of the daemon when it runs the code of its worktree or the age of its sealed snapshot is unknown, else the sealed time of the snapshot it runs (a lagging machine on old sealed code moves to any newer generation, whenever its daemon started).
pub fn upgrade_candidate(source: &str, started_ms: u64, running_digest: &str, running_created_ms: Option<u64>, candidates: &[(String, u64)]) -> Option<String> {
    let baseline = if source == "worktree" { started_ms } else { running_created_ms.unwrap_or(started_ms) };
    candidates.iter().find(|(digest, created)| digest != running_digest && *created > baseline).map(|(digest, _)| digest.clone())
}

/// ⏱️ Whether the upgrade check of a daemon is due (`UpgradeTimerCase` of the schema): it never ran or `interval` milliseconds passed; the check runs on a timer of its own, never inside the follow loop.
pub fn upgrade_check_due(last: Option<u64>, now: u64, interval: u64) -> bool { last.is_none_or(|at| now.saturating_sub(at) >= interval) }

/// 🪜️ Whether an upgrade that ended `exhausted` escalates now (`ExhaustedEscalationCase` of the schema), byte-compatible with `exhaustedEscalationV1` of the TypeScript daemon: the record is `exhausted` since `after` milliseconds and the last escalation (`None`: none) is `every` milliseconds old.
pub fn exhausted_escalation(state: &str, at: u64, escalated: Option<u64>, now: u64, after: u64, every: u64) -> bool { state == "exhausted" && now.saturating_sub(at) >= after && now >= at && escalated.is_none_or(|last| now >= last && now - last >= every) }

/// 🔁️ When a daemon restarts for new code (`Rule` of the schema).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule { pub stable: u64, pub defer_limit: u64, pub jitter_span: u64, pub minimum_uptime: u64, pub return_after: u64, pub busy_cap: u64 }

impl Rule {
    /// 🔁️ The defaults of the TypeScript attester: 5 s stable, no defer limit, 60 s jitter, 30 s uptime, 5 min before the original code returns, 5 min busy cap.
    pub fn standard() -> Self { Self { stable: policy("stableMilliseconds"), defer_limit: u64::MAX, jitter_span: policy("jitterSpanMilliseconds"), minimum_uptime: policy("minimumUptimeMilliseconds"), return_after: policy("returnMilliseconds"), busy_cap: policy("busyCapMilliseconds") } }
}

/// 🧐️ What the watcher asks of its caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action { Idle, Check, Restart }

struct Adopt { digest: String, since: u64, first: u64 }

struct Verdict { digest: String, ok: bool, retry_at: Option<u64> }

/// 👁️ Watches the code on disk against the running code: a digest that differs and stayed the same for the stable time is checked (`Action::Check`, answered with `answer`), and a checked digest restarts the daemon after its jitter, the minimum uptime and a quiet moment (`Action::Restart`).
pub struct Watch { rule: Rule, origin: String, started: String, boot_at: u64, adopt: Option<Adopt>, verdict: Option<Verdict>, checking: bool }

impl Watch {
    /// 👁️ Starts watching at `boot_at` for the code `started`.
    pub fn new(rule: Rule, origin: &str, started: &str, boot_at: u64) -> Self { Self { rule, origin: origin.to_owned(), started: started.to_owned(), boot_at, adopt: None, verdict: None, checking: false } }

    /// 🔎️ One round: `observed` is the digest of the code on disk when it was read this round, `busy` tells the daemon works, `retry_after` is when a retryable refusal is asked again.
    pub fn tick(&mut self, now: u64, observed: Option<&str>, busy: bool) -> Action {
        if let Some(digest) = observed {
            if digest == self.started { self.adopt = None; self.verdict = None; self.checking = false; }
            else if self.adopt.as_ref().is_none_or(|adopt| adopt.digest != digest) {
                let first = self.adopt.as_ref().map_or(now, |adopt| adopt.first);
                self.adopt = Some(Adopt { digest: digest.to_owned(), since: now, first });
                self.verdict = None;
                self.checking = false;
            }
        }
        let Some(adopt) = &self.adopt else { return Action::Idle };
        let quiet = adopt.since.saturating_add(self.rule.stable).min(adopt.first.saturating_add(self.rule.defer_limit));
        if now < quiet { return Action::Idle; }
        if let Some(verdict) = &self.verdict { if !verdict.ok && verdict.retry_at.is_some_and(|at| now >= at) && verdict.digest == adopt.digest { self.verdict = None; } }
        if self.verdict.is_none() && !self.checking { self.checking = true; return Action::Check; }
        let Some(verdict) = &self.verdict else { return Action::Idle };
        if !verdict.ok || verdict.digest != adopt.digest { return Action::Idle; }
        let at = quiet.saturating_add(restart_jitter(&self.origin, &adopt.digest, self.rule.jitter_span));
        let uptime = self.rule.minimum_uptime.max(if adopt.digest == self.started { self.rule.return_after } else { 0 });
        if now >= at && now.saturating_sub(self.boot_at) >= uptime && (!busy || now.saturating_sub(at) >= self.rule.busy_cap) { Action::Restart } else { Action::Idle }
    }

    /// 🔎️ The digest of the code on disk that waits to be checked or restarted for.
    pub fn adopted(&self) -> Option<&str> { self.adopt.as_ref().map(|adopt| adopt.digest.as_str()) }

    /// 📬️ The answer of a check: `Ok` admits the digest, `Err(reason)` refuses it (a retryable refusal asks again at `retry_at`), `Again` (`None`) repeats the check at once.
    pub fn answer(&mut self, digest: &str, result: Option<Result<(), (String, Option<u64>)>>) {
        if self.adopt.as_ref().is_none_or(|adopt| adopt.digest != digest) { return; }
        self.checking = false;
        self.verdict = match result { None => None, Some(Ok(())) => Some(Verdict { digest: digest.to_owned(), ok: true, retry_at: None }), Some(Err((_, retry_at))) => Some(Verdict { digest: digest.to_owned(), ok: false, retry_at }) };
    }
}

/// 🔁️ Whether a refused self-check says only that the machine was too slow or could not start the check, so the code is not blamed.
pub fn retryable(reason: &str) -> bool { reason.starts_with("self-check timed out") || reason.starts_with("self-check could not start") }

/// 📜️ The run history of `.cache/f/k/history.json`: the first start of each digest and the digests refused as a revert (at most 64 each).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct History { pub runs: Vec<(String, u64)>, pub refused: Vec<String> }

/// 🔑️ One field of the local snapshot layout (`CodeSnapshotLayoutPolicy` of the resilience schema).
fn layout() -> Value { serde_json::from_str::<Value>(RESILIENCE).expect("resilience schema")["definitions"]["CodeSnapshotLayoutPolicy"]["const"].clone() }

/// 📍️ The code directory of a worktree (`.cache/f/k`, the `directory` of `CodeSnapshotLayoutPolicy`).
pub fn code_directory(root: &Path) -> PathBuf { layout()["directory"].as_array().into_iter().flatten().filter_map(Value::as_str).fold(root.to_path_buf(), |base, part| base.join(part)) }

/// 🔑️ How many leading hex characters of a digest name its local snapshot directory (`keyCharacters` of `CodeSnapshotLayoutPolicy`).
pub fn code_key_characters() -> usize { layout()["keyCharacters"].as_u64().expect("key characters") as usize }

/// 📂️ The local directory of the snapshot with `digest`.
pub fn code_snapshot_directory(root: &Path, digest: &str) -> PathBuf { code_directory(root).join(&digest[..code_key_characters().min(digest.len())]) }

/// 🧰️ The companions of the sealed code, the files that no module imports but that provisioning runs from a checkout (`paths` of `SealCompanionsPolicy` of the resilience schema; twin of `sealCompanionsV1`).
pub fn seal_companions() -> Vec<String> { serde_json::from_str::<Value>(RESILIENCE).expect("resilience schema")["definitions"]["SealCompanionsPolicy"]["const"]["paths"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect() }

/// 🛰️ The code the sidecar roles run (`SealRolesPolicy` of the resilience schema; twin of `sealRolesV1`): the launcher as a `/` path relative to the worktree, the name of the file of a role module, the module directories of every role and the extensions of the literal run-time reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealRoles { pub sidecar: String, pub module: String, pub roles: Vec<(String, Vec<String>)>, pub extensions: Vec<String> }

/// 🛰️ The roles of the schema.
pub fn seal_roles() -> SealRoles {
    let schema: Value = serde_json::from_str(RESILIENCE).expect("resilience schema");
    let policy = &schema["definitions"]["SealRolesPolicy"]["const"];
    let names = |value: &Value| value.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
    SealRoles { sidecar: policy["sidecar"].as_str().unwrap_or_default().to_owned(), module: policy["module"].as_str().unwrap_or_default().to_owned(), roles: policy["roles"].as_object().into_iter().flatten().map(|(role, modules)| (role.clone(), names(modules))).collect(), extensions: names(&policy["reads"]["extensions"]) }
}

impl SealRoles {
    /// 🚪️ The directory of the launcher as a `/` path relative to the worktree.
    pub fn directory(&self) -> String { self.sidecar.rsplit_once('/').map_or(String::new(), |(directory, _)| directory.to_owned()) }
    /// 🚪️ The entries of the roles: the launcher and the module file of the module directories of every role, each once, in the order of the schema.
    pub fn entries(&self) -> Vec<String> {
        let directory = self.directory();
        let mut entries = vec![self.sidecar.clone()];
        for name in self.roles.iter().flat_map(|(_, modules)| modules) { let entry = format!("{directory}/{name}/{}", self.module); if !entries.contains(&entry) { entries.push(entry); } }
        entries
    }
}

impl History {
    /// 📖️ Reads the history; an absent or unclosed file is an empty history.
    pub fn read(root: &Path) -> Self {
        let Some(text) = fs::read_to_string(code_directory(root).join("history.json")).ok().filter(|text| resilience("History").validate_json(text).is_ok()) else { return Self::default() };
        let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        Self { runs: value["runs"].as_array().into_iter().flatten().filter_map(|row| Some((row["digest"].as_str()?.to_owned(), row["firstMs"].as_u64()?))).collect(), refused: value["refused"].as_array().into_iter().flatten().filter_map(|row| row.as_str().map(str::to_owned)).collect() }
    }

    /// ✍️ Writes the history (tmp + rename), keeping the last 64 of each list.
    pub fn write(&self, root: &Path) -> std::io::Result<()> {
        let keep = policy("historyLimit") as usize;
        let tail = |len: usize| len.saturating_sub(keep);
        let value = json!({"version": 1, "runs": self.runs[tail(self.runs.len())..].iter().map(|(digest, first)| json!({"digest": digest, "firstMs": first})).collect::<Vec<_>>(), "refused": self.refused[tail(self.refused.len())..]});
        let directory = code_directory(root);
        fs::create_dir_all(&directory)?;
        let temporary = directory.join(format!("history.json.{}.tmp", std::process::id()));
        fs::write(&temporary, value.to_string()).and_then(|()| fs::rename(&temporary, directory.join("history.json")))
    }

    /// 📜️ Records the first start of a digest.
    pub fn run(&mut self, digest: &str, now: u64) { if !self.runs.iter().any(|(seen, _)| seen == digest) { self.runs.push((digest.to_owned(), now)); } }

    /// 🚫️ Records a refused digest.
    pub fn refuse(&mut self, digest: &str) { if !self.refused.iter().any(|seen| seen == digest) { self.refused.push(digest.to_owned()); } }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
