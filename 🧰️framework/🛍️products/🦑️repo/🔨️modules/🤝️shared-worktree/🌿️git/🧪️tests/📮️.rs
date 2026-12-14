//! 📮️ The stage register tests: an archivist and a member over real git with an in-memory replica host, mirroring the TS scenarios.

use crate::{
    plumbing::{Operation, Register},
    plumbing,
    runner::{Process, Run, Runner},
    stage::{index_signature, stage_health, stage_objects_for_apply, Event, Host, Observer, Publish, Say, Stage},
    tests::{cli, has_git, no, repository},
    INDEX_BASE, INDEX_PREFIX,
};
use std::{cell::{Cell, RefCell}, collections::{BTreeMap, BTreeSet}, fs, path::{Path, PathBuf}};

fn stamp(offset: u64, origin: &str) -> String { format!("{:013}-{:06}-{origin}", 1_700_000_000_000 + offset, 0) }

struct Fake { worktree: PathBuf, server: bool, origin: String, manifest: RefCell<BTreeMap<String, Register>>, applied: RefCell<BTreeMap<String, Register>>, queue: RefCell<BTreeSet<String>>, events: RefCell<Vec<Say>>, clock: Cell<u64>, tick: Cell<u64>, writable: Cell<bool>, attempts: Cell<usize> }

fn fake(worktree: &Path, server: bool) -> Fake {
    Fake { worktree: worktree.to_owned(), server, origin: if server { "g1-server" } else { "g1-m01" }.into(), manifest: RefCell::default(), applied: RefCell::default(), queue: RefCell::default(), events: RefCell::default(), clock: Cell::new(1_800_000_000_000), tick: Cell::new(100), writable: Cell::new(true), attempts: Cell::new(0) }
}

impl Fake {
    fn receive(&self, path: &str, entry: Register) { self.manifest.borrow_mut().insert(path.to_owned(), entry); self.queue.borrow_mut().insert(path.to_owned()); }
    fn link(&self, offset: u64, target: &str) -> Register { Register { hlc: stamp(offset, "g1-server"), operation: Operation::Link(target.to_owned()) } }
    fn said(&self, reason: &str) -> usize { self.events.borrow().iter().filter(|event| event.reason.as_deref() == Some(reason) || event.event == reason).count() }
}

impl Host for Fake {
    fn worktree(&self) -> &Path { &self.worktree }
    fn server(&self) -> bool { self.server }
    fn archivist(&self) -> String { "g1-server".into() }
    fn now(&self) -> u64 { self.clock.get() }
    fn base(&self) -> Option<Register> { self.manifest.borrow().get(INDEX_BASE).cloned() }
    fn each(&self) -> Vec<(String, Register)> { self.manifest.borrow().iter().filter(|(path, _)| path.starts_with(INDEX_PREFIX)).map(|(path, entry)| (path.clone(), entry.clone())).collect() }
    fn held(&self) -> Vec<(String, Register)> { self.applied.borrow().iter().map(|(path, entry)| (path.clone(), entry.clone())).collect() }
    fn pending(&self) -> BTreeMap<String, Register> { self.queue.borrow().iter().filter_map(|path| Some((path.clone(), self.manifest.borrow().get(path)?.clone()))).collect() }
    fn emit(&self, events: &[Event]) -> Option<Vec<String>> {
        self.attempts.set(self.attempts.get() + 1);
        if !self.writable.get() { return None; }
        let mut hlcs = Vec::new();
        for event in events {
            let entry = Register { hlc: stamp(self.tick.replace(self.tick.get() + 1), &self.origin), operation: if event.link { Operation::Link(event.target.clone().unwrap()) } else { Operation::Delete } };
            self.manifest.borrow_mut().insert(event.path.clone(), entry.clone());
            self.applied.borrow_mut().insert(event.path.clone(), entry.clone());
            hlcs.push(entry.hlc);
        }
        Some(hlcs)
    }
    fn settle(&self, paths: &[String]) { for path in paths { self.queue.borrow_mut().remove(path); if let Some(entry) = self.manifest.borrow().get(path) { self.applied.borrow_mut().insert(path.clone(), entry.clone()); } } }
    fn enqueue(&self, paths: &[String]) { self.queue.borrow_mut().extend(paths.iter().cloned()); }
    fn say(&self, event: Say) { self.events.borrow_mut().push(event); }
}

