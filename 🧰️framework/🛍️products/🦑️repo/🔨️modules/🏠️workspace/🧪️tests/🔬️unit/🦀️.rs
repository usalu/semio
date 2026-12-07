use super::*;

#[test]
fn double_star_spans_directories() {
    assert!(glob_match("**/*.go", "a/b/two.go").unwrap());
    assert!(glob_match("**/*.go", "root.go").unwrap());
    assert!(!glob_match("*.go", "a/one.go").unwrap());
}

#[test]
fn ignore_precedence_is_last_rule_wins() {
    let ignore = GitIgnore::compile_lines(["build/", "!build/keep.txt"]);
    assert!(ignore.matches_path("build/out.o"));
    assert!(!ignore.matches_path("build/keep.txt"));
}

#[test]
fn missing_config_yields_defaults() {
    let config = parse_repo_config("");
    assert!(!config.logging.session);
    assert!(config.logging.operations);
    assert_eq!(config.logging.detail, "standard");
}

#[test]
fn logging_section_overrides_defaults() {
    let config = parse_repo_config("[logging]\nsession = on\ndetail = \"full\"\n");
    assert!(config.logging.session);
    assert!(config.logging.include_native());
}

#[test]
fn tool_names_match_registry_patterns() {
    assert!(tool_name_matches("VSCODE_*", "VSCODE_GIT_ASKPASS"));
    assert!(tool_name_matches("LC_*", "LC_ALL"));
    assert!(tool_name_matches("*_X_*", "A_X_B"));
    assert!(tool_name_matches("NODE_OPTIONS", "NODE_OPTIONS"));
    assert!(!tool_name_matches("NODE_OPTIONS", "NODE_OPTIONS2"));
    assert!(!tool_name_matches("npm_config_*", "NPM"));
}

#[test]
fn registry_rows_parse_into_tools_and_denied_names() {
    let registry = parse_tool_registry(r#"{"environment":{"deny":["VSCODE_*"]},"tools":[{"id":"git","commands":["git"],"locate":[{"kind":"environment","name":"SEMIO_TOOL_GIT"},{"kind":"path","directories":["/opt/homebrew/bin"]}],"environment":{"deny":["GIT_DIR"],"set":{"A":"1"}}}]}"#).unwrap();
    assert_eq!(registry.deny, vec!["VSCODE_*".to_string()]);
    let git = &registry.tools[0];
    assert_eq!((git.id.as_str(), git.commands.clone(), git.directories.clone(), git.deny.clone()), ("git", vec!["git".to_string()], vec!["/opt/homebrew/bin".to_string()], vec!["GIT_DIR".to_string()]));
    assert_eq!(git.set, vec![("A".to_string(), "1".to_string())]);
    assert!(parse_tool_registry("not json").is_none());
}

#[test]
fn run_tool_runs_a_registered_tool_and_refuses_an_unknown_id() {
    if !program_exists("git") {
        return;
    }
    let result = run_tool("git", &["--version".to_string()], &ToolRunOptions::default()).unwrap();
    assert_eq!(result.status, Some(0));
    assert!(String::from_utf8_lossy(&result.stdout).starts_with("git version"));
    assert!(run_tool("no-such-tool-for-the-registry", &[], &ToolRunOptions::default()).is_err());
}

#[test]
fn declared_invocation_projection_matches_shared_neutral_corpus() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🔨️modules/🏃️process/🧰️tools/🧪️tests/🔎️resolve/📣️invocations/🔣️.json")).unwrap();
    for row in corpus["projections"].as_array().unwrap() {
        let registry = parse_tool_registry(&serde_json::json!({"tools":[{"id":"fixture","commands":row["commands"],"invocations":row["invocations"]}]}).to_string()).unwrap();
        let (selected, prefix) = registered_tool_invocation(&registry.tools[0], row["requested"].as_str().unwrap());
        assert_eq!(selected, row["selected"].as_str().unwrap());
        assert_eq!(prefix, json_strings(row.get("prefix")).as_slice());
    }
    for invalid in corpus["invalid"].as_array().unwrap() {
        assert!(parse_tool_registry(&serde_json::json!({"tools":[{"id":"fixture","commands":["bun","bunx"],"invocations":[invalid]}]}).to_string()).is_none());
    }
    for invalid in corpus["invalidLists"].as_array().unwrap() {
        assert!(parse_tool_registry(&serde_json::json!({"tools":[{"id":"fixture","commands":["bun","bunx"],"invocations":invalid}]}).to_string()).is_none());
    }
}

#[test]
fn mapped_registered_invocation_keeps_prefix_before_caller_arguments() {
    let mut command = spawn_command("bunx");
    command.arg("--version");
    let args = command.get_args().map(|value| value.to_string_lossy().into_owned()).collect::<Vec<_>>();
    assert_eq!(args, vec!["x", "--version"]);
    assert!(command.get_envs().any(|(key,value)| key == "SEMIO_TOOL_RUN" && value.is_some_and(|value| value == "bun")));
}

#[cfg(windows)]
#[test]
fn windows_invocation_recorder() {
    let args = std::env::args().collect::<Vec<_>>();
    if let Some(index) = args.iter().position(|value| value == "--semio-record") {
        println!("SEMIO_ARGV={}", serde_json::to_string(&args[index + 1..]).unwrap());
        std::process::exit(0);
    }
}

