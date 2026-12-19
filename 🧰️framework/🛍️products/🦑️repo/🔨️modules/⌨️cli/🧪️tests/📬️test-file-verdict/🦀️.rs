//! 🧾️ Exercises the compiled public test command and its channel on disk.
use std::{fs, path::Path, process::Command};

#[test]
fn empty_file_selection_delivers_the_requested_document() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors()
        .find(|root| root.join("MODULE.bazel").is_file()).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../📚️library/🏗️build/🔬️test-file/🎯️affected/🧪️tests/direct-member.json"
    )).unwrap();
    let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let directory = parent.join(format!("public-verdict-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    let verdict = directory.join("verdict.json");
    for language in ["en", "de"] {
        let changed = Path::new(fixture["empty"].as_str().unwrap());
        let (cwd, operand) = if language == "de" {
            (root.join(changed.parent().unwrap()), changed.file_name().unwrap())
        } else {
            (root.to_owned(), changed.as_os_str())
        };
        fs::write(&verdict, "prior verdict").unwrap();
        for dry_run in [true, false] {
            let mut command = Command::new(env!("CARGO_BIN_EXE_repo"));
            command.current_dir(&cwd).args(["test", "--json", "--bail"])
                .env("SEMIO_WORKSPACE_ROOT", root).env("SEMIO_LANGUAGE", language)
                .env("SEMIO_REPO_PROFILE", "1").env("SEMIO_SOURCE_SNAPSHOT_MODE", "off")
                .env("SEMIO_TEST_FILE_RESULT", &verdict);
            for key in ["SEMIO_SCRIPT_PROCESS_INVOCATION", "SEMIO_SOURCE_SNAPSHOT", "SEMIO_SOURCE_SNAPSHOT_USED",
                "SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT", "SEMIO_SOURCE_SNAPSHOT_FRESH", "SEMIO_SNAPSHOT_TERMINAL_REQUEST"] {
                command.env_remove(key);
            }
            if dry_run { command.arg("--dry-run"); }
            let run = command.arg("--").arg(operand).output().unwrap();
            let diagnostics = String::from_utf8(run.stderr).unwrap();
            assert!(run.status.success(), "{diagnostics}");
            assert!(diagnostics.lines().any(|line| {
                let mut fields = line.split('\t');
                fields.nth(2) == Some("cli.native.handler") && fields.nth(3) == Some("test_file_plan::try_run")
            }), "{diagnostics}");
            if dry_run {
                assert_eq!(serde_json::from_slice::<serde_json::Value>(&run.stdout).unwrap(), serde_json::json!({"version":1,"files":[]}));
                assert_eq!(fs::read_to_string(&verdict).unwrap(), "prior verdict");
            } else {
                assert!(run.stdout.is_empty());
                assert_eq!(serde_json::from_slice::<serde_json::Value>(&fs::read(&verdict).unwrap()).unwrap(), fixture["emptyRun"]);
            }
        }
    }
    fs::remove_dir_all(directory).unwrap();
}