fn blob(root: &Path, text: &str) -> String { cli(root, &["hash-object", "-w", "--stdin"], Some(text), &[]).trim().to_owned() }

fn staging(root: &Path, path: &str, oid: &str, mode: &str) { cli(root, &["update-index", "--add", "--cacheinfo", &format!("{mode},{oid},{path}")], None, &[]); }

fn files(root: &Path, extra: &[(&str, &str)]) -> Vec<String> {
    cli(root, &["ls-files", "-s", "-z"], None, extra).split('\0').filter(|line| !line.is_empty()).map(|line| { let (head, path) = line.split_once('\t').unwrap(); let mut words = head.split(' '); format!("{} {} {path}", words.next().unwrap(), words.next().unwrap()) }).collect()
}

fn tree_from(root: &Path, entries: &[(&str, &str)]) -> String {
    let index = root.join(".git").join(format!("scratch-{}", crate::runner::token()));
    for (path, oid) in entries { cli(root, &["update-index", "--add", "--cacheinfo", &format!("100644,{oid},{path}")], None, &[("GIT_INDEX_FILE", index.to_str().unwrap())]); }
    let tree = cli(root, &["write-tree"], None, &[("GIT_INDEX_FILE", index.to_str().unwrap())]).trim().to_owned();
    let _ = fs::remove_file(index);
    tree
}

fn key(path: &str) -> String { format!("{INDEX_PREFIX}{path}") }

#[test]
fn a_fold_derived_known_tree_publishes_a_local_stage_even_when_the_record_is_garbage() {
    if !has_git() { return; }
    let root = repository("known");
    let host = fake(&root, true);
    let stage = Stage::default();
    staging(&root, "a.txt", &blob(&root, "a\n"), "100644");
    assert!(stage.publish(&Process, &host, None, &no).base);
    staging(&root, "b.txt", &blob(&root, "b\n"), "100644");
    assert_eq!(stage.publish(&Process, &host, None, &no).published, 1);
    fs::create_dir_all(root.join(".cache/f")).unwrap();
    fs::write(root.join(".cache/f/git-index.json"), "{garbage").unwrap();
    let stage = Stage::default();
    staging(&root, "c.txt", &blob(&root, "c\n"), "100644");
    let result = stage.publish(&Process, &host, None, &no);
    assert_eq!((result.published, result.base), (1, false));
    assert_eq!(host.manifest.borrow().keys().filter(|path| path.starts_with(INDEX_PREFIX)).cloned().collect::<Vec<_>>(), [key("b.txt"), key("c.txt")]);
    assert_eq!(Stage::default().publish(&Process, &host, None, &no).published, 0);
}

#[test]
fn a_stage_with_no_proof_of_its_origin_is_replaced_by_the_fold_and_the_old_index_is_kept() {
    if !has_git() { return; }
    let root = repository("noproof");
    let host = fake(&root, false);
    let (local, base, entry) = (blob(&root, "mine\n"), blob(&root, "base\n"), blob(&root, "entry\n"));
    staging(&root, "a.txt", &local, "100644");
    host.receive(INDEX_BASE, host.link(1, &format!("tree {}", tree_from(&root, &[("base.txt", &base)]))));
    host.receive(&key("e.txt"), host.link(2, &format!("100644 {entry}")));
    let stage = Stage::default();
    stage.apply(&Process, &host, None, &no);
    assert_eq!(files(&root, &[]), [format!("100644 {base} base.txt"), format!("100644 {entry} e.txt")]);
    let kept = host.events.borrow().iter().find(|event| event.event == "overwritten").cloned().unwrap();
    assert_eq!((kept.reason.as_deref(), kept.count), (Some("local-stage-replaced"), Some(3)));
    let name = kept.lost.unwrap().replace("lost/", "");
    assert_eq!(files(&root, &[("GIT_INDEX_FILE", root.join(".cache/f/lost").join(&name).to_str().unwrap())]), [format!("100644 {local} a.txt")]);
    assert!(host.queue.borrow().is_empty());
    assert_eq!(stage_health(&root).state, "shared");
}

