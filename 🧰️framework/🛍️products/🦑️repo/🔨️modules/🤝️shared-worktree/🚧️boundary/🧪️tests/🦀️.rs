//! 🧪️ Runs the language-agnostic vectors `🧫️fixtures/🔣️.json` and `🧫️fixtures/normalize.json` (both also run against the TypeScript twin), the NFC tables against the reference ICU output, the checked hash under replacement, modification and cancellation, and the scanner on real trees.

use super::{fold::fold_name, hash::{hash_file, hash_file_checked, HashError, CHUNK_BYTES, IDENTITY_BYTES}, ignore::{case_dependent_ignores, Ignore, IgnoreRules}, normalize::{is_nfc, nfc}, policy::{absolute_units, git_private, git_shared, link_refusal, litter_path, local_only_path, local_only_refusal, path_budget, refuse_path, shared, Language, Refusal, PATH_LIMIT_UNITS}, scan::{scan_shared, Kind, ScanError, Walker}};
use serde_json::Value;
use std::{cell::{Cell, RefCell}, fs, io::Write, path::{Path, PathBuf}};

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("replica-boundary-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

fn repository_text() -> String {
    let mut directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    loop {
        if directory.join(".gitignore").is_file() && directory.join(".git").exists() { return fs::read_to_string(directory.join(".gitignore")).unwrap(); }
        assert!(directory.pop(), "the repository .gitignore was not found");
    }
}

fn put(root: &Path, relative: &str, content: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

fn no() -> bool { false }

#[test]
fn the_gitignore_vectors_agree_with_the_oracle_groups() {
    for group in fixture()["ignore"].as_array().unwrap() {
        let text = if group["source"] == "repository" { repository_text() } else { group["lines"].as_array().unwrap().iter().map(|line| line.as_str().unwrap()).collect::<Vec<_>>().join("\n") };
        let ignore = Ignore::compile(&text, false);
        for row in group["cases"].as_array().unwrap() {
            assert_eq!(ignore.ignores(row["path"].as_str().unwrap(), row["directory"].as_bool().unwrap()), row["ignored"].as_bool().unwrap(), "{} {} directory={}", group["name"], row["path"], row["directory"]);
        }
    }
}

#[test]
fn a_pattern_that_ends_in_literals_is_refused_by_its_tail_and_matched_with_reused_buffers() {
    let sensitive = Ignore::compile("*.log\nbuild-*-out\n/a/*b\\*\n", false);
    let insensitive = Ignore::compile("*.LOG\nBuild-*-Out\n", true);
    for _ in 0..3 {
        assert!(sensitive.ignores("x/y/z.log", false) && sensitive.ignores("build--out", false) && sensitive.ignores("a/xb*", false));
        assert!(!sensitive.ignores("z.logs", false) && !sensitive.ignores("z.LOG", false) && !sensitive.ignores("build-x-ou", false) && !sensitive.ignores("a/xb", false) && !sensitive.ignores("a/xbq", false));
        assert!(insensitive.ignores("deep/z.log", false) && insensitive.ignores("BUILD-1-OUT", false) && !insensitive.ignores("z.logx", false) && !insensitive.ignores("b-1-out", false));
    }
}

#[test]
fn the_digest_line_endings_and_trailing_slash_behave_like_the_twin() {
    assert_eq!(Ignore::compile("", false).digest(), semio_framework_hash::sha256_hex(b""));
    assert_ne!(Ignore::compile("a\n", false).digest(), Ignore::compile("a\r\n", false).digest());
    let ignore = Ignore::compile("build/\r\n*.log\r\n", false);
    assert!(ignore.ignores("x/build", true) && ignore.ignores("x/build/", true) && ignore.ignores("a.log", false) && !ignore.ignores("a.txt", false));
    let anchored = Ignore::compile("node_modules\n*.log\n/out/\n", false);
    assert!(anchored.child("d0/keep.log", false) && !anchored.child("d0/keep.txt", false) && anchored.child("out", true) && !anchored.child("sub/out", true));
}

#[test]
fn the_whole_repository_file_compiles_and_stays_fast_on_many_paths() {
    let ignore = Ignore::compile(&repository_text(), false);
    let ignored = (0..20000).filter(|i| ignore.ignores(&format!("dir{}/sub{}/file{i}.ts", i % 97, i % 13), false)).count();
    assert_eq!(ignored, 0);
    let decisions = (20000 + 97 * 13 + 97) as u64;
    let bound = decisions * ignore.rule_count() as u64;
    assert!(ignore.candidates() <= bound, "{} rule tries exceed one try of every rule per distinct name or directory ({bound})", ignore.candidates());
}

#[test]
fn a_rule_that_depends_on_case_is_reported_where_the_two_verdicts_first_differ() {
    let paths = |rows: &[&str]| rows.iter().map(|row| (*row).to_owned()).collect::<Vec<_>>();
    let text = "Backup/\n*.LOG\n/Out\n";
    assert_eq!(case_dependent_ignores(text, &paths(&["backup/x.txt", "Backup/y.txt", "src/a.log", "src/a.txt", "out", "Out", "deep/out"]), &no).unwrap(), ["backup", "out", "src/a.log"]);
    assert!(case_dependent_ignores(text, &paths(&["src/a.txt", "a.TXT"]), &no).unwrap().is_empty());
}

#[test]
fn the_fold_vectors_and_the_fold_table_hold() {
    for row in fixture()["folds"].as_array().unwrap() {
        assert_eq!(fold_name(row["a"].as_str().unwrap()) == fold_name(row["b"].as_str().unwrap()), row["same"].as_bool().unwrap(), "{} {} {}", row["a"], row["b"], row["note"]);
    }
    let table: Value = serde_json::from_str(include_str!("../../../../../../🔨️modules/📁️filesystem/📂️paths/🔤️fold/🔣️.json")).unwrap();
    for row in table["map"].as_array().unwrap() {
        let (point, folded) = (char::from_u32(row[0].as_u64().unwrap() as u32).unwrap().to_string(), row[1].as_str().unwrap());
        assert_eq!(fold_name(&point), folded);
        assert_eq!(fold_name(folded), folded);
    }
    for (left, right) in [("Case.txt", "case.txt"), ("ας.txt", "ασ.txt"), ("Σ.txt", "ς.txt"), ("Straße", "STRASSE"), ("É.md", "é.md")] { assert_eq!(fold_name(left), fold_name(right), "{left} {right}"); }
    for (left, right) in [("a.txt", "b.txt"), ("a.txt", "a.txt "), ("i", "İ"), ("ab", "a b")] { assert_ne!(fold_name(left), fold_name(right), "{left} {right}"); }
}

#[test]
fn nfc_reproduces_every_vector_of_the_reference_runtime() {
    let vectors: Value = serde_json::from_str(include_str!("🧫️fixtures/normalize.json")).unwrap();
    let cases = vectors["cases"].as_array().unwrap();
    assert!(cases.len() > 1000);
    for case in cases {
        let (input, wanted) = (case[0].as_str().unwrap(), case[1].as_str().unwrap());
        assert_eq!(nfc(input), wanted, "{:?}", input.chars().map(|c| c as u32).collect::<Vec<_>>());
        assert_eq!(nfc(wanted), wanted);
    }
    assert_eq!(nfc("\u{ac00}\u{11a8}"), "\u{ac01}");
    assert_eq!(nfc("\u{1100}\u{1161}\u{11a8}"), "\u{ac01}");
}

#[test]
fn a_text_is_nfc_exactly_when_normalizing_it_changes_nothing_and_judging_a_large_manifest_of_emoji_paths_stays_linear() {
    let vectors: Value = serde_json::from_str(include_str!("🧫️fixtures/normalize.json")).unwrap();
    for case in vectors["cases"].as_array().unwrap() { for text in [case[0].as_str().unwrap(), case[1].as_str().unwrap()] { assert_eq!(is_nfc(text), nfc(text) == text, "{:?}", text.chars().map(|c| c as u32).collect::<Vec<_>>()); } }
    for point in (0..0x11_0000u32).filter_map(char::from_u32) { let text = point.to_string(); assert_eq!(is_nfc(&text), nfc(&text) == text, "{:04x}", point as u32); }
    assert!(is_nfc("🧰\u{fe0f}framework/🛍\u{fe0f}products") && !is_nfc("e\u{301}") && !is_nfc("\u{1100}\u{1161}"));
    let ignore = Ignore::compile("", false);
    let started = std::time::Instant::now();
    let kept = (0..100_000u32).filter(|index| { let path = format!("🧰\u{fe0f}framework/🛍\u{fe0f}products/🦑\u{fe0f}repo/🔨\u{fe0f}modules/🤝\u{fe0f}shared-worktree/🔁\u{fe0f}replica/dir{}/file{index}.rs", index % 900); shared(&path, false, &ignore) }).count();
    assert_eq!(kept, 100_000);
    assert!(started.elapsed() < std::time::Duration::from_secs(4), "{} ms for 100000 emoji paths: judging a path must not normalize it again (it was 160 microseconds a path, 16 s here)", started.elapsed().as_millis());
}

#[test]
fn the_path_policy_vectors_hold() {
    for row in fixture()["paths"].as_array().unwrap() {
        let path = format!("{}{}", row["path"].as_str().unwrap().repeat(row["times"].as_u64().unwrap_or(1) as usize), row["suffix"].as_str().unwrap_or(""));
        assert_eq!(refuse_path(&path).map(Refusal::name), row["refusal"].as_str(), "{:?}", row["path"]);
    }
    for row in fixture()["links"].as_array().unwrap() {
        assert_eq!(link_refusal(row["path"].as_str().unwrap(), row["target"].as_str().unwrap()).map(Refusal::name), row["refusal"].as_str(), "{} -> {}", row["path"], row["target"]);
    }
    let ignore = Ignore::compile("", false);
    for row in fixture()["git"].as_array().unwrap() {
        let (path, wanted) = (row["path"].as_str().unwrap(), row["shared"].as_bool().unwrap());
        assert_eq!(git_shared(path), wanted, "{path}");
        assert_eq!(shared(path, false, &ignore), wanted && !path.contains("/.git/"), "{path}");
        assert_eq!(git_private(path), !wanted && (path == ".git" || path.starts_with(".git/")), "{path}");
    }
    for row in fixture()["localOnly"].as_array().unwrap() {
        let path = row["path"].as_str().unwrap();
        assert_eq!(local_only_path(path), row["localOnly"].as_bool().unwrap(), "{path}: {}", row["note"]);
        if row["localOnly"].as_bool().unwrap() { assert!(!shared(path, false, &ignore), "{path}"); }
    }
    for row in fixture()["litter"].as_array().unwrap() {
        let path = row["path"].as_str().unwrap();
        assert_eq!(litter_path(path), row["litter"].as_bool().unwrap(), "{path}: {}", row["note"]);
        if row["litter"].as_bool().unwrap() { assert!(!shared(path, false, &ignore), "{path}"); }
    }
}

#[test]
fn shared_combines_ignore_git_and_the_path_policy() {
    let ignore = Ignore::compile("*.log\n", false);
    for (path, wanted) in [("src/a.ts", true), ("src/a.log", false), (".git/config", false), (".git/index", false), (".git/refs/heads/main", true), (".git/index.lock", false), (".git/info/exclude", false), ("sub/.git/config", false), ("src/con.ts", false), (".gitignore", true)] {
        assert_eq!(shared(path, false, &ignore), wanted, "{path}");
    }
}

#[test]
fn device_names_budgets_and_refusal_texts() {
    for name in ["COM\u{b9}", "com\u{b2}.txt", "Lpt\u{b3}.tar.gz", "NUL.", "aux", "Con .txt"] { assert!(refuse_path(&format!("dir/{name}")).is_some(), "{name}"); }
    for name in ["COM\u{2074}", "COM10", "console", "nul-device", "aux_1"] { assert!(refuse_path(&format!("dir/{name}")).is_none(), "{name}"); }
    let (windows, mac, linux, long) = (path_budget("win32", false), path_budget("darwin", false), path_budget("linux", false), path_budget("win32", true));
    assert_eq!((windows.0, windows.1, long.1, mac.0, mac.1, linux.1, PATH_LIMIT_UNITS), (true, 259, 32766, false, 1023, 4095, 256));
    assert_eq!(absolute_units(windows, "C:\\semio", "a/b"), "C:\\semio\\a\\b".len());
    assert_eq!(absolute_units(windows, "C:\\semio\\", "\u{1F600}"), 9 + 2);
    assert_eq!(absolute_units(mac, "/Users/Shared/semio", "\u{1F600}"), "/Users/Shared/semio/".len() + 4);
    let text = local_only_refusal("replica", "t/🗑️generated", Language::Both);
    for part in ["replica", "t/🗑️generated", "local-output-worker", "Refused", "Abgelehnt"] { assert!(text.contains(part), "{part}"); }
    assert!(!local_only_refusal("replica", "x", Language::En).contains("Abgelehnt"));
}

#[test]
fn hashing_streams_sha256_and_reports_stability() {
    let root = scratch("hash");
    fs::write(root.join("f.txt"), "hello").unwrap();
    let hashed = hash_file(&root.join("f.txt")).unwrap();
    assert_eq!((hashed.sha256.as_str(), hashed.bytes, hashed.stable), ("2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824", 5, true));
    fs::write(root.join("f.txt"), "").unwrap();
    assert_eq!(hash_file(&root.join("f.txt")).unwrap().sha256, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(hash_file(&root.join("missing")).unwrap_err().kind(), std::io::ErrorKind::NotFound);
    let _ = fs::remove_dir_all(root);
}

fn create_mutable(path: &Path, bytes: u64, first: u8) {
    let mut file = fs::File::create(path).unwrap();
    file.write_all(&[first]).unwrap();
    file.set_len(bytes).unwrap();
    file.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1577836800)).unwrap();
}

#[test]
fn checked_hashing_is_bounded_when_the_file_is_stable_replaced_modified_or_cancelled() {
    let spec = &fixture()["mutableHash"];
    let (bytes, chunk, check, first, digest) = (spec["bytes"].as_u64().unwrap(), spec["chunkBytes"].as_u64().unwrap(), spec["checkBytes"].as_u64().unwrap(), spec["firstByte"].as_u64().unwrap() as u8, spec["sha256"].as_str().unwrap());
    assert_eq!((chunk, check), (CHUNK_BYTES, IDENTITY_BYTES));
    for scenario in ["stable", "replaced", "modified", "cancelled"] {
        let root = scratch(&format!("mutable-{scenario}"));
        let (file, replacement) = (root.join("source"), root.join("replacement"));
        create_mutable(&file, bytes, first);
        if scenario == "replaced" { create_mutable(&replacement, bytes, first); }
        let (report, stop) = (RefCell::new(Vec::<u64>::new()), Cell::new(false));
        let outcome = hash_file_checked(&file, &|| stop.get(), &mut |done, total| {
            assert_eq!(total, bytes);
            assert!(done - report.borrow().last().copied().unwrap_or(0) <= chunk);
            report.borrow_mut().push(done);
            if report.borrow().len() != 1 { return; }
            match scenario {
                "cancelled" => stop.set(true),
                "replaced" => fs::rename(&replacement, &file).unwrap(),
                "modified" => {
                    let handle = fs::OpenOptions::new().write(true).open(&file).unwrap();
                    #[cfg(unix)]
                    std::os::unix::fs::FileExt::write_at(&handle, &[1], bytes - 1).unwrap();
                    handle.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1577836800)).unwrap();
                }
                _ => {}
            }
        });
        match scenario {
            "stable" => {
                assert_eq!(outcome.unwrap(), Some((digest.to_owned(), bytes)));
                assert_eq!(*report.borrow(), (0..bytes.div_ceil(chunk)).map(|i| bytes.min((i + 1) * chunk)).collect::<Vec<_>>());
            }
            "cancelled" => { assert!(matches!(outcome, Err(HashError::Cancelled))); assert_eq!(*report.borrow(), [chunk]); }
            _ => { assert_eq!(outcome.unwrap(), None); assert_eq!(report.borrow().last().copied(), Some(check)); }
        }
        let _ = fs::remove_dir_all(root);
    }
}

