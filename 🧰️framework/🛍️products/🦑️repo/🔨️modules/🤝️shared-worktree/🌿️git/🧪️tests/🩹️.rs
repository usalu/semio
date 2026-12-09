//! 🩹️ The healing, guard and view-process tests of the git module against real git, with a fake runner for the order of the broken-root verdicts.

use crate::{guards::{git_guards, spelling, volume, GuardOptions}, heal::{self, Broken}, observe::{self, Change}, runner::{Outcome, Process, Run, Runner}, tests::{cli, has_git, no, repository, scratch}};
use std::{cell::RefCell, fs, path::Path};

fn put(root: &Path, name: &str, text: &str) { let file = root.join(name); fs::create_dir_all(file.parent().unwrap()).unwrap(); fs::write(file, text).unwrap(); }

fn committed() -> std::path::PathBuf {
    let root = repository("heal");
    put(&root, "a.txt", "a\n");
    cli(&root, &["add", "a.txt"], None, &[]);
    cli(&root, &["commit", "-q", "-m", "initial"], None, &[]);
    root
}

struct Script { answers: RefCell<Vec<Option<Outcome>>>, seen: RefCell<Vec<Vec<String>>> }

impl Runner for Script {
    fn run(&self, _: &Path, args: &[&str], _: &Run<'_>, _: &dyn Fn() -> bool) -> Option<Outcome> {
        self.seen.borrow_mut().push(args.iter().map(|arg| (*arg).to_owned()).collect());
        self.answers.borrow_mut().remove(0)
    }
}

fn say(code: i32, out: &str) -> Option<Outcome> { Some(Outcome { code, out: out.as_bytes().to_vec(), err: String::new() }) }

