//! 🪜️ The resumable steps of `join --adopt`: plan, save the stage, fetch the objects, decide and apply the files, publish the local work, restore the stage and write the report; `.cache/f/adopt.json` names the last finished step and a rerun continues after it. Twin of `adoptV1` of `../../../../../../🤝️shared-worktree/🔁️replica/🧲️adopt/🟦️.ts`.
//! @see ../../../../../../🤝️shared-worktree/🔁️replica/🧲️adopt/🧬️schema/🔣️.json

use super::{fleet_tip, inside_nested, relation, survey, Git, Survey, CATEGORIES};
use semio_framework_replica_boundary::{ignore::Ignore, normalize::nfc, policy::{refuse_path, Refusal}, scan::scan_shared};
use semio_framework_replica_engine::{absolute, Known, Replica};
use semio_framework_replica_git::{index_realm, plumbing, runner::{Process, Run}};
use semio_framework_replica_journal::{blob::blob_path, event::Operation};
use serde_json::{json, Value};
use std::{collections::BTreeSet, fs, path::{Path, PathBuf}};

const STEPS: [&str; 8] = ["planned", "saved", "objects", "files", "applied", "published", "staged", "reported"];

/// 🎛️ The inputs of an adoption: `force` adopts a repository without common history, `sample` is the number of example paths per category and `fault` returns true to stop after a finished step (tests use it to simulate a crash).
pub struct Options<'a> { pub force: bool, pub sample: usize, pub fault: &'a dyn Fn(&str) -> bool }

/// ⛔️ Why an adoption did not start: the worktree already has local state, or the repositories share no commit.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused { Joined, History }

/// 🏁️ What a finished adoption did: the plan counts, the report and what stayed queued.
pub struct Done { pub report: Value, pub queued: usize, pub same: u64 }

fn local_directory(worktree: &Path) -> PathBuf { worktree.join(".cache").join("f") }

/// 🕰️ The stamp of a wall time: ISO 8601 with `-` for the separators of the clock, so it is a file name.
pub fn stamp_of(ms: u64) -> String {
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
    format!("{year:04}-{month:02}-{day:02}T{:02}-{:02}-{:02}-{:03}Z", rest / 3_600_000, rest / 60_000 % 60, rest / 1000 % 60, rest % 1000)
}

fn write_json(file: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = file.parent() { fs::create_dir_all(parent).map_err(|error| error.to_string())?; }
    let temporary = file.with_extension("tmp");
    fs::write(&temporary, value.to_string()).and_then(|()| fs::rename(&temporary, file)).map_err(|error| error.to_string())
}

fn read_json(file: &Path) -> Option<Value> { serde_json::from_str(&fs::read_to_string(file).ok()?).ok() }

fn copy_aside(from: &Path, to: &Path) -> Result<(), String> {
    if let Some(parent) = to.parent() { fs::create_dir_all(parent).map_err(|error| error.to_string())?; }
    let meta = fs::symlink_metadata(from).map_err(|error| error.to_string())?;
    if meta.file_type().is_symlink() { fs::write(to, fs::read_link(from).map_err(|error| error.to_string())?.to_string_lossy().as_bytes()).map_err(|error| error.to_string()) } else { fs::copy(from, to).map(|_| ()).map_err(|error| error.to_string()) }
}

fn lost_path(stamp: &str, category: &str, path: &str) -> String { format!("lost/adopt-{stamp}/{category}/{path}") }

fn normalise_names(replica: &Replica, cancelled: &dyn Fn() -> bool) -> Vec<String> {
    let mut renamed = Vec::new();
    for _ in 0..8 {
        let rules = replica.rules();
        let Ok(scan) = scan_shared(&replica.settings.worktree, &rules, cancelled, None, None) else { break };
        let mut moved = false;
        for (path, why) in scan.refused.iter().filter(|(_, why)| *why == Refusal::NotNfc) {
            let _ = why;
            let clean = nfc(path);
            let (from, to) = (absolute(&replica.settings.worktree, path), absolute(&replica.settings.worktree, &clean));
            if refuse_path(&clean).is_some() || fs::symlink_metadata(&to).is_ok() { continue; }
            if let Some(parent) = to.parent() { let _ = fs::create_dir_all(parent); }
            if fs::rename(&from, &to).is_ok() { renamed.push(clean); moved = true; }
        }
        if !moved { break; }
    }
    renamed.sort();
    renamed
}

