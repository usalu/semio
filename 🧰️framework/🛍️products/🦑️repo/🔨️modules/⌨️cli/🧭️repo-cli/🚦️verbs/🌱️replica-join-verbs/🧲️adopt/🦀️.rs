//! 🧲️ The classification and the survey of `join --adopt`: what one local path becomes when an existing repository is adopted into the fleet, decided from content and never from a modification time. Twin of `classifyV1`, `reasonV1` and the survey of `../../../../../🤝️shared-worktree/🔁️replica/🧲️adopt/🟦️.ts`.
//! @see ../../../../../🤝️shared-worktree/🔁️replica/🧲️adopt/🧬️schema/🔣️.json

use semio_framework_replica_boundary::{hash::hash_file, policy::{refuse_path, shared, Refusal}, scan::{scan_shared, Kind}};
use semio_framework_replica_engine::{absolute, Replica};
use semio_framework_replica_git::{index_realm, runner::{Outcome, Process, Run, Runner}};
use semio_framework_replica_journal::{blob::blob_path, event::{Cursor, Operation}, read::read_event_spans, store::list_origins};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet, HashMap, HashSet}, fs, path::Path};

#[path = "🪜️steps/🦀️.rs"]
pub mod steps;
#[path = "🎬️commands/🦀️.rs"]
pub mod commands;

pub const CATEGORIES: [&str; 7] = ["same", "materialise", "publish", "edit", "stale", "conflict", "nested"];

/// 🪞️ One local file or link as the classification sees it.
#[derive(Clone, Debug, Default)]
pub struct Local { pub link: bool, pub sha256: Option<String>, pub executable: Option<bool>, pub target: Option<String> }

/// 🛰️ The fleet's winning entry of the same path: `put`, `link` or `delete`.
#[derive(Clone, Debug)]
pub struct Remote { pub operation: &'static str, pub sha256: Option<String>, pub executable: Option<bool>, pub target: Option<String>, pub hlc: String }

/// 🧾️ What is known about a local content besides the fleet's winner.
#[derive(Clone, Copy, Debug)]
pub struct Evidence { pub seen: Option<&'static str>, pub base: &'static str, pub fleet_since: Option<bool> }

pub const NO_EVIDENCE: Evidence = Evidence { seen: None, base: "unknown", fleet_since: None };

fn same_content(local: &Local, remote: &Remote) -> bool {
    match remote.operation {
        "put" => !local.link && local.sha256.is_some() && local.sha256 == remote.sha256 && (local.executable.is_none() || remote.executable.is_none() || local.executable == remote.executable),
        "link" => local.link && local.target == remote.target,
        _ => false,
    }
}

/// ⚖️ Classifies one path from the local fact, the fleet's winner and the evidence; `None` means nothing to do.
pub fn classify(local: Option<&Local>, remote: Option<&Remote>, evidence: Evidence) -> Option<&'static str> {
    let Some(local) = local else { return if remote.is_none_or(|remote| remote.operation == "delete") { None } else { Some("materialise") } };
    if remote.is_some_and(|remote| same_content(local, remote)) { return Some("same"); }
    if evidence.seen.is_some() { return Some("stale"); }
    let Some(remote) = remote else { return Some("publish") };
    if evidence.base == "equal" { return Some("stale"); }
    if evidence.fleet_since == Some(false) { return Some(if remote.operation == "delete" { "publish" } else { "edit" }); }
    Some("conflict")
}

/// 🗒️ The reason that goes with a category; `None` for the categories that need none.
pub fn reason(category: Option<&str>, remote: Option<&Remote>, evidence: Evidence) -> Option<&'static str> {
    match category {
        Some("stale") => Some(evidence.seen.unwrap_or("base")),
        Some("edit") => Some("fleet-unchanged"),
        Some("conflict") => Some(if remote.is_some_and(|remote| remote.operation == "delete") { "deleted-by-fleet" } else if evidence.base == "unknown" { "no-base" } else { "both-changed" }),
        _ => None,
    }
}

fn text_of(value: &Value) -> Option<String> { value.as_str().map(str::to_owned) }

fn local_of(value: &Value) -> Option<Local> {
    (!value.is_null()).then(|| Local { link: value["kind"] == "link", sha256: text_of(&value["sha256"]), executable: value["executable"].as_bool(), target: text_of(&value["target"]) })
}

