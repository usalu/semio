//! 🗄️ Throwaway-repository replays: corpus rows of the repository-backed modules and the end-to-end oracle messages of the bundle and micro commit.

use semio_framework_repo_commit::attribution::{attribute, sort_commit_bundles_by_edit_total, validate_bundle_day_deltas_attribution, DayDeltas};
use semio_framework_repo_commit::body::parse_commit_bundle_body;
use semio_framework_repo_commit::bundle_model::{Bundle, Delta};
use semio_framework_repo_commit::clock::Moment;
use semio_framework_repo_commit::contributor::Contributor;
use semio_framework_repo_commit::git::{Git, SystemGit};
use semio_framework_repo_commit::metrics::format::Kind;
use semio_framework_repo_commit::metrics::scan::{fold, scan_files, ScanRunner, Tree};
use semio_framework_repo_commit::micro_commit::run_micro_commit;
use semio_framework_repo_commit::path_prefixes::{assign_changed_paths_to_bundles, build_bundle_path_prefix_sets, infer_path_prefixes_for_bundle_label, path_matches_bundle_index, resolve_bundle_indices_for_numstat_row};
use semio_framework_repo_commit::prepared_message::build_micro_commit_message;
use semio_framework_repo_commit::run_commit::{build_commit_message, run_commit};
use semio_framework_repo_commit::session::Session;
use semio_framework_repo_commit::tags::find_last_bundle_wip_commit;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct Repo {
    root: PathBuf,
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn load(folder: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(folder).join("\u{1F9EA}\u{FE0F}tests").join("\u{1F523}\u{FE0F}.json");
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).expect("corpus json")
}

