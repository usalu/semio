"""🦀️ Wires the seal look, the held ground and the history retry into the staged Rust sources and tests."""
import json, pathlib
root = pathlib.Path(__file__).parent / "stage/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"
replica = root / "🔁️replica"
def edit(path, *swaps):
    s = path.read_text()
    for old, new in swaps:
        assert s.count(old) == 1, (path.parent.name, s.count(old), old[:90]); s = s.replace(old, new)
    path.write_text(s)

edit(root / "🎣️tiers/🦀️.rs", ('#[path = "🪞️heads/🦀️.rs"]\npub mod heads;', '#[path = "🪞️heads/🦀️.rs"]\npub mod heads;\n\n#[path = "⏳️history-retry/🦀️.rs"]\npub mod history_retry;'))

edit(replica / "🛟️supervisor/🔏️code/🦀️.rs", ('''fn read_seal(directory: &Path) -> Option<Value> {
    let text = fs::read_to_string(directory.join("sealed.json")).ok()?;
    resilience("SealedCode").validate_json(&text).ok()?;
    serde_json::from_str(&text).ok()
}''', '''fn seal_of(directory: &Path) -> io::Result<Option<Value>> {
    let text = match fs::read_to_string(directory.join("sealed.json")) {
        Ok(text) => text,
        Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory | io::ErrorKind::InvalidData) => return Ok(None),
        Err(error) => return Err(error),
    };
    Ok(if resilience("SealedCode").validate_json(&text).is_ok() { serde_json::from_str(&text).ok() } else { None })
}

fn read_seal(directory: &Path) -> Option<Value> { seal_of(directory).ok().flatten() }'''),
('''so this is the one question "is this binary one the fleet sealed".
pub fn store_holds(store: &Path, relative: &str, sha256: &str) -> bool {
    list_store(store).iter().any(|snapshot| read_seal(&snapshot.directory).is_some_and(|seal| seal["files"].as_array().into_iter().flatten().any(|file| file["path"] == relative && file["sha256"] == sha256)))
}''', '''so this is the one question "is this binary one the fleet sealed". The snapshot `named` answers first, so that a store with hundreds of snapshots is searched only when it does not hold the file; a seal or directory that cannot be read is an error unless another seal holds the file, never the answer "not sealed".
/// @see ../../🔄️native/🧪️tests/🧫️fixtures/🔏️seal-look.json
pub fn store_holds(store: &Path, named: Option<&str>, relative: &str, sha256: &str) -> io::Result<bool> {
    let base = store_directory(store);
    let holds = |digest: &str| seal_of(&base.join(digest)).map(|seal| seal.is_some_and(|seal| seal["digest"] == digest && seal["files"].as_array().into_iter().flatten().any(|file| file["path"] == relative && file["sha256"] == sha256)));
    let mut unread = None;
    if let Some(digest) = named.filter(|digest| is_digest(digest)) { match holds(digest) { Ok(true) => return Ok(true), Ok(false) => {} Err(error) => unread = Some(error) } }
    let entries = match fs::read_dir(&base) { Ok(entries) => entries, Err(error) if error.kind() == io::ErrorKind::NotFound => return unread.map_or(Ok(false), Err), Err(error) => return Err(error) };
    for entry in entries {
        let found = entry.and_then(|entry| { let name = entry.file_name().to_string_lossy().into_owned(); if is_digest(&name) && named != Some(name.as_str()) { holds(&name) } else { Ok(false) } });
        match found { Ok(true) => return Ok(true), Ok(false) => {} Err(error) => { unread.get_or_insert(error); } }
    }
    unread.map_or(Ok(false), Err)
}'''))

edit(replica / "🔄️native/🦀️.rs", ('''and a daemon that runs it only receives.
pub fn sealed(store: &Path, binary: &str) -> bool { code::store_holds(store, &snapshot_name(&target()), binary) }''', '''and a daemon that runs it only receives. The snapshot of the embedded source digest is asked first; an error means that nobody can say.
pub fn sealed(store: &Path, binary: &str) -> io::Result<bool> { code::store_holds(store, embedded_digest().as_deref(), &snapshot_name(&target()), binary) }'''))