#[test]
fn the_broken_verdicts_follow_the_order_git_meets_them() {
    let root = scratch("broken");
    assert_eq!(heal::git_broken(&Process, &root, &no), None);
    fs::create_dir_all(root.join(".git")).unwrap();
    assert_eq!(heal::git_broken(&Process, &root, &no), Some(Broken::HeadUnreadable));
    fs::write(root.join(".git").join("HEAD"), "ref: refs/heads/main\n").unwrap();
    let tip = "a".repeat(40);
    let step = |answers: Vec<Option<Outcome>>| heal::git_broken(&Script { answers: RefCell::new(answers), seen: RefCell::new(Vec::new()) }, &root, &no);
    assert_eq!(step(vec![say(128, "")]), Some(Broken::ConfigUnreadable));
    assert_eq!(step(vec![say(1, ""), say(1, "")]), Some(Broken::HeadUnresolvable));
    assert_eq!(step(vec![say(1, ""), say(0, "nope\n")]), Some(Broken::HeadUnresolvable));
    assert_eq!(step(vec![say(0, "false\n"), say(0, &format!("{tip}\n")), say(1, "")]), Some(Broken::TipMissing));
    assert_eq!(step(vec![say(0, "false\n"), say(0, &format!("{tip}\n")), say(0, "")]), Some(Broken::IndexMissing));
    fs::write(root.join(".git").join("index"), "").unwrap();
    assert_eq!(step(vec![say(0, "false\n"), say(0, &format!("{tip}\n")), say(0, "")]), None);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_config_git_cannot_parse_is_replaced_by_a_minimal_one_and_kept_in_lost() {
    if !has_git() { return; }
    let root = committed();
    let config = root.join(".git").join("config");
    fs::write(&config, "[core\n\tbare = =\n").unwrap();
    assert_eq!(heal::git_broken(&Process, &root, &no), Some(Broken::ConfigUnreadable));
    assert!(heal::repair_git_config(&Process, &root, 1_700_000_000_123, &no));
    assert_eq!(heal::git_broken(&Process, &root, &no), None);
    assert_eq!(fs::read_to_string(root.join(".cache/f/lost/1700000000123-git-config/config")).unwrap(), "[core\n\tbare = =\n");
    let text = fs::read_to_string(&config).unwrap();
    assert!(text.contains("repositoryformatversion = 0") && text.contains("bare = false") && text.contains("autocrlf"));
    assert_eq!(cli(&root, &["rev-parse", "HEAD"], None, &[]).trim().len(), 40);
    let sound = fs::read_to_string(&config).unwrap();
    assert!(!heal::repair_git_config(&Process, &root, 1, &no));
    assert_eq!(fs::read_to_string(&config).unwrap(), sound);
    fs::remove_file(&config).unwrap();
    assert!(!heal::repair_git_config(&Process, &root, 2, &no));
    assert!(!config.exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn info_exclude_rules_are_emptied_kept_once_and_the_pins_are_set_once() {
    if !has_git() { return; }
    let root = committed();
    put(&root, ".git/info/exclude", "# comment\nscratch/\n*.sample\n");
    put(&root, "b.sample", "x\n");
    assert!(!cli(&root, &["status", "--porcelain"], None, &[]).contains("b.sample"));
    let changed = heal::normalise_git_config(&Process, &root, "linux", &no);
    assert!(changed.contains(&"info/exclude".to_owned()) && changed.contains(&"core.eol".to_owned()) && changed.contains(&"index.version".to_owned()), "{changed:?}");
    assert!(cli(&root, &["status", "--porcelain"], None, &[]).contains("b.sample"));
    let kept: Vec<_> = fs::read_dir(root.join(".cache/f/lost")).unwrap().filter_map(|entry| entry.ok()).filter(|entry| entry.file_name().to_string_lossy().ends_with("-info-exclude")).collect();
    assert_eq!(kept.len(), 1);
    assert_eq!(fs::read_to_string(kept[0].path()).unwrap(), "# comment\nscratch/\n*.sample\n");
    assert_eq!(cli(&root, &["config", "--local", "core.eol"], None, &[]).trim(), "lf");
    assert!(heal::normalise_git_config(&Process, &root, "linux", &no).iter().all(|name| name != "info/exclude"));
    assert!(heal::normalise_git_config(&Process, &scratch("none"), "linux", &no).is_empty());
    cli(&root, &["config", "--local", "commit.template", "/outside/template"], None, &[]);
    assert!(heal::normalise_git_config(&Process, &root, "linux", &no).contains(&"commit.template".to_owned()));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_shallow_boundary_over_present_history_is_removed_and_one_over_absent_history_stays() {
    if !has_git() { return; }
    let root = committed();
    for name in ["b", "c"] { put(&root, &format!("{name}.txt"), &format!("{name}\n")); cli(&root, &["add", "-A"], None, &[]); cli(&root, &["commit", "-q", "-m", name], None, &[]); }
    let tip = cli(&root, &["rev-parse", "HEAD"], None, &[]).trim().to_owned();
    let shallow = root.join(".git").join("shallow");
    fs::write(&shallow, format!("{tip}\n")).unwrap();
    assert_eq!(cli(&root, &["rev-list", "--count", "HEAD"], None, &[]).trim(), "1");
    assert!(heal::repair_git_shallow(&Process, &root, 1_700_000_000_456, &no));
    assert!(!shallow.exists());
    assert_eq!(fs::read_to_string(root.join(".cache/f/lost/1700000000456-git-shallow/shallow")).unwrap(), format!("{tip}\n"));
    assert_eq!(cli(&root, &["rev-list", "--count", "HEAD"], None, &[]).trim(), "3");
    assert!(!heal::repair_git_shallow(&Process, &root, 2, &no));
    fs::write(&shallow, format!("{}\n", "0".repeat(40))).unwrap();
    assert!(!heal::repair_git_shallow(&Process, &root, 3, &no));
    assert!(shallow.exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn tracked_entries_crlf_scripts_unmerged_and_the_rebase_request() {
    if !has_git() { return; }
    let root = committed();
    put(&root, "ok.sh", "#!/bin/sh\n");
    put(&root, "dos.sh", "#!/bin/sh\r\n");
    put(&root, "dos.txt", "x\r\n");
    cli(&root, &["add", "-A"], None, &[]);
    let tracked = heal::tracked_entries(&Process, &root, &no).unwrap();
    assert_eq!(tracked.iter().map(|entry| entry.path.as_str()).collect::<Vec<_>>(), ["a.txt", "dos.sh", "dos.txt", "ok.sh"]);
    assert!(tracked.iter().all(|entry| entry.oid.is_empty()));
    assert_eq!(heal::crlf_scripts(&Process, &root, &no), Some(vec!["dos.sh".to_owned()]));
    assert_eq!(heal::unmerged(&Process, &root, &no), 0);
    assert!(heal::tracked_entries(&Process, &scratch("nogit"), &no).is_none());
    assert!(!heal::rebase_requested(&root));
    heal::request_rebase(&root).unwrap();
    assert!(heal::rebase_requested(&root));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn unmerged_entries_are_counted_by_their_stages() {
    if !has_git() { return; }
    let root = committed();
    cli(&root, &["checkout", "-q", "-b", "other"], None, &[]);
    put(&root, "a.txt", "other\n");
    cli(&root, &["commit", "-q", "-am", "other"], None, &[]);
    cli(&root, &["checkout", "-q", "main"], None, &[]);
    put(&root, "a.txt", "main\n");
    cli(&root, &["commit", "-q", "-am", "main"], None, &[]);
    let merge = std::process::Command::new("git").args(["merge", "other"]).current_dir(&root).env("GIT_CONFIG_GLOBAL", "/dev/null").output().unwrap();
    assert!(!merge.status.success());
    assert_eq!(heal::unmerged(&Process, &root, &no), 3);
    assert_eq!(heal::tracked_entries(&Process, &root, &no).unwrap().iter().filter(|entry| entry.path == "a.txt").count(), 1);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_spelling_check_names_absent_paths_and_their_variants() {
    let root = scratch("spelling");
    for name in ["present.txt", "foo.txt", "dir/x.txt", "cafe\u{301}.txt"] { put(&root, name, ""); }
    let found = spelling(&root, &["present.txt", "Foo.txt", "gone.txt", "Dir/x.txt", "dir/X.txt", "caf\u{e9}.txt"].map(str::to_owned));
    let insensitive = volume(&root).case_insensitive;
    assert_eq!(insensitive, cfg!(any(target_os = "macos", windows)));
    if insensitive {
        assert_eq!(found.absent, ["Foo.txt", "gone.txt", "Dir/x.txt", "dir/X.txt", "caf\u{e9}.txt"]);
    } else {
        assert_eq!(found.absent, ["Foo.txt", "gone.txt", "Dir/x.txt", "dir/X.txt", "caf\u{e9}.txt"]);
    }
    assert_eq!(found.variants, ["Foo.txt", "Dir/x.txt", "dir/X.txt", "caf\u{e9}.txt"]);
    assert_eq!(found.composed, ["caf\u{e9}.txt"]);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_guards_count_what_makes_a_machine_see_something_else() {
    if !has_git() { return; }
    let root = repository("guards");
    put(&root, ".gitignore", "Backup/\n*.log\n");
    for name in ["a.txt", "run.sh", "kept.log", "CON.txt"] { put(&root, name, "x\n"); }
    put(&root, &format!("{}/{}/f.txt", "d".repeat(120), "e".repeat(120)), "x\n");
    #[cfg(unix)]
    std::os::unix::fs::symlink("/etc", root.join("abs")).unwrap();
    cli(&root, &["add", "-f", "-A"], None, &[]);
    cli(&root, &["commit", "-q", "-m", "initial"], None, &[]);
    #[cfg(unix)]
    fs::set_permissions(root.join("run.sh"), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    put(&root, "backup/x.txt", "x\n");
    put(&root, "Backup/hidden.txt", "x\n");
    put(&root, ".git/info/exclude", "# comment\n\nscratch/\n");
    let options = GuardOptions { platform: Some("win32".into()), long_paths: Some(false), modeless: Some(false) };
    let guards = git_guards(&Process, &root, &options, &no).unwrap();
    assert_eq!(guards.pins, crate::pins_hash());
    assert!(guards.version.is_some_and(|version| version.chars().next().is_some_and(|first| first.is_ascii_digit())));
    assert_eq!((guards.info_exclude, guards.tracked_ignored, guards.over_budget, guards.case_mismatch), (1, 1, 1, 0));
    assert_eq!(guards.case_ignore, 1);
    #[cfg(unix)]
    assert_eq!((guards.tracked_refused, guards.mode_mismatch), (2, Some(1)));
    assert!(guards.samples.contains(&"refused CON.txt".to_owned()));
    #[cfg(unix)]
    assert!(guards.samples.contains(&"unsafe-link abs".to_owned()) && guards.samples.contains(&"mode run.sh".to_owned()));
    assert_eq!(git_guards(&Process, &root, &GuardOptions { platform: Some("win32".into()), long_paths: Some(true), modeless: None }, &no).unwrap().over_budget, 0);
    assert_eq!(git_guards(&Process, &root, &GuardOptions { platform: Some("win32".into()), long_paths: Some(true), modeless: Some(true) }, &no).unwrap().mode_mismatch, None);
    assert!(git_guards(&Process, &scratch("no-repository"), &GuardOptions::default(), &no).is_none());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_view_reads_the_status_and_the_delta_equals_a_full_read() {
    if !has_git() { return; }
    let root = repository("view");
    for name in ["keep.txt", "mod.txt", "gone.txt", "dir/in.txt"] { put(&root, name, "1\n"); }
    cli(&root, &["add", "-A"], None, &[]);
    cli(&root, &["commit", "-q", "-m", "initial"], None, &[]);
    let clean = observe::git_view(&Process, &root, &no).unwrap();
    assert!(clean.lines.is_empty());
    let mut tree = cli(&root, &["write-tree"], None, &[]).trim().to_owned();
    let mut view = clean;
    let steps: [(&str, Vec<&str>, bool); 4] = [("mod", vec!["mod.txt"], false), ("new", vec!["new.txt", "dir/more.txt"], false), ("stage", vec!["mod.txt"], true), ("remove", vec!["gone.txt"], false)];
    for (step, paths, restage) in steps {
        match step {
            "mod" => put(&root, "mod.txt", "2\n"),
            "new" => { put(&root, "new.txt", "n\n"); put(&root, "dir/more.txt", "m\n"); }
            "stage" => { cli(&root, &["add", "mod.txt"], None, &[]); }
            _ => fs::remove_file(root.join("gone.txt")).unwrap(),
        }
        let after = cli(&root, &["write-tree"], None, &[]).trim().to_owned();
        let change = Change { paths: paths.iter().map(|path| (*path).to_owned()).collect(), restage: restage.then(|| (Some(tree.clone()), Some(after.clone()))) };
        tree = after;
        let next = observe::git_view_delta(&Process, &root, &view, &change, &no).unwrap();
        let full = observe::git_view(&Process, &root, &no).unwrap();
        assert_eq!((next.lines.clone(), next.digest.clone(), next.stage.clone()), (full.lines, full.digest, full.stage), "{step}");
        view = next;
    }
    assert!(observe::git_view_delta(&Process, &root, &view, &Change { paths: vec!["sub/.gitignore".into()], restage: None }, &no).is_none());
    assert!(observe::git_view_delta(&Process, &root, &view, &Change { paths: (0..20_001).map(|index| format!("p{index}")).collect(), restage: None }, &no).is_none());
    assert_eq!(observe::git_view_delta(&Process, &root, &view, &Change { paths: vec![".git/index".into(), ".git/HEAD".into()], restage: None }, &no), Some(view.clone()));
    assert!(observe::git_view(&Process, &scratch("nogit"), &no).is_none());
    let _ = fs::remove_dir_all(root);
}
