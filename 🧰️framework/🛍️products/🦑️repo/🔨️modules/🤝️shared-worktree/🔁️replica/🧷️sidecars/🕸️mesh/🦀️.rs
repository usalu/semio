//! 🕸️ The pure rules of the fleet SSH mesh, byte-compatible with `🟨️.mjs`: the gate verdict on a peer's command, key rotation, the usable roster, the `authorized_keys` and `known_hosts` texts, key fingerprints and the parsers of the read-only verb `service` (`🩺️service/🟨️.mjs`). The runtime (keys, sshd, service, client, gate verbs) exists only in `🟨️.mjs`, which every machine runs with node built-ins.
//! @see ./🧬️schema/🔣️.json
//! @see https://man.openbsd.org/sshd#AUTHORIZED_KEYS_FILE_FORMAT

use semio_framework_hash::Sha256;
use semio_framework_io_base64::{base64_standard_decode, base64_standard_encode};
use serde_json::{json, Value};
use std::sync::LazyLock;

#[path = "🧭️reach/🦀️.rs"]
pub mod reach;

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const DAY: i64 = 86_400_000;

/// 🧬️ The mesh schema.
pub static ROOT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("mesh schema"));

/// 📐️ The mesh policy (`Policy` of the schema).
pub fn policy() -> &'static Value { &ROOT["definitions"]["Policy"]["const"] }

/// 🚪️ The verdict of the gate on a command: `{ok:true,verb,args}` or `{ok:false,verb,reason}` exactly as `meshGateVerdictV1`.
pub fn gate_verdict(command: &str, policy: &Value) -> Value {
    let words: Vec<&str> = command.split_whitespace().collect();
    let Some((verb, args)) = words.split_first() else { return json!({"ok": false, "verb": null, "reason": "empty"}) };
    let Some(rule) = policy["verbs"].get(*verb) else { return json!({"ok": false, "verb": null, "reason": "verb-unknown"}) };
    if rule["enabled"] != json!(true) { return json!({"ok": false, "verb": verb, "reason": "verb-refused"}); }
    let pid = |text: &&str| { let bytes = text.as_bytes(); (1..=10).contains(&bytes.len()) && bytes[0] != b'0' && bytes.iter().all(u8::is_ascii_digit) };
    let fits = match rule["arguments"].as_str().unwrap_or("") {
        "none" => args.is_empty(),
        "pids" => (1..=64).contains(&args.len()) && args.iter().all(pid),
        "cancel-word" => args.is_empty() || (args.len() == 1 && args[0] == policy["rebaseline"]["cancelWord"].as_str().unwrap_or("cancel")),
        "digest" => args.len() == 1 && args[0].len() == 64 && args[0].bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
        _ => false,
    };
    if fits { json!({"ok": true, "verb": verb, "args": args}) } else { json!({"ok": false, "verb": verb, "reason": "argument-invalid"}) }
}

/// 🧭️ The bytes of the rebaseline marker the replica reads, exactly as `meshRebaselineMarkerV1`.
/// @see ./🧬️schema/🔣️.json `Policy.rebaseline`
pub fn rebaseline_marker(at_ms: i64, policy: &Value) -> String {
    let text = |key: &str| Value::String(policy["rebaseline"][key].as_str().unwrap_or("").to_string()).to_string();
    format!("{{\"version\":1,\"sequence\":0,\"atMs\":{at_ms},\"by\":{},\"reason\":{}}}", text("by"), text("reason"))
}

/// 🔎️ The verdict on a hardware address as a wake-on-LAN target, exactly as `meshMacVerdictV1`: `usable`, `malformed`, `zero`, `placeholder`, `multicast` or `locally-administered`.
pub fn mac_verdict(mac: &str, policy: &Value) -> &'static str {
    let bytes = mac.as_bytes();
    let well = bytes.len() == 17 && bytes.iter().enumerate().all(|(index, byte)| if index % 3 == 2 { *byte == b':' } else { byte.is_ascii_digit() || (b'a'..=b'f').contains(byte) });
    if !well { return "malformed"; }
    if mac == "00:00:00:00:00:00" { return "zero"; }
    if policy["mac"]["placeholders"].as_array().into_iter().flatten().any(|row| row.as_str() == Some(mac)) { return "placeholder"; }
    let first = u8::from_str_radix(&mac[..2], 16).unwrap_or(0) as i64;
    if first & policy["mac"]["multicastBit"].as_i64().unwrap_or(1) != 0 { "multicast" } else if first & policy["mac"]["locallyAdministeredBit"].as_i64().unwrap_or(2) != 0 { "locally-administered" } else { "usable" }
}