fn remote_of(value: &Value) -> Option<Remote> {
    (!value.is_null()).then(|| Remote { operation: match value["operation"].as_str() { Some("put") => "put", Some("link") => "link", _ => "delete" }, sha256: text_of(&value["sha256"]), executable: value["executable"].as_bool(), target: text_of(&value["target"]), hlc: text_of(&value["hlc"]).unwrap_or_default() })
}

fn evidence_of(value: &Value) -> Evidence {
    if value.is_null() { return NO_EVIDENCE; }
    Evidence {
        seen: match value["seen"].as_str() { Some("journal") => Some("journal"), Some("git") => Some("git"), _ => None },
        base: match value["base"].as_str() { Some("absent") => "absent", Some("equal") => "equal", Some("differs") => "differs", _ => "unknown" },
        fleet_since: value["fleetSince"].as_bool(),
    }
}

/// 🧪️ Decides one row of the fixture table `classes`: `{local, remote, evidence}` in, `{category, reason}` out.
pub fn decide_row(row: &Value) -> Value {
    let (local, remote, evidence) = (local_of(&row["local"]), remote_of(&row["remote"]), evidence_of(&row["evidence"]));
    let category = classify(local.as_ref(), remote.as_ref(), evidence);
    json!({"category": category, "reason": reason(category, remote.as_ref(), evidence)})
}

fn bit(executable: bool) -> &'static str { if executable { "+x" } else { "" } }

fn is_oid(text: &str) -> bool { matches!(text.len(), 40 | 64) && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

pub(crate) struct Git<'a> { pub worktree: &'a Path, pub cancelled: &'a dyn Fn() -> bool }

impl Git<'_> {
    pub(crate) fn run(&self, args: &[&str], stdin: Option<&[u8]>) -> Option<Outcome> { Process.run(self.worktree, args, &Run { stdin, ..Run::default() }, self.cancelled) }
    pub(crate) fn text(&self, args: &[&str], stdin: Option<&[u8]>) -> Option<String> { self.run(args, stdin).filter(|outcome| outcome.code == 0).map(|outcome| String::from_utf8_lossy(&outcome.out).trim().to_owned()) }
}

fn blob_text(replica: &Replica, path: &str) -> Option<String> {
    match &replica.manifest.get(path)?.operation { Operation::Put { sha256, .. } => fs::read_to_string(blob_path(&replica.settings.store, sha256).ok()?).ok(), _ => None }
}

/// 🌿️ The tip of the fleet's branch from the folded `.git/HEAD` and its refs.
pub fn fleet_tip(replica: &Replica) -> Option<String> {
    let head = blob_text(replica, ".git/HEAD")?.trim().to_owned();
    if is_oid(&head) { return Some(head); }
    let name = head.strip_prefix("ref: ")?.to_owned();
    if let Some(loose) = blob_text(replica, &format!(".git/{name}")).map(|text| text.trim().to_owned()).filter(|text| is_oid(text)) { return Some(loose); }
    blob_text(replica, ".git/packed-refs")?.lines().find(|line| line.ends_with(&format!(" {name}"))).and_then(|line| line.split(' ').next()).filter(|value| is_oid(value)).map(str::to_owned)
}

fn relation_of(git: &Git<'_>, fleet: Option<&str>, local: Option<&str>) -> &'static str {
    let (Some(fleet), Some(local)) = (fleet, local) else { return "none" };
    if fleet == local { return "equal"; }
    if git.run(&["cat-file", "-e", &format!("{fleet}^{{commit}}")], None).is_none_or(|outcome| outcome.code != 0) { return "unknown"; }
    if git.run(&["merge-base", "--is-ancestor", local, fleet], None).is_some_and(|outcome| outcome.code == 0) { return "fleet-ahead"; }
    if git.run(&["merge-base", "--is-ancestor", fleet, local], None).is_some_and(|outcome| outcome.code == 0) { return "local-ahead"; }
    if git.text(&["merge-base", local, fleet], None).is_some_and(|base| is_oid(&base)) { "diverged" } else { "unrelated" }
}

pub(crate) fn relation(replica: &Replica, cancelled: &dyn Fn() -> bool) -> &'static str {
    let git = Git { worktree: &replica.settings.worktree, cancelled };
    let local = git.text(&["rev-parse", "--verify", "-q", "HEAD^{commit}"], None).filter(|text| is_oid(text));
    relation_of(&git, fleet_tip(replica).as_deref(), local.as_deref())
}