#[test]
fn a_guarded_stage_publish_prepares_each_blob_once_before_emitting_and_retries_the_same_index() {
    if !has_git() { return; }
    let root = repository("stage-dependencies");
    let host = fake(&root, true);
    let stage = Stage::default();
    let (staged, seen, ready) = (blob(&root, "staged\n"), RefCell::new(Vec::<Vec<String>>::new()), Cell::new(false));
    let prepare = |oids: &[String], _: &[String]| { seen.borrow_mut().push(oids.to_vec()); ready.get() };
    let waiting = |result: Publish| (result.published, result.waiting);
    assert_eq!(waiting(stage.publish(&Process, &host, Some(&prepare), &no)), (0, true));
    staging(&root, "first.txt", &staged, "100644");
    assert_eq!(waiting(stage.publish(&Process, &host, Some(&prepare), &no)), (0, true));
    assert!(seen.borrow().is_empty() && host.manifest.borrow().is_empty());
    let first = stage.publish(&Process, &host, None, &no);
    assert_eq!((first.published, first.base), (1, true));
    let next = blob(&root, "next\n");
    staging(&root, "second.txt", &next, "100644");
    staging(&root, "run.sh", &next, "100755");
    staging(&root, "submodule", &"1".repeat(40), "160000");
    cli(&root, &["update-index", "--force-remove", "--", "first.txt"], None, &[]);
    assert_eq!(waiting(stage.publish(&Process, &host, Some(&prepare), &no)), (0, true));
    assert_eq!(*seen.borrow(), [vec![next.clone()]]);
    assert_eq!(host.manifest.borrow().len(), 1);
    ready.set(true);
    assert_eq!(waiting(stage.publish(&Process, &host, Some(&prepare), &no)), (4, false));
    assert_eq!(host.manifest.borrow()[&key("run.sh")].operation, Operation::Link(format!("100755 {next}")));
    assert_eq!(waiting(stage.publish(&Process, &host, Some(&prepare), &no)), (0, false));
    assert_eq!(seen.borrow().len(), 2);
    cli(&root, &["update-index", "--force-remove", "--", "second.txt"], None, &[]);
    assert_eq!(waiting(stage.publish(&Process, &host, Some(&prepare), &no)), (1, false));
    assert_eq!(seen.borrow().last().unwrap(), &Vec::<String>::new());
    crate::heal::request_rebase(&root).unwrap();
    assert_eq!(waiting(stage.publish(&Process, &host, Some(&prepare), &no)), (0, true));
    assert!(crate::heal::rebase_requested(&root));
    let base = stage.publish(&Process, &host, None, &no);
    assert_eq!((base.published, base.base), (1, true));
    assert!(!crate::heal::rebase_requested(&root));
}

#[test]
fn an_author_stage_is_certified_after_publication_and_a_refused_journal_write_is_retried() {
    if !has_git() { return; }
    let root = repository("stage-journal-retry");
    let host = fake(&root, true);
    let stage = Stage::default();
    let staged = blob(&root, "staged\n");
    host.writable.set(false);
    assert!(!stage.index_certified(&root));
    staging(&root, "first.txt", &staged, "100644");
    assert_eq!(stage.publish(&Process, &host, None, &no), Publish { published: 0, base: false, waiting: true });
    assert!(!stage.index_certified(&root) && host.manifest.borrow().is_empty());
    host.writable.set(true);
    assert_eq!(stage.publish(&Process, &host, None, &no), Publish { published: 1, base: true, waiting: false });
    assert!(stage.index_certified(&root));
    assert_eq!(host.base().unwrap().operation, Operation::Link(format!("tree {}", tree_from(&root, &[("first.txt", &staged)]))));
    staging(&root, "second.txt", &staged, "100644");
    assert!(!stage.index_certified(&root));
    host.writable.set(false);
    assert_eq!(stage.publish(&Process, &host, None, &no), Publish { published: 0, base: false, waiting: true });
    host.writable.set(true);
    assert_eq!(stage.publish(&Process, &host, None, &no), Publish { published: 1, base: false, waiting: false });
    assert!(stage.index_certified(&root));
    assert_eq!(host.manifest.borrow()[&key("second.txt")].operation, Operation::Link(format!("100644 {staged}")));
    assert_eq!(host.attempts.get(), 4);
    assert_eq!(stage.publish(&Process, &host, None, &no), Publish::default());
    let index = fs::OpenOptions::new().write(true).open(root.join(".git/index")).unwrap();
    index.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000)).unwrap();
    assert!(!stage.index_certified(&root));
    assert_eq!(stage.publish(&Process, &host, None, &no), Publish::default());
    assert!(stage.index_certified(&root));
    assert_eq!(host.attempts.get(), 4);
}