edit(replica / "🔄️native/🧪️tests/🦀️.rs",
('assert!(!sealed(&store, &sha256_hex(b"sealed binary")), "an empty store seals nothing");', 'assert!(!sealed(&store, &sha256_hex(b"sealed binary")).unwrap(), "an empty store seals nothing");'),
('assert!(sealed(&store, &sha256_hex(b"sealed binary")));', 'assert!(sealed(&store, &sha256_hex(b"sealed binary")).unwrap());'),
('assert!(!sealed(&store, &sha256_hex(b"a build made on the machine")),', 'assert!(!sealed(&store, &sha256_hex(b"a build made on the machine")).unwrap(),'),
('''assert!(!code::store_holds(&store, "bin/other", &sha256_hex(b"sealed binary")), "the path of the seal counts too");
}''', '''assert!(!code::store_holds(&store, None, "bin/other", &sha256_hex(b"sealed binary")).unwrap(), "the path of the seal counts too");
}

#[test]
fn the_seal_look_follows_the_shared_vectors_and_never_takes_an_unreadable_seal_for_an_answer() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔏️seal-look.json")).unwrap();
    let binary = sha256_hex(b"the running binary");
    for case in fixture["cases"].as_array().unwrap() {
        let store = temp("look");
        for (digest, seal) in case["snapshots"].as_object().unwrap() {
            let folder = code::store_directory(&store).join(digest);
            fs::create_dir_all(&folder).unwrap();
            let closed = |sha256: &str| json!({"version": 1, "digest": digest, "createdMs": 1, "moduleRoot": "m", "files": [{"path": "bin/repo", "bytes": 1, "sha256": sha256, "executable": true}]}).to_string();
            match seal.as_str().unwrap() {
                "holds" => fs::write(folder.join("sealed.json"), closed(&binary)).unwrap(),
                "other" => fs::write(folder.join("sealed.json"), closed(&sha256_hex(b"another binary"))).unwrap(),
                "broken" => fs::write(folder.join("sealed.json"), "{").unwrap(),
                "unreadable" => fs::create_dir(folder.join("sealed.json")).unwrap(),
                _ => {}
            }
        }
        let look = match code::store_holds(&store, case["named"].as_str(), "bin/repo", &binary) { Ok(true) => "sealed", Ok(false) => "unsealed", Err(_) => "unreadable" };
        assert_eq!(look, case["look"].as_str().unwrap(), "{}", case["name"]);
    }
}'''))