/// 🚶️ A walker driven in zero-budget slices (one directory each) ends with exactly the scan of one call.
#[test]
fn a_walker_driven_in_slices_returns_the_same_scan_as_one_call() {
    let root = scratch("walker");
    for file in ["b.txt", "a.txt", "src/z.ts", "src/deep/y.ts", "out/o.txt", "sub/kept.txt"] { let path = root.join(file); fs::create_dir_all(path.parent().unwrap()).unwrap(); fs::write(path, file).unwrap(); }
    let ignore = Ignore::compile("/out/\n", false);
    let no = || false;
    let mut walker = Walker::new();
    let mut slices = 0;
    while !walker.step(&root, &ignore, &no, std::time::Duration::ZERO).unwrap() { slices += 1; assert!(slices < 100); }
    assert!(slices >= 3);
    assert_eq!(walker.finish(), scan_shared(&root, &ignore, &no, None, None).unwrap());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_scanner_lists_shared_files_sorted_and_skips_ignored_trees_and_nested_repositories() {
    let root = scratch("scan");
    for file in ["b.txt", "a.txt", "src/z.ts", "src/deep/y.ts", "keep.log", "out/o.txt", "sub/out/o.txt", "sub/kept.txt", "node_modules/x/index.js", ".git/HEAD", ".git/config", ".git/index", ".git/logs/HEAD", "sub/.git/config", "t/🗑️generated/a.log", "t/🗑generated/b.log", "t/keep.txt"] { put(&root, file, "x"); }
    let ignore = Ignore::compile("node_modules\n*.log\n/out/\n", false);
    let scan = scan_shared(&root, &ignore, &no, None, None).unwrap();
    assert_eq!(scan.entries.iter().map(|entry| entry.path.as_str()).collect::<Vec<_>>(), [".git/HEAD", "a.txt", "b.txt", "src/deep/y.ts", "src/z.ts", "t/keep.txt"]);
    assert!(scan.refused.is_empty());
    let mut seen = Vec::new();
    let visited = scan_shared(&root, &ignore, &no, Some(&mut |entry| seen.push(entry.path)), None).unwrap();
    seen.sort();
    assert!(visited.entries.is_empty() && seen == scan.entries.iter().map(|entry| entry.path.clone()).collect::<Vec<_>>());
    assert_eq!(scan_shared(&root, &ignore, &no, None, None).unwrap(), scan);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_scanner_refuses_policy_violations_case_collisions_and_unsafe_links() {
    let root = scratch("refuse");
    for file in ["ok.txt", "bad:name.txt", "trail.", "aux.txt", "con/inner.txt", "Case.txt", "case.txt"] { put(&root, file, "x"); }
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        symlink("ok.txt", root.join("ok")).unwrap();
        symlink("../outside", root.join("escape")).unwrap();
        symlink("/etc/passwd", root.join("absolute")).unwrap();
        symlink("src", root.join("dirlink")).unwrap();
        symlink("C:\\Windows", root.join("drive")).unwrap();
    }
    let scan = scan_shared(&root, &Ignore::compile("", false), &no, None, None).unwrap();
    let kept: Vec<&str> = scan.entries.iter().map(|entry| entry.path.as_str()).collect();
    let both = fs::read_dir(&root).unwrap().filter(|item| ["Case.txt", "case.txt"].contains(&item.as_ref().unwrap().file_name().to_str().unwrap())).count() == 2;
    let refused: Vec<(&str, &str)> = scan.refused.iter().map(|(path, reason)| (path.as_str(), reason.name())).collect();
    for (path, reason) in [("aux.txt", "reserved-name"), ("bad:name.txt", "illegal-character"), ("con", "reserved-name"), ("trail.", "trailing-dot-or-space")] { assert!(refused.contains(&(path, reason)), "{path}"); }
    if both { assert!(refused.contains(&("case.txt", "case-collision")) && kept.contains(&"Case.txt") && !kept.contains(&"case.txt")); }
    #[cfg(unix)]
    {
        for (path, reason) in [("absolute", "unsafe-link"), ("escape", "unsafe-link"), ("drive", "unsafe-link")] { assert!(refused.contains(&(path, reason)), "{path}"); }
        assert!(kept.contains(&"ok") && kept.contains(&"dirlink") && !kept.contains(&"con/inner.txt"));
        let link = scan.entries.iter().find(|entry| entry.path == "ok").unwrap();
        assert_eq!((link.kind, link.target.as_deref(), link.executable), (Kind::Link, Some("ok.txt"), false));
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_scanner_reports_the_executable_bit_the_listing_times_and_honours_cancellation() {
    let root = scratch("modes");
    put(&root, "run.sh", "#!/bin/sh\n");
    put(&root, "plain.txt", "x");
    #[cfg(unix)]
    fs::set_permissions(root.join("run.sh"), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let mut listed = Vec::new();
    let scan = scan_shared(&root, &Ignore::compile("", false), &no, None, Some(&mut |path, mtime| listed.push((path.to_owned(), mtime)))).unwrap();
    assert_eq!(scan.entries.iter().find(|entry| entry.path == "run.sh").unwrap().executable, cfg!(unix));
    assert!(!scan.entries.iter().find(|entry| entry.path == "plain.txt").unwrap().executable);
    assert_eq!(listed.len(), 1);
    assert!(listed[0].1 > 0.0);
    assert!(matches!(scan_shared(&root, &Ignore::compile("", false), &|| true, None, None), Err(ScanError::Cancelled)));
    assert!(matches!(scan_shared(&root.join("missing"), &Ignore::compile("", false), &no, None, None), Err(ScanError::Io(_))));
    let _ = fs::remove_dir_all(root);
}
