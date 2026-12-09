use super::*;

#[test]
fn affected_member_counts_canonical_test_cases() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors()
        .find(|path| path.join("MODULE.bazel").is_file()).unwrap().canonicalize().unwrap();
    let data: Value = serde_json::from_str(include_str!("../../🎯️affected/🧪️tests/direct-member.json")).unwrap();
    let mut args = ["test-file", "--affected", "--dry-run", "--json", "--"].map(String::from).to_vec();
    args.extend(serde_json::from_value::<Vec<String>>(data["changed"].clone()).unwrap());
    let Some(Outcome::Affected { output, notices }) = direct_plan(&root, &root, &args, "en", &|| false) else { panic!("native affected plan") };
    let plan: Value = serde_json::from_str(&output).unwrap();
    let files: Vec<_> = plan["files"].as_array().unwrap().iter().map(|row| row["file"].clone()).collect();
    assert_eq!(Value::Array(files), data["routes"]);
    assert_eq!(notices.len(), 2);
    assert_eq!(notices[0], text("en", "affected.row.member", &[("file", data["changed"][0].as_str().unwrap()), ("tests", &data["memberTests"].to_string())]));
}

#[test]
fn affected_execution_finishes_only_for_an_empty_selection() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors()
        .find(|path| path.join("MODULE.bazel").is_file()).unwrap().canonicalize().unwrap();
    let data: Value = serde_json::from_str(include_str!("../../🎯️affected/🧪️tests/direct-member.json")).unwrap();
    let args = ["test-file", "--affected", "--json", "--bail", "--", data["empty"].as_str().unwrap()].map(str::to_owned);
    assert!(!eligible(&args, false));
    assert!(eligible(&args, true));
    let Some(Outcome::EmptyRun { output, notices, json: true }) = direct_plan(&root, &root, &args, "en", &|| false) else { panic!("empty affected execution") };
    assert_eq!(serde_json::from_str::<Value>(&output).unwrap(), data["emptyRun"]);
    assert_eq!(notices.len(), 2);
    let mut nonempty = args;
    nonempty[5] = data["changed"][0].as_str().unwrap().to_owned();
    assert!(direct_plan(&root, &root, &nonempty, "en", &|| false).is_none());
}

#[test]
fn native_planning_admission_matches_shared_arguments() {
    let cases: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in cases["arguments"].as_array().unwrap() {
        let mut args = vec![String::from("test-file")];
        args.extend(serde_json::from_value::<Vec<String>>(row["args"].clone()).unwrap());
        let expected = &row["expected"];
        let planned = expected["dryRun"] == true || expected["affected"] == true;
        assert_eq!(arguments(&args).is_some_and(|result| result.is_ok()), planned, "{}", row["id"]);
    }
}

#[test]
fn malformed_execution_arguments_are_refused_before_snapshot_admission() {
    let cases: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in cases["arguments"].as_array().unwrap() {
        if !matches!(row["refusal"].as_str(), Some("usage" | "option.unknown" | "option.repeated")) { continue; }
        let mut args = vec![String::from("test-file")];
        args.extend(serde_json::from_value::<Vec<String>>(row["args"].clone()).unwrap());
        assert!(matches!(arguments(&args), Some(Err(_))), "{}", row["id"]);
    }
}

#[test]
fn native_paths_convert_only_host_separators() {
    let cases: Value = serde_json::from_str(include_str!("../../🧪️tests/native-path-components.json")).unwrap();
    let host = if cfg!(windows) { "windows" } else { "posix" };
    for row in cases.as_array().unwrap() {
        assert_eq!(repository_path(Path::new(row["raw"].as_str().unwrap())).as_deref(), row[host].as_str());
        if let Some(expected) = row["direct"][host].as_bool() {
            assert_eq!(direct_change(row[host].as_str().unwrap()), expected);
        }
    }
}

