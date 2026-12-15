use semio_framework_replica_journal::{append::append_events, blob::{store_blob, StoreOptions}, event::{Entry, Event, Operation}, snapshot::write_snapshot};
use std::{collections::{BTreeMap, HashMap}, fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

fn main() {
    let root = PathBuf::from(std::env::args().nth(1).expect("sandbox"));
    let store = root.join("store");
    fs::create_dir_all(store.join("v1")).unwrap();
    let source = root.join("fleet-content");
    let mode = std::env::args().nth(2).unwrap_or_default();
    if mode == "append" {
        let prior = store_blob(&store, "g1-server", &source, StoreOptions::plain(&|| false)).unwrap();
        let next = root.join("concurrent-content");
        fs::write(&next, "concurrent fleet version\n").unwrap();
        let stored = store_blob(&store, "g1-server", &next, StoreOptions::plain(&|| false)).unwrap();
        let millis = (SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64).saturating_sub(1000);
        let event = Event { hlc: format!("{millis:013}-000000-g1-server"), path: "example.txt".into(), operation: Operation::Put { sha256: stored.sha256.clone(), bytes: stored.bytes, executable: false }, base: Some(prior.sha256), kind: None };
        append_events(&store, "g1-server", &[event], &mut |_| {}, &|| false).unwrap();
        println!("{}", stored.sha256);
        return;
    }
    let base = mode == "base" || mode == "base-journal";
    fs::write(&source, if base { "base version\n" } else { "fleet version\n" }).unwrap();
    let stored = store_blob(&store, "g1-server", &source, StoreOptions::plain(&|| false)).unwrap();
    let millis = (SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64).saturating_sub(if base { 5000 } else { 0 });
    let hlc = format!("{millis:013}-000000-g1-server");
    let operation = Operation::Put { sha256: stored.sha256, bytes: stored.bytes, executable: false };
    let entry = Entry { hlc: hlc.clone(), operation: operation.clone() };
    write_snapshot(&store, "g1-server", &hlc, &HashMap::from([("example.txt".into(), entry)]), &BTreeMap::new(), &|| false).unwrap();
    if mode == "base-journal" {
        let event = Event { hlc, path: "example.txt".into(), operation, base: None, kind: None };
        append_events(&store, "g1-server", &[event], &mut |_| {}, &|| false).unwrap();
    }
}