/// 🔄️ `rotate` when a key created at `created` is due at `now`, else `keep`.
pub fn rotation(created: i64, now: i64, policy: &Value) -> &'static str { if now - created >= policy["rotateDays"].as_i64().unwrap_or(30) * DAY { "rotate" } else { "keep" } }

/// #️⃣ The `ssh-keygen -l` fingerprint of a public key line; `None` when its blob is not base64.
pub fn fingerprint(public_key: &str) -> Option<String> {
    let blob = base64_standard_decode(public_key.split(' ').nth(1)?).ok()?;
    let mut hash = Sha256::default();
    hash.update(&blob);
    Some(format!("SHA256:{}", base64_standard_encode(hash.finalize()).trim_end_matches('=')))
}

/// 📇️ The usable roster at `now` as `meshUsableRosterV1`: fresh, not revoked, admitted origins (`verified` is the Ed25519 check of the caller) sorted by origin, with live user keys (active) and live host keys (also next ones).
pub fn usable_roster(roster: &[Value], revocations: &Value, now: i64, policy: &Value, verified: &dyn Fn(&Value) -> bool) -> Vec<Value> {
    let revoked = |kind: &str| -> Vec<String> { revocations["entries"].as_array().into_iter().flatten().filter(|row| row["kind"] == kind).filter_map(|row| row["value"].as_str().map(str::to_owned)).collect() };
    let (origins, keys) = (revoked("origin"), revoked("key"));
    let live = |key: &Value| !keys.iter().any(|value| key["fingerprint"].as_str() == Some(value)) && key["retiresMs"].as_i64().is_none_or(|retires| retires > now);
    let stale = policy["rosterStaleDays"].as_i64().unwrap_or(14) * DAY;
    let mut out: Vec<Value> = roster.iter().filter(|entry| !origins.iter().any(|origin| entry["originId"].as_str() == Some(origin)) && now - entry["wallMs"].as_i64().unwrap_or(0) <= stale && reach::entry_admitted(!entry["signature"].is_null(), verified(entry))).map(|entry| {
        let mut entry = entry.clone();
        let users: Vec<Value> = entry["userKeys"].as_array().into_iter().flatten().filter(|key| live(key) && key["activeFromMs"].as_i64().unwrap_or(i64::MAX) <= now).cloned().collect();
        let hosts: Vec<Value> = entry["hostKeys"].as_array().into_iter().flatten().filter(|key| live(key)).cloned().collect();
        entry["userKeys"] = json!(users);
        entry["hostKeys"] = json!(hosts);
        entry
    }).collect();
    out.sort_by(|left, right| left["originId"].as_str().cmp(&right["originId"].as_str()));
    out
}

/// 🪪️ Where the origin key of the checkout `worktree` lies for a process whose environment `env` answers, spelled by the machine state exactly as `meshIdentityPathV1` of `🟨️.mjs` does.
/// @see ../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🦀️.rs
pub fn identity_path(worktree: &str, env: &dyn Fn(&str) -> Option<String>) -> String { semio_framework_process_machine_state::path(std::path::Path::new(worktree), [".cache", "f", "identity", "origin.key"], env).to_string_lossy().into_owned() }

/// 🧮️ The `reason count` words of `reasons` in order of first appearance, `none` for no reasons: the twin of `meshReasonSummaryV1`.
pub fn reason_summary(reasons: &[&str]) -> String {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for reason in reasons { match counts.iter_mut().find(|row| row.0 == *reason) { Some(row) => row.1 += 1, None => counts.push((reason, 1)) } }
    if counts.is_empty() { "none".to_owned() } else { counts.iter().map(|(reason, count)| format!("{reason} {count}")).collect::<Vec<_>>().join(", ") }
}