daemon = replica / "🏃️daemon"
edit(daemon / "🦀️.rs",
('''/// 🔏️ The seal recheck of a daemon that started receive-only because the store held no seal of its binary (for instance a store unreadable during a disk shortage): every `period` ms it asks `check` on a thread of its own (at most one look in flight, so a hanging store never holds the loop) and leaves receive-only with one `sealed` notice as soon as the store holds the seal.
pub(crate) struct SealRecheck { due: u64, period: u64, pending: Option<std::sync::mpsc::Receiver<bool>>, check: Arc<dyn Fn() -> bool + Send + Sync> }''',
'''/// 🔏️ What a look for the own seal says while the daemon stays receive-only: the store holds no seal of the binary, or its seals could not be read.
fn unsealed_notice(look: &io::Result<bool>) -> Value { match look { Err(error) => notice("blocked", "daemon.seal-unreadable", &[("reason", error.to_string())]), Ok(_) => notice("blocked", "daemon.unsealed", &[]) } }

/// 🔏️ The seal recheck of a daemon that started receive-only because the store held no seal of its binary or could not be read (for instance during a disk shortage): every `period` ms it asks `check` on a thread of its own (at most one look in flight, so a hanging store never holds the loop) and leaves receive-only with one `sealed` notice as soon as the store holds the seal; a change between "no seal" and "unreadable" is said once.
pub(crate) struct SealRecheck { due: u64, period: u64, unreadable: bool, pending: Option<std::sync::mpsc::Receiver<io::Result<bool>>>, check: Arc<dyn Fn() -> io::Result<bool> + Send + Sync> }'''),
('pub(crate) fn new(now: u64, period: u64, check: Arc<dyn Fn() -> bool + Send + Sync>) -> Self { Self { due: now.saturating_add(period), period, pending: None, check } }',
 'pub(crate) fn new(now: u64, period: u64, check: Arc<dyn Fn() -> io::Result<bool> + Send + Sync>) -> Self { Self { due: now.saturating_add(period), period, unreadable: false, pending: None, check } }'),
('''else starts the next look when it is due.
    pub(crate) fn turn(&mut self, sealed_only: bool, unsealed: &mut bool, reachable: bool, now: u64, emit: &mut dyn FnMut(Value)) {''',
'''else starts the next look when it is due; returns whether the daemon left receive-only.
    pub(crate) fn turn(&mut self, sealed_only: bool, unsealed: &mut bool, reachable: bool, now: u64, emit: &mut dyn FnMut(Value)) -> bool {'''),
('''                Ok(found) => { self.pending = None; if found && *unsealed { *unsealed = false; emit(notice("sealed", "daemon.sealed", &[])); } }
                Err(std::sync::mpsc::TryRecvError::Empty) => return,''',
'''                Ok(look) => {
                    self.pending = None;
                    if matches!(look, Ok(true)) && *unsealed { *unsealed = false; emit(notice("sealed", "daemon.sealed", &[])); return true; }
                    if *unsealed && self.unreadable != look.is_err() { self.unreadable = look.is_err(); emit(unsealed_notice(&look)); }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => return false,'''),
('if !seal_recheck_due(sealed_only, *unsealed, reachable, now, self.due) { return; }', 'if !seal_recheck_due(sealed_only, *unsealed, reachable, now, self.due) { return false; }'),
('''        std::thread::spawn(move || { let _ = send.send(check()); });
        self.pending = Some(answer);
    }''', '''        std::thread::spawn(move || { let _ = send.send(check()); });
        self.pending = Some(answer);
        false
    }'''),
('if options.sealed_only && !semio_framework_replica_native::sealed(&store, &report::code_digest()) { replica.unsealed = true; emit(notice("blocked", "daemon.unsealed", &[])); }',
 '''if options.sealed_only {
        let look = semio_framework_replica_native::sealed(&store, &report::code_digest());
        if !matches!(look, Ok(true)) { replica.unsealed = true; emit(unsealed_notice(&look)); }
    }'''),
('        seal.turn(options.sealed_only, &mut replica.unsealed, store_ok, now, &mut *emit);', '        if seal.turn(options.sealed_only, &mut replica.unsealed, store_ok, now, &mut *emit) { clock.flush = now; }'),
('clock.flush = if waiting { now } else { now + pace("debounceMilliseconds") };', 'clock.flush = if !rebasing && replica.publish_ground() != "ok" { now + pace("heldPublishMilliseconds") } else if waiting { now } else { now + pace("debounceMilliseconds") };'))

edit(daemon / "🧬️schema/🔣️.json", ('    "sealRecheckMilliseconds": 60000\n', '    "sealRecheckMilliseconds": 60000,\n    "heldPublishMilliseconds": 10000\n'))
edit(daemon / "📖️texts/🔣️.json", ('  "daemon.sealed": {', '''  "daemon.seal-unreadable": {
   "en": "The seals of the store cannot be read ({reason}): the daemon only receives, keeps every local change waiting and looks again every minute.",
   "de": "Die Siegel des Stores sind nicht lesbar ({reason}): der Daemon empfängt nur, hält jede lokale Änderung wartend und sieht jede Minute erneut nach."
  },
  "daemon.sealed": {'''))
edit(daemon / "🧪️tests/🦀️.rs",
('let check: Arc<dyn Fn() -> bool + Send + Sync> =', 'let check: Arc<dyn Fn() -> std::io::Result<bool> + Send + Sync> ='),
('assert!(unsealed && said.is_empty(), "an unreadable store keeps the daemon receive-only: {said:?}");', '''assert!(unsealed && said.len() == 1 && said[0]["event"] == "blocked" && said[0]["en"].as_str().unwrap().contains("cannot be read"), "an unreadable store keeps the daemon receive-only and says so: {said:?}");
        said.clear();'''))
