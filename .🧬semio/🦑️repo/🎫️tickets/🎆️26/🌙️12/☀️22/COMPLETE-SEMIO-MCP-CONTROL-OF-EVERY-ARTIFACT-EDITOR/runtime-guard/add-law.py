"""Appends the forked-log law to the folder durability laws: add-law.py live|copy (copies the two fixtures into the copy)."""
import os,sys,shutil
ROOT='/Users/ueli/Documents/semio'; BASE=ROOT if sys.argv[1]=='live' else ROOT+'/.cache/native-mcp/src'
D='🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🧪️tests/💾️durability/'
if BASE!=ROOT:
    for name in ('forked-log.semio','forked-log.json'): shutil.copyfile(os.path.join(ROOT,D,name),os.path.join(BASE,D,name))
p=os.path.join(BASE,D,'🦀️.rs'); s=open(p,encoding='utf8').read()
law='''/// 🧷️ LAW: on the records of a real note a soak shortened (three edits, then an empty put), no conditional save drops history and compaction keeps a log that was shortened anyway.
#[test]
fn a_conditional_save_never_drops_history_and_compaction_keeps_a_shortened_log() {
    semio_framework_async::block_on(async {
        let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("forked-log.json")).unwrap();
        let document = law["document"].as_str().unwrap();
        let root = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned output"));
        let folder = root.join(format!("forked-{}", std::process::id()));
        std::fs::create_dir_all(folder.join(".semio")).unwrap();
        std::fs::write(folder.join(".semio/events.semio"), include_bytes!("forked-log.semio")).unwrap();
        let records: Vec<_> = FolderEventLogStorage::new(folder.clone()).events().unwrap().into_iter().filter(|event| event.key == document).collect();
        let (empty, long) = (&records[0], &records[law["editsDropped"].as_u64().unwrap() as usize]);
        let guarded = folder.join("guarded");
        std::fs::create_dir_all(&guarded).unwrap();
        let storage = FolderEventLogStorage::new(guarded);
        storage.write(document, &empty.metadata, &empty.primary, &empty.secondary).await.unwrap();
        assert!(storage.write_snapshot_if_current(document, &empty.metadata, (&empty.primary, &empty.secondary), None, &long.primary, &long.secondary).await.unwrap().is_some(), "a longer history saves");
        let refused = storage.write_snapshot_if_current(document, &empty.metadata, (&long.primary, &long.secondary), None, &empty.primary, &empty.secondary).await.expect_err("a shorter history never saves");
        assert!(refused.to_string().contains(law["refusal"].as_str().unwrap()), "{refused}");
        assert_eq!(storage.read(document).await.unwrap(), Some((long.primary.clone(), long.secondary.clone())), "the refused save leaves the document untouched");
        let bulk = vec![7u8; super::compaction::FOLDER_EVENT_COMPACTION_FLOOR_BYTES as usize];
        let held = |storage: &FolderEventLogStorage| storage.events().unwrap().iter().filter(|event| event.key == document).count();
        for (shortened, kept) in [(false, 1), (true, 2)] {
            let folder = folder.join(format!("compaction-{shortened}"));
            std::fs::create_dir_all(&folder).unwrap();
            let storage = FolderEventLogStorage::new(folder);
            storage.write(document, &long.metadata, &empty.primary, &empty.secondary).await.unwrap();
            storage.write(document, &long.metadata, &long.primary, &long.secondary).await.unwrap();
            if shortened { storage.write(document, &long.metadata, &empty.primary, &empty.secondary).await.unwrap(); }
            for _ in 0..4 { storage.write("bulk", "schema", &bulk, b"spr").await.unwrap(); }
            assert_eq!(held(&storage), if shortened { kept + 1 } else { kept }, "shortened {shortened}");
        }
        std::fs::remove_dir_all(folder).unwrap();
    });
}
'''
if 'mod compaction;' not in open(os.path.join(BASE,D,'../../📥️lifted/🔄️sync/🦀️.rs'),encoding='utf8').read():
    a=law.index('        let bulk = '); b=law.index('        std::fs::remove_dir_all(folder).unwrap();')
    law=law[:a]+law[b:]
    law=law.replace('and compaction keeps a log that was shortened anyway.','(this tree has no log compaction).').replace('_and_compaction_keeps_a_shortened_log','')
for mark in ('/// 🪢️ LAW: the log a soak forked','/// 🧷️ LAW: on the records of a real note'):
    if mark in s: s=s[:s.index(mark)]
open(p,'w',encoding='utf8').write(s+law); print('law written')