fn texts(value: &Value) -> Vec<&str> { value.as_array().into_iter().flatten().filter_map(Value::as_str).collect() }

/// 🔐️ The `authorized_keys` text as `meshAuthorizedKeysV1`: restricted, pinned to the peer's addresses, forced to the gate command with `{peer}` replaced.
pub fn authorized_keys(roster: &[Value], revocations: &Value, now: i64, gate_command: &str, policy: &Value, verified: &dyn Fn(&Value) -> bool) -> String {
    let mut out = String::new();
    for entry in usable_roster(roster, revocations, now, policy, verified) {
        let origin = entry["originId"].as_str().unwrap_or("");
        let addresses = texts(&entry["addresses"]);
        let from = if addresses.is_empty() { String::new() } else { format!(",from=\"{}\"", addresses.join(",")) };
        let command = gate_command.replace("{peer}", origin).replace('\\', "\\\\").replace('"', "\\\"");
        for key in entry["userKeys"].as_array().into_iter().flatten() { out.push_str(&format!("restrict{from},command=\"{command}\" {} semio-mesh:{origin}\n", key["key"].as_str().unwrap_or(""))); }
    }
    out
}

/// 🗝️ The `known_hosts` text as `meshKnownHostsV1`: one `semio-mesh-<origin>` line per usable host key.
pub fn known_hosts(roster: &[Value], revocations: &Value, now: i64, policy: &Value, verified: &dyn Fn(&Value) -> bool) -> String {
    let mut out = String::new();
    for entry in usable_roster(roster, revocations, now, policy, verified) {
        for key in entry["hostKeys"].as_array().into_iter().flatten() { out.push_str(&format!("semio-mesh-{} {}\n", entry["originId"].as_str().unwrap_or(""), key["key"].as_str().unwrap_or(""))); }
    }
    out
}

/// 🔎️ The candidate files of a binary kind (`sshd`, `ssh`, `keygen`) in the order they are tried, exactly as `meshBinaryCandidatesV1`: the system ones of the policy, then the executable of the pinned user-level OpenSSH below `managed_directory`.
/// @see ./🧬️schema/🔣️.json `Policy.managed`
pub fn binary_candidates(kind: &str, platform: &str, managed_directory: Option<&str>, policy: &Value) -> Vec<String> {
    let mut out: Vec<String> = texts(&policy["binaries"][kind][platform]).into_iter().map(str::to_owned).collect();
    if let (Some(directory), Some(executable)) = (managed_directory, policy["managed"]["executables"][kind][platform].as_str()) { out.push(format!("{}{}{executable}", directory.trim_end_matches(['\\', '/']), if platform == "windows" { '\\' } else { '/' })); }
    out
}

/// 🧰️ The directory of the pinned OpenSSH in the answer of `repo tools list --json` (a list or an object with it as `data`), exactly as `meshManagedDirectoryV1`: the directory of the command found for `managed.tool`.
pub fn managed_directory(listing: &Value, policy: &Value) -> Option<String> {
    let rows = if listing.is_array() { listing } else { &listing["data"] };
    let command = rows.as_array()?.iter().find(|row| row["id"] == policy["managed"]["tool"])?["command"].as_str()?;
    let cut = command.rfind(['/', '\\'])?;
    (cut > 0).then(|| command[..cut].to_owned())
}

/// 🧭️ The files the repo command is looked for, in order, exactly as `meshRepoCandidatesV1` (the home folder is `HOME`, else `USERPROFILE`).
pub fn repo_candidates(platform: &str, environment: &Value, entry_directory: &str, policy: &Value) -> Vec<String> {
    let separator = if platform == "windows" { "\\" } else { "/" };
    let trim = |text: &str| text.trim_end_matches(['\\', '/']).to_owned();
    let base = |name: &str| match name { "home" => environment["HOME"].as_str().or_else(|| environment["USERPROFILE"].as_str()), _ => environment["LOCALAPPDATA"].as_str() };
    let mut out: Vec<String> = policy["managed"]["repoCandidates"][platform].as_array().into_iter().flatten().filter_map(|row| {
        let mut parts = vec![trim(base(row["base"].as_str()?)?)];
        parts.extend(texts(&row["segments"]).into_iter().map(str::to_owned));
        Some(parts.join(separator))
    }).collect();
    out.push([trim(entry_directory).as_str(), "native", if platform == "windows" { "repo.exe" } else { "repo" }].join(separator));
    out.push("repo".to_owned());
    out
}