#[test]
fn a_locked_author_index_waits_until_its_staged_tree_is_certifiable_and_keeps_the_lock() {
    if !has_git() { return; }
    let root = repository("stage-lock-retry");
    let host = fake(&root, true);
    let stage = Stage::default();
    staging(&root, "first.txt", &blob(&root, "staged\n"), "100644");
    assert_eq!(stage.publish(&Process, &host, None, &no).published, 1);
    let late = blob(&root, "late\n");
    staging(&root, "second.txt", &late, "100644");
    let lock = root.join(".git/index.lock");
    let object = root.join(".git/objects").join(&late[..2]).join(&late[2..]);
    let bytes = fs::read(&object).unwrap();
    fs::write(&lock, "held").unwrap();
    fs::remove_file(&object).unwrap();
    assert_eq!(stage.publish(&Process, &host, None, &no), Publish { published: 0, base: false, waiting: true });
    assert!(!host.manifest.borrow().contains_key(&key("second.txt")));
    assert_eq!(fs::read_to_string(&lock).unwrap(), "held");
    fs::write(&object, bytes).unwrap();
    assert_eq!(stage.publish(&Process, &host, None, &no), Publish { published: 1, base: false, waiting: false });
    assert_eq!(fs::read_to_string(&lock).unwrap(), "held");
}

#[test]
fn a_missing_index_is_restored_from_the_registers_without_publishing_a_delete() {
    if !has_git() { return; }
    let root = repository("restore");
    let host = fake(&root, true);
    let stage = Stage::default();
    staging(&root, "a.txt", &blob(&root, "a\n"), "100644");
    staging(&root, "d/b.txt", &blob(&root, "b\n"), "100644");
    stage.publish(&Process, &host, None, &no);
    let (before, count) = (files(&root, &[]), host.manifest.borrow().len());
    fs::remove_file(root.join(".git/index")).unwrap();
    stage.publish(&Process, &host, None, &no);
    assert_eq!(files(&root, &[]), before);
    assert_eq!(host.manifest.borrow().len(), count);
    assert_eq!(host.said("index-missing"), 1);
}

#[test]
fn unmerged_entries_are_reported_never_published_and_sharing_resumes_after_they_are_resolved() {
    if !has_git() { return; }
    let root = repository("unmerged");
    let host = fake(&root, true);
    let stage = Stage::default();
    let (one, two, three) = (blob(&root, "1\n"), blob(&root, "2\n"), blob(&root, "3\n"));
    staging(&root, "a.txt", &one, "100644");
    stage.publish(&Process, &host, None, &no);
    cli(&root, &["update-index", "--index-info"], Some(&format!("100644 {one} 1\tu.txt\n100644 {two} 2\tu.txt\n100644 {three} 3\tu.txt\n")), &[]);
    assert_eq!(crate::heal::unmerged(&Process, &root, &no), 3);
    assert!(!stage.index_certified(&root));
    let count = host.manifest.borrow().len();
    assert_eq!(stage.publish(&Process, &host, None, &no), Publish::default());
    assert_eq!(stage_health(&root).reason.as_deref(), Some("unmerged"));
    assert_eq!(host.manifest.borrow().len(), count);
    cli(&root, &["update-index", "--force-remove", "--", "u.txt"], None, &[]);
    staging(&root, "u.txt", &two, "100644");
    assert_eq!(stage.publish(&Process, &host, None, &no).published, 1);
    assert_eq!(stage_health(&root).state, "shared");
}

