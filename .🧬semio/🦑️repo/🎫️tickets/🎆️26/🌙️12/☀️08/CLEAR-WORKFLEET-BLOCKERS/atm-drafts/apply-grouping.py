import sys,os
root=sys.argv[1]
E=os.path.join(root,'🔁️replica/⚙️engine/🦀️.rs');T=os.path.join(root,'🔁️replica/⚙️engine/🧪️tests/🦀️.rs');DM=os.path.join(root,'🔁️replica/🏃️daemon/🦀️.rs')
def sub(s,a,b):
    assert s.count(a)==1,a[:80]
    return s.replace(a,b,1)
s=open(E).read()
s=sub(s,'use semio_framework_replica_journal::{append::append_events,','use semio_framework_replica_journal::{append::{append_events, append_events_marked},')
s=sub(s,'    pub sets: semio_framework_replica_engine_sets::Sets,','    pub sets: semio_framework_replica_engine_sets::Sets,\n    pub group_sets: bool,\n    pub sets_read: std::cell::Cell<Option<(u64, bool)>>,')
s=sub(s,'sets: Default::default()','sets: Default::default(), group_sets: false, sets_read: std::cell::Cell::new(None)')
s=sub(s,'            self.settings.mutate("append", || Ok(append_events(&self.settings.store, &self.settings.origin, &all, &mut |_| {}, &never).map(|_| ())?))?;','            let marks = if self.group_sets && self.fleet_reads_sets() { mark_sets(&all) } else { Vec::new() };\n            self.settings.mutate("append", || Ok(append_events_marked(&self.settings.store, &self.settings.origin, &all, &marks, &mut |_| {}, &never).map(|_| ())?))?;')
h='    /// 🗑️ Adds the delete of every file of a retired pack'
s=sub(s,h,'''    /// 🧳️ Whether publishers may mark events with a change set now: every live other origin advertises protocol 4 (twin of `fleetReadsSetsV1`). The answer is kept for 30 seconds; a grouping replica advertises protocol 4 itself.
    fn fleet_reads_sets(&self) -> bool {
        let now = wall(&self.settings);
        if let Some((at, answer)) = self.sets_read.get() { if now.saturating_sub(at) < 30_000 { return answer; } }
        let origins = store_paths(&self.settings.store).origins;
        let own = origins.join(&self.settings.origin);
        let _ = fs::create_dir_all(&own);
        let body = "{\\"version\\":1,\\"protocol\\":4}";
        if fs::read_to_string(own.join("protocol.json")).ok().as_deref() != Some(body) {
            let temp = own.join(format!("protocol.json.{}.tmp", std::process::id()));
            if fs::write(&temp, body).is_ok() { let _ = fs::rename(&temp, own.join("protocol.json")); }
        }
        let live = 7 * 24 * 3600 * 1000;
        let answer = fs::read_dir(&origins).into_iter().flatten().flatten().filter(|entry| entry.file_name().to_string_lossy() != self.settings.origin.as_str() && !entry.file_name().to_string_lossy().starts_with('.')).all(|entry| {
            let seen = fs::metadata(entry.path().join("attest.json")).and_then(|meta| meta.modified()).ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map(|time| time.as_millis() as u64);
            if seen.is_none_or(|seen| now.saturating_sub(seen) > live) { return true; }
            fs::read_to_string(entry.path().join("protocol.json")).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["protocol"].as_u64()).unwrap_or(1) >= 4
        });
        self.sets_read.set(Some((now, answer)));
        answer
    }

'''+h)
s=s.rstrip('\n')+'''

/// 🧳️ The change-set marks of the events of one quiet window (schema `SetPlanCase`, twin of `markSetsV1`): puts and deletes are planned together, the id of a set is the hlc of its first member in path order, `None` for an event outside every set.
fn mark_sets(events: &[Event]) -> Vec<Option<(String, u64)>> {
    use semio_framework_replica_tiers::{set_plan, SET_MAX_BYTES, SET_MAX_MEMBERS, SET_MIN_MEMBERS};
    let members: Vec<(String, u64)> = events.iter().filter_map(|event| match &event.operation { Operation::Put { bytes, .. } => Some((event.path.clone(), *bytes)), Operation::Delete => Some((event.path.clone(), 0)), Operation::Link { .. } => None }).collect();
    let (sets, _) = set_plan(&members, SET_MIN_MEMBERS, SET_MAX_MEMBERS, SET_MAX_BYTES);
    let by: std::collections::HashMap<&str, &str> = events.iter().map(|event| (event.path.as_str(), event.hlc.as_str())).collect();
    let mut mark: std::collections::HashMap<&str, (String, u64)> = std::collections::HashMap::new();
    for set in &sets { let id = by[set[0].as_str()].to_owned(); for path in set { mark.insert(path.as_str(), (id.clone(), set.len() as u64)); } }
    events.iter().map(|event| mark.get(event.path.as_str()).cloned()).collect()
}
'''
open(E,'w').write(s)
d=open(DM).read()
d=sub(d,'    if options.sealed_only && !semio_framework_replica_native::sealed(','    replica.group_sets = true;\n    if options.sealed_only && !semio_framework_replica_native::sealed(')
open(DM,'w').write(d)
t=open(T).read()
t=t.rstrip('\n')+'''

fn published_lines(store: &Path, origin: &str) -> Vec<Value> {
    let segment = semio_framework_replica_journal::store::store_paths(store).origins.join(origin).join("segments").join(semio_framework_replica_journal::store::segment_name(0));
    fs::read_to_string(segment).unwrap_or_default().lines().map(|line| serde_json::from_str(line).unwrap()).collect()
}

#[test]
fn a_grouping_publisher_marks_one_window_with_puts_and_deletes_as_one_set_and_a_bulk_window_stays_unmarked() {
    let (store, time) = faulty_world();
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    a.group_sets = true;
    put(&a.settings.worktree, "old.txt", "old", 1_700_000_000);
    a.publish_all().unwrap();
    fs::remove_file(a.settings.worktree.join("old.txt")).unwrap();
    put(&a.settings.worktree, "new.txt", "old", 1_700_000_100);
    a.publish_all().unwrap();
    let rows = published_lines(&store, "a");
    let marked: Vec<&Value> = rows.iter().filter(|row| row.get("set").is_some()).collect();
    assert_eq!(marked.iter().map(|row| row["operation"].as_str().unwrap()).collect::<Vec<_>>(), ["put", "delete"]);
    assert_eq!(marked[0]["set"], marked[1]["set"]);
    assert_eq!(marked[0]["set"]["size"], 2);
    let mut bulk = Replica::open(timed("c", &store, &time)).unwrap();
    bulk.group_sets = true;
    for index in 0..300 { put(&bulk.settings.worktree, &format!("bulk/f{index}.txt"), &format!("{index}"), 1_700_000_000); }
    bulk.publish_all().unwrap();
    assert!(published_lines(&store, "c").iter().all(|row| row.get("set").is_none()), "a window of more than 256 files is never marked");
}

#[test]
fn a_missing_blob_holds_the_whole_set_of_a_grouping_publisher_and_the_set_lands_when_the_blob_returns() {
    let (store, time) = faulty_world();
    let mut b = Replica::open(timed("b", &store, &time)).unwrap();
    b.group_sets = true;
    put(&b.settings.worktree, "x.txt", "lost content", 1_700_000_000);
    put(&b.settings.worktree, "y.txt", "kept content", 1_700_000_000);
    b.publish_all().unwrap();
    assert_eq!(published_lines(&store, "b").iter().filter(|row| row.get("set").is_some()).count(), 2);
    let mut a = Replica::open(timed("a", &store, &time)).unwrap();
    a.refresh().unwrap();
    let Some(semio_framework_replica_journal::event::Operation::Put { sha256, .. }) = a.manifest.get("x.txt").map(|entry| entry.operation.clone()) else { panic!("x.txt entry") };
    let blob = semio_framework_replica_journal::blob::blob_path(&store, &sha256).unwrap();
    let bytes = fs::read(&blob).unwrap();
    fs::remove_file(&blob).unwrap();
    a.follow_once().unwrap();
    assert!(a.shared_tree().is_empty(), "the whole set waits for its missing blob");
    fs::write(&blob, bytes).unwrap();
    a.follow_once().unwrap();
    assert_eq!(a.shared_tree().keys().cloned().collect::<Vec<_>>(), ["x.txt", "y.txt"]);
}
'''
open(T,'w').write(t)
print("applied to",root)