/// 🔐️ The `icacls` arguments that leave a file to the account and `SYSTEM`, exactly as `meshAclArgumentsV1`.
pub fn acl_arguments(file: &str, user: &str) -> Vec<String> { [file, "/inheritance:r", "/grant:r", &format!("{user}:(F)"), "/grant:r", "*S-1-5-18:(F)"].map(str::to_owned).to_vec() }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

/// 🛟️ The plan of the self-heal for stopped processes as `meshPausedPlanV1`: nothing resumes before the pressure has been calm for `calmSeconds`, the warden's processes are only reported, per process the back-off doubles up to its maximum and `maximumAttempts` makes it exhausted.
pub fn paused_plan(case: &Value, policy: &Value) -> Value {
    let (rule, now) = (&policy["paused"], case["nowMs"].as_i64().unwrap_or(0));
    let seconds = |key: &str| rule[key].as_i64().unwrap_or(0);
    let calm = texts(&rule["resumeLevels"]).contains(&case["pressure"].as_str().unwrap_or("")) && case["calmSinceMs"].as_i64().is_some_and(|since| now - since >= seconds("calmSeconds") * 1000);
    let (mut resume, mut held, mut waiting, mut exhausted) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for row in case["stopped"].as_array().into_iter().flatten() {
        let pid = row["pid"].as_i64().unwrap_or(0);
        if row["heldByWarden"] == json!(true) { held.push(pid); continue; }
        if row["stoppedForMs"].as_i64().unwrap_or(0) < seconds("minimumStoppedSeconds") * 1000 { continue; }
        let tried = &case["attempts"][format!("{pid}:{}", row["comm"].as_str().unwrap_or(""))];
        let count = tried["count"].as_i64().unwrap_or(0);
        if tried.is_object() && count >= seconds("maximumAttempts") { exhausted.push(pid); }
        else if !calm || tried.is_object() && now < tried["atMs"].as_i64().unwrap_or(0) + seconds("backoffMaximumMilliseconds").min(seconds("backoffBaseMilliseconds").saturating_mul(1_i64 << (count - 1).clamp(0, 40))) { waiting.push(pid); }
        else { resume.push(pid); }
    }
    json!({"calm": calm, "resume": resume, "held": held, "waiting": waiting, "exhausted": exhausted})
}

fn cut(text: &str, limit: usize) -> String { text.chars().take(limit).collect() }

fn small_integer(text: &str) -> Option<i64> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    ((1..=10).contains(&digits.len()) && digits.bytes().all(|byte| byte.is_ascii_digit())).then(|| text.parse().ok()).flatten()
}

fn text_limit(policy: &Value) -> usize { policy["serviceReport"]["textCharacters"].as_u64().unwrap_or(400) as usize }

fn service_fields(loaded: Option<bool>, state: Option<&str>, pid: Option<i64>, last_exit_code: Option<i64>, runs: Option<i64>, program: Option<&str>) -> Value {
    json!({"loaded": loaded, "state": state, "pid": pid.filter(|pid| *pid > 0), "lastExitCode": last_exit_code, "runs": runs.filter(|runs| *runs >= 0), "program": program})
}