pub(crate) fn merged_ignore(replica: &Replica) -> Ignore {
    let fleet = match replica.manifest.get(".gitignore").map(|entry| &entry.operation) { Some(Operation::Put { sha256, .. }) => blob_path(&replica.settings.store, sha256).ok().and_then(|file| fs::read_to_string(file).ok()).unwrap_or_default(), _ => String::new() };
    let local = fs::read_to_string(replica.settings.worktree.join(".gitignore")).unwrap_or_default();
    Ignore::compile(&format!("{fleet}\n{local}"), false)
}

fn lift_refs(replica: &Replica, stamp: &str, cancelled: &dyn Fn() -> bool) {
    let git = Git { worktree: &replica.settings.worktree, cancelled };
    let Some(listing) = git.run(&["for-each-ref", "--format=%(refname) %(objectname)"], None).filter(|outcome| outcome.code == 0) else { return };
    let text = |path: &str| match replica.manifest.get(path).map(|entry| &entry.operation) { Some(Operation::Put { sha256, .. }) => blob_path(&replica.settings.store, sha256).ok().and_then(|file| fs::read_to_string(file).ok()).unwrap_or_default(), _ => String::new() };
    let oid = |value: &str| matches!(value.len(), 40 | 64) && value.bytes().all(|byte| byte.is_ascii_hexdigit());
    let (mut fleet, mut gone) = (std::collections::BTreeMap::<String, String>::new(), BTreeSet::<String>::new());
    for (path, entry) in &replica.manifest {
        if !path.starts_with(".git/refs/") { continue; }
        if matches!(entry.operation, Operation::Delete) { gone.insert(path[5..].to_owned()); continue; }
        let value = text(path).trim().to_owned();
        if oid(&value) { fleet.insert(path[5..].to_owned(), value); }
    }
    for line in text(".git/packed-refs").lines() {
        let mut words = line.split(' ');
        if let (Some(value), Some(name)) = (words.next(), words.next()) { if oid(value) && name.starts_with("refs/") && !fleet.contains_key(name) { fleet.insert(name.to_owned(), value.to_owned()); } }
    }
    let lift = |name: &str, value: &str| {
        let file = absolute(&replica.settings.worktree.join(".git"), name);
        if fs::symlink_metadata(&file).is_ok() { return; }
        if let Some(parent) = file.parent() { let _ = fs::create_dir_all(parent); }
        let _ = fs::write(file, format!("{value}\n"));
    };
    for row in String::from_utf8_lossy(&listing.out).lines() {
        let Some((name, value)) = row.split_once(' ') else { continue };
        if !name.starts_with("refs/") || name.starts_with("refs/remotes/") || name.starts_with("refs/adopt/") || name == "refs/stash" { continue; }
        match fleet.get(name) {
            Some(mine) if mine == value => {}
            None => { if !gone.contains(name) { lift(name, value); } }
            Some(_) if name.starts_with("refs/heads/") => lift(name, value),
            Some(_) => lift(&format!("refs/adopt/{stamp}/{}", name[5..].replace('/', "-")), value),
        }
    }
    if let Some(stashes) = git.text(&["stash", "list", "--format=%H"], None).filter(|text| !text.is_empty()) {
        for (index, hash) in stashes.lines().take(1000).enumerate() { if oid(hash) { lift(&format!("refs/adopt/{stamp}/stash-{index}"), hash); } }
    }
}

fn fleet_wins(path: &str) -> bool { path == ".git/HEAD" || path == ".git/packed-refs" || (path.starts_with(".git/refs/") && !path.starts_with(".git/refs/heads/") && !path.starts_with(".git/refs/adopt/")) }