#[test]
fn a_member_that_needs_the_archivists_tree_names_it_retries_within_the_bound_and_follows_when_it_arrives() {
    if !has_git() { return; }
    let (archivist, root) = (repository("named-archivist"), repository("named-member"));
    let host = fake(&root, false);
    let stage = Stage::default();
    let oid = blob(&archivist, "x\n");
    blob(&root, "x\n");
    let tree = tree_from(&archivist, &[("x.txt", &oid)]);
    host.receive(INDEX_BASE, host.link(1, &format!("tree {tree}")));
    for _ in 0..8 { host.clock.set(host.clock.get() + 40_000); stage.apply(&Process, &host, None, &no); }
    let health = stage_health(&root);
    assert_eq!((health.state.as_str(), health.reason.as_deref(), health.waiting_for.clone()), ("waiting", Some("objects-missing"), vec![tree.clone()]));
    assert_eq!(host.said("objects-missing"), 1);
    for attempts in 1..=64 { assert!(crate::stage_retry_delay(attempts) <= 30_000); }
    let object = format!(".git/objects/{}/{}", &tree[..2], &tree[2..]);
    fs::create_dir_all(root.join(".git/objects").join(&tree[..2])).unwrap();
    fs::write(root.join(&object), fs::read(archivist.join(&object)).unwrap()).unwrap();
    host.clock.set(host.clock.get() + 40_000);
    stage.apply(&Process, &host, None, &no);
    assert_eq!((stage_health(&root).state.as_str(), stage_health(&root).reason), ("shared", None));
    assert_eq!(files(&root, &[]), [format!("100644 {oid} x.txt")]);
    let _ = Run::default();
}

#[test]
fn a_stage_record_names_at_most_eight_waiting_objects_and_refuses_a_malformed_name() {
    if !has_git() { return; }
    let root = repository("named-many");
    let host = fake(&root, false);
    let stage = Stage::default();
    let late: Vec<String> = (0..12).map(|index| cli(&root, &["hash-object", "--stdin"], Some(&format!("late {index}\n")), &[]).trim().to_owned()).collect();
    host.receive(INDEX_BASE, host.link(1, &format!("tree {}", tree_from(&root, &[("base.txt", &blob(&root, "base\n"))]))));
    stage.apply(&Process, &host, None, &no);
    for (index, oid) in late.iter().enumerate() { host.receive(&key(&format!("late-{index}.txt")), host.link(2 + index as u64, &format!("100644 {oid}"))); }
    host.clock.set(host.clock.get() + 40_000);
    stage.apply(&Process, &host, None, &no);
    let mut sorted = late.clone();
    sorted.sort();
    assert_eq!(stage_health(&root).waiting_for, sorted[..8]);
    let record = root.join(".cache/f/git-index.json");
    let mut value: serde_json::Value = serde_json::from_str(&fs::read_to_string(&record).unwrap()).unwrap();
    value["waitingFor"] = serde_json::json!(["not an object id"]);
    fs::write(&record, value.to_string()).unwrap();
    assert_eq!((stage_health(&root).state.as_str(), stage_health(&root).reason), ("shared", None));
}

#[test]
fn verify_follows_the_fold_and_the_stage_objects_name_the_loose_files_of_an_incremental_apply() {
    if !has_git() { return; }
    let root = repository("verify");
    let host = fake(&root, true);
    let stage = Stage::default();
    assert!(stage.verify(&Process, &host, &no).skipped);
    let one = blob(&root, "1\n");
    staging(&root, "a.txt", &one, "100644");
    stage.publish(&Process, &host, None, &no);
    let ok = stage.verify(&Process, &host, &no);
    assert!(ok.ok && !ok.skipped && ok.expected == ok.actual && ok.expected.is_some());
    staging(&root, "b.txt", &one, "100644");
    let bad = stage.verify(&Process, &host, &no);
    assert!(!bad.ok && bad.expected != bad.actual);
    let pending = BTreeMap::from([(key("b.txt"), Register { hlc: stamp(900, "g1-server"), operation: Operation::Link(format!("100644 {one}")) }), (key("gone"), Register { hlc: stamp(901, "g1-server"), operation: Operation::Delete })]);
    assert_eq!(stage_objects_for_apply(&host, &pending), Some(BTreeSet::from([format!(".git/objects/{}/{}", &one[..2], &one[2..])])));
    assert_eq!(stage_objects_for_apply(&host, &BTreeMap::from([(INDEX_BASE.to_owned(), host.base().unwrap())])), None);
    assert_eq!(stage_objects_for_apply(&host, &BTreeMap::new()), None);
    let strange = BTreeMap::from([(key("x"), Register { hlc: stamp(902, "g1-other"), operation: Operation::Delete })]);
    assert_eq!(stage_objects_for_apply(&host, &strange), None);
    assert!(!index_signature(&root).is_empty());
}