#[test]
fn path_errors_match_shared_checkout_refusals() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|path| path.join("MODULE.bazel").is_file()).unwrap().canonicalize().unwrap();
    let data:Value=serde_json::from_str(include_str!("../../🧪️tests/native-path-refusals.json")).unwrap();
    for row in data.as_array().unwrap() {
        let file=row["file"].as_str().unwrap();
        let refusal=paths(&root,&root,&[file],false,&||false).unwrap().err().unwrap();
        assert_eq!(refusal.key,row["key"].as_str().unwrap());
    }
}

#[test]
fn native_paths_respect_the_declared_suite_table() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/native-table-ownership.json")).unwrap();
    let (table, _) = OwnedJsonSchemaValidator::compile("{}").unwrap()
        .validate_document_with_control(&fixture["table"].to_string(), &ValidationControl::default()).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let ownership = table_ownership(&table, row[0].as_str().unwrap());
        let actual = match ownership {
            TableOwnership::Helper => "helper", TableOwnership::Suite(_) => "suite", TableOwnership::Unowned => "unowned",
        };
        assert_eq!(actual, row[1].as_str().unwrap());
    }
}

#[test]
fn suites_follow_shared_precedence_in_declaration_order() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/native-table-ownership.json")).unwrap();
    let fixture = &fixture["precedence"];
    let (table, _) = OwnedJsonSchemaValidator::compile("{}").unwrap().validate_document_with_control(&fixture.to_string(), &ValidationControl::default()).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let ids: Vec<_> = suites::owners(&table,row["file"].as_str().unwrap()).into_iter().map(|suite| suite["id"].as_str().unwrap()).collect();
        assert_eq!(serde_json::json!(ids),row["owners"]);
    }
}

#[test]
fn oracle_owners_follow_the_shared_reference_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["oracleOwners"].as_array().unwrap() {
        let owner = oracle_owner(row["file"].as_str().unwrap(), |path| {
            Some(row["entries"].as_array().unwrap().iter().any(|entry| entry == path).then(|| "__main__".into()))
        }).unwrap();
        assert_eq!(owner.as_deref(), row["expected"].as_str());
    }
}

#[test]
fn path_declarations_only_win_when_no_source_or_config_can_change_the_runner() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/native-table-ownership.json")).unwrap();
    for row in fixture["pathRules"].as_array().unwrap() {
        let rule = plain_path_rule(row["file"].as_str().unwrap()).and_then(|rule| rule["id"].as_str());
        assert_eq!(rule, row["rule"].as_str());
    }
}

#[test]
fn static_test_imports_match_the_independent_source_corpus() {
    let corpus: Value = serde_json::from_str(include_str!("../../🧭️runner/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in corpus["imports"].as_array().unwrap() {
        assert_eq!(imports::imported(row["text"].as_str().unwrap(), &|| false),
            row["expected"].as_str(), "{}", row["id"]);
    }
}

#[test]
fn plain_import_planning_preserves_ownership_and_cancellation() {
    let file = "pkg/tests/real.ts";
    let bun = "import {it} from 'bun:test';";
    assert_eq!(plain_import_rule(file, imports::imported(bun, &|| false)).unwrap()["id"], "bun-test");
    assert!(plain_import_rule(file, imports::imported(bun, &|| true)).is_none());
    assert!(plain_import_rule(file, imports::imported("import {it} from 'vitest';", &|| false)).is_none());
    assert!(plain_import_rule(file, imports::imported("import {it} from 'bun:test'; import {it} from 'vitest';", &|| false)).is_none());
}

#[test]
fn public_helper_refusal_uses_the_declaring_table_in_both_languages() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/native-table-ownership.json")).unwrap();
    let file = fixture["publicHelper"]["file"].as_str().unwrap();
    let table = fixture["publicHelper"]["table"].as_str().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors()
        .find(|path| path.join("MODULE.bazel").is_file()).unwrap();
    let args = ["test-file", "--dry-run", file].map(String::from);
    for language in ["en", "de"] {
        let Some(Outcome::RefusedPlan { output, notices }) = direct_plan(root, root, &args, language, &|| false) else {
            panic!("native planner did not refuse the declared helper");
        };
        assert_eq!(output, "");
        assert_eq!(notices, [text(language, "file.helper", &[("file", file), ("table", table)])]);
    }
}