edit(daemon / "🧪️tests/seal-recheck.test.ts",
('expect(source).toContain("seal.turn(options.sealed_only, &mut replica.unsealed, store_ok, now, &mut *emit);");', 'expect(source).toContain("if seal.turn(options.sealed_only, &mut replica.unsealed, store_ok, now, &mut *emit) { clock.flush = now; }");\n expect(source).toContain(\'publish_ground() != "ok" { now + pace("heldPublishMilliseconds") }\');\n expect(Number.isInteger(schema.definitions.Pace.const.heldPublishMilliseconds)).toBe(true);'),
('for(const language of ["en","de"] as const)expect(texts.messages["daemon.sealed"][language].length).toBeGreaterThan(20);', 'for(const language of ["en","de"] as const){expect(texts.messages["daemon.sealed"][language].length).toBeGreaterThan(20);expect(texts.messages["daemon.seal-unreadable"][language]).toContain("{reason}");}'))
(daemon / "🧪️tests/seal-look.test.ts").write_text('''/** 🔏️ Contract: the vectors of the seal look agree with an independent SQLite decision over the seals of the store.
 * @see ../../🔄️native/🧪️tests/🧫️fixtures/🔏️seal-look.json */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "../../🔄️native/🧪️tests/🧫️fixtures/🔏️seal-look.json" with {type:"json"};

for(const row of fixture.cases)test(row.name,()=>{
 const db=new Database(":memory:");
 try{
  db.run("CREATE TABLE seal(digest TEXT,state TEXT)");
  for(const [digest,state] of Object.entries(row.snapshots))db.run("INSERT INTO seal VALUES(?,?)",[digest,state]);
  const oracle=db.query("SELECT CASE WHEN sum(state='holds')>0 THEN 'sealed' WHEN sum(state='unreadable')>0 THEN 'unreadable' ELSE 'unsealed' END look FROM seal").get() as {look:string};
  expect(oracle.look).toBe(row.look);
 }finally{db.close();}
});
''')

engine = replica / "⚙️engine"
edit(engine / "🦀️.rs",
("    pub unchecked: BTreeMap<String, &'static str>,", "    pub unchecked: BTreeMap<String, &'static str>,\n    pub history_retries: BTreeMap<String, semio_framework_replica_tiers::history_retry::HistoryRetry>,"),
("unchecked: BTreeMap::new(),", "unchecked: BTreeMap::new(), history_retries: BTreeMap::new(),"))
edit(root / "📒️journal/🚧️faults/📖️texts/🔣️.json", ('  "fault.object-unchecked": {', '''  "fault.history-unreadable": {
   "en": "Files of {origin} are not published because the committed history of git cannot be read on this machine ({reason}): git objects are missing or git is too slow. The question is repeated with growing pauses and the files are published once it is answered.",
   "de": "Dateien von {origin} werden nicht veröffentlicht, weil die festgeschriebene Geschichte von git auf diesem Rechner nicht lesbar ist ({reason}): git-Objekte fehlen oder git ist zu langsam. Die Frage wird in wachsenden Abständen wiederholt, und die Dateien werden veröffentlicht, sobald sie beantwortet ist."
  },
  "fault.object-unchecked": {'''))