/// 📟️ The fixed fields of one `launchctl print` answer exactly as `serviceLaunchdV1` of `🩺️service/🟨️.mjs`: only the lines of the job block (nested blocks skipped), `state`, `pid`, the code of `last exit code`, `runs` and `program`.
/// @see ./🧬️schema/🔣️.json `Policy.serviceReport.launchd`
pub fn service_launchd(text: &str, policy: &Value) -> Value {
    let (mut fields, mut depth): (Vec<(&str, &str)>, usize) = (Vec::new(), 0);
    for line in text.split('\n') {
        let row = line.trim();
        if row.ends_with('{') { depth += 1; continue; }
        if row == "}" { depth = depth.saturating_sub(1); continue; }
        let Some((key, value)) = row.split_once(" = ").filter(|_| depth == 1) else { continue };
        if key.starts_with(|first: char| first.is_ascii_lowercase()) && key.chars().all(|item| item.is_ascii_lowercase() || item == ' ') && !fields.iter().any(|row| row.0 == key) { fields.push((key, value)); }
    }
    let field = |key: &str| fields.iter().find(|row| row.0 == key).map(|row| row.1);
    let code = field("last exit code").and_then(|value| small_integer(value.split_once(':').map_or(value, |pair| pair.0)));
    let (state, program) = (field("state").map(|value| cut(value, text_limit(policy))), field("program").map(|value| cut(value, text_limit(policy))));
    service_fields(Some(!fields.is_empty()), state.as_deref(), field("pid").and_then(small_integer), code, field("runs").and_then(small_integer), program.as_deref())
}

/// 🎛️ The fixed fields of one `systemctl --user show` answer exactly as `serviceSystemdV1`: `loaded` from `LoadState`, `state` as `ActiveState (SubState)`, `MainPID`, `ExecMainStatus` and the `path=` of `ExecStart`.
pub fn service_systemd(text: &str, policy: &Value) -> Value {
    let mut fields: Vec<(&str, &str)> = Vec::new();
    for line in text.split('\n') { if let Some((key, value)) = line.split_once('=').filter(|pair| !pair.0.is_empty()) { if !fields.iter().any(|row| row.0 == key) { fields.push((key, value.trim())); } } }
    let field = |key: &str| fields.iter().find(|row| row.0 == key).map(|row| row.1);
    let state = field("ActiveState").filter(|active| !active.is_empty()).map(|active| cut(&match field("SubState").filter(|sub| !sub.is_empty()) { Some(sub) => format!("{active} ({sub})"), None => active.to_owned() }, text_limit(policy)));
    let start = field("ExecStart").unwrap_or("");
    let program = start.match_indices("path=").filter(|(at, _)| *at == 0 || matches!(start.as_bytes()[at - 1], b'{' | b' ' | b';')).map(|(at, _)| start[at + 5..].split([' ', ';']).next().unwrap_or("")).find(|path| !path.is_empty()).map(|path| cut(path, text_limit(policy)));
    service_fields(field("LoadState").map(|load| load == "loaded"), state.as_deref(), field("MainPID").and_then(small_integer), field("ExecMainStatus").and_then(small_integer), None, program.as_deref())
}

fn word_at(text: &str, word: &str) -> bool {
    let inner = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    text.match_indices(word).any(|(at, _)| (at == 0 || !inner(text.as_bytes()[at - 1])) && text.as_bytes().get(at + word.len()).is_none_or(|byte| !inner(*byte)))
}

fn lower_hex(text: &str) -> bool { !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

/// 🔏️ The code signature of one `codesign -d -vvv -r-` answer exactly as `serviceSignatureV1`: identifier, team (`not set` is none), ad-hoc, CDHash and the class of the designated requirement (`stable` only for an identifier of `serviceReport.identifiers` with a certificate leaf hash).
/// @see ../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs `classifyRequirementV1`
pub fn service_signature(text: &str, policy: &Value) -> Value {
    let lower = text.to_lowercase();
    if lower.contains("code object is not signed") || lower.contains("not signed at all") { return json!({"identifier": null, "team": null, "adhoc": false, "cdhash": null, "class": "unsigned"}); }
    let lines: Vec<&str> = text.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line)).collect();
    let field = |key: &str| lines.iter().find_map(|line| line.strip_prefix(key).and_then(|rest| rest.strip_prefix('='))).map(str::trim);
    let line = lines.iter().map(|row| row.strip_prefix('#').map_or(*row, str::trim_start).trim()).find(|row| row.starts_with("designated => "));
    let identifiers = texts(&policy["serviceReport"]["identifiers"]);
    let stable = |line: &str| line.strip_prefix("designated => identifier \"").and_then(|rest| rest.split_once('"')).is_some_and(|(identifier, rest)| identifiers.contains(&identifier) && rest.strip_prefix(" and certificate leaf = H\"").and_then(|hash| hash.strip_suffix('"')).is_some_and(|hash| hash.len() == 40 && lower_hex(hash)));
    let cdhash = |line: &str| {
        let Some(mut rest) = line.strip_prefix("designated => ") else { return false };
        loop {
            let Some((hash, after)) = rest.strip_prefix("cdhash H\"").and_then(|tail| tail.split_once('"')) else { return false };
            if !lower_hex(hash) { return false; }
            rest = after.strip_prefix(" or ").unwrap_or(after);
            if rest.is_empty() { return true; }
        }
    };
    let class = match line { None => "unknown", Some(line) if stable(line) => "stable", Some(line) if word_at(line, "anchor") || word_at(line, "certificate") => "certificate", Some(line) if cdhash(line) => "cdhash", Some(_) => "unknown" };
    let limit = text_limit(policy);
    json!({"identifier": field("Identifier").filter(|value| !value.is_empty()).map(|value| cut(value, limit)), "team": field("TeamIdentifier").filter(|value| !value.is_empty() && *value != "not set").map(|value| cut(value, limit)), "adhoc": lines.contains(&"Signature=adhoc"), "cdhash": field("CDHash").filter(|hash| (40..=64).contains(&hash.len()) && lower_hex(hash)), "class": class})
}