fn decide(replica: &mut Replica, stamp: &str, decided: &Value) -> Result<(), String> {
    let (worktree, directory) = (replica.settings.worktree.clone(), local_directory(&replica.settings.worktree));
    for item in decided["moves"].as_array().into_iter().flatten() {
        let (path, category) = (item["path"].as_str().unwrap_or_default(), item["category"].as_str().unwrap_or_default());
        let target = absolute(&worktree, path);
        if fs::symlink_metadata(&target).map_or(true, |meta| meta.is_dir()) { continue; }
        copy_aside(&target, &absolute(&directory, &lost_path(stamp, category, path)))?;
        fs::remove_file(&target).map_err(|error| error.to_string())?;
    }
    let held: Vec<(String, String)> = replica.manifest.iter().filter_map(|(path, entry)| match &entry.operation { Operation::Put { sha256, .. } if fleet_wins(path) => Some((path.clone(), sha256.clone())), _ => None }).collect();
    for (path, sha256) in held {
        let target = absolute(&worktree, &path);
        if !fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_file()) || semio_framework_replica_boundary::hash::hash_file(&target).is_ok_and(|hashed| hashed.sha256 == sha256) { continue; }
        copy_aside(&target, &absolute(&directory, &format!("lost/adopt-{stamp}/git/{path}")))?;
        fs::remove_file(&target).map_err(|error| error.to_string())?;
    }
    for path in decided["publish"].as_array().into_iter().chain(decided["edit"].as_array()).flatten().filter_map(Value::as_str) {
        if let Some(entry) = replica.manifest.get(path).cloned() { replica.files.insert(path.to_owned(), Known { entry, mtime_ms: 0.0, seen_ms: None }); replica.queue.remove(path); }
    }
    Ok(())
}

fn drain(replica: &mut Replica, cancelled: &dyn Fn() -> bool) -> Result<(), String> {
    let mut stalled = 0;
    for _ in 0..80 {
        if replica.queue.is_empty() || stalled >= 8 || cancelled() { break; }
        let before = replica.queue.len();
        replica.follow_once().map_err(|error| format!("{error:?}"))?;
        replica.save_state(&|| false).map_err(|error| format!("{error:?}"))?;
        stalled = if replica.queue.len() < before { 0 } else { stalled + 1 };
        if !replica.queue.is_empty() && stalled > 0 { std::thread::sleep(std::time::Duration::from_millis(150)); }
    }
    Ok(())
}

fn git_paths(replica: &Replica) -> Vec<String> {
    let mut found = vec![".git/HEAD".to_owned(), ".git/packed-refs".to_owned()];
    fn walk(root: &Path, directory: &str, every: bool, known: &std::collections::BTreeMap<String, Known>, found: &mut Vec<String>) {
        for item in fs::read_dir(absolute(root, directory)).into_iter().flatten().flatten() {
            let path = format!("{directory}/{}", item.file_name().to_string_lossy());
            if item.file_type().is_ok_and(|kind| kind.is_dir()) { walk(root, &path, every, known, found); } else if every || !known.contains_key(&path) { found.push(path); }
        }
    }
    walk(&replica.settings.worktree, ".git/refs", true, &replica.files, &mut found);
    walk(&replica.settings.worktree, ".git/objects", false, &replica.files, &mut found);
    found
}

fn restage(replica: &Replica, marker: &Value, post: Option<String>, cancelled: &dyn Fn() -> bool) -> Option<String> {
    let git = Git { worktree: &replica.settings.worktree, cancelled };
    let (tip, commit) = (marker["fleetTip"].as_str(), git.text(&["rev-parse", "--verify", "-q", "HEAD^{commit}"], None));
    let (Some(tip), Some(commit), Some(post)) = (tip, commit, post.as_deref()) else { return post };
    if commit == tip { return Some(post.to_owned()); }
    let (Some(tip_tree), Some(head_tree)) = (git.text(&["rev-parse", &format!("{tip}^{{tree}}")], None), git.text(&["rev-parse", "HEAD^{tree}"], None)) else { return Some(post.to_owned()) };
    let Some(delta) = plumbing::diff_tree(&Process, &replica.settings.worktree, Some(&tip_tree), post, cancelled) else { return Some(post.to_owned()) };
    if !plumbing::read_tree(&Process, &replica.settings.worktree, &head_tree, &Run::default(), cancelled) || !plumbing::update_index(&Process, &replica.settings.worktree, &delta, &Run { hash: Some(head_tree.len()), ..Run::default() }, cancelled) { return Some(post.to_owned()); }
    plumbing::write_tree(&Process, &replica.settings.worktree, &Run::default(), cancelled).or(Some(post.to_owned()))
}