#[test]
fn refused_oracle_preserves_adjacent_routes_and_notices() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/native-table-ownership.json")).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors()
        .find(|path| path.join("MODULE.bazel").is_file()).unwrap();
    let file = fixture["mixedOracles"]["orphan"].as_str().unwrap();
    let admitted = fixture["mixedOracles"]["admitted"].as_str().unwrap();
    let helper = fixture["publicHelper"]["file"].as_str().unwrap();
    let table = fixture["publicHelper"]["table"].as_str().unwrap();
    for language in ["en", "de"] {
        let uncompiled = fixture["uncompiledCargo"].as_str().unwrap();
        let args = ["test-file","--dry-run","--json","--",helper,file,uncompiled,admitted].map(str::to_owned);
        let Some(Outcome::RefusedPlan { output, notices }) = direct_plan(root,root,&args,language,&|| false) else {
            panic!("Expected partial plan");
        };
        let plan: Value = serde_json::from_str(&output).unwrap();
        let rows = plan["files"].as_array().unwrap();
        assert_eq!(rows.len(),1);
        assert_eq!(rows[0]["file"],admitted);
        assert_eq!(notices,[text(language,"file.helper",&[("file",helper),("table",table)]),text(language,"oracle.orphan",&[("file",file)]),text(language,"runner.cargo-uncompiled",&[("file",uncompiled)])]);
    }
}

#[test]
fn affected_direct_patterns_match_the_shared_change_corpus() {
    let cases: Value = serde_json::from_str(include_str!("../../🎯️affected/🧪️tests/direct-tests.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let path = case["path"].as_str().unwrap();
        assert_eq!(direct_change(path), case["selected"].as_bool().unwrap(), "{path}");
    }
}

#[test]
fn mixed_feature_and_go_routes_preserve_first_occurrence() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/mixed-native.json")).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors()
        .find(|path| path.join("MODULE.bazel").is_file()).unwrap();
    let mut args = vec!["test-file".into(), "--dry-run".into(), "--json".into()];
    args.extend(fixture["inputs"].as_array().unwrap().iter().map(|file| file.as_str().unwrap().to_owned()));
    let Some(Outcome::Output(output)) = direct_plan(root, root, &args, "en", &|| false) else {
        panic!("native planner did not serve mixed routes");
    };
    let document: Value = serde_json::from_str(&output).unwrap();
    let rows = document["files"].as_array().unwrap();
    for (field, expected) in [("file", "files"), ("mode", "modes"), ("preparationMs", "preparationMs")] {
        assert_eq!(rows.iter().map(|row| row[field].clone()).collect::<Vec<_>>(), *fixture[expected].as_array().unwrap());
    }
}

#[test]
fn live_suite_registrations_follow_the_checkout_policy() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/native-table-policy.json")).unwrap();
    let mut policy = POLICY.clone();
    policy["tables"] = serde_json::json!([fixture["table"]]);
    let read = |policy: &Value| checkout_tables(&policy.to_string(), true, &|| false).map(|tables| tables.into_owned());
    assert_eq!(read(&policy).unwrap(), vec![fixture["table"].clone()]);
    assert!(checkout_tables(&policy.to_string(), true, &||true).is_none());
    policy["tables"][0]["id"] = fixture["invalidId"].clone();
    assert!(read(&policy).is_none());
    policy["tables"] = serde_json::json!([fixture["table"], fixture["table"]]);
    assert!(read(&policy).is_none());
    policy["tables"] = serde_json::json!([fixture["table"]]);
    policy["needs"]["files"] = serde_json::json!([fixture["executionNeed"]]);
    assert!(read(&policy).is_some(), "dry-run plan remains valid with checkout-owned file execution requirements");
    assert!(checkout_tables(&policy.to_string(), false, &|| false).is_none());
    let mut invalid = policy.clone();
    invalid["needs"]["files"][0]["unexpected"] = true.into();
    assert!(read(&invalid).is_none());
    let mut changed_condition = policy.clone();
    changed_condition["needs"]["conditions"]["tracked-checkout"]["checkoutOnly"] = false.into();
    assert!(read(&changed_condition).is_none());
    policy["limits"]["maximumFiles"] = serde_json::json!(1);
    assert!(read(&policy).is_none());
}

