use super::*;
use std::fs;

#[test]
fn nuget_updates_are_scoped_to_the_reporting_framework() {
    let bytes = br#"{"projects":[{"frameworks":[{"framework":"net8.0","topLevelPackages":[{"id":"Example.Lib","latestVersion":"1.0.4"}]},{"framework":"net6.0","topLevelPackages":[{"id":"Example.Lib","latestVersion":"1.0.2"}]}]}]}"#;
    let result = upgrades(Report { bytes: bytes.to_vec(), truncated: false }).unwrap();
    assert_eq!(result, BTreeSet::from([("net6.0".to_owned(), "Example.Lib".to_owned(), "1.0.2".to_owned()), ("net8.0".to_owned(), "Example.Lib".to_owned(), "1.0.4".to_owned())]));
    assert!(upgrades(Report { bytes: bytes.to_vec(), truncated: true }).is_err());
}

#[test]
fn applying_a_dotnet_project_checks_each_tool_result_and_preserves_argv() {
    fn tool(root: &Path, directory: &Path, args: &[String], output: Option<&mut (dyn Write + Send)>) -> Result<i32, CliError> {
        assert_eq!(directory, root);
        let mut trace = fs::OpenOptions::new().append(true).create(true).open(root.join("trace")).unwrap();
        writeln!(trace, "{}", serde_json::json!(args)).unwrap();
        if args[1] == "list" {
            output.unwrap().write_all(br#"{"projects":[{"frameworks":[{"framework":"net8.0","topLevelPackages":[{"id":"A","latestVersion":"1.0"},{"id":"B","latestVersion":"1.2"}]}]}]}"#).unwrap();
            Ok(0)
        } else {
            Ok(37)
        }
    }
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = base.join(format!("apply-dotnet-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let manifest = root.join("my app.csproj");
    fs::write(&manifest, []).unwrap();
    let args = ["dotnet", "list", "my app.csproj", "package", "--outdated", "--format", "json"].map(str::to_owned).to_vec();
    let step = Step { manifest, args, dotnet: true };
    assert_eq!(apply_step(&root, &step, tool, false), Err(CliError::Exit(37)));
    let trace = fs::read_to_string(root.join("trace")).unwrap();
    let rows: Vec<Value> = trace.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(rows, vec![serde_json::json!(step.args), serde_json::json!(["dotnet", "add", "my app.csproj", "package", "A", "--version", "1.0", "--framework", "net8.0"])]);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn package_plans_follow_the_physical_fixture() {
    let data: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = base.join(format!("dependency-update-{}", std::process::id()));
    for name in data["files"].as_array().unwrap() {
        let path = root.join(name.as_str().unwrap());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, []).unwrap();
    }
    let doc = serde_json::json!({"updates":data["declarations"]});
    let rust = plan(&root, "rust", &doc).unwrap();
    let dirs: Vec<_> = rust.iter().map(|step| step.manifest.parent().unwrap().strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/")).collect();
    assert_eq!(serde_json::json!(dirs), data["expectedRustDirectories"]);
    let all = plan(&root, "all", &doc).unwrap();
    assert_eq!(all.len(), 7);
    assert!(all.iter().any(|step| step.dotnet && step.args[2] == "app.csproj"));
    assert!(plan(&root, "unknown", &doc).is_err());
    assert!(plan(&root, "go", &serde_json::json!({"updates":[{"package-ecosystem":"gomod","directory":"/../elsewhere"}]})).is_err());
    fs::remove_dir_all(root).unwrap();
}