fn names(value: &Value) -> Vec<String> { value.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect() }

fn report(marker: &Value, origin: &str, decided: &Value, renamed: &[String], changed: &[String], pending: &[String]) -> Value {
    let stamp = marker["stamp"].as_str().unwrap_or_default();
    let (mut stale, mut conflicts) = (Vec::new(), Vec::new());
    for item in decided["moves"].as_array().into_iter().flatten() {
        let (path, category) = (item["path"].as_str().unwrap_or_default(), item["category"].as_str().unwrap_or_default());
        let lost = lost_path(stamp, category, path);
        if category == "stale" { stale.push(json!({"path": path, "lost": lost, "reason": item["reason"]})); } else { conflicts.push(json!({"path": path, "lost": lost, "reason": item["reason"], "local": item["sha256"], "fleet": item["fleet"]})); }
    }
    let by_path = |left: &Value, right: &Value| left["path"].as_str().cmp(&right["path"].as_str());
    stale.sort_by(by_path);
    conflicts.sort_by(by_path);
    let (mut published, mut edited) = (names(&decided["publish"]), names(&decided["edit"]));
    published.sort();
    edited.sort();
    json!({"version": 1, "stamp": stamp, "originId": origin, "renamed": renamed, "counts": marker["counts"], "published": published, "edited": edited, "stale": stale, "conflicts": conflicts, "linearised": [], "stage": {"lost": marker["stageLost"], "changed": changed.len(), "paths": changed.iter().take(1000).collect::<Vec<_>>()}, "pending": pending, "nested": marker["nested"], "issues": []})
}

fn list(title: &str, items: &[String]) -> String {
    if items.is_empty() { return String::new(); }
    let shown: String = items.iter().take(500).map(|item| format!("- {item}\n")).collect();
    let more = if items.len() > 500 { format!("- ... {} more in the JSON report\n", items.len() - 500) } else { String::new() };
    format!("\n## {title} ({})\n\n{shown}{more}\n", items.len())
}

fn markdown(value: &Value) -> String {
    let text = |item: &Value, key: &str| item[key].as_str().unwrap_or_default().to_owned();
    let short = |item: &Value, key: &str| item[key].as_str().map_or_else(|| "deleted".to_owned(), |full| full.chars().take(12).collect());
    let counts: String = CATEGORIES.iter().map(|category| format!("- {category}: {}\n", value["counts"][category])).collect();
    let conflicts: Vec<String> = value["conflicts"].as_array().into_iter().flatten().map(|item| format!("{} ({}) local {}, fleet {} -> {}", text(item, "path"), text(item, "reason"), short(item, "local"), short(item, "fleet"), text(item, "lost"))).collect();
    let stale: Vec<String> = value["stale"].as_array().into_iter().flatten().map(|item| format!("{} ({}) -> {}", text(item, "path"), text(item, "reason"), text(item, "lost"))).collect();
    let paths: String = names(&value["stage"]["paths"]).iter().take(500).map(|path| format!("- {path}\n")).collect();
    format!("# Adoption report {} of {}\n\n{counts}{}{}{}{}{}\n## Stage\n\nPrevious local index: {}\nStaged paths whose state changed: {}\n{paths}{}{}", text(value, "stamp"), text(value, "originId"),
        list("Names that were not NFC (macOS tar extracts them like that), renamed to NFC before anything was compared", &names(&value["renamed"])),
        list("Conflicts: changed here and in the fleet, the fleet's version stays, the local version is kept in lost/", &conflicts),
        list("Stale: older versions of fleet files or files the fleet deleted, the fleet wins, local bytes in lost/", &stale),
        list("Edited here on top of the fleet's version, published as edits", &names(&value["edited"])),
        list("Only here, published as new work", &names(&value["published"])),
        value["stage"]["lost"].as_str().unwrap_or("none"), value["stage"]["changed"],
        list("Pending (still queued)", &names(&value["pending"])), list("Nested repositories left alone", &names(&value["nested"])))
}