#[test]
fn the_git_state_reports_head_commit_and_the_stage_tree_and_names_why_it_cannot() {
    if !has_git() { return; }
    let root = repository("state");
    let stage = Stage::default();
    let unborn = stage.git_state(&Process, &root, Observer::Write, &no);
    assert_eq!((unborn.present, unborn.head.as_deref(), unborn.commit.clone(), unborn.observation), (true, Some("refs/heads/main"), None, None));
    assert!(unborn.index_tree.is_some());
    let one = blob(&root, "1\n");
    staging(&root, "a.txt", &one, "100644");
    let staged = stage.git_state(&Process, &root, Observer::Observe, &no);
    assert_eq!(staged.index_tree, Some(cli(&root, &["write-tree"], None, &[]).trim().to_owned()));
    cli(&root, &["commit", "-q", "-m", "x"], None, &[]);
    let committed = stage.git_state(&Process, &root, Observer::Write, &no);
    assert_eq!(committed.commit.unwrap(), cli(&root, &["rev-parse", "HEAD"], None, &[]).trim());
    fs::remove_file(root.join(".git/index")).unwrap();
    assert_eq!(stage.git_state(&Process, &root, Observer::Write, &no).observation, Some("index-missing"));
    let empty = crate::tests::scratch("no-git");
    assert_eq!(stage.git_state(&Process, &empty, Observer::Write, &no).present, false);
}

fn loose_objects(root: &Path) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for fan in fs::read_dir(root.join(".git/objects")).unwrap().flatten() {
        let name = fan.file_name().to_string_lossy().into_owned();
        if name.len() != 2 || !name.bytes().all(|byte| byte.is_ascii_hexdigit()) { continue; }
        for file in fs::read_dir(fan.path()).unwrap().flatten() { found.insert(format!("{name}{}", file.file_name().to_string_lossy())); }
    }
    found
}

#[test]
fn a_member_adopting_the_archivists_stage_writes_no_object_below_git_publishes_none_and_reads_the_archivists_tree_while_the_archivist_keeps_writing_real_trees() {
    if !has_git() { return; }
    let (server, root) = (repository("leaves-server"), repository("leaves-member"));
    let (base, entry) = (blob(&root, "base\n"), blob(&root, "entry\n"));
    blob(&server, "base\n");
    blob(&server, "entry\n");
    let base_tree = tree_from(&root, &[("d/e/base.txt", &base)]);
    let expected = tree_from(&server, &[("d/e/base.txt", &base), ("d/e/f/entry.txt", &entry)]);
    let host = fake(&root, false);
    host.receive(INDEX_BASE, host.link(1, &format!("tree {base_tree}")));
    host.receive(&key("d/e/f/entry.txt"), host.link(2, &format!("100644 {entry}")));
    let (held, stage) = (loose_objects(&root), Stage::default());
    stage.apply(&Process, &host, None, &no);
    assert_eq!(files(&root, &[]), [format!("100644 {base} d/e/base.txt"), format!("100644 {entry} d/e/f/entry.txt")]);
    assert_eq!(loose_objects(&root), held);
    assert_eq!(stage.git_state(&Process, &root, Observer::Observe, &no).index_tree.as_deref(), Some(expected.as_str()));
    assert!(stage.verify(&Process, &host, &no).ok);
    assert_eq!(stage.publish(&Process, &host, None, &no).published, 0);
    assert_eq!(loose_objects(&root), held);
    assert!(root.join(".cache/f/observed").join(&expected[..2]).join(&expected[2..]).is_file());
    let kind = Process.run(&root, &["cat-file", "-t", &expected], &Run::default(), &no).unwrap();
    assert_eq!(String::from_utf8_lossy(&kind.out).trim(), "tree");
    assert_eq!(plumbing::diff_tree(&Process, &root, None, &expected, &no).unwrap().iter().map(|change| change.path.clone()).collect::<Vec<_>>(), ["d/e/base.txt", "d/e/f/entry.txt"]);
    let (author, before) = (fake(&server, true), loose_objects(&server));
    staging(&server, "d/x.txt", &blob(&server, "x\n"), "100644");
    assert!(Stage::default().publish(&Process, &author, None, &no).base);
    assert!(loose_objects(&server).len() > before.len());
}
