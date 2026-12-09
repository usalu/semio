use super::*;
use std::cell::RefCell;

const TAXONOMY: &str = include_str!("../../../🔣️taxonomy.json");

struct Fake { seen: RefCell<Vec<Vec<String>>>, code: i32 }

impl Runner for Fake {
    fn run(&self, arguments: &[String], _: &Path, _: &dyn Fn() -> bool) -> Result<i32, Text> {
        self.seen.borrow_mut().push(arguments.to_vec());
        Ok(self.code)
    }
}

fn words(line: &str) -> Vec<String> { line.split_whitespace().map(str::to_owned).collect() }

fn taxonomy() -> Taxonomy { Taxonomy::from_json(&serde_json::from_str(TAXONOMY).unwrap()).unwrap() }

fn oracle() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🗿️scaffold-oracle/🔣️.json")).unwrap() }

fn sandbox(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-new-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(path.join("owners/🔌️neutral/🗿️artifacts/🧾️json/🏅️standards/🔖️1")).unwrap();
    std::fs::write(path.join("owners/🔌️neutral/.keep"), "").unwrap();
    std::fs::canonicalize(path).unwrap()
}

#[test]
fn the_taxonomy_names_the_scaffold_leaves() {
    let taxonomy = taxonomy();
    assert_eq!((taxonomy.rust_leaf.as_str(), taxonomy.typescript_leaf.as_str(), taxonomy.manifest.as_str()), ("🦀️.rs", "🟦️.ts", "🔣️.json"));
    assert_eq!(taxonomy.standard_prefix.as_deref(), Some("🔖️"));
}

#[test]
fn plans_follow_the_retired_command_line() {
    assert_eq!(plan(&[]).unwrap(), Plan::Usage);
    assert_eq!(plan(&words("bogus")).unwrap(), Plan::Usage);
    assert_eq!(plan(&words("artifact owners/x 🧾️json --dry-run")).unwrap(), Plan::Scaffold { kind: Kind::Artifact, owner: "owners/x".into(), directory: "🧾️json".into(), dry_run: true });
    assert_eq!(plan(&words("standard a b --verify")).unwrap(), Plan::Scaffold { kind: Kind::Standard, owner: "a".into(), directory: "b".into(), dry_run: false });
    for delegated in ["subset a b", "mutation a b --composite", "crates pkg --hard=1/2/3 --lift=a,b", "leaves file.rs --rust", "crates pkg --unmirror"] {
        assert_eq!(plan(&words(delegated)).unwrap(), Plan::Delegate(words(delegated)), "{delegated}");
    }
    assert_eq!(plan(&words("artifact a --bogus")).unwrap_err().en, "new artifact: unknown option --bogus");
    assert_eq!(plan(&words("subset a b --bogus")).unwrap_err().de, "new subset: unbekannte Option --bogus");
    assert_eq!(plan(&words("artifact a")).unwrap_err().en, "new artifact: expected an exact owner path and a new directory");
    assert!(plan(&words("standard a b c")).is_err());
}