struct Pending { path: String, mtime_ms: f64, link: bool, key: String, mark: String, goid: String, local: Local, remote: Option<Remote>, seen: Option<&'static str>, base: &'static str, base_id: Option<String> }

/// 🗺️ The decision about every path, the paths to publish and the local content set aside.
#[derive(Default)]
pub struct Survey {
    pub counts: BTreeMap<&'static str, u64>,
    pub samples: BTreeMap<&'static str, Vec<String>>,
    pub decisions: Vec<Value>,
    pub nested: Vec<String>,
    pub nested_roots: BTreeSet<String>,
    pub same: Vec<(String, f64)>,
    pub publish: Vec<String>,
    pub edit: Vec<String>,
    pub moves: Vec<Value>,
    pub present: BTreeSet<String>,
    pub renamed: Vec<String>,
    pub fleet_tip: Option<String>,
    pub local_tip: Option<String>,
    pub relation: &'static str,
    pub staged: Option<usize>,
    pub events: u64,
    pub commits: usize,
}

pub(crate) fn inside_nested(roots: &BTreeSet<String>, path: &str) -> bool {
    !roots.is_empty() && path.match_indices('/').any(|(cut, _)| roots.contains(&path[..cut]))
}

fn remote_entry(replica: &Replica, path: &str) -> Option<Remote> {
    let entry = replica.manifest.get(path)?;
    Some(match &entry.operation {
        Operation::Put { sha256, executable, .. } => Remote { operation: "put", sha256: Some(sha256.clone()), executable: Some(*executable), target: None, hlc: entry.hlc.clone() },
        Operation::Link { target } => Remote { operation: "link", sha256: None, executable: None, target: Some(target.clone()), hlc: entry.hlc.clone() },
        Operation::Delete => Remote { operation: "delete", sha256: None, executable: None, target: None, hlc: entry.hlc.clone() },
    })
}

fn fleet_key(remote: Option<&Remote>) -> Option<String> {
    remote.and_then(|remote| match remote.operation { "put" => remote.sha256.clone(), "link" => remote.target.as_ref().map(|target| format!("link:{target}")), _ => None })
}

fn history(replica: &Replica, wanted: &HashSet<String>, modeless: bool, cancelled: &dyn Fn() -> bool) -> (HashMap<String, HashSet<String>>, u64) {
    let (mut found, mut events) = (HashMap::<String, HashSet<String>>::new(), 0u64);
    for origin in list_origins(&replica.settings.store).unwrap_or_default() {
        let mut cursor: Option<Cursor> = None;
        loop {
            let Ok(spans) = read_event_spans(&replica.settings.store, &origin, cursor, None, None, Some(100_000), &|| cancelled()) else { break };
            events += spans.events.len() as u64;
            for event in &spans.events {
                if !wanted.contains(&event.path) { continue; }
                let key = match &event.operation { Operation::Put { sha256, executable, .. } => format!("{sha256}{}", bit(!modeless && *executable)), Operation::Link { target } => format!("link:{target}"), Operation::Delete => continue };
                found.entry(event.path.clone()).or_default().insert(key);
            }
            if spans.events.is_empty() || Some(spans.cursor) == cursor { break; }
            cursor = Some(spans.cursor);
        }
    }
    (found, events)
}

fn fleet_tips(replica: &Replica, git: &Git<'_>, refs: &[String], past: &HashMap<String, HashSet<String>>, tip: Option<&str>) -> Vec<String> {
    let mut found: BTreeSet<String> = tip.into_iter().map(str::to_owned).collect();
    for path in refs {
        for key in past.get(path).into_iter().flatten() {
            if found.len() >= 20_000 { break; }
            let sha = &key[..key.len().min(64)];
            let Some(text) = blob_path(&replica.settings.store, sha).ok().and_then(|file| fs::read_to_string(file).ok()) else { continue };
            for line in text.lines() { if let Some(first) = line.split_whitespace().next().filter(|word| is_oid(word)) { found.insert(first.to_owned()); } }
        }
    }
    if found.is_empty() { return Vec::new(); }
    let input = found.iter().map(String::as_str).collect::<Vec<_>>().join("\n") + "\n";
    git.text(&["cat-file", "--batch-check"], Some(input.as_bytes())).map(|text| text.lines().filter(|line| line.split(' ').nth(1) == Some("commit")).filter_map(|line| line.split(' ').next()).map(str::to_owned).collect()).unwrap_or_default()
}

