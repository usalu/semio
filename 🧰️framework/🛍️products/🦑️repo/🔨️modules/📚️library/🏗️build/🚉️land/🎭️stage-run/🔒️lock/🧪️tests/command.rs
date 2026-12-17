use crate::{command, execution::ChildResult};
use semio_framework_hash::sha256_hex;
use std::{cell::Cell, fs, path::{Path, PathBuf}, process::Command, time::{SystemTime, UNIX_EPOCH}};

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[test]
#[ignore = "requires an independently issued offline Cargo and short physical fixture root"]
fn physical_command_passes_and_refuses_with_real_cargo() {
    let cargo = PathBuf::from(std::env::var_os("SEMIO_STAGE_TEST_CARGO").expect("Pinned Cargo executable"));
    let parent = PathBuf::from(std::env::var_os("SEMIO_STAGE_TEST_ROOT").expect("Short physical fixture root"));
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let private = Scratch(parent.join(format!("sl-{:05x}", nonce & 0xfffff)));
    fs::create_dir(&private.0).unwrap();
    let root = private.0.join("root");
    let base = private.0.join("b");
    let placement = command::Placement {
        base: Some(&base), home: None,
        test_path_limit: 200,
    };
    fs::create_dir(&root).unwrap();
    let original = "[workspace]\n[package]\nname=\"stage_native_probe\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[lib]\npath=\"lib.rs\"\n";
    fs::write(root.join("Cargo.toml"), original).unwrap();
    fs::write(root.join("lib.rs"), "pub fn evidence() {}").unwrap();
    let invoke = |cwd: &Path, args: &[&str]| {
        let output = Command::new(&cargo).args(args).current_dir(cwd)
            .env("CARGO_HOME", private.0.join("cargo-cache"))
            .env("CARGO_TARGET_DIR", private.0.join("target"))
            .env("RUSTC", cargo.with_file_name(if cfg!(windows) { "rustc.exe" } else { "rustc" }))
            .env("RUSTDOC", cargo.with_file_name(if cfg!(windows) { "rustdoc.exe" } else { "rustdoc" }))
            .env("RUSTC_WRAPPER", "").env("RUSTC_WORKSPACE_WRAPPER", "")
            .env("CARGO_BUILD_RUSTC_WRAPPER", "").env("CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER", "")
            .output().unwrap();
        let bytes = if matches!(args[0], "metadata" | "test") && output.status.success() { &output.stdout } else { &output.stderr };
        ChildResult { status: output.status.code(), output: String::from_utf8_lossy(bytes).into_owned() }
    };
    let generated = invoke(&root, &["generate-lockfile", "--offline"]);
    assert_eq!(generated.status, Some(0), "{}", generated.output);
    let prior = fs::read(root.join("Cargo.lock")).unwrap();
    for (language, version, status, substitute) in [("en", "0.2.0", "passed", false), ("de", "0.2.0", "passed", false),
        ("de", "invalid", "failed", false), ("en", "0.2.0", "cancelled", false), ("en", "0.2.0", "failed", true)] {
        let stage = private.0.join(format!("{language}-{status}-{substitute}"));
        fs::create_dir_all(stage.join("tree")).unwrap();
        let manifest = original.replace("0.1.0", version);
        fs::write(stage.join("tree/Cargo.toml"), &manifest).unwrap();
        let edition = serde_json::json!({"version":1,"id":"stage","title":"","lane":"a",
            "bases":{"Cargo.toml":sha256_hex(original.as_bytes())},"deletes":[]});
        let document = serde_json::to_vec(&edition).unwrap();
        fs::write(stage.join("stage.json"), &document).unwrap();
        let overlay = crate::overlay::path(&root, &stage, "a", &placement, &|| false).expect("Physical overlay scope");
        let cancelled = Cell::new(false);
        let run = |cwd: &Path, args: &[&str]| {
            let result = invoke(cwd, args);
            if status == "cancelled" { cancelled.set(true); }
            if substitute && result.status == Some(0) && args[0] == "update" {
                fs::write(cwd.join("Cargo.lock"), &prior).unwrap();
            }
            result
        };
        let result = command::run_selected(&root, &stage, &placement, language, &crate::ingress::Operation::Lock, &|| cancelled.get(), |_| {}, run)
            .unwrap_or_else(|| panic!("Native scope for {language}/{version} into {}", overlay.display()));
        assert_eq!(result.status, status, "{}", result.render(language, false));
        if status == "passed" {
            let lock = fs::read(stage.join("tree/Cargo.lock")).unwrap();
            assert_ne!(lock, prior);
            assert!(String::from_utf8(lock).unwrap().contains(r#"version = "0.2.0""#));
            let base_lock = stage.join("base").join(sha256_hex(&prior));
            assert_eq!(fs::read(base_lock).unwrap(), prior);
        } else {
            assert!(!stage.join("tree/Cargo.lock").exists());
            assert_eq!(fs::read(stage.join("stage.json")).unwrap(), document);
        }
        assert_eq!(fs::read(root.join("Cargo.lock")).unwrap(), prior);
    }

    let workspace = private.0.join("workspace");
    for (directory, name) in [("member-a", "stage_ws_a"), ("member-b", "stage_ws_b")] {
        let member = workspace.join("crates").join(directory);
        fs::create_dir_all(member.join("src")).unwrap();
        fs::write(member.join("Cargo.toml"), format!("[package]\nname=\"{name}\"\nversion=\"0.1.0\"\nedition=\"2021\"\n")).unwrap();
        fs::write(member.join("src/lib.rs"), "pub fn evidence() {}").unwrap();
    }
    let before = "[workspace]\nresolver=\"2\"\nmembers=[\"crates/member-a\"]\n";
    let after = "[workspace]\nresolver=\"2\"\nmembers=[\"crates/member-*\"]\n";
    fs::write(workspace.join("Cargo.toml"), before).unwrap();
    assert_eq!(invoke(&workspace, &["generate-lockfile", "--offline"]).status, Some(0));
    let live_lock = fs::read(workspace.join("Cargo.lock")).unwrap();
    let stage = private.0.join("member-pattern");
    fs::create_dir_all(stage.join("tree")).unwrap();
    fs::write(stage.join("tree/Cargo.toml"), after).unwrap();
    let doc = serde_json::json!({"version":1,"id":"stage","title":"","lane":"a",
        "bases":{"Cargo.toml":sha256_hex(before.as_bytes())},"deletes":[]});
    fs::write(stage.join("stage.json"), serde_json::to_vec(&doc).unwrap()).unwrap();
    let mut calls = Vec::new();
    let result = command::run_selected(&workspace, &stage, &placement, "en", &crate::ingress::Operation::Lock, &|| false, |_| {}, |cwd, argv| {
        calls.push(argv[0].to_owned());
        invoke(cwd, argv)
    }).expect("Bounded nested Cargo members");
    assert_eq!(result.status, "passed", "{}", result.render("en", false));
    assert_eq!(calls, ["update", "metadata"]);
    assert_eq!(fs::read(workspace.join("Cargo.lock")).unwrap(), live_lock);
    let staged = fs::read_to_string(stage.join("tree/Cargo.lock")).unwrap();
    assert!(staged.contains(r#"name = "stage_ws_a""#) && staged.contains(r#"name = "stage_ws_b""#));

    let stage = private.0.join("metadata-query");
    fs::create_dir_all(stage.join("tree")).unwrap();
    fs::write(stage.join("tree/Cargo.toml"), original.replace("0.1.0", "0.3.0")).unwrap();
    let record = serde_json::to_vec(&serde_json::json!({"version":1,"id":"stage","title":"","lane":"a",
        "bases":{"Cargo.toml":sha256_hex(original.as_bytes())},"deletes":[]})).unwrap();
    fs::write(stage.join("stage.json"), &record).unwrap();
    let args = ["metadata", "--no-deps", "--format-version=1", "--offline"].map(str::to_owned);
    let query = crate::ingress::Operation::Cargo { kind: crate::ingress::CargoKind::Metadata, store: "shared", configuration: "prototype", manifest: "Cargo.toml", args: &args, targets: Vec::new() };
    let result = command::run_selected(&root, &stage, &placement, "de", &query, &|| false, |_| {}, invoke)
        .expect("Native staged metadata");
    assert_eq!(result.status, "passed", "{}", result.render("de", false));
    let output: serde_json::Value = serde_json::from_str(&result.render("de", true)).unwrap();
    let metadata: serde_json::Value = serde_json::from_str(output["lines"][0].as_str().unwrap()).unwrap();
    assert_eq!(metadata["packages"][0]["version"], "0.3.0");
    assert!(metadata["packages"][0]["manifest_path"].as_str().unwrap().starts_with(output["overlay"].as_str().unwrap()));
    assert_eq!(fs::read(stage.join("stage.json")).unwrap(), record);
    assert!(!stage.join("tree/Cargo.lock").exists());
    assert_eq!(fs::read(root.join("Cargo.lock")).unwrap(), prior);

    let compiler_cases: serde_json::Value = serde_json::from_str(include_str!("compiler.json")).unwrap();
    for row in compiler_cases.as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let event = row["event"].as_str().unwrap();
        let stage = private.0.join(name);
        fs::create_dir_all(stage.join("tree")).unwrap();
        let selected = original.replace("edition=", "description=\"staged compiler input\"\nedition=");
        fs::write(stage.join("tree/Cargo.toml"), &selected).unwrap();
        fs::write(stage.join("stage.json"), &record).unwrap();
        let staged_lock = stage.join("tree/Cargo.lock");
        match row["lock"].as_str().unwrap() {
            "original" => fs::write(&staged_lock, &prior).unwrap(),
            "invalid" => fs::write(&staged_lock, b"version = 4\n").unwrap(),
            "missing" => fs::write(stage.join("tree/Cargo.toml"), selected.replace("0.1.0", "0.9.0")).unwrap(),
            _ => panic!("Unknown fixture lock"),
        }
        let staged_before = fs::read(&staged_lock).ok();
        let words = ["stage", "cargo", name, "--", "check", "--frozen"].map(str::to_owned);
        let operation = crate::ingress::parse(&words).unwrap().operation;
        let cancelled = Cell::new(false);
        let mut calls = 0;
        let result = command::run_selected(&root, &stage, &placement, "en", &operation, &|| cancelled.get(),
            |_| { if event == "cancel" { cancelled.set(true); } }, |overlay, argv| {
                calls += 1;
                let expected = overlay.join("Cargo.toml");
                assert_eq!(argv, ["check", "--frozen", "--manifest-path", expected.to_str().unwrap()]);
                assert_eq!(fs::read_to_string(expected).unwrap(), selected);
                if event == "swap" {
                    fs::write(overlay.join("Cargo.lock"), b"version = 4\n").unwrap();
                    return ChildResult { status: Some(0), output: String::new() };
                }
                invoke(&root, argv)
            });
        assert_eq!(result.as_ref().map_or("declined", |answer| answer.status), row["status"], "{name}");
        assert_eq!(calls, row["calls"], "{name}");
        assert_eq!(fs::read(stage.join("stage.json")).unwrap(), record);
        assert_eq!(fs::read(&staged_lock).ok(), staged_before);
        assert_eq!(fs::read(root.join("Cargo.lock")).unwrap(), prior);
    }

    let library_stage = private.0.join("library-only");
    fs::create_dir_all(library_stage.join("tree")).unwrap();
    fs::write(library_stage.join("stage.json"), serde_json::to_vec(&serde_json::json!({
        "version":1,"id":"stage","title":"","lane":"a","bases":{},"deletes":[]
    })).unwrap()).unwrap();
    let src = root.join("src");
    fs::create_dir(&src).unwrap();
    fs::write(src.join("main.rs"), "compile_error!(\"default target must stay excluded\");").unwrap();
    let out = invoke(&root, &["test", "--frozen"]);
    assert_eq!(out.status, Some(101));
    assert!(out.output.contains("default target must stay excluded"));
    let words = ["stage", "cargo", "library-only", "--", "test", "--frozen", "--lib"].map(str::to_owned);
    let operation = crate::ingress::parse(&words).unwrap().operation;
    let answer = command::run_selected(&root, &library_stage, &placement, "en", &operation, &|| false, |_| {}, |overlay, argv| {
        let manifest = overlay.join("Cargo.toml");
        assert_eq!(argv, ["test", "--frozen", "--lib", "--manifest-path", manifest.to_str().unwrap()]);
        invoke(&root, argv)
    }).unwrap();
    assert_eq!(answer.status, "passed", "{}", answer.render("en", false));
    fs::remove_dir_all(&src).unwrap();

    let rust_cases: serde_json::Value = serde_json::from_str(include_str!("compiler-source.json")).unwrap();
    let live_rust = fs::read(root.join("lib.rs")).unwrap();
    let staged_rust = "pub fn evidence() {}\n#[test] fn stage_uses_replacement() { evidence(); }\n\
        #[used] static ARTIFACT_MARKER: [u8; 26] = *b\"stage-native-build-marker!\";\n";
    let artifact = private.0.join("target/debug/libstage_native_probe.rlib");
    for row in rust_cases.as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let event = row["event"].as_str().unwrap();
        let verb = row["verb"].as_str().unwrap();
        let stage = private.0.join(name);
        fs::create_dir_all(stage.join("tree")).unwrap();
        let edited = stage.join("tree/lib.rs");
        fs::write(&edited, staged_rust).unwrap();
        let base_digest = row["base"].as_str().map(|base| if base == "original" { sha256_hex(&live_rust) } else { "e".repeat(64) });
        let record = serde_json::to_vec(&serde_json::json!({"version":1,"id":"stage","title":"","lane":"a",
            "bases":{"lib.rs":base_digest},"deletes":[]})).unwrap();
        fs::write(stage.join("stage.json"), &record).unwrap();
        let words = ["stage", "cargo", name, "--", verb, "--frozen"].map(str::to_owned);
        let operation = crate::ingress::parse(&words).unwrap().operation;
        if verb == "build" && row["status"] == "passed" { assert!(!artifact.exists()); }
        let mut calls = 0;
        let result = command::run_selected(&root, &stage, &placement, "en", &operation, &|| false, |_| {}, |overlay, argv| {
            calls += 1;
            let manifest = overlay.join("Cargo.toml");
            let rust = overlay.join("lib.rs");
            assert_eq!(argv, [verb, "--frozen", "--manifest-path", manifest.to_str().unwrap()]);
            assert_eq!(fs::read_to_string(&rust).unwrap(), staged_rust);
            match event {
                "overlay" => fs::write(rust, &live_rust).unwrap(),
                "stage" => fs::write(&edited, &live_rust).unwrap(),
                "compile" => return invoke(&root, argv),
                _ => panic!("Unknown compiler replacement case"),
            }
            ChildResult { status: Some(0), output: String::new() }
        });
        assert_eq!(result.as_ref().map_or("declined", |answer| answer.status), row["status"], "{name}");
        assert_eq!(calls, row["calls"], "{name}");
        if verb == "test" && row["status"] == "passed" {
            assert!(result.unwrap().render("en", false).contains("test stage_uses_replacement ... ok"));
        }
        if verb == "build" && row["status"] == "passed" {
            let marker = b"stage-native-build-marker!";
            assert!(fs::read(&artifact).unwrap().windows(marker.len()).any(|bytes| bytes == marker));
        }
        assert_eq!(fs::read(stage.join("stage.json")).unwrap(), record);
        assert_eq!(fs::read(root.join("lib.rs")).unwrap(), live_rust);
        assert_eq!(fs::read(root.join("Cargo.lock")).unwrap(), prior);
        assert!(!stage.join("tree/Cargo.lock").exists());
    }

    let warm = command::run_selected(&root, &stage, &placement, "de", &query, &|| false, |_| {}, invoke)
        .expect("Authenticated warm staged metadata");
    assert_eq!(warm.status, "passed");
    let warm: serde_json::Value = serde_json::from_str(&warm.render("de", true)).unwrap();
    assert_eq!(warm["overlay"], output["overlay"]);

    for operation in [&crate::ingress::Operation::Lock, &query] {
        let stage = private.0.join(format!("stop-{}", operation.name()));
        fs::create_dir_all(stage.join("tree")).unwrap();
        fs::write(stage.join("tree/Cargo.toml"), original.replace("0.1.0", "0.3.0")).unwrap();
        fs::write(stage.join("stage.json"), &record).unwrap();
        let cancelled = Cell::new(false);
        let prefix = if matches!(operation, crate::ingress::Operation::Lock) { "[stage] (1/1) locking" } else { "[stage] cargo " };
        let notice = |text: &str| { if text.starts_with(prefix) { cancelled.set(true); } };
        let outcome = command::run_selected(&root, &stage, &placement, "en", operation, &|| cancelled.get(), notice, |_, _| {
            panic!("Cancelled Stage attempted to launch Cargo");
        }).unwrap();
        assert_eq!(outcome.status, "cancelled");
        assert_eq!(fs::read(stage.join("stage.json")).unwrap(), record);
        assert!(!stage.join("tree/Cargo.lock").exists());
    }

    let stage = private.0.join("nested-metadata");
    let path = "nested/Cargo.toml";
    fs::create_dir_all(root.join("nested")).unwrap();
    fs::create_dir_all(stage.join("tree/nested")).unwrap();
    fs::write(root.join(path), original).unwrap();
    fs::copy(root.join("lib.rs"), root.join("nested/lib.rs")).unwrap();
    fs::write(stage.join("tree").join(path), original.replace("0.1.0", "0.4.0")).unwrap();
    let record = serde_json::to_vec(&serde_json::json!({"version":1,"id":"stage","title":"","lane":"a",
        "bases":{(path):sha256_hex(original.as_bytes())},"deletes":[]})).unwrap();
    fs::write(stage.join("stage.json"), &record).unwrap();
    assert!(command::run_selected(&root, &stage, &placement, "en", &query, &|| false, |_| {}, |_, _| {
        panic!("An implicit root manifest cannot select a nested stage")
    }).is_none());
    let args = ["metadata", "--no-deps", "--format-version=1", "--frozen", "--manifest-path", path].map(str::to_owned);
    let query = crate::ingress::Operation::Cargo { kind: crate::ingress::CargoKind::Metadata, store: "shared", configuration: "prototype", manifest: path, args: &args, targets: Vec::new() };
    let result = command::run_selected(&root, &stage, &placement, "en", &query, &|| false, |_| {}, invoke)
        .expect("Explicit nested staged metadata");
    assert_eq!(result.status, "passed", "{}", result.render("en", false));
    let output: serde_json::Value = serde_json::from_str(&result.render("en", true)).unwrap();
    let metadata: serde_json::Value = serde_json::from_str(output["lines"][0].as_str().unwrap()).unwrap();
    assert_eq!(metadata["packages"][0]["version"], "0.4.0");
    assert_eq!(Path::new(metadata["packages"][0]["manifest_path"].as_str().unwrap()), Path::new(output["overlay"].as_str().unwrap()).join(path));
    assert_eq!(fs::read(stage.join("stage.json")).unwrap(), record);
}