#[cfg(windows)]
#[test]
fn windows_batch_invocation_preserves_literal_arguments() {
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let directory = base.join(format!("batch Ω space {}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    let script = directory.join("recorder.cmd");
    let executable = std::env::current_exe().unwrap();
    fs::write(&script, format!("@echo off\r\n\"{}\" windows_invocation_recorder --nocapture -- --semio-record %*\r\n", executable.display())).unwrap();
    let expected = vec!["x", "two words", "Grüße Ω", "a&b|c(d)^e!f", "", "C:\\path\\"];
    let output = spawn_command(script.to_str().unwrap()).args(&expected).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let observed: Vec<String> = serde_json::from_str(stdout.lines().find_map(|line| line.strip_prefix("SEMIO_ARGV=")).unwrap()).unwrap();
    assert_eq!(observed, expected);
    for argument in ["a\"b", "%SEMIO_ARGV_SENTINEL%", "line\nnext"] {
        match spawn_command(script.to_str().unwrap()).arg(argument).env("SEMIO_ARGV_SENTINEL", "expanded").output() {
            Ok(output) => {
                assert!(output.status.success());
                let stdout = String::from_utf8(output.stdout).unwrap();
                let observed: Vec<String> = serde_json::from_str(stdout.lines().find_map(|line| line.strip_prefix("SEMIO_ARGV=")).unwrap()).unwrap();
                assert_eq!(observed, vec![argument]);
            }
            Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput),
        }
    }
    let refused = spawn_command(script.to_str().unwrap()).arg("line\nnext").output().unwrap_err();
    assert_eq!(refused.kind(), std::io::ErrorKind::InvalidInput);
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn shared_glob_vectors_hold_for_the_bounded_matcher() {
    let source: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📡️glob-vectors.json")).unwrap();
    for row in source["vectors"].as_array().unwrap().iter().chain(source["braceVectors"].as_array().unwrap()) {
        assert_eq!(glob_match(row["pattern"].as_str().unwrap(), row["path"].as_str().unwrap()).unwrap(), row["expected"].as_bool().unwrap(), "{row}");
    }
}

#[test]
fn filesystem_expansion_visits_only_reachable_physical_depths() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/physical-glob.json")).unwrap();
    let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = scratch.join(format!("glob-{}", std::process::id()));
    for value in contract["files"].as_array().unwrap() {
        let path = root.join(value.as_str().unwrap());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, []).unwrap();
    }
    for case in contract["cases"].as_array().unwrap() {
        let pattern = root.join(case["pattern"].as_str().unwrap());
        let mut visited = 0;
        let found = filepath_glob_with(pattern.to_str().unwrap(), &mut |count| visited = count).unwrap();
        let expected: Vec<_> = case["expected"].as_array().unwrap().iter().map(|name| root.join(name.as_str().unwrap()).display().to_string()).collect();
        assert_eq!(found, expected, "{pattern:?}");
        assert!(visited <= case["maximumVisits"].as_u64().unwrap() as usize, "{pattern:?} visited {visited}");
    }
    assert!(filepath_glob_at(&root, "{..,one}/x.rs").is_err());
    assert_eq!(filepath_glob_at(&root, "one/x.rs").unwrap(), vec![PathBuf::from("one").join("x.rs").to_string_lossy().to_string()]);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&root, root.join("loop")).unwrap();
        let found = filepath_glob(root.join("**/*.rs").to_str().unwrap()).unwrap();
        assert_eq!(found.len(), 2);
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn literal_path_shortcuts_preserve_full_token_matching() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("literal-paths.json")).unwrap();
    for pattern in cases["patterns"].as_array().unwrap() {
        let rule = Pattern::compile(pattern.as_str().unwrap()).unwrap();
        for path in cases["paths"].as_array().unwrap() {
            let path = path.as_str().unwrap();
            let text: Vec<_> = path.chars().collect();
            let reference = rule.alternatives.iter().any(|tokens| matches_tokens(tokens, &text));
            assert_eq!(rule.matches_repository_path(path), reference, "{pattern} {path}");
        }
    }
}

#[test]
fn ordered_rule_precedence_crosses_candidate_word_boundaries() {
    for count in [1, 5, 6, 7, 8, 9, 63, 64, 65, 127, 128, 129, 513] {
        let mut rules = vec!["*".to_string()];
        rules.extend((0..count).map(|id| format!("unused-{id}.log")));
        rules.push("!retained.log".into());
        let ignore = GitIgnore::compile_lines(rules.iter().map(String::as_str));
        assert!(!ignore.matches_path("retained.log"));
        assert!(ignore.matches_path("ignored.log"));
        rules.push("retained.log".into());
        assert!(GitIgnore::compile_lines(rules.iter().map(String::as_str)).matches_path("retained.log"));
    }
}

#[test]
fn transitively_ignored_subtrees_require_a_covering_rule_and_no_later_exception() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/ignored-subtrees.json")).unwrap();
    for row in contract.as_array().unwrap() {
        let strings = |key: &str| row[key].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>();
        let matcher = GitIgnore::compile_lines(strings("rules"));
        let directory = row["directory"].as_str().unwrap();
        assert_eq!(matcher.ignores_subtree(directory), row["omit"].as_bool().unwrap(), "{row}");
        let actual: Vec<bool> = strings("paths").into_iter().map(|path| matcher.matches_path(path)).collect();
        let expected: Vec<bool> = row["ignored"].as_array().unwrap().iter().map(|value| value.as_bool().unwrap()).collect();
        assert_eq!(actual, expected, "{row}");
    }
}