fn fork_of(git: &Git<'_>, local: &str, tips: &[String]) -> Option<String> {
    if tips.is_empty() { return Some(local.to_owned()); }
    let input = format!("{local}\n{}\n", tips.iter().map(|tip| format!("^{tip}")).collect::<Vec<_>>().join("\n"));
    let own = git.text(&["rev-list", "--first-parent", "--stdin"], Some(input.as_bytes()))?;
    if own.is_empty() { return Some(local.to_owned()); }
    git.text(&["rev-parse", "--verify", "-q", &format!("{}^", own.lines().last()?)], None).filter(|parent| is_oid(parent))
}

fn base_of(git: &Git<'_>, commit: &str, paths: &HashSet<&str>, modeless: bool) -> Option<HashMap<String, String>> {
    let listing = git.run(&["ls-tree", "-r", "-z", "--full-tree", commit], None).filter(|outcome| outcome.code == 0)?;
    let mut base = HashMap::new();
    for row in String::from_utf8_lossy(&listing.out).split('\0') {
        let Some((head, path)) = row.split_once('\t') else { continue };
        let fields: Vec<&str> = head.split(' ').collect();
        if let [mode, "blob", id] = fields[..] { if paths.contains(path) { base.insert(path.to_owned(), format!("{id}{}", bit(!modeless && mode == "100755"))); } }
    }
    Some(base)
}

fn ancestor_blobs(git: &Git<'_>, tips: &[String], paths: &[&str], modeless: bool) -> HashMap<String, HashSet<String>> {
    let mut found = HashMap::<String, HashSet<String>>::new();
    if tips.is_empty() { return found; }
    let input = tips.join("\n") + "\n";
    for chunk in paths.chunks(200) {
        let mut args = vec!["--literal-pathspecs", "log", "--no-renames", "--raw", "--no-abbrev", "-z", "--format=", "--stdin", "--"];
        args.extend(chunk.iter().copied());
        let Some(log) = git.run(&args, Some(input.as_bytes())).filter(|outcome| outcome.code == 0) else { continue };
        let text = String::from_utf8_lossy(&log.out).into_owned();
        let tokens: Vec<&str> = text.split('\0').collect();
        let mut index = 0;
        while index < tokens.len() {
            let token = tokens[index];
            if !token.starts_with(':') || index + 1 >= tokens.len() { index += 1; continue; }
            let fields: Vec<&str> = token[1..].split(' ').collect();
            let path = tokens[index + 1];
            index += 2;
            if fields.len() < 4 { continue; }
            for (mode, id) in [(fields[0], fields[2]), (fields[1], fields[3])] { if !id.bytes().all(|byte| byte == b'0') { found.entry(path.to_owned()).or_default().insert(format!("{id}{}", bit(!modeless && mode == "100755"))); } }
        }
    }
    found
}

fn goid_of(git: &Git<'_>, data: &[u8], executable: bool, modeless: bool) -> Option<String> {
    git.text(&["hash-object", "--no-filters", "--stdin"], Some(data)).map(|id| format!("{id}{}", bit(!modeless && executable)))
}

fn fleet_identity(replica: &Replica, git: &Git<'_>, remote: Option<&Remote>, modeless: bool) -> Option<String> {
    let remote = remote?;
    match remote.operation {
        "link" => goid_of(git, remote.target.as_deref()?.as_bytes(), false, true),
        "put" => Some(blob_path(&replica.settings.store, remote.sha256.as_deref()?).ok().and_then(|file| fs::read(file).ok()).and_then(|data| goid_of(git, &data, remote.executable == Some(true), modeless)).unwrap_or_default()),
        _ => None,
    }
}

