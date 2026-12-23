use super::*;
use serde_json::{Value, json};

#[test]
fn the_same_metadata_projection_binds_the_retained_root_and_members() {
    fn projection(rows: &[Package]) -> Value {
        Value::Array(rows.iter().map(|row| json!({"name":row.name,"library":row.lib,"tests":row.tests,"directory":row.directory})).collect())
    }

    let fixture: Value = serde_json::from_str(include_str!("workspace-projection.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut metadata = fixture["metadata"].clone();
        if let Some(root) = case.get("root") { metadata["workspace_root"] = root.clone(); }
        let bytes = serde_json::to_vec(&metadata).unwrap();
        let direct = packages(&bytes);
        assert_eq!(direct.is_some(), case["hasPackages"] == true, "{}", case["name"]);
        if let Some(direct) = direct { assert_eq!(projection(&direct), fixture["packages"]); }
        let held = described_workspace(&bytes);
        assert_eq!(held.as_ref().and_then(|(root, _)| root.to_str()), case["workspace"].as_str(), "{}", case["name"]);
        if let Some((_, rows)) = held { assert_eq!(projection(&rows), fixture["packages"]); }
    }
}

#[test]
fn selections_match_the_shared_vectors() {
    let corpus: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut metadata = json!({"workspace_members": [], "packages": []});
    for (name, tests) in corpus["packages"].as_object().unwrap() {
        let mut targets = vec![json!({"name": normalize(name), "kind": ["lib"]})];
        targets.extend(tests.as_array().unwrap().iter().map(|test| json!({"name": test, "kind": ["test"]})));
        metadata["workspace_members"].as_array_mut().unwrap().push(json!(name));
        metadata["packages"].as_array_mut().unwrap().push(json!({"id": name, "name": name, "targets": targets}));
    }
    let workspace = packages(&serde_json::to_vec(&metadata).unwrap()).unwrap();
    for row in corpus["selections"].as_array().unwrap() {
        let path = row["path"].as_str().unwrap();
        match select(path, &workspace) {
            Err(key) => assert_eq!(row["error"], key, "{path}"),
            Ok(selection) => assert_eq!(
                row["expected"],
                json!({
                    "path": path, "package": selection.package, "binary": selection.binary,
                    "target": selection.target(), "filter": selection.filter
                }),
                "{path}"
            ),
        }
    }
}

fn strings(value: &Value) -> impl Iterator<Item = &str> {
    value.as_array().into_iter().flatten().filter_map(Value::as_str)
}

#[test]
fn standalone_verdicts_require_the_requested_harness() {
    let corpus: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in corpus["verdicts"].as_array().unwrap() {
        if row.get("owners").is_some() {
            continue;
        }
        let output = strings(&row["output"]).collect::<Vec<_>>().join("\n");
        for (part, expected) in row["parts"].as_array().unwrap().iter().zip(strings(&row["expected"])) {
            let filters: Vec<_> = strings(&part["filters"]).collect();
            for width in [1, 7, 256] {
                let mut evidence = HarnessEvidence::new(part["binary"].as_str().unwrap(), &filters);
                for bytes in output.as_bytes().chunks(width) {
                    evidence.observe(bytes);
                }
                evidence.finish();
                let states: Vec<_> = filters.iter().map(|name| evidence.result(name)).collect();
                let observed = if states.contains(&Some(false)) {
                    "failed"
                } else if states.contains(&None) {
                    "split"
                } else {
                    "ok"
                };
                assert_eq!(observed, expected, "{}", row["id"]);
                if let Some(rows) = row.get("unmatched") {
                    let index = row["parts"].as_array().unwrap().iter().position(|other| other == part).unwrap();
                    let mut want: Vec<_> = strings(&rows[index]).collect();
                    want.sort_unstable();
                    assert_eq!(evidence.unmatched(), want, "{}", row["id"]);
                }
            }
        }
    }
}

#[test]
fn long_diagnostic_lines_do_not_mask_subsequent_test_results() {
    let mut evidence = HarnessEvidence::new("sample", &["case"]);
    let noise = [b'x'; 8192];
    for _ in 0..8193 {
        evidence.observe(&noise);
    }
    evidence.observe(b"\nRunning tests/a.rs (target/debug/deps/sample-1234)\ntest case ... ok\n");
    evidence.finish();
    assert_eq!(evidence.result("case"), Some(true));
}

#[test]
fn merged_arguments_match_the_shared_vectors() {
    let corpus: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in corpus["arguments"].as_array().unwrap() {
        let parts: Vec<Part> = serde_json::from_value(row["parts"].clone()).unwrap();
        let args = arguments(row["target"]["name"].as_str(), &parts);
        assert_eq!(json!(args), row["expected"], "{}", row["id"]);
    }
}

#[test]
fn merge_material_matches_the_environment_vectors() {
    let rows: Value = serde_json::from_str(include_str!("merge-environment.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let material = |side: &str| {
            let environment = serde_json::from_value(row[side].clone()).unwrap();
            merge_material("work", &environment)
        };
        let shared = material("left").zip(material("right")).is_some_and(|(left, right)| left == right);
        assert_eq!(shared, row["share"], "{}", row["name"]);
    }
}

fn rows(corpus: &Value, key: &str) -> Vec<Value> {
    corpus[key].as_array().unwrap().clone()
}

#[test]
fn resolutions_match_the_shared_vectors() {
    let corpus: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows(&corpus, "resolutions") {
        let workspace: Vec<Package> = row["packages"].as_array().unwrap().iter().map(|package| Package {
            id: package["package"].as_str().unwrap().to_owned(),
            name: package["package"].as_str().unwrap().to_owned(),
            lib: package["lib"].as_str().unwrap().to_owned(),
            tests: strings(&package["tests"]).map(str::to_owned).collect(),
            directory: package["directory"].as_str().map(str::to_owned),
        }).collect();
        let lines: Vec<&str> = strings(&row["listing"]).collect();
        let mut evidence = listing::Evidence::new(&workspace);
        for header in lines.iter().filter_map(|line| line.trim_start().strip_prefix("Running ")) {
            let Some(name) = harness_name(header) else { continue; };
            let executable = harness_executable(header).unwrap();
            let (package, target, kind) = workspace.iter().find_map(|package| {
                if package.lib == normalize(name) { return Some((package, package.lib.as_str(), "lib")); }
                package.tests.iter().find(|test| normalize(test) == normalize(name)).map(|test| (package, test.as_str(), "test"))
            }).unwrap();
            let frame = json!({"reason":"compiler-artifact","package_id":package.id,"executable":executable,"target":{"name":target,"kind":[kind]},"profile":{"test":true}});
            evidence.observe(format!("{frame}\n").as_bytes(), |_| {}).unwrap();
        }
        for line in lines { evidence.observe(format!("{line}\n").as_bytes(), |_| {}).unwrap(); }
        let answer = resolve(row["query"].as_str().unwrap(), &evidence.finish(|_| {}).unwrap(), &workspace);
        match (&answer, row.get("expected"), row.get("error")) {
            (Ok(paths), Some(expected), _) => assert_eq!(&json!(paths), expected, "{}", row["id"]),
            (Err(refusal), _, Some(error)) => assert_eq!(&json!(refusal.key()), error, "{}", row["id"]),
            _ => panic!("{} {answer:?}", row["id"]),
        }
    }
}

#[test]
fn declarations_and_file_workspaces_match_the_shared_vectors() {
    let corpus: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let reader = |manifests: &Value| {
        let manifests = manifests.clone();
        move |directory: &str| manifests[directory].as_str().map(str::to_owned)
    };
    let folders = |manifests: &Value| {
        let paths: Vec<String> = manifests.as_object().unwrap().keys().cloned().collect();
        move |directory: &str| {
            let mut names: Vec<String> = paths.iter().filter_map(|path| path.strip_prefix(&format!("{directory}/"))).filter(|name| !name.contains('/')).map(str::to_owned).collect();
            names.sort();
            names
        }
    };
    for row in rows(&corpus, "declarations") {
        let found: Vec<Value> = declared_crates(row["root"].as_str().unwrap(), &reader(&row["manifests"]), &folders(&row["manifests"])).into_iter().map(|(name, workspace)| json!({"name": name, "workspace": workspace})).collect();
        assert_eq!(json!(found), row["expected"], "{}", row["id"]);
    }
    for row in rows(&corpus, "fileWorkspaces") {
        let read = reader(&row["manifests"]);
        let declared = declared_crates(&read("").unwrap_or_default(), &read, &folders(&row["manifests"]));
        assert_eq!(json!(file_workspace(row["file"].as_str().unwrap(), &read, &declared)), row["expected"], "{}", row["id"]);
    }
}

#[test]
fn the_listing_run_builds_only_the_owners_of_files() {
    let workspace = vec![Package { id: "semio-kernel".into(), name: "semio-kernel".into(), lib: "semio_kernel".into(), tests: vec![], directory: Some("/w/kernel".into()) }];
    let mut expected = CARGO.prefix.clone();
    expected.extend(["test", "-p", "semio-kernel", "--tests", "--no-fail-fast", "--message-format=json-render-diagnostics", "--color=never", "--", "--list"].map(str::to_owned));
    assert_eq!(list_arguments(&["/w/kernel/src/pump.rs"], &workspace), expected);
    assert!(list_arguments(&["splits_at_limit"], &workspace).contains(&"--workspace".to_owned()));
}

#[test]
fn retained_rust_selection_matches_the_shared_oracle_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("retained.json")).unwrap();
    let root = std::env::current_dir().unwrap().join("retained-rust-fixture");
    let at = |path: &str| {
        if let Some(relative) = path.strip_prefix('!') {
            std::path::PathBuf::from(relative)
        } else if let Some(sibling) = path.strip_prefix("../") {
            root.parent().unwrap().join(sibling)
        } else {
            root.join(path)
        }
    };
    let merged = |base: &str, row: &Value| {
        let mut result = fixture[base].as_object().unwrap().clone();
        if let Some(changes) = row[base].as_object() {
            result.extend(changes.clone());
        }
        Value::Object(result)
    };
    for row in fixture["cases"].as_array().unwrap() {
        let selector = merged("selector", row);
        let held = merged("held", row);
        let mut metadata = merged("metadata", row);
        metadata["workspace_root"] = json!(at(metadata["workspace_root"].as_str().unwrap()));
        let packages = metadata["packages"].as_array_mut().unwrap();
        if row["metadata"]["duplicate_package"] == true {
            packages.push(packages[0].clone());
        }
        for package in packages {
            package["manifest_path"] = json!(at(package["manifest_path"].as_str().unwrap()));
            let targets = package["targets"].as_array_mut().unwrap();
            if row["metadata"]["duplicate_target"] == true && !targets.is_empty() {
                targets.push(targets[0].clone());
            }
            for target in targets {
                target["src_path"] = json!(at(target["src_path"].as_str().unwrap()));
            }
        }
        let physical = |path: &std::path::Path| {
            let key = path.strip_prefix(&root).ok()?;
            if key.as_os_str().is_empty() {
                return Some(root.clone());
            }
            let key = key.to_str()?.replace('\\', "/");
            if let Some(changed) = row["paths"].get(&key) {
                return changed.as_str().map(at);
            }
            strings(&fixture["paths"]).any(|entry| entry == key).then(|| at(&key))
        };
        let observed = retained::select(
            &serde_json::to_vec(&selector).unwrap(),
            &root,
            held["digest"].as_str().unwrap(),
            &serde_json::to_vec(&metadata).unwrap(),
            physical,
        );
        let answer = match observed {
            Ok(selection) => json!({"binary":selection.binary,"arguments":selection.arguments}),
            Err(reason) => json!(match reason {
                retained::Refusal::Request => "request",
                retained::Refusal::Source => "source",
                retained::Refusal::Package => "package",
                retained::Refusal::Target => "target",
            }),
        };
        assert_eq!(answer, row["expected"], "{}", row["id"]);
    }
}