/// 🗺️ The plan of a survey as the JSON the commands show.
pub fn plan_of(found: &Survey, dry_run: bool) -> Value {
    json!({"version": 1, "dryRun": dry_run, "renamed": found.renamed, "counts": found.counts, "samples": found.samples, "decisions": found.decisions, "nested": found.nested, "git": {"fleetTip": found.fleet_tip, "localTip": found.local_tip, "relation": found.relation, "stagedPaths": found.staged}, "evidence": {"events": found.events, "commits": found.commits}})
}

fn counts_of(found: &Survey) -> Value { json!(found.counts) }

/// 🧳️ Adopts the existing repository at the worktree of an open replica into the fleet, loss-free, content-based and resumable.
pub fn adopt(replica: &mut Replica, options: &Options<'_>, cancelled: &dyn Fn() -> bool) -> Result<Result<Done, Refused>, String> {
    let (worktree, store) = (replica.settings.worktree.clone(), replica.settings.store.clone());
    let directory = local_directory(&worktree);
    let (marker_file, decided_file, stage_file) = (directory.join("adopt.json"), directory.join("adopt.json.decided"), directory.join("adopt.json.stage"));
    let now = (replica.settings.now)();
    let mut marker = read_json(&marker_file).unwrap_or_else(|| json!({"version": 1, "step": "begin", "stamp": stamp_of(now), "startedMs": now, "force": options.force, "fleetTip": null, "preTree": null, "stageLost": null, "counts": {}, "nested": []}));
    if !marker_file.exists() { write_json(&marker_file, &marker)?; }
    let reached = |marker: &Value, step: &str| marker["step"].as_str().and_then(|done| STEPS.iter().position(|known| *known == done)).is_some_and(|done| STEPS.iter().position(|known| *known == step).is_some_and(|wanted| wanted <= done));
    let finish = |replica: &mut Replica, marker: &mut Value, step: &str| -> Result<bool, String> { marker["step"] = json!(step); write_json(&marker_file, marker)?; replica.save_state(&|| false).map_err(|error| format!("{error:?}"))?; Ok((options.fault)(step)) };
    let stamp = marker["stamp"].as_str().unwrap_or_default().to_owned();
    let mut renamed = Vec::new();
    let mut found: Option<Survey> = None;
    if !reached(&marker, "files") {
        replica.ignore = merged_ignore(replica);
        renamed = normalise_names(replica, cancelled);
        let surveyed = survey(replica, options.sample, cancelled)?;
        if !reached(&marker, "planned") {
            marker["fleetTip"] = json!(surveyed.fleet_tip);
            marker["counts"] = counts_of(&surveyed);
            marker["nested"] = json!(surveyed.nested);
            marker["renamed"] = json!(renamed.iter().chain(surveyed.renamed.iter()).cloned().collect::<BTreeSet<_>>());
            if !decided_file.exists() { write_json(&decided_file, &json!({"publish": surveyed.publish, "edit": surveyed.edit, "moves": surveyed.moves}))?; }
            if finish(replica, &mut marker, "planned")? { return Err("fault planned".to_owned()); }
        }
        found = Some(surveyed);
    }
    if !reached(&marker, "saved") {
        let index = worktree.join(".git").join("index");
        let (mut pre, mut kept) = (None, None);
        if fs::symlink_metadata(&index).is_ok() {
            copy_aside(&index, &directory.join("lost").join(format!("adopt-{stamp}")).join("index"))?;
            kept = Some(format!("lost/adopt-{stamp}/index"));
            pre = plumbing::write_tree(&Process, &worktree, &Run::default(), cancelled);
        }
        lift_refs(replica, &stamp, cancelled);
        marker["preTree"] = json!(pre);
        marker["stageLost"] = json!(kept);
        if finish(replica, &mut marker, "saved")? { return Err("fault saved".to_owned()); }
    }
    if !reached(&marker, "objects") {
        if let Some(found) = &found {
            for (path, mtime) in &found.same {
                if let Some(entry) = replica.manifest.get(path).filter(|entry| !matches!(entry.operation, Operation::Delete)).cloned() { replica.files.insert(path.clone(), Known { entry, mtime_ms: *mtime, seen_ms: Some(now as f64) }); replica.queue.remove(path); }
            }
        }
        if worktree.join(".git").join("HEAD").exists() && replica.manifest.contains_key(".git/HEAD") {
            replica.queue = replica.manifest.iter().filter(|(path, entry)| path.starts_with(".git/objects/") && !matches!(entry.operation, Operation::Delete) && !replica.files.contains_key(*path)).map(|(path, _)| path.clone()).collect();
            drain(replica, cancelled)?;
            if relation(replica, cancelled) == "unrelated" && !marker["force"].as_bool().unwrap_or(false) && !options.force { return Ok(Err(Refused::History)); }
        }
        if finish(replica, &mut marker, "objects")? { return Err("fault objects".to_owned()); }
    }
    let decided = read_json(&decided_file).unwrap_or_else(|| json!({"publish": [], "edit": [], "moves": []}));
    if !reached(&marker, "files") {
        decide(replica, &stamp, &decided)?;
        let roots: BTreeSet<String> = found.as_ref().map(|found| found.nested_roots.clone()).unwrap_or_default();
        let present: BTreeSet<String> = found.as_ref().map(|found| found.present.clone()).unwrap_or_default();
        let wanted: Vec<(String, bool)> = replica.manifest.iter().map(|(path, entry)| (path.clone(), matches!(entry.operation, Operation::Delete))).collect();
        for (path, deleted) in wanted {
            if replica.files.contains_key(&path) || replica.queue.contains(&path) { continue; }
            if !index_realm(&path) && inside_nested(&roots, &path) { continue; }
            if deleted && !present.contains(&path) { let entry = replica.manifest[&path].clone(); replica.files.insert(path, Known { entry, mtime_ms: 0.0, seen_ms: None }); } else { replica.queue.insert(path); }
        }
        if finish(replica, &mut marker, "files")? { return Err("fault files".to_owned()); }
    }
    if !reached(&marker, "applied") {
        drain(replica, cancelled)?;
        if finish(replica, &mut marker, "applied")? { return Err("fault applied".to_owned()); }
    }
    if !reached(&marker, "published") {
        let mut targets: BTreeSet<String> = names(&decided["publish"]).into_iter().chain(names(&decided["edit"])).collect();
        targets.extend(git_paths(replica));
        let targets: Vec<String> = targets.into_iter().collect();
        for chunk in targets.chunks(5000) { replica.publish_paths(chunk).map_err(|error| format!("{error:?}"))?; }
        if finish(replica, &mut marker, "published")? { return Err("fault published".to_owned()); }
    }
    let mut changed: Vec<String> = Vec::new();
    if !reached(&marker, "staged") {
        let post = restage(replica, &marker, plumbing::write_tree(&Process, &worktree, &Run::default(), cancelled), cancelled);
        if let (Some(pre), Some(post)) = (marker["preTree"].as_str(), post.as_deref()) {
            if pre != post { changed = plumbing::diff_tree(&Process, &worktree, Some(pre), post, cancelled).unwrap_or_default().into_iter().map(|change| change.path).collect(); }
        }
        write_json(&stage_file, &json!(changed))?;
        if finish(replica, &mut marker, "staged")? { return Err("fault staged".to_owned()); }
    } else { changed = names(&read_json(&stage_file).unwrap_or_else(|| json!([]))); }
    let pending: Vec<String> = replica.queue.iter().filter(|path| !index_realm(path)).cloned().collect();
    if renamed.is_empty() { renamed = names(&marker["renamed"]); }
    let done = report(&marker, &replica.settings.origin, &decided, &renamed, &changed, &pending);
    let base = directory.join("lost").join(format!("adopt-{stamp}"));
    write_json(&directory.join("lost").join(format!("adopt-{stamp}.json")), &done)?;
    fs::write(directory.join("lost").join(format!("adopt-{stamp}.md")), markdown(&done)).map_err(|error| error.to_string())?;
    fs::create_dir_all(&base).map_err(|error| error.to_string())?;
    if finish(replica, &mut marker, "reported")? { return Err("fault reported".to_owned()); }
    let _ = (store, fleet_tip(replica));
    Ok(Ok(Done { same: done["counts"]["same"].as_u64().unwrap_or(0), queued: replica.queue.len(), report: done }))
}