impl Repo {
    fn new(branch: &str) -> Repo {
        let root = std::env::temp_dir().join(format!("semio-commit-{}-{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
        std::fs::create_dir_all(&root).unwrap();
        let root = root.canonicalize().unwrap();
        let repo = Repo { root };
        repo.git(&["init", "-q", "-b", branch]);
        for (key, value) in [("user.name", "t"), ("user.email", "u@example.com"), ("commit.gpgsign", "false"), ("core.hooksPath", "/dev/null"), ("core.autocrlf", "false")] {
            repo.git(&["config", "--local", key, value]);
        }
        repo
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git").args(args).current_dir(&self.root).env("GIT_CONFIG_NOSYSTEM", "1").output().expect("git");
        assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    }

    fn put(&self, files: &Value) {
        for (path, text) in files.as_object().into_iter().flatten() {
            let target = path.split('/').fold(self.root.clone(), |dir, part| dir.join(part));
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::fs::write(target, text.as_str().unwrap()).unwrap();
        }
    }

    fn commit(&self, subject: &str, body: Option<&str>) {
        self.git(&["add", "-A"]);
        match body {
            Some(body) => self.git(&["commit", "-q", "-m", subject, "-m", body]),
            None => self.git(&["commit", "-q", "-m", subject]),
        };
    }

    fn open(&self) -> Git {
        Git::open(Arc::new(SystemGit), &self.root, Arc::new(|| false))
    }
}

fn s(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

fn delta(value: &Value) -> Delta {
    Delta { added: value["added"].as_i64().unwrap_or(0), removed: value["removed"].as_i64().unwrap_or(0), edited: value["edited"].as_i64().unwrap_or(0) }
}

fn bundles_of(value: &Value) -> Vec<Bundle> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|bundle| Bundle {
            label: s(&bundle["label"]).to_owned(),
            dates: bundle["dates"].as_array().unwrap().iter().map(|day| semio_framework_repo_commit::bundle_model::DateSection { date_line: s(&day["dateLine"]).to_owned(), bullets: day["bullets"].as_array().unwrap().iter().map(|b| s(b).to_owned()).collect() }).collect(),
        })
        .collect()
}

fn strings(value: &Value) -> Vec<String> {
    value.as_array().unwrap().iter().map(|item| s(item).to_owned()).collect()
}

fn days_of(value: &Value) -> DayDeltas {
    value.as_array().unwrap().iter().map(|bundle| bundle.as_array().unwrap().iter().map(|pair| (s(&pair[0]).to_owned(), delta(&pair[1]))).collect::<BTreeMap<_, _>>()).collect()
}

fn replay_attribution() -> (Repo, String, String, Value) {
    let c = load("\u{1F4C8}\u{FE0F}attribution");
    let repo = Repo::new("main");
    repo.put(&c["repo"]["base"]);
    repo.commit("base", None);
    let base = repo.git(&["rev-parse", "HEAD"]);
    for commit in c["repo"]["commits"].as_array().unwrap() {
        repo.put(&commit["files"]);
        repo.commit(s(&commit["subject"]), Some(s(&commit["body"])));
    }
    let head = repo.git(&["rev-parse", "HEAD"]);
    (repo, base, head, c)
}

#[test]
fn attribution_and_path_prefixes() {
    let (repo, base, head, c) = replay_attribution();
    let git = repo.open();
    let bundles = bundles_of(&c["bundles"]);
    let expected = &c["expected"];
    let assigned = assign_changed_paths_to_bundles(&git, &base, &head, &bundles);
    assert_eq!(assigned, expected["assigned"].as_array().unwrap().iter().map(strings).collect::<Vec<_>>());
    let sets = build_bundle_path_prefix_sets(&git, &base, &head, &bundles);
    assert_eq!(sets, expected["prefixSets"].as_array().unwrap().iter().map(strings).collect::<Vec<_>>());
    for row in expected["infer"].as_array().unwrap() {
        let paths = row["paths"].as_array().map(|_| strings(&row["paths"]));
        assert_eq!(infer_path_prefixes_for_bundle_label(&git, &base, &head, s(&row["label"]), paths.as_deref()), strings(&row["expected"]), "{row}");
    }
    for row in c["rowMatch"].as_array().unwrap() {
        let mut got = resolve_bundle_indices_for_numstat_row(s(&row["field"]), &sets, &bundles);
        got.sort_unstable();
        assert_eq!(got.iter().map(|i| *i as i64).collect::<Vec<_>>(), row["expected"].as_array().unwrap().iter().map(|i| i.as_i64().unwrap()).collect::<Vec<_>>(), "{row}");
    }
    for row in c["pathMatch"].as_array().unwrap() {
        let prefix_sets: Vec<Vec<String>> = row["prefixSets"].as_array().unwrap().iter().map(strings).collect();
        assert_eq!(path_matches_bundle_index(s(&row["path"]), row["index"].as_u64().unwrap() as usize, &prefix_sets, &bundles), row["expected"].as_bool().unwrap(), "{row}");
    }
    let derived = attribute(&git, &base, &head, &bundles, None).expect("attribute");
    assert_eq!(derived.uloc_days, days_of(&expected["dateUloc"]));
    assert_eq!(derived.size_days, days_of(&expected["dateSize"]));
    let totals = |value: &Value| value["bundleTotals"].as_array().unwrap().iter().map(delta).collect::<Vec<_>>();
    assert_eq!(derived.uloc.bundle_totals, totals(&expected["partitionUloc"]));
    assert_eq!(derived.uloc.range_total, delta(&expected["partitionUloc"]["rangeTotal"]));
    assert_eq!(derived.size.bundle_totals, totals(&expected["partitionSize"]));
    assert_eq!(derived.size.range_total, delta(&expected["partitionSize"]["rangeTotal"]));
    let reversed = vec![bundles[1].clone(), bundles[0].clone()];
    let ranked = sort_commit_bundles_by_edit_total(&git, &base, &head, &reversed).expect("sorted");
    assert_eq!(ranked.iter().map(|bundle| bundle.label.clone()).collect::<Vec<_>>(), strings(&c["sortReverse"]["expectedOrder"]));
    for row in c["validate"].as_array().unwrap() {
        let rows = row.get("bundles").map_or_else(|| bundles.clone(), bundles_of);
        let outcome = validate_bundle_day_deltas_attribution(&rows, &days_of(&row["days"]), &row["totals"].as_array().unwrap().iter().map(delta).collect::<Vec<_>>(), Kind::Uloc, row["additive"].as_bool().unwrap());
        match row["message"].as_str() {
            None => assert!(outcome.is_ok(), "{row}"),
            Some(message) => assert!(outcome.expect_err("refused").to_string().contains(message), "{row}"),
        }
    }
}

#[test]
fn tags_find_the_last_bundle_wip() {
    let c = load("\u{1F516}\u{FE0F}tags");
    let repo = Repo::new("main");
    for subject in c["repo"]["commits"].as_array().unwrap() {
        repo.git(&["commit", "-q", "--allow-empty", "-m", s(subject)]);
    }
    let wip = find_last_bundle_wip_commit(&repo.open()).expect("wip");
    assert_eq!(wip.subject, s(&c["repo"]["commits"][c["repo"]["expectedIndex"].as_u64().unwrap() as usize]));
    let none = Repo::new("main");
    for subject in c["repo"]["none"].as_array().unwrap() {
        none.git(&["commit", "-q", "--allow-empty", "-m", s(subject)]);
    }
    assert!(find_last_bundle_wip_commit(&none.open()).is_none());
}

struct Oracle {
    repo: Repo,
    fixture: Value,
    wip: String,
}

fn oracle() -> Oracle {
    let fixture = load("\u{1F500}\u{FE0F}run-commit");
    let repo = Repo::new(s(&fixture["branch"]));
    repo.put(&fixture["base"]);
    repo.commit("base", None);
    repo.git(&["commit", "-q", "--allow-empty", "-m", s(&fixture["wipSubject"])]);
    let wip = repo.git(&["rev-parse", "HEAD"]);
    for commit in fixture["commits"].as_array().unwrap() {
        repo.put(&commit["files"]);
        repo.commit(s(&commit["subject"]), Some(s(&commit["body"])));
    }
    let meta = repo.root.join(".\u{1F9EC}semio").join("\u{1F991}\u{FE0F}repo").join("\u{1F9D1}\u{FE0F}\u{200D}\u{1F4BB}\u{FE0F}devs").join("ueli");
    std::fs::create_dir_all(&meta).unwrap();
    std::fs::write(meta.join("\u{1F9D1}\u{FE0F}\u{200D}\u{1F4BB}\u{FE0F}contributor.json"), serde_json::to_string(&fixture["contributor"]).unwrap()).unwrap();
    std::fs::write(repo.root.join(".git/info/exclude"), ".\u{1F9EC}semio\n").unwrap();
    Oracle { repo, fixture, wip }
}

fn now(fixture: &Value) -> Moment {
    Moment::of(&fixture["now"].as_array().unwrap().iter().map(|part| part.as_i64().unwrap()).collect::<Vec<_>>())
}

#[test]
fn the_bundle_commit_message_equals_the_oracle() {
    let o = oracle();
    let git = o.repo.open();
    let bundles = parse_commit_bundle_body(s(&o.fixture["body"])).expect("body");
    let contributor = Contributor::from_json(&o.fixture["contributor"]);
    let message = build_commit_message(&git, &contributor, &bundles, &o.wip, "HEAD", &ScanRunner { progress: None }, None, &now(&o.fixture)).expect("message");
    assert_eq!(message, s(&o.fixture["expected"]["commitMessage"]));
}

#[test]
fn the_micro_commit_message_equals_the_oracle() {
    let o = oracle();
    o.repo.put(&o.fixture["staged"]["files"]);
    o.repo.git(&["add", "-A"]);
    let bullets = strings(&o.fixture["staged"]["bullets"]);
    let contributor = Contributor::from_json(&o.fixture["contributor"]);
    let message = build_micro_commit_message(&o.repo.open(), &contributor, &bullets, &ScanRunner { progress: None }, &now(&o.fixture)).expect("message");
    assert_eq!(message, s(&o.fixture["expected"]["microMessage"]));
}

fn session_run(o: &Oracle, input: &str, workflow: fn(&mut Session<'_>, &[String]) -> i32, segments: &[&str], cancel: bool) -> (i32, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let mut stdin = || Ok(input.to_owned());
    let git = Git::open(Arc::new(SystemGit), &o.repo.root, Arc::new(move || cancel));
    let code = {
        let mut session = Session { git, language: "en", out: &mut out, err: &mut err, input: &mut stdin, progress: None, now: now(&o.fixture) };
        workflow(&mut session, &segments.iter().map(|segment| (*segment).to_owned()).collect::<Vec<_>>())
    };
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn the_commit_command_checks_and_prepares_the_oracle_body() {
    let o = oracle();
    let body = s(&o.fixture["body"]);
    let (code, out, err) = session_run(&o, body, run_commit, &["check"], false);
    assert_eq!((code, out.as_str()), (0, ""), "{err}");
    assert!(err.contains("commit check: OK"), "{err}");
    let (code, out, err) = session_run(&o, body, run_commit, &["prepare"], false);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains(s(&o.fixture["expected"]["commitMessage"]).trim_end()), "{out}");
    assert!(out.contains("git tag -s -m"), "{out}");
    assert!(std::fs::read_to_string(o.repo.root.join(".git/compose-commit-message")).unwrap() == s(&o.fixture["expected"]["commitMessage"]));
    let (code, _, err) = session_run(&o, "", run_commit, &["log"], false);
    assert_eq!(code, 0, "{err}");
    let (code, _, err) = session_run(&o, "nonsense", run_commit, &["check"], false);
    assert_eq!(code, 1, "{err}");
    let (code, _, err) = session_run(&o, body, run_commit, &["check"], true);
    assert_eq!(code, 130, "{err}");
    assert!(err.contains("cancelled"), "{err}");
}

#[test]
fn the_micro_commit_command_stages_and_prepares_the_oracle_bullets() {
    let o = oracle();
    o.repo.put(&o.fixture["staged"]["files"]);
    let (code, _, err) = session_run(&o, "", run_micro_commit, &["stage"], false);
    assert_eq!(code, 0, "{err}");
    let (code, out, _) = session_run(&o, "", run_micro_commit, &["diff"], false);
    assert!(code == 0 && out.contains("framework/core/z.ts"));
    let bullets = strings(&o.fixture["staged"]["bullets"]).join("\n");
    let (code, out, err) = session_run(&o, &bullets, run_micro_commit, &["prepare"], false);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out, s(&o.fixture["expected"]["microMessage"]));
    assert!(o.repo.root.join(".git/COMMIT_EDITMSG").exists() && o.repo.root.join(".git/compose-micro-commit-active").exists());
    let (code, _, _) = session_run(&o, "", run_micro_commit, &["reset"], false);
    assert_eq!(code, 0);
    assert!(!o.repo.root.join(".git/compose-micro-commit-active").exists());
    let (code, _, _) = session_run(&o, "", run_micro_commit, &["install-hooks"], false);
    assert!(code == 0 && o.repo.root.join(".git/hooks/prepare-commit-msg").exists());
}

#[test]
fn micro_commit_reports_unreadable_bullet_input() {
    let o = oracle();
    o.repo.put(&o.fixture["staged"]["files"]);
    o.repo.git(&["add", "-A"]);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let mut stdin = || Err("stdin: read failed".to_owned());
    let code = {
        let mut session = Session { git: o.repo.open(), language: "en", out: &mut out, err: &mut err, input: &mut stdin, progress: None, now: now(&o.fixture) };
        run_micro_commit(&mut session, &["prepare".to_owned()])
    };
    assert_eq!(code, 1);
    assert!(String::from_utf8(err).unwrap().contains("stdin: read failed"));
    let (code, _, err) = session_run(&o, "", run_micro_commit, &["prepare", "--", "missing.txt"], false);
    assert_eq!(code, 1);
    assert!(err.contains("missing.txt"), "{err}");
}

fn fixture_path(case: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join("\u{1F9EA}\u{FE0F}tests").join("\u{1F9EB}\u{FE0F}fixtures").join(case).join("\u{1F523}\u{FE0F}.json")
}

fn lines_of(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text.lines().map(|line| line.trim_end().to_owned()).filter(|line| !line.is_empty()).collect();
    lines.sort();
    lines
}

#[test]
fn micro_commit_prepare_keeps_the_existing_index() {
    let path = fixture_path("\u{1F52C}\u{FE0F}micro-commit-staged-index");
    let fixture: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).unwrap();
    for item in fixture["cases"].as_array().unwrap() {
        let repo = Repo::new("fixture-\u{26F3}\u{FE0F}wip");
        repo.git(&["config", "--local", "user.email", "fixture@example.com"]);
        let devs = repo.root.join(".\u{1F9EC}semio").join("\u{1F991}\u{FE0F}repo").join("\u{1F9D1}\u{FE0F}\u{200D}\u{1F4BB}\u{FE0F}devs").join("fixture");
        std::fs::create_dir_all(&devs).unwrap();
        std::fs::write(devs.join("\u{1F9D1}\u{FE0F}\u{200D}\u{1F4BB}\u{FE0F}contributor.json"), r#"{"alias":"fixture","emoji":"🧪","name":"Fixture","email":"fixture@example.com"}"#).unwrap();
        std::fs::write(devs.join("micro-commit.json"), r#"{"level":"prepare-only"}"#).unwrap();
        let seed = |files: &Value| {
            let map: serde_json::Map<String, Value> = files.as_array().unwrap().iter().map(|file| (s(&file["path"]).to_owned(), file["bytes"].clone())).collect();
            repo.put(&Value::Object(map));
        };
        let paths = |files: &Value| files.as_array().unwrap().iter().map(|file| s(&file["path"]).to_owned()).collect::<Vec<_>>();
        seed(&item["tracked"]);
        let mut add = vec!["add", "--"];
        let tracked = paths(&item["tracked"]);
        add.extend(tracked.iter().map(String::as_str));
        repo.git(&add);
        repo.git(&["commit", "-q", "-m", "base"]);
        seed(&item["staged"]);
        let staged = paths(&item["staged"]);
        if !staged.is_empty() {
            let mut add = vec!["add", "--"];
            add.extend(staged.iter().map(String::as_str));
            repo.git(&add);
        }
        seed(&item["unstaged"]);
        seed(&item["untracked"]);
        let bullets: Vec<String> = item["bullets"].as_array().unwrap().iter().map(|bullet| s(bullet).to_owned()).collect();
        let before = (lines_of(&repo.git(&["status", "--porcelain=v1", "-uall"])), lines_of(&repo.git(&["diff", "--cached", "--name-only"])));
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut stdin = || Ok(bullets.join("\n"));
        let code = {
            let mut session = Session { git: repo.open(), language: "en", out: &mut out, err: &mut err, input: &mut stdin, progress: None, now: Moment::of(&[2026, 12, 6, 10, 0, 0]) };
            run_micro_commit(&mut session, &["prepare".to_owned()])
        };
        let (out, err) = (String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
        let after = (lines_of(&repo.git(&["status", "--porcelain=v1", "-uall"])), lines_of(&repo.git(&["diff", "--cached", "--name-only"])));
        assert_eq!(code as i64, item["expectExit"].as_i64().unwrap(), "{item}: {err}");
        assert_eq!(after, before, "{item}");
        let mut expected = staged.clone();
        expected.sort();
        assert_eq!(after.1, expected);
        if code == 0 {
            assert!(out.contains(&bullets[0]) && out.contains("Signed-off-by:"), "{out}");
        } else {
            assert!(err.contains("nothing is staged"), "{err}");
        }
    }
}

fn counts(value: &Value) -> BTreeMap<String, i64> {
    value.as_object().unwrap().iter().map(|(lang, n)| (lang.clone(), n.as_i64().unwrap())).collect()
}

#[test]
fn micro_commit_metrics_count_the_index_once_per_blob() {
    let fixture: Value = serde_json::from_str(&std::fs::read_to_string(fixture_path("\u{1F52C}\u{FE0F}micro-commit-metrics-cache")).unwrap()).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let repo = Repo::new("main");
        repo.put(&case["base"]);
        repo.commit("base", None);
        let git = repo.open();
        scan_files(&git, &Tree::Revision("HEAD".to_owned()), None).expect("head scan");
        let cache = repo.root.join(".git/compose-metrics-blobs");
        assert!(std::fs::read_to_string(&cache).unwrap().starts_with("semio-metrics-blobs 1\n"));
        repo.put(&case["staged"]);
        for path in case["removed"].as_array().unwrap() { repo.git(&["rm", "-q", "--cached", s(path)]); }
        let staged: Vec<&str> = case["staged"].as_object().unwrap().keys().map(String::as_str).collect();
        let mut add = vec!["add", "--"];
        add.extend(staged);
        repo.git(&add);
        repo.put(&case["unstaged"]);
        let warm = fold(&scan_files(&git, &Tree::Index, None).expect("warm scan"), &[]);
        std::fs::remove_file(&cache).unwrap();
        let cold = fold(&scan_files(&git, &Tree::Index, None).expect("cold scan"), &[]);
        assert_eq!((&warm.uloc, &warm.size), (&cold.uloc, &cold.size), "{}", s(&case["id"]));
        assert_eq!((warm.uloc, warm.size.clone()), (counts(&case["uloc"]), counts(&case["size"])), "{}", s(&case["id"]));
        let listed = repo.git(&["ls-files", "-z"]);
        let git_bytes: i64 = listed.split('\0').filter(|path| !path.is_empty()).map(|path| repo.git(&["cat-file", "-s", &format!(":{path}")]).parse::<i64>().unwrap()).sum();
        assert_eq!(warm.size.values().sum::<i64>(), git_bytes, "sizes agree with git cat-file -s");
    }
}

#[test]
fn micro_commit_diff_prints_a_bounded_digest() {
    let o = oracle();
    let plan = ".\u{1F9EC}semio/\u{1F991}\u{FE0F}repo/\u{1F3AB}\u{FE0F}tickets/x/a.plan.md";
    let mut files = serde_json::Map::new();
    for index in 0..300 { files.insert(format!("framework/m{}/s{}/f{index}.ts", index % 9, index % 17), Value::from(format!("export const v{index} = {index};\n"))); }
    files.insert(plan.to_owned(), Value::from("# Plan\nDecide the digest.\n"));
    o.repo.put(&Value::Object(files));
    o.repo.git(&["add", "-A", "--force"]);
    let (code, out, err) = session_run(&o, "", run_micro_commit, &["diff"], false);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("\u{D7}301 +302 -0 A301") && out.contains("ticket plans \u{D7}1") && out.contains("+Decide the digest."), "{out}");
    let tree: Vec<&str> = out.lines().skip_while(|line| !line.starts_with("tree")).skip(1).take_while(|line| !line.is_empty()).collect();
    assert!(!tree.is_empty() && tree.len() <= 80, "{tree:?}");
    let (code, out, _) = session_run(&o, "", run_micro_commit, &["diff", "--rows", "3", "--bytes", "0", "--", "framework"], false);
    let tree: Vec<&str> = out.lines().skip_while(|line| !line.starts_with("tree")).skip(1).take_while(|line| !line.is_empty()).collect();
    assert!(code == 0 && tree.len() <= 3 && out.contains("\u{D7}300 ") && !out.contains("+export"), "{out}");
    let (code, _, err) = session_run(&o, "", run_micro_commit, &["diff", "--patch"], false);
    assert!(code == 1 && err.contains("--patch"), "{err}");
    let (code, out, _) = session_run(&o, "", run_micro_commit, &["diff", "--patch", "--", "framework/m0/s0/f0.ts"], false);
    assert!(code == 0 && out.starts_with("diff --git") && out.contains("+export const v0 = 0;"), "{out}");
    let (code, _, err) = session_run(&o, "", run_micro_commit, &["diff", "--rows"], false);
    assert!(code == 1 && err.contains("usage"), "{err}");
    let (code, out, err) = session_run(&o, "", run_micro_commit, &["metrics"], false);
    assert!(code == 0 && out.contains("\u{1F4CA}\u{FE0F}metric"), "{out}{err}");
    let (code, _, err) = session_run(&o, "", run_micro_commit, &["prepare"], false);
    assert!(code == 1 && err.contains("tree") && err.contains("drill down"), "{err}");
}