/// 🧭️ Surveys the worktree against the folded manifest of an open replica: classifies every shared path, reads the journal and the repository's history for the evidence, and changes nothing.
pub fn survey(replica: &Replica, sample: usize, cancelled: &dyn Fn() -> bool) -> Result<Survey, String> {
    let (worktree, modeless) = (replica.settings.worktree.clone(), replica.settings.modeless);
    let rules = replica.rules();
    let mut directories = Vec::<String>::new();
    let scan = scan_shared(&worktree, &rules, cancelled, None, Some(&mut |directory: &str, _| directories.push(directory.to_owned()))).map_err(|error| format!("{error:?}"))?;
    let mut found = Survey { relation: "none", ..Survey::default() };
    for category in CATEGORIES { found.counts.insert(category, 0); found.samples.insert(category, Vec::new()); }
    found.renamed = scan.refused.iter().filter(|(_, why)| *why == Refusal::NotNfc).map(|(path, _)| semio_framework_replica_boundary::normalize::nfc(path)).collect();
    found.renamed.sort();
    found.nested_roots = directories.iter().filter(|directory| !directory.is_empty() && fs::symlink_metadata(absolute(&worktree, &format!("{directory}/.git"))).is_ok()).cloned().collect();
    found.nested = found.nested_roots.iter().cloned().collect();
    let mut note = |found: &mut Survey, category: &'static str, path: &str| { *found.counts.get_mut(category).unwrap() += 1; let samples = found.samples.get_mut(category).unwrap(); if samples.len() < sample { samples.push(path.to_owned()); } };
    for path in found.nested.clone() { note(&mut found, "nested", &path); }
    let git = Git { worktree: &worktree, cancelled };
    let repository = fs::symlink_metadata(worktree.join(".git").join("HEAD")).is_ok();
    let local_tip = if repository { git.text(&["rev-parse", "--verify", "-q", "HEAD^{commit}"], None).filter(|text| is_oid(text)) } else { None };
    let mut pending = Vec::<Pending>::new();
    let mut unhashed = Vec::new();
    for entry in &scan.entries {
        found.present.insert(entry.path.clone());
        if inside_nested(&found.nested_roots, &entry.path) || entry.path.starts_with(".git/") { continue; }
        let remote = remote_entry(replica, &entry.path);
        let executable = (!modeless).then_some(entry.executable);
        if entry.kind == Kind::Link {
            let local = Local { link: true, sha256: None, executable: None, target: entry.target.clone() };
            if remote.as_ref().is_some_and(|remote| same_content(&local, remote)) { note(&mut found, "same", &entry.path); found.same.push((entry.path.clone(), entry.mtime_ms)); continue; }
            let key = format!("link:{}", entry.target.clone().unwrap_or_default());
            pending.push(Pending { path: entry.path.clone(), mtime_ms: entry.mtime_ms, link: true, mark: key.clone(), key, goid: String::new(), local, remote, seen: None, base: "unknown", base_id: None });
            continue;
        }
        let hashed = hash_file(&absolute(&worktree, &entry.path)).map_err(|error| error.to_string())?;
        let local = Local { link: false, sha256: Some(hashed.sha256.clone()), executable, target: None };
        if remote.as_ref().is_some_and(|remote| same_content(&local, remote)) { note(&mut found, "same", &entry.path); found.same.push((entry.path.clone(), entry.mtime_ms)); continue; }
        unhashed.push(entry.path.clone());
        pending.push(Pending { path: entry.path.clone(), mtime_ms: entry.mtime_ms, link: false, key: hashed.sha256.clone(), mark: format!("{}{}", hashed.sha256, bit(executable == Some(true))), goid: String::new(), local, remote, seen: None, base: "unknown", base_id: None });
    }
    pending.sort_by(|left, right| left.path.cmp(&right.path));
    if repository && !pending.is_empty() {
        let input = pending.iter().filter(|item| !item.link).map(|item| item.path.as_str()).collect::<Vec<_>>().join("\n") + "\n";
        let ids = git.text(&["hash-object", "--no-filters", "--stdin-paths"], Some(input.as_bytes())).unwrap_or_default();
        let mut ids = ids.lines();
        for item in pending.iter_mut() {
            if item.link { item.goid = goid_of(&git, item.local.target.clone().unwrap_or_default().as_bytes(), false, true).unwrap_or_default(); }
            else if let Some(id) = ids.next() { item.goid = format!("{id}{}", bit(!modeless && item.local.executable == Some(true))); }
        }
    }
    found.fleet_tip = fleet_tip(replica);
    let refs: Vec<String> = if pending.is_empty() { Vec::new() } else { replica.manifest.keys().filter(|path| path.as_str() == ".git/HEAD" || path.as_str() == ".git/packed-refs" || path.starts_with(".git/refs/")).cloned().collect() };
    let wanted: HashSet<String> = pending.iter().map(|item| item.path.clone()).chain(refs.iter().cloned()).collect();
    let (past, events) = if pending.is_empty() { (HashMap::new(), 0) } else { history(replica, &wanted, modeless, cancelled) };
    found.events = events;
    let tips = if pending.is_empty() || !repository { Vec::new() } else { fleet_tips(replica, &git, &refs, &past, found.fleet_tip.as_deref()) };
    found.commits = tips.len();
    let fork = if pending.is_empty() { None } else { local_tip.as_deref().and_then(|local| fork_of(&git, local, &tips)) };
    let paths: HashSet<&str> = pending.iter().map(|item| item.path.as_str()).collect();
    let base = fork.as_deref().and_then(|commit| base_of(&git, commit, &paths, modeless));
    for item in pending.iter_mut() {
        item.seen = past.get(&item.path).is_some_and(|set| set.contains(&item.mark)).then_some("journal");
        item.base_id = base.as_ref().and_then(|map| map.get(&item.path).cloned());
        item.base = match (&base, &item.base_id) { (None, _) => "unknown", (Some(_), None) => "absent", (Some(_), Some(id)) => if *id == item.goid { "equal" } else { "differs" } };
    }
    let searched: Vec<&str> = pending.iter().filter(|item| item.seen.is_none() && !(item.remote.is_some() && item.base == "equal")).map(|item| item.path.as_str()).collect();
    if repository && !searched.is_empty() && searched.len() <= 50_000 {
        let blobs = ancestor_blobs(&git, &tips, &searched, modeless);
        for item in pending.iter_mut() { if blobs.get(&item.path).is_some_and(|set| set.contains(&item.goid)) && item.seen.is_none() { item.seen = Some("git"); } }
    }
    for item in &pending {
        let mut since = None;
        if item.seen.is_none() && item.base != "equal" && item.base != "unknown" { since = Some(fleet_identity(replica, &git, item.remote.as_ref(), modeless) != item.base_id); }
        let evidence = Evidence { seen: item.seen, base: item.base, fleet_since: since };
        let category = classify(Some(&item.local), item.remote.as_ref(), evidence).unwrap_or("publish");
        let why = reason(Some(category), item.remote.as_ref(), evidence);
        note(&mut found, category, &item.path);
        let decision = |wall: u64| json!({"path": item.path, "category": category, "reason": why, "localSha256": item.key, "fleetSha256": fleet_key(item.remote.as_ref()), "modeOnly": fleet_key(item.remote.as_ref()).as_deref() == Some(item.key.as_str()), "remoteWallMs": wall, "localMtimeMs": item.mtime_ms});
        let wall = item.remote.as_ref().map_or(0, |remote| remote.hlc.get(..13).and_then(|text| text.parse().ok()).unwrap_or(0));
        match category {
            "publish" => found.publish.push(item.path.clone()),
            "edit" => { found.edit.push(item.path.clone()); found.decisions.push(decision(wall)); }
            "stale" | "conflict" => {
                found.decisions.push(decision(wall));
                found.moves.push(json!({"path": item.path, "category": category, "reason": why, "sha256": item.key, "fleet": fleet_key(item.remote.as_ref())}));
            }
            _ => {}
        }
    }
    let mut vanished = Vec::new();
    for (path, entry) in &replica.manifest {
        if matches!(entry.operation, Operation::Delete) || found.present.contains(path) || index_realm(path) || inside_nested(&found.nested_roots, path) { continue; }
        if !shared(path, false, &rules) || refuse_path(path).is_some() { continue; }
        vanished.push(path.clone());
    }
    for path in vanished { note(&mut found, "materialise", &path); }
    found.decisions.sort_by(|left, right| left["path"].as_str().cmp(&right["path"].as_str()));
    found.staged = if repository { git.run(&["diff", "--cached", "--name-only"], None).filter(|outcome| outcome.code == 0).map(|outcome| String::from_utf8_lossy(&outcome.out).lines().filter(|line| !line.is_empty()).count()) } else { None };
    found.relation = relation_of(&git, found.fleet_tip.as_deref(), local_tip.as_deref());
    found.local_tip = local_tip;
    Ok(found)
}