#[test]
fn retained_rust_receipt_signature_inputs_match_the_shared_vectors() {
    fn extend(base: &mut Value, fields: &Value) {
        if let Some(fields) = fields.as_object() {
            base.as_object_mut().unwrap().extend(fields.clone());
        }
    }

    let fixture: Value = serde_json::from_str(include_str!("retained-receipt.json")).unwrap();
    let expected = serde_json::to_vec(&fixture["invocation"]).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut invocation = fixture["invocation"].clone();
        for key in ["invocation", "selector", "authority"] {
            match key {
                "invocation" => extend(&mut invocation, &row[key]),
                key => extend(&mut invocation[key], &row[key]),
            }
        }
        for key in ["compiler", "store", "capacity"] {
            extend(&mut invocation["authority"][key], &row[key]);
        }
        let mut harness = fixture["evidence"].clone();
        extend(&mut harness, &row["harness"]);
        extend(&mut harness, &row["tamper"]);
        let receipt = json!({
            "version":1,"invocation":invocation,"harness":harness,"signature":"A".repeat(86)
        });
        let result = retained::receipt::signature_input(&serde_json::to_vec(&receipt).unwrap(), &expected);
        if row["accepted"] == true {
            assert_eq!(json!(result.unwrap().text), row["nativeText"], "{}", row["id"]);
        } else if row.get("tamper").is_some() || row.get("signing").is_some() {
            assert!(result.is_ok(), "{}", row["id"]);
        } else {
            assert!(result.is_err(), "{}", row["id"]);
        }
    }
}
