import sys,os
root=sys.argv[1]
DM=os.path.join(root,'🔁️replica','🏃️daemon','🦀️.rs');DT=os.path.join(root,'🔁️replica','🏃️daemon','🧪️tests','🦀️.rs')
def sub(s,a,b):
    assert s.count(a)==1,a[:80]
    return s.replace(a,b,1)
s=open(DM,encoding='utf8').read()
s=sub(s,'''fn sync_on(worktree: &Path) -> bool {
    fs::read_to_string(worktree.join(".cache").join("f").join("sync.json")).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["enabled"].as_bool()).unwrap_or(true)
}''','''fn sync_on(worktree: &Path, store: &Path, origin: &str) -> bool {
    let switch = fs::read_to_string(worktree.join(".cache").join("f").join("sync.json")).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["enabled"].as_bool()).unwrap_or(true);
    switch && !store.join("v1").join("origins").join(origin).join("parked.json").exists()
}''')
s=sub(s,'let on = sync_on(&worktree);','let on = sync_on(&worktree, &replica.settings.store, &replica.settings.origin);')
s=s.replace('/// 🚦️ Whether the daemon may publish and follow as a live origin','/// 🚦️ Whether the daemon may publish and follow as a live origin',1)
open(DM,'w',encoding='utf8').write(s)
t=open(DT,encoding='utf8').read()
t=sub(t,'fn attested_at(store: &Path, origin: &str) -> Option<u64> {','''#[test]
fn a_parked_origin_pauses_like_a_switched_off_sync_and_resumes_when_the_record_goes() {
    let _serial = serial();
    let (store, a, _b) = world();
    let first = start(&a);
    until("the loop runs", 3000, &[&first], || semio_framework_attest::record::read_activity(&store, "a").is_some_and(|activity| activity["stage"] == "pause"));
    let record = store.join("v1").join("origins").join("a").join("parked.json");
    fs::create_dir_all(record.parent().unwrap()).unwrap();
    fs::write(&record, r#"{"version":1,"originId":"a","by":"test","wallMs":1,"reason":""}"#).unwrap();
    until("the parked loop names its stage", 3000, &[&first], || semio_framework_attest::record::read_activity(&store, "a").is_some_and(|activity| activity["stage"] == "sync-paused"));
    fs::remove_file(&record).unwrap();
    until("the stage is the pause again once the record is gone", 3000, &[&first], || semio_framework_attest::record::read_activity(&store, "a").is_some_and(|activity| activity["stage"] == "pause"));
    let _ = first.finish();
}

fn attested_at(store: &Path, origin: &str) -> Option<u64> {''')
open(DT,'w',encoding='utf8').write(t)
print("applied park daemon to",root)
