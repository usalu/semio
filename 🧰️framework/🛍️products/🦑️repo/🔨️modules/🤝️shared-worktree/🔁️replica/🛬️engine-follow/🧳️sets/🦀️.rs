//! 🧳️ The set gate of the follower: the members of a marked change set are applied together or not at all. Twin of `🧳️change-sets/🚦️gate/🟦️.ts`.
//! @see ../../🧳️change-sets/🚦️gate/🟦️.ts

use super::{Known, absolute, holds, learn, note_echo, wall, fault, holds_published_bytes, Budget, Entry, Follower, Operation};
use semio_framework_replica_boundary::hash::hash_file;
use semio_framework_replica_engine_sets::{commit_set, gate_record, Condition, File, Member, State};
use semio_framework_replica_journal::blob::blob_path;
use semio_framework_replica_tiers::{base_guard_verdict, open_set_held, BaseGuard, Relation, SetVerdict, SET_ABANDON_SECONDS, SET_HORIZON_SECONDS};
use std::{collections::{BTreeMap, BTreeSet, HashSet}, fs};

/// 🧳️ What the gate decided for one turn: the members it committed (path, hlc, sha256) and the paths that must wait out of the ordinary apply.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SetTurn { pub committed: Vec<(String, String, String)>, pub held: HashSet<String> }

fn delete_state(replica: &impl Follower, member: &Member) -> State {
    let target = absolute(&replica.settings().worktree, &member.path);
    let Ok(meta) = fs::symlink_metadata(&target) else { return State::Ready };
    if !meta.is_file() { return State::Conflict; }
    let Ok(local) = hash_file(&target).map(|hashed| hashed.sha256) else { return State::Conflict };
    let applied = replica.files().get(&member.path).is_some_and(|known| matches!(&known.entry.operation, Operation::Put { sha256, .. } if *sha256 == local));
    if applied || holds_published_bytes(&target, &replica.settings().store, replica.lineage(), &member.path) { State::Ready } else { State::Conflict }
}

fn state_of(replica: &mut impl Follower, member: &Member, left: &HashSet<String>) -> State {
    if left.contains(&member.hlc) { return State::Foreign; }
    let Some(entry) = replica.manifest().get(&member.path).cloned() else { return State::Missing };
    if entry.hlc > member.hlc { return State::Superseded; }
    if entry.hlc < member.hlc || matches!(entry.operation, Operation::Put { .. }) != member.sha256.is_some() || matches!(entry.operation, Operation::Link { .. }) { return State::Missing; }
    let Some(sha) = member.sha256.as_deref() else { return delete_state(replica, member) };
    if !blob_path(&replica.settings().store, sha).is_ok_and(|blob| blob.exists()) { let now = wall(replica.settings()); replica.want_blob(&member.path, sha); replica.miss(&member.path, &member.hlc, sha, now); return State::Missing; }
    let target = absolute(&replica.settings().worktree, &member.path);
    let meta = fs::symlink_metadata(&target).ok();
    if meta.as_ref().is_some_and(|meta| !meta.is_file()) { return State::Conflict; }
    let local = meta.and_then(|_| hash_file(&target).ok()).map(|hashed| hashed.sha256);
    let applied = replica.files().get(&member.path).and_then(|known| match &known.entry.operation { Operation::Put { sha256, .. } => Some(sha256.clone()), _ => None });
    let published = local.as_deref().is_some_and(|_| holds_published_bytes(&target, &replica.settings().store, replica.lineage(), &member.path)) && (applied.is_some() || local.as_deref().is_some_and(|local| replica.event_knows(local)));
    match base_guard_verdict(local.as_deref(), applied.as_deref(), member.base.as_deref(), Some(sha), Relation::Behind, published, false) {
        BaseGuard::Same | BaseGuard::Apply | BaseGuard::SetBack => State::Ready,
        _ => State::Conflict,
    }
}