edit(replica / "🔄️engine-refresh/📮️publish/🦀️.rs",
('use semio_framework_replica_tiers::{EchoVerdict,', 'use semio_framework_replica_tiers::{history_retry::{history_due, history_failed, history_reported}, EchoVerdict,'),
('if ground != "ok" && !(ground == "register" && self.rebaseline_active()) { return Ok(Report::default()); }', 'if ground != "ok" && !(ground == "register" && self.rebaseline_active()) { return Ok(Report { retry: self.unpublished_of(paths), ..Report::default() }); }'),
('''    fn unchanged(&self, path: &str, meta: &fs::Metadata) -> bool;
}''', '''    fn unchanged(&self, path: &str, meta: &fs::Metadata) -> bool;
    /// 🚪️ The paths of `paths` whose file differs from what this replica published or applied: what waits while the publish ground is closed, so that a change made meanwhile is published once it opens.
    fn unpublished_of(&self, paths: &[String]) -> Vec<String>;
    /// 📣️ Forgets the history questions of the paths that no longer wait and states the ones that failed often enough as one `history-unreadable` finding, which ends with the last of them.
    fn report_history(&mut self, left: &[String], now: u64);
}'''),
('''    fn unchanged(&self, path: &str, meta: &fs::Metadata) -> bool {
''', '''    fn unpublished_of(&self, paths: &[String]) -> Vec<String> {
        let rules = self.rules();
        paths.iter().filter(|path| match fs::symlink_metadata(absolute(&self.settings.worktree, path)) {
            Ok(meta) => !meta.is_dir() && !self.unchanged(path, &meta) && shared(path, false, &rules),
            Err(_) => self.files.get(path.as_str()).is_some_and(|known| !matches!(known.entry.operation, Operation::Delete)),
        }).cloned().collect()
    }
    fn report_history(&mut self, left: &[String], now: u64) {
        if !self.history_retries.is_empty() {
            let (left, unchecked): (HashSet<&str>, _) = (left.iter().map(String::as_str).collect(), &self.unchecked);
            self.history_retries.retain(|path, _| unchecked.contains_key(path) || left.contains(path.as_str()));
        }
        let mut stuck = self.history_retries.iter().filter(|(_, row)| history_reported(row));
        let Some((first, row)) = stuck.next() else { self.faults.resolve_kind("history-unreadable"); return };
        let reason = format!("{}: {first} ({}×)", 1 + stuck.count(), row.attempts);
        self.faults.note(faults::Fault { kind: "history-unreadable", origin: self.settings.origin.clone(), path: None, segment: None, byte: None, event: None, reason, since_ms: now, last_ms: now, count: 0 }, now);
    }
    fn unchanged(&self, path: &str, meta: &fs::Metadata) -> bool {
'''),
("&& !self.manifest.contains_key(path.as_str())).map(|(path, _)| (*path).clone()).collect();", "&& !self.manifest.contains_key(path.as_str()) && history_due(self.history_retries.get(path.as_str()), wall_ms as u64)).map(|(path, _)| (*path).clone()).collect();"),
('''                let candidate = match candidate {
                    _ if fs::symlink_metadata(self.settings.worktree.join(".git")).is_err() => None,
''', '''                let candidate = match candidate {
                    _ if fs::symlink_metadata(self.settings.worktree.join(".git")).is_err() => None,
                    Some(_) if !history_due(self.history_retries.get(path.as_str()), wall_ms as u64) => {
                        self.unchecked.insert(path.clone(), "history");
                        report.retry.push(path.clone());
                        continue;
                    }
'''),
('''                                    self.unchecked.insert(path.clone(), if readable { "history" } else { "journal" });
''', '''                                    self.unchecked.insert(path.clone(), if readable { "history" } else { "journal" });
                                    if readable { let failed = history_failed(self.history_retries.get(path.as_str()), wall_ms as u64); self.history_retries.insert(path.clone(), failed); }
'''),
('''                            self.unchecked.insert(path.clone(), if git == "error" { "history" } else { "journal" });
''', '''                            self.unchecked.insert(path.clone(), if git == "error" { "history" } else { "journal" });
                            if git == "error" { let failed = history_failed(self.history_retries.get(path.as_str()), wall_ms as u64); self.history_retries.insert(path.clone(), failed); }
'''),
('''        history::keep_held_puts(&self.settings.worktree, &self.unchecked);
''', '''        history::keep_held_puts(&self.settings.worktree, &self.unchecked);
        self.report_history(&report.left, wall_ms as u64);
'''))