/// 🚦️ The fixed predicate of the TCC lines exactly as `serviceTccPredicateV1`: the subsystem and a message naming one of the own identifiers.
pub fn service_tcc_predicate(policy: &Value) -> String {
    let report = &policy["serviceReport"];
    format!("subsystem == \"{}\" AND ({})", report["tcc"]["subsystem"].as_str().unwrap_or(""), texts(&report["identifiers"]).iter().map(|identifier| format!("eventMessage CONTAINS \"{identifier}\"")).collect::<Vec<_>>().join(" OR "))
}

fn tcc_line(line: &str, limit: usize) -> Option<Value> {
    let shape = |at: &[u8]| at.len() == 23 && at.iter().enumerate().all(|(index, byte)| match index { 4 | 7 => *byte == b'-', 10 => *byte == b' ', 13 | 16 => *byte == b':', 19 => *byte == b'.', _ => byte.is_ascii_digit() });
    let at = line.get(..23).filter(|at| shape(at.as_bytes()))?;
    let rest = line[23..].strip_prefix(char::is_whitespace)?.trim_start();
    let kind_end = rest.find(char::is_whitespace)?;
    let (kind, rest) = (&rest[..kind_end], &rest[kind_end..]);
    if kind.chars().count() > 4 { return None; }
    let rest = rest.trim_start();
    let open = rest.find('[')?;
    let (process, rest) = (&rest[..open], &rest[open + 1..]);
    if process.is_empty() || process.chars().count() > 200 { return None; }
    let (pid, rest) = rest.split_once(':')?;
    let (tid, rest) = rest.split_once(']')?;
    if !(1..=10).contains(&pid.len()) || !pid.bytes().all(|byte| byte.is_ascii_digit()) || !(1..=20).contains(&tid.len()) || !tid.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase() || byte == b'x') { return None; }
    let text = if rest.is_empty() { "" } else { rest.strip_prefix(' ')? };
    Some(json!({"at": at, "type": kind, "process": cut(process.trim(), 80), "pid": pid.parse::<i64>().ok()?, "text": cut(text, limit)}))
}

/// 📑️ The entries of one `log show --style compact` answer exactly as `serviceTccLinesV1`: every line that starts with a timestamp, the last `tcc.maximumLines`, each message cut to `textCharacters`, and whether more matched.
pub fn service_tcc_lines(text: &str, policy: &Value) -> Value {
    let (limit, maximum) = (text_limit(policy), policy["serviceReport"]["tcc"]["maximumLines"].as_u64().unwrap_or(40) as usize);
    let rows: Vec<Value> = text.split('\n').filter_map(|line| tcc_line(line.strip_suffix('\r').unwrap_or(line), limit)).collect();
    json!({"lines": rows[rows.len().saturating_sub(maximum)..], "truncated": rows.len() > maximum})
}