/// 🧳️ Holds back the queued paths whose put belongs to a set its author has not completed (`origins/<origin>/open-set.json`): none of them lands before the completion mark, however long it takes; the finding names the author and the number and turns louder after the abandon time of a set.
fn hold_open_sets(replica: &mut impl Follower, queue: &std::collections::VecDeque<String>, now: u64) -> HashSet<String> {
    let mut queued: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for path in queue {
        let Some(entry) = replica.manifest().get(path) else { continue };
        if let Some(origin) = entry.hlc.splitn(3, '-').nth(2) { queued.entry(origin.to_owned()).or_default().push((path.clone(), entry.hlc.clone())); }
    }
    let mut held = HashSet::new();
    for (origin, rows) in queued {
        let file = replica.settings().store.join("v1").join("origins").join(&origin).join("open-set.json");
        let Some(record) = fs::read(file).ok().and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok()).filter(|value| value["complete"] == false) else { continue };
        let id = record["id"].as_str().unwrap_or_default();
        let released = fs::read_to_string(replica.settings().worktree.join(".cache").join("f").join("released-sets.jsonl")).unwrap_or_default().lines().filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok()).filter(|row| row["origin"] == origin.as_str() && row["id"] == id).filter_map(|row| row["count"].as_u64()).max().unwrap_or(0);
        let queued: Vec<(&str, &str)> = rows.iter().map(|row| (row.0.as_str(), row.1.as_str())).collect();
        let waiting = open_set_held(&record, released as usize, &queued);
        let Some((path, hlc)) = rows.iter().find(|row| waiting.contains(&row.0)).map(|row| (row.0.clone(), row.1.clone())) else { continue };
        let members = record["count"].as_u64().unwrap_or(0).saturating_sub(released);
        let started = record["id"].as_str().and_then(|id| semio_framework_replica_journal::hlc::parse_hlc(id).ok()).map_or(now, |at| at.ms);
        let kind = if now.saturating_sub(started) / 1000 >= SET_ABANDON_SECONDS { "set-stuck" } else { "set-incomplete" };
        fault(replica, kind, &path, &hlc, &members.to_string());
        held.extend(waiting);
    }
    if held.is_empty() && !queue.is_empty() { for kind in ["set-incomplete", "set-stuck"] { replica.faults_mut().resolve_kind(kind); } }
    held
}