#[test]
fn nested_suite_scripts_keep_member_counts_and_canonical_routes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors()
        .find(|path| path.join("MODULE.bazel").is_file()).unwrap().canonicalize().unwrap();
    let rows: Vec<Value> = serde_json::from_str(include_str!("../../🎯️affected/🧪️tests/nested-suite.json")).unwrap();
    for row in rows {
        let directory = row["directory"].as_str().unwrap();
        let script = format!("{directory}/🟦️.ts");
        for changed in [directory, &script] {
            let args = ["test-file", "--affected", "--dry-run", "--json", "--", changed].map(str::to_owned);
            let Some(Outcome::Affected { output, notices }) = direct_plan(&root, &root, &args, "en", &|| false) else { panic!("native affected plan for {changed}") };
            let plan: Value = serde_json::from_str(&output).unwrap();
            assert_eq!(plan["files"].as_array().unwrap().len(), 1);
            assert_eq!(plan["files"][0]["file"], format!("{directory}/{}", row["result"].as_str().unwrap()));
            assert_eq!(plan["files"][0]["suite"], row["suite"]);
            let expected = if changed == directory {
                text("en", "affected.row.member", &[("file", changed), ("tests", &row["members"].to_string())])
            } else { text("en", "affected.row.test", &[("file", changed)]) };
            assert_eq!(notices, [expected]);
        }
    }
}

#[test]
fn deleted_operands_remain_checkout_relative_changes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize().unwrap();
    let data: Value = serde_json::from_str(include_str!("../../🎯️affected/🧪️tests/deleted-sources.json")).unwrap();
    for row in data.as_array().unwrap() {
        let file = row["removed"].as_str().unwrap();
        assert_eq!(paths(&root, &root, &[file,file], true, &|| false).unwrap().ok(), Some(vec![file.to_owned()]));
        assert_eq!(paths(&root, &root, &[file], false, &|| false).unwrap().err().unwrap().key, "file.missing");
    }
}

#[test]
fn native_law_inside_suite_selects_cargo_package() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors()
        .find(|path| path.join("MODULE.bazel").is_file()).unwrap().canonicalize().unwrap();
    let law: Value = serde_json::from_str(include_str!("../../🧪️tests/native-suite-overlap.json")).unwrap();
    let args = ["test-file", "--dry-run", "--json", "--", law["file"].as_str().unwrap()].map(str::to_owned);
    let Some(Outcome::Output(output)) = direct_plan(&root, &root, &args, "en", &|| false) else { panic!("native Cargo route") };
    let plan: Value = serde_json::from_str(&output).unwrap();
    let row = &plan["files"][0];
    assert_eq!(row["mode"], law["mode"]);
    assert_eq!(row["runner"], law["runner"]);
    assert_eq!(row["runsOnHost"], true);
    assert!(row["selection"]["arguments"].as_array().unwrap().contains(&law["package"]));
}

#[test]
fn affected_case_plan_keeps_the_requested_level() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors()
        .find(|path| path.join("MODULE.bazel").is_file()).unwrap().canonicalize().unwrap();
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/case-selection.json")).unwrap();
    let file = format!("{}/🧪️tests/{}/{}", fixture["owner"].as_str().unwrap(), fixture["name"].as_str().unwrap(), fixture["feature"].as_str().unwrap());
    for level in ["quick", "long"] {
        let args = ["test-file", "--affected", "--dry-run", "--json", "--level", level, "--", &file].map(str::to_owned);
        let Some(Outcome::Affected { output, .. }) = direct_plan(&root, &root, &args, "en", &|| false) else { panic!("native affected case plan") };
        let plan: Value = serde_json::from_str(&output).unwrap();
        let route = plan["files"].as_array().unwrap().iter().find(|row| row["file"] == file).unwrap();
        assert_eq!(route["caseTarget"]["arguments"][3], level);
    }
}
