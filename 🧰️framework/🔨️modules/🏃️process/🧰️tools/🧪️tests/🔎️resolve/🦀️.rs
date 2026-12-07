//! 🧪 Exercises native command lookup and diagnostic projections.
use super::*;
use serde_json::json;

#[test]
fn attempted_locations_are_formatted_only_for_a_detailed_report() {
    let fixture = document(include_str!("package-roots.json"));
    let mut visited = 0;
    for pair in array(&fixture["expected"]) {
        Attempts(None).record(|| { visited += 1; text(pair).to_owned() });
    }
    assert_eq!(visited, 0);
    let mut report = Vec::new();
    for pair in array(&fixture["expected"]) {
        Attempts(Some(&mut report)).record(|| { visited += 1; text(pair).to_owned() });
    }
    assert_eq!(visited, report.len());
    assert_eq!(json!(report), fixture["expected"]);
}

#[test]
fn wide_package_lookup_preserves_command_and_search_order() {
    let document = document(include_str!("package-roots.json"));
    let fixture = &document["earlyMatch"];
    let mut registry = crate::authored().clone();
    registry["packageRoots"] = json!([fixture["pattern"]]);
    let nx = array(&registry["tools"]).iter().find(|entry| entry["id"] == "nx").unwrap();
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = base.join(format!("wide-roots-{}", std::process::id()));
    let store = root.join("store");
    fs::create_dir_all(&store).unwrap();
    let width = fixture["nameWidth"].as_u64().unwrap() as usize;
    let count = fixture["installations"].as_u64().unwrap();
    for n in (0..count).rev() { fs::create_dir(store.join(format!("{n:0width$}"))).unwrap(); }
    let exe = std::env::current_exe().unwrap();
    for case in array(&fixture["lookups"]) {
        let script = case["installation"].as_u64().map(|n| store.join(format!("{n:0width$}")).join("modules/nx/dist/bin/nx.js"));
        if let Some(path) = &script {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        let variable = |name: &str| match name {
            "HOME" | "USERPROFILE" => Some(path_text(&root)),
            "SEMIO_TOOL_NODE" if case["interpreter"] == true => Some(path_text(&exe)),
            _ => None,
        };
        let resolver = Resolver::new(&root, &registry, Host::current(None, &variable), |root, part, _| root.join(part));
        let (detailed, attempts) = resolver.inspect(nx, None);
        let plain = resolver.command(nx, None);
        assert_eq!(plain.source, detailed.source);
        assert_eq!(plain.pin, detailed.pin);
        let expected = script.as_ref().filter(|_| case["selected"] == true).map(|path| vec![path.clone()]);
        let paths = |cmd: Command| cmd.prefix.into_iter().map(PathBuf::from).collect::<Vec<_>>();
        assert_eq!(plain.command.map(paths), expected);
        assert_eq!(detailed.command.map(paths), expected);
        let visited = case["visited"].as_u64().unwrap();
        assert_eq!(attempts.first().map(String::as_str), Some("SEMIO_TOOL_NX"));
        let paths = (0..visited).map(|n| store.join(format!("{n:0width$}")).join("modules/nx/dist/bin/nx.js"));
        assert!(attempts[1..].iter().map(PathBuf::from).eq(paths), "{case}");
        if let Some(path) = script { fs::remove_file(path).unwrap(); }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn managed_wasm_paths_match_the_shared_resolver_vectors() {
    let registry = crate::authored();
    let fixture = document(include_str!("wasm-tools.json"));
    let digest = json!({"sha256":"a".repeat(64), "extras":{}});
    for row in array(&fixture) {
        let entry = array(&registry["tools"]).iter().find(|entry| entry["id"] == row["tool"]).unwrap();
        let rule = array(&entry["locate"]).iter().find(|rule| rule["kind"] == "provisioned").unwrap();
        let platform = text(&row["platform"]);
        let host = format!("{platform}-arm64");
        let partition = text(&registry["partitions"][text(&rule["partition"])]).to_owned();
        let directories = array(&rule["segments"]).iter().map(|segment| provisioned_segment(text(segment), Some(&digest), "130", &host));
        let executable = format!("{}{}", text(&rule["executable"]), if platform == "win32" { ".exe" } else { "" });
        let result = std::iter::once(partition).chain(directories).chain([executable]).collect::<Vec<_>>().join("/");
        assert_eq!(result, text(&row["path"]), "{row}");
    }
}

#[test]
fn managed_cpp_paths_match_the_shared_resolver_vectors() {
    let registry = crate::authored();
    let fixture = document(include_str!("cpp-tools.json"));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(7).unwrap();
    for row in array(&fixture) {
        let entry = array(&registry["tools"]).iter().find(|entry| entry["id"] == row["tool"]).unwrap();
        let rule = array(&entry["locate"]).iter().find(|rule| rule["kind"] == "provisioned").unwrap();
        let host = Host { platform: text(&row["platform"]), architecture: text(&row["arch"]), runtime: None, variable: &|_| None };
        let resolver = Resolver::new(root, registry, host, |workspace, part, _| workspace.join(part));
        let pins = pin::read(&entry["pin"], &mut resolver.pins.borrow_mut());
        let command = text(&row["command"]);
        let secondary = (entry["commands"][0] != command).then_some(command);
        let mut tried = Vec::new();
        resolver.locate(entry, rule, &pins, &mut Attempts(Some(&mut tried)), 0, secondary);
        let expected = text(&row["path"]).trim_end_matches(".exe");
        assert_eq!(tried, [path_text(&root.join(expected))], "{row}");
    }
}

#[test]
fn runtime_filename_matches_registered_executable_suffixes() {
    let registry = crate::authored();
    let mut bun = array(&registry["tools"]).iter().find(|entry| entry["id"] == "bun").unwrap().clone();
    bun["locate"] = json!([{"kind":"runtime"}]);
    let root = std::env::current_dir().unwrap();
    for row in array(&document(include_str!("runtime-filenames.json"))) {
        let runtime = root.join(text(&row["filename"]));
        let host = Host { platform: "win32", architecture: "x64", runtime: Some(&runtime), variable: &|_| None };
        let resolver = Resolver::new(&root, registry, host, |base, name, _| base.join(name));
        let actual = resolver.command(&bun, None).command.map(|command| command.path);
        assert_eq!(actual, row["matched"].as_bool().unwrap().then(|| path_text(&runtime)), "{}", row["filename"]);
    }
}