/// 🚦️ Gates the queued paths of one follow turn: a set whose members are all ready is committed with one atomic swap, a set that waits, is vetoed or fails to commit keeps its members out of the ordinary apply, a conflicting member leaves the set (a `conflict-detected` event of reason `set`) and is applied like any other path. A set whose first event is older than the horizon is released without a look at the disk (its verdict never depends on the members). A bounded turn spends at most half of its slice on the gate and commits as many sets as fit into it (a set is judged with a disk hash per member, so judging them all each turn and committing one made the cost of a backlog of sets quadratic: 430 open sets kept the workers 100 to 450 seconds in one turn); the sets not reached keep their members out of the ordinary apply for this turn without touching the disk, and the next turn continues behind the last judged set (`Sets::cursor`), so no set starves behind a waiting one.
/// 🛟️ The first ready set of a turn always lands, whatever the slice and the latency of the store are (the half slice only limits how many further sets are judged): a judgement that is thrown away because the slice ran out would repeat every turn until the horizon released the set (g1-server set 1797784891757, 38 members, 2026-12-20: m11, m12 and m16 applied nothing for 15 minutes); a stop request still ends the judgement between two members, and blobs are read once and verified in memory.
/// @see ../../⚙️engine/🧪️tests/🧫️fixtures/⏱️set-stall.json
/// @see ../../⚙️engine/🧪️tests/🧫️fixtures/⏱️set-backlog.json
pub fn gate_sets(replica: &mut impl Follower, queue: &std::collections::VecDeque<String>, budget: &Budget) -> SetTurn {
    let mut turn = SetTurn::default();
    let bounded = budget.paths != usize::MAX;
    let spare = budget.slice.is_none_or(|slice| !slice.is_zero());
    let (started, share) = (std::time::Instant::now(), budget.slice.map(|slice| slice / 2));
    let spent = || bounded && (share.is_some_and(|share| started.elapsed() >= share) || (budget.stop)());
    let now = wall(replica.settings());
    let open = hold_open_sets(replica, queue, now);
    turn.held.extend(open.iter().cloned());
    let mut ids: BTreeSet<String> = BTreeSet::new();
    for path in queue {
        let Some(entry) = replica.manifest().get(path) else { continue };
        if let Some(id) = replica.sets().set_of(&entry.hlc) { ids.insert(id.to_owned()); }
    }
    let after = replica.sets().cursor().map(str::to_owned);
    let (behind, rest): (Vec<String>, Vec<String>) = ids.into_iter().partition(|id| after.as_deref().is_some_and(|cursor| id.as_str() > cursor));
    let order: Vec<String> = behind.into_iter().chain(rest).collect();
    let mut reached = order.len();
    for (index, id) in order.iter().enumerate() {
        if index > 0 && spent() { reached = index; break; }
        let id = id.clone();
        let hlc_ms = semio_framework_replica_journal::hlc::parse_hlc(&id).map_or(0, |at| at.ms);
        if now.saturating_sub(hlc_ms) / 1000 > SET_HORIZON_SECONDS { replica.sets_mut().drop_set(&id); continue; }
        let Some((_, members)) = replica.sets().find(&id) else { continue };
        if members.iter().any(|member| open.contains(&member.path)) { continue; }
        let mut left: HashSet<String> = HashSet::new();
        let mut states: Vec<(Member, State)> = Vec::new();
        let mut aborted = false;
        for member in &members {
            if bounded && (budget.stop)() { aborted = true; break; }
            let state = state_of(replica, member, &left);
            if state == State::Conflict {
                let worktree = replica.settings().worktree.clone();
                let target = absolute(&worktree, &member.path);
                let local = hash_file(&target).map(|hashed| hashed.sha256).ok();
                let _ = holds::append_conflict_event(&worktree, "conflict-detected", &member.path, &member.hlc, member.sha256.as_deref().unwrap_or(""), member.base.as_deref(), local.as_deref(), "set", false, None, None, now);
                left.insert(member.hlc.clone());
                states.push((member.clone(), State::Foreign));
            } else { states.push((member.clone(), state)); }
        }
        if aborted { replica.sets_mut().mark(&id, Some(Condition::Held)); for member in &members { turn.held.insert(member.path.clone()); } continue; }
        let record = gate_record(&replica.settings().worktree, &id, false);
        let lookup = |wanted: &Member| states.iter().find(|(member, _)| member.hlc == wanted.hlc).map_or(State::Missing, |(_, state)| *state);
        let verdict = replica.sets().verdict(&id, lookup, record == "veto", now, hlc_ms);
        let Some(verdict) = verdict else { continue };
        match verdict {
            SetVerdict::Release | SetVerdict::Abandon => { replica.sets_mut().drop_set(&id); continue; }
            SetVerdict::Wait | SetVerdict::Escalate => { replica.sets_mut().mark(&id, Some(Condition::Waiting)); for (member, state) in &states { if *state != State::Foreign { turn.held.insert(member.path.clone()); } } continue; }
            SetVerdict::Apply if !(budget.stop)() && spare && (turn.committed.is_empty() || !spent()) => {}
            _ => { replica.sets_mut().mark(&id, Some(Condition::Held)); for (member, state) in &states { if *state != State::Foreign { turn.held.insert(member.path.clone()); } } continue; }
        }
        replica.sets_mut().mark(&id, Some(Condition::Staging));
        let ready: Vec<&Member> = states.iter().filter(|(_, state)| *state == State::Ready).map(|(member, _)| member).collect();
        let mut files: Vec<File> = Vec::new();
        let mut broken = false;
        for member in &ready {
            let Some(sha) = member.sha256.as_deref() else { files.push(File { path: member.path.clone(), bytes: None, executable: false }); continue };
            let Ok(blob) = blob_path(&replica.settings().store, sha) else { broken = true; break };
            let bytes = fs::read(&blob).ok().filter(|bytes| semio_framework_hash::sha256_hex(bytes) == sha);
            let Some(bytes) = bytes else { fault(replica, "blob-corrupt", &member.path, &member.hlc, sha); replica.want_blob(&member.path, sha); broken = true; break };
            let executable = matches!(replica.manifest().get(&member.path), Some(Entry { operation: Operation::Put { executable: true, .. }, .. }));
            files.push(File { path: member.path.clone(), bytes: Some(bytes), executable: executable && !replica.settings().modeless });
        }
        if broken { replica.sets_mut().mark(&id, Some(Condition::Held)); for member in &ready { turn.held.insert(member.path.clone()); } continue; }
        let total: u64 = files.iter().map(|file| file.bytes.as_ref().map_or(0, |bytes| bytes.len() as u64)).sum();
        if !(budget.room)(total) { replica.sets_mut().mark(&id, Some(Condition::Held)); for member in &ready { turn.held.insert(member.path.clone()); } continue; }
        let worktree = replica.settings().worktree.clone();
        if !commit_set(&worktree, &id, &files, budget.stop, &|_, _| {}).unwrap_or(false) { replica.sets_mut().mark(&id, Some(Condition::Held)); for member in &ready { turn.held.insert(member.path.clone()); } continue; }
        for member in ready {
            let target = absolute(&worktree, &member.path);
            let known = replica.files().get(&member.path).cloned();
            if member.sha256.is_none() {
                if let Some(entry) = replica.manifest().get(&member.path).cloned() { replica.files_mut().insert(member.path.clone(), Known { entry, mtime_ms: 0.0, seen_ms: None, unverified: true }); }
                super::prune(&worktree, &member.path);
                turn.committed.push((member.path.clone(), member.hlc.clone(), String::new()));
                continue;
            }
            let Ok(meta) = fs::symlink_metadata(&target) else { continue };
            let sha = member.sha256.clone().unwrap_or_default();
            { let seen = Some(wall(replica.settings()) as f64); learn(replica, &member.path, semio_framework_replica_engine_base::mtime_of(&meta), seen, false); }
            note_echo(replica, &member.path, known.as_ref(), &sha, false);
            if let Some(parent) = target.parent() { replica.durability_mut().note(parent); }
            turn.committed.push((member.path.clone(), member.hlc.clone(), sha));
        }
        replica.sets_mut().drop_set(&id);
    }
    for id in &order[reached..] {
        let Some((_, members)) = replica.sets().find(id) else { continue };
        for member in members { turn.held.insert(member.path); }
    }
    let judged = if reached < order.len() { Some(order[reached - 1].clone()) } else { None };
    replica.sets_mut().set_cursor(judged);
    turn
}