#[test]
fn destinations_match_the_retired_scaffolder() {
    let root = sandbox("destinations");
    let taxonomy = taxonomy();
    for row in oracle()["destinations"].as_array().unwrap() {
        let kind = match row["kind"].as_str().unwrap() { "artifact" => Kind::Artifact, "standard" => Kind::Standard, _ => continue };
        let result = destination(&root, kind, row["owner"].as_str().unwrap(), row["newDirectory"].as_str().unwrap(), &taxonomy);
        match (row["destination"].as_str(), row["error"].as_str()) {
            (Some(expected), None) => assert_eq!(result.unwrap(), expected, "{row}"),
            (None, Some(message)) => assert_eq!(result.unwrap_err().en, message, "{row}"),
            _ => unreachable!(),
        }
    }
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn scaffold_trees_match_the_retired_scaffolder_byte_for_byte() {
    let root = sandbox("trees");
    let taxonomy = taxonomy();
    let never = || false;
    for (name, kind) in [("artifact", Kind::Artifact), ("standard", Kind::Standard)] {
        let expected = &oracle()["trees"][name];
        let target = expected["destination"].as_str().unwrap();
        let rows = leaves(kind, target, &taxonomy);
        let paths = |value: &Value| value.as_array().unwrap().iter().map(|path| path.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        let dry = write(&root, &rows, true, &never).unwrap();
        assert_eq!((dry.created, dry.skipped), (paths(&expected["dry"]["created"]), paths(&expected["dry"]["skipped"])));
        assert!(!root.join(target).exists());
        let first = write(&root, &rows, false, &never).unwrap();
        assert_eq!((first.created, first.skipped), (paths(&expected["first"]["created"]), paths(&expected["first"]["skipped"])));
        for (path, content) in expected["files"].as_object().unwrap() { assert_eq!(&std::fs::read_to_string(root.join(path)).unwrap(), content.as_str().unwrap(), "{path}"); }
        let second = write(&root, &rows, false, &never).unwrap();
        assert_eq!((second.created, second.skipped), (paths(&expected["second"]["created"]), paths(&expected["second"]["skipped"])));
    }
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn cancellation_stops_before_the_next_file() {
    let root = sandbox("cancel");
    let rows = leaves(Kind::Artifact, "owners/🔌️neutral/🗿️artifacts/🧾️x", &taxonomy());
    let calls = std::cell::Cell::new(0);
    let cancelled = || { calls.set(calls.get() + 1); calls.get() > 1 };
    assert!(write(&root, &rows, false, &cancelled).is_err());
    assert!(root.join(&rows[0].0).exists() && !root.join(&rows[1].0).exists());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_command_reports_its_files_in_both_languages_and_delegates_the_heavy_scaffolds() {
    let root = sandbox("run");
    std::fs::write(root.join("tax.json"), TAXONOMY).unwrap();
    std::fs::write(root.join("📋️project.json"), r#"{"metadata":{"semio":{"taxonomy":"tax.json"}}}"#).unwrap();
    let (lines, never) = (RefCell::new(Vec::new()), || false);
    let out = |line: &str| lines.borrow_mut().push(line.to_owned());
    let runner = Fake { seen: RefCell::new(Vec::new()), code: 4 };
    assert_eq!(run(&root, Some("en"), &words("artifact owners/🔌️neutral 🧾️fresh --dry-run"), &runner, &never, &out), 0);
    assert_eq!(lines.borrow()[0], "new: owners/🔌️neutral/🗿️artifacts/🧾️fresh — would create 2 file(s), 0 already present.");
    assert_eq!(lines.borrow()[1], "  + (dry-run) owners/🔌️neutral/🗿️artifacts/🧾️fresh/🦀️.rs");
    lines.borrow_mut().clear();
    assert_eq!(run(&root, Some("de"), &words("artifact owners/🔌️neutral 🧾️fresh"), &runner, &never, &out), 0);
    assert_eq!(run(&root, Some("de"), &words("artifact owners/🔌️neutral 🧾️fresh"), &runner, &never, &out), 0);
    assert_eq!(lines.borrow()[3], "new: owners/🔌️neutral/🗿️artifacts/🧾️fresh — angelegt 0 Datei(en), 2 bereits vorhanden.");
    assert_eq!(run(&root, Some("en"), &words("artifact /etc x"), &runner, &never, &out), 1);
    assert_eq!(run(&root, Some("en"), &[], &runner, &never, &out), 1);
    assert!(runner.seen.borrow().is_empty());
    assert_eq!(run(&root, Some("en"), &words("subset a b"), &runner, &never, &out), 4);
    let seen = runner.seen.borrow();
    assert!(seen[0][0].ends_with("📜️script.ts") && seen[0][1..] == ["new", "subset", "a", "b"]);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn usage_speaks_both_languages() {
    assert!(usage(Some("en"))[0].starts_with("usage: repo new artifact") && usage(Some("en"))[1].starts_with("   or: repo new standard"));
    assert!(usage(Some("de"))[0].starts_with("Verwendung: repo new artifact"));
    assert_eq!(usage(None).len(), 6);
}

#[test]
fn the_self_runner_stops_a_child_when_cancellation_is_raised() {
    if cfg!(windows) { return; }
    let runner = SelfRunner { executable: PathBuf::from("sleep") };
    assert_eq!(runner.run(&["30".to_owned()], Path::new("."), &|| true).unwrap(), 130);
}
