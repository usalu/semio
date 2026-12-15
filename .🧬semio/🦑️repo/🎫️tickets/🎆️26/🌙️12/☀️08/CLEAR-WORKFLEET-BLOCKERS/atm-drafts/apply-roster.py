import sys,os
root=sys.argv[1]
E=os.path.join(root,'🔁️replica','⚙️engine','🦀️.rs');ET=os.path.join(root,'🔁️replica','⚙️engine','🧪️tests','🦀️.rs')
def sub(s,a,b):
    assert s.count(a)==1,a[:80]
    return s.replace(a,b,1)
s=open(E,encoding='utf8').read()
s=sub(s,'            if seen.is_none_or(|seen| now.saturating_sub(seen) > live) { return true; }','            if entry.path().join("retired.json").exists() || entry.path().join("parked.json").exists() || seen.is_none_or(|seen| now.saturating_sub(seen) > live) { return true; }')
s=sub(s,'Whether publishers may mark events with a change set now: every live other origin advertises protocol 4','Whether publishers may mark events with a change set now: every active other origin (not retired, not parked, attested within a week) advertises protocol 4')
open(E,'w',encoding='utf8').write(s)
t=open(ET,encoding='utf8').read().rstrip('\n')+'''

#[test]
fn the_roster_vectors_give_the_lowest_protocol_that_decides_whether_a_grouping_publisher_marks() {
    let vectors: Value = serde_json::from_str(include_str!("🧫️fixtures/📶️roster.json")).unwrap();
    for case in vectors["cases"].as_array().unwrap() {
        let (store, time) = faulty_world();
        let now = time.get();
        for (origin, row) in case["origins"].as_object().unwrap() {
            let directory = semio_framework_replica_journal::store::store_paths(&store).origins.join(origin);
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join("attest.json"), "{}").unwrap();
            let age = row["ageSeconds"].as_u64().unwrap();
            fs::File::options().write(true).open(directory.join("attest.json")).unwrap().set_modified(SystemTime::UNIX_EPOCH + std::time::Duration::from_millis(now.saturating_sub(age * 1000))).unwrap();
            if let Some(protocol) = row["protocol"].as_u64() { fs::write(directory.join("protocol.json"), format!("{{\\"version\\":1,\\"protocol\\":{protocol}}}")).unwrap(); }
            if row["state"] == "retired" { fs::write(directory.join("retired.json"), "{}").unwrap(); }
            if row["state"] == "parked" { fs::write(directory.join("parked.json"), "{}").unwrap(); }
        }
        let mut own = Replica::open(timed("g1-own", &store, &time)).unwrap();
        own.group_sets = true;
        put(&own.settings.worktree, "x.txt", "x", 1_700_000_000);
        put(&own.settings.worktree, "y.txt", "y", 1_700_000_000);
        own.publish_all().unwrap();
        let marked = published_lines(&store, "g1-own").iter().any(|row| row.get("set").is_some());
        assert_eq!(marked, case["lowest"].as_u64().unwrap() >= 4, "{}", case["name"]);
    }
}
'''
open(ET,'w',encoding='utf8').write(t+'\n')
print("applied roster to",root)