edit(engine / "🧪️tests/🦀️.rs", ('''#[test]
fn more_new_files_than_one_round_checks_are_all_published_over_an_incomplete_history() {''', '''#[test]
fn an_unreadable_history_is_asked_with_growing_pauses_reported_and_published_once_it_answers() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/⏳️history-retry.json")).unwrap();
    let (path, fresh, lost) = (fixture["path"].as_str().unwrap(), fixture["fresh"].as_str().unwrap(), fixture["lost"].as_str().unwrap());
    for case in fixture["cases"].as_array().unwrap() {
        let (store, time) = faulty_world();
        let sc = timed("c", &store, &time);
        git_in(&sc.worktree, &["init", "-q"]);
        for step in ["committed", "later"] {
            for (name, text) in fixture[step].as_object().unwrap() { put(&sc.worktree, name, text.as_str().unwrap(), 1_600_000_000); }
            git_in(&sc.worktree, &["add", "-A"]);
            git_in(&sc.worktree, &["commit", "-q", "-m", step]);
        }
        let objects = sc.worktree.join(".git").join("objects");
        let run = std::process::Command::new("git").args(["rev-parse", &format!("HEAD:{lost}")]).current_dir(&sc.worktree).output().unwrap();
        let id = String::from_utf8(run.stdout).unwrap().trim().to_owned();
        let object = objects.join(&id[..2]).join(&id[2..]);
        let bytes = fs::read(&object).unwrap();
        lose_tree(&sc.worktree, lost);
        let mut c = Replica::open(sc.clone()).unwrap();
        let began = time.get();
        for (index, look) in case["looks"].as_array().unwrap().iter().enumerate() {
            time.set(began + look["atMs"].as_u64().unwrap());
            if look["restore"].as_bool().unwrap() { fs::write(&object, &bytes).unwrap(); }
            let mut asked = vec![path.to_owned()];
            if index > 0 { put(&sc.worktree, fresh, &format!("new at {index}\\n"), time.get() / 1_000); asked.push(fresh.to_owned()); }
            let report = c.publish_paths(&asked).unwrap();
            assert_eq!(report.retry.iter().any(|held| held == path), look["held"].as_bool().unwrap(), "{}: {look}", case["name"]);
            assert_eq!(!sent_of(&store, "c", path).is_empty(), look["sent"].as_bool().unwrap(), "{}: {look}", case["name"]);
            assert!(index == 0 || !sent_of(&store, "c", fresh).is_empty(), "a new file never waits for another one: {look}");
            assert_eq!(kinds(&c).contains(&"history-unreadable"), look["reported"].as_bool().unwrap(), "{}: {look}", case["name"]);
        }
    }
}

#[test]
fn what_changes_while_the_ground_is_closed_waits_and_is_published_once_it_opens() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔏️held-ground.json")).unwrap();
    let list = |key: &str| fixture[key].as_array().unwrap().iter().map(|path| path.as_str().unwrap().to_owned()).collect::<Vec<String>>();
    let (store, time) = faulty_world();
    let sc = timed("c", &store, &time);
    put(&sc.worktree, ".gitignore", fixture["ignore"].as_str().unwrap(), time.get() / 1_000 - 60);
    for (path, text) in fixture["before"].as_object().unwrap() { put(&sc.worktree, path, text.as_str().unwrap(), time.get() / 1_000 - 60); }
    let mut c = Replica::open(sc.clone()).unwrap();
    c.publish_all().unwrap();
    time.set(time.get() + 5_000);
    c.unsealed = true;
    for (path, text) in fixture["write"].as_object().unwrap() { put(&sc.worktree, path, text.as_str().unwrap(), time.get() / 1_000); }
    for path in list("remove") { fs::remove_file(sc.worktree.join(path)).unwrap(); }
    let held = c.publish_paths(&list("asked")).unwrap();
    assert_eq!((held.published, held.deleted, &held.retry), (0, 0, &list("retry")));
    c.unsealed = false;
    let sent = c.publish_paths(&held.retry).unwrap();
    assert_eq!((sent.published + sent.deleted, sent.retry.len()), (list("retry").len() as u64, 0));
}

#[test]
fn more_new_files_than_one_round_checks_are_all_published_over_an_incomplete_history() {'''))
