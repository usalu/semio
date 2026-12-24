use super::*;
use semio_framework_test_fixtures::fixture_path;

#[semio_framework_async_macros::async_test]
async fn interaction_spec_parses_box_asset() {
    let raw = std::fs::read_to_string(fixture_path!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/📦️box.json")).expect("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/📦️box.json").leak();
    let spec: InteractionSpec = semio_framework_pack_json::from_json_str(raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("📦️box.json parses as InteractionSpec");
    assert_eq!(spec.id, "primitive.box");
    assert_eq!(spec.machine.initial, "idle");
    assert!(spec.state("first_corner").is_some());
    assert!(spec.state("ready").is_some());
    assert_eq!(spec.commit.operation.action, "primitive.createBoxFromCorners");
    assert!(spec.commit.operation.params.contains_key("cornerA"));
    assert!(spec.commit.operation.params.contains_key("cornerB"));
    assert!(spec.commit.operation.params.contains_key("height"));
    assert_eq!(spec.commit.from_states, vec!["ready".to_string()]);
}

#[semio_framework_async_macros::async_test]
async fn interaction_spec_parses_sphere_asset_with_command_finish() {
    let raw = std::fs::read_to_string(fixture_path!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/🌐️sphere.json")).expect("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/🌐️sphere.json").leak();
    let spec: InteractionSpec = semio_framework_pack_json::from_json_str(raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("🌐️sphere.json parses as InteractionSpec");
    assert_eq!(spec.id, "solid.sphere");
    assert_eq!(spec.commit.operation.action, "command.finish");
    assert!(spec.display.states.iter().any(|s| s.state == "radius"));
}

#[semio_framework_async_macros::async_test]
async fn interaction_spec_parses_all_energy_and_structure_classic_assets() {
    let sources = [
        std::fs::read_to_string(fixture_path!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🔥️aec.building.energy/🕹️interactions/🧱️constructBasePlate.json")).expect("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🔥️aec.building.energy/🕹️interactions/🧱️constructBasePlate.json").leak(),
        std::fs::read_to_string(fixture_path!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🔥️aec.building.energy/🕹️interactions/🚧️constructExternalWall.json")).expect("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🔥️aec.building.energy/🕹️interactions/🚧️constructExternalWall.json").leak(),
        std::fs::read_to_string(fixture_path!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🔥️aec.building.energy/🕹️interactions/🚢️constructHull.json")).expect("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🔥️aec.building.energy/🕹️interactions/🚢️constructHull.json").leak(),
        std::fs::read_to_string(fixture_path!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🔥️aec.building.energy/🕹️interactions/🏠️constructRoof.json")).expect("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🔥️aec.building.energy/🕹️interactions/🏠️constructRoof.json").leak(),
        std::fs::read_to_string(fixture_path!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🔥️aec.building.energy/🕹️interactions/🪟️constructWindows.json")).expect("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🔥️aec.building.energy/🕹️interactions/🪟️constructWindows.json").leak(),
        std::fs::read_to_string(fixture_path!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🌉️aec.building/🕹️interactions/🧱️constructOneWayRe-72a083.json")).expect("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🌉️aec.building/🕹️interactions/🧱️constructOneWayRe-72a083.json").leak(),
        std::fs::read_to_string(fixture_path!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🌉️aec.building/🕹️interactions/🏛️constructReinforc-411bd6.json")).expect("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🌉️aec.building/🕹️interactions/🏛️constructReinforc-411bd6.json").leak(),
        std::fs::read_to_string(fixture_path!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🌉️aec.building/🕹️interactions/🛡️constructReinforc-c38891.json")).expect("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🌉️aec.building/🕹️interactions/🛡️constructReinforc-c38891.json").leak(),
        std::fs::read_to_string(fixture_path!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🌉️aec.building/🕹️interactions/🚧️constructReinforc-e8fc67.json")).expect("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🌉️aec.building/🕹️interactions/🚧️constructReinforc-e8fc67.json").leak(),
    ];
    for raw in sources {
        let spec: InteractionSpec = semio_framework_pack_json::from_json_str(raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("asset parses as InteractionSpec");
        assert!(matches!(spec.commit.operation.action.as_str(), "construct.parts" | "construct.hosted"));
        assert!(spec.commit.operation.params.contains_key("attributes"));
        assert!(spec.commit.operation.params.contains_key("typology"));
    }
}

/// 🤝️ Regression guard: every `interaction/*.json` asset in the tree must parse as
/// `InteractionSpec` — catches schema drift between the JSON assets and these Rust types.
#[semio_framework_async_macros::async_test]
async fn every_interaction_asset_on_disk_parses_as_interaction_spec() {
    let root = fixture_path!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions");
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with(".json")) && path.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()) == Some("🕹️interactions") {
                out.push(path);
            }
        }
    }
    let mut files = Vec::new();
    walk(&root, &mut files);
    assert!(files.len() >= 40, "expected at least 40 interaction assets, found {}", files.len());
    let mut failures = Vec::new();
    for file in &files {
        let raw = std::fs::read_to_string(file).expect("read asset");
        if let Err(err) = semio_framework_pack_json::from_json_str::<InteractionSpec>(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject) {
            failures.push(format!("{}: {}", file.display(), err));
        }
    }
    assert!(failures.is_empty(), "{} interaction assets failed to parse:\n{}", failures.len(), failures.join("\n"));
}

#[semio_framework_async_macros::async_test]
async fn evaluate_expr_supports_path_const_var_and_boolean_combinators() {
    let mut context = std::collections::HashMap::new();
    context.insert("height".to_string(), DslValue::float(2.5));
    context.insert("origin".to_string(), DslValue::Array(vec![DslValue::float(0.0), DslValue::float(0.0), DslValue::float(0.0)]));
    let env = ExprEnv { context: &context, event: None, definitions: None, result: None };
    let vars = std::collections::HashMap::new();

    let path_expr = Expr::Path { root: ExprPathRoot::Context, segments: vec![ExprPathSegment::Field { name: "height".into() }] };
    assert_eq!(evaluate_expr(&path_expr, &env, &vars), DslValue::float(2.5));

    let exists_expr = Expr::Exists { target: ExprPathTarget { root: ExprPathRoot::Context, segments: vec![ExprPathSegment::Field { name: "origin".into() }] } };
    assert_eq!(evaluate_expr(&exists_expr, &env, &vars), DslValue::Bool(true));

    let missing_exists_expr = Expr::Exists { target: ExprPathTarget { root: ExprPathRoot::Context, segments: vec![ExprPathSegment::Field { name: "missing".into() }] } };
    assert_eq!(evaluate_expr(&missing_exists_expr, &env, &vars), DslValue::Bool(false));

    let binop_expr = Expr::Binop { operation: ExprBinop::Greater, left: Box::new(path_expr.clone()), right: Box::new(Expr::Const { value: DslValue::float(1.0) }) };
    assert_eq!(evaluate_expr(&binop_expr, &env, &vars), DslValue::Bool(true));

    let all_expr = Expr::All { args: vec![exists_expr, binop_expr] };
    assert_eq!(evaluate_expr(&all_expr, &env, &vars), DslValue::Bool(true));

    let let_expr = Expr::Let {
        bindings: vec![ExprBinding { name: "h".into(), value: Box::new(path_expr) }],
        body: Box::new(Expr::Binop { operation: ExprBinop::Multiply, left: Box::new(Expr::Var { name: "h".into() }), right: Box::new(Expr::Const { value: DslValue::float(2.0) }) }),
    };
    assert_eq!(evaluate_expr(&let_expr, &env, &vars), DslValue::float(5.0));
}

#[semio_framework_async_macros::async_test]
async fn interaction_spec_guard_evaluates_against_context() {
    let raw = std::fs::read_to_string(fixture_path!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🔥️aec.building.energy/🕹️interactions/🚧️constructExternalWall.json")).expect("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🔥️aec.building.energy/🕹️interactions/🚧️constructExternalWall.json").leak();
    let spec: InteractionSpec = semio_framework_pack_json::from_json_str(raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("parses");
    let mut context = std::collections::HashMap::new();
    let env_without = ExprEnv { context: &context, event: None, definitions: None, result: None };
    assert!(!spec.guard("fromSelection", &env_without));
    context.insert("path".to_string(), DslValue::String("curve".to_string()));
    let env_with = ExprEnv { context: &context, event: None, definitions: None, result: None };
    assert!(spec.guard("fromSelection", &env_with));
    assert!(!spec.guard("unknownGuard", &env_with));
}

#[semio_framework_async_macros::async_test]
async fn expression_operator_fixture_evaluates_known_operators_and_refuses_unknown_ones() {
    let raw = std::fs::read_to_string(fixture_path!("../../🧪️tests/🧫️fixtures/🧮️expression-operators/🔣️.json")).expect("operator fixture");
    let fixture = semio_framework_pack_json::parse(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture json");
    let cases = fixture.get("cases").and_then(semio_framework_pack_json::Value::as_array).expect("cases");
    assert!(cases.len() >= 20);
    let context = std::collections::HashMap::new();
    let env = ExprEnv { context: &context, event: None, definitions: None, result: None };
    let vars = std::collections::HashMap::new();
    for case in cases {
        let name = case.get("name").and_then(semio_framework_pack_json::Value::as_str).expect("name");
        let decoded = <Expr as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(case.get("expr").expect("expr")));
        let expect = case.get("expect").expect("expect");
        if expect.get("decodeError").is_some() {
            assert!(decoded.is_err(), "{name}: an unknown operator must refuse to decode, got {decoded:?}");
            continue;
        }
        let expr = decoded.unwrap_or_else(|error| panic!("{name}: {error}"));
        let want = semio_framework_pack_json::to_dsl_value(expect.get("value").expect("value"));
        let got = evaluate_expr(&expr, &env, &vars);
        match (&want, &got) {
            (DslValue::Bool(a), DslValue::Bool(b)) => assert_eq!(a, b, "{name}"),
            _ => assert_eq!(want.as_f64(), got.as_f64(), "{name}: {got:?}"),
        }
    }
}

fn close(want: &DslValue, got: &DslValue, tolerance: f64) -> bool {
    match (want, got) {
        (DslValue::Array(want), DslValue::Array(got)) => want.len() == got.len() && want.iter().zip(got).all(|(want, got)| close(want, got, tolerance)),
        (DslValue::Object(want), DslValue::Object(got)) => want.len() == got.len() && want.iter().all(|(key, want)| got.iter().any(|(other, got)| other == key && close(want, got, tolerance))),
        (DslValue::Number(_), DslValue::Number(_)) => want.as_f64().zip(got.as_f64()).is_some_and(|(want, got)| (want - got).abs() <= tolerance * want.abs().max(1.0)),
        _ => want == got,
    }
}

fn context_of(value: Option<&DslValue>) -> std::collections::HashMap<String, DslValue> {
    value.and_then(DslValue::as_object).unwrap_or_default().iter().cloned().collect()
}

#[semio_framework_async_macros::async_test]
async fn expression_function_fixture_evaluates_every_case() {
    let raw = std::fs::read_to_string(fixture_path!("../../🧪️tests/🧫️fixtures/🧩️expression-functions/🔣️.json")).expect("function fixture");
    let fixture = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture json"));
    let tolerance = fixture.get("tolerance").and_then(DslValue::as_f64).expect("tolerance");
    let cases = fixture.get("cases").and_then(DslValue::as_array).expect("cases");
    assert!(cases.len() >= 100);
    let vars = std::collections::HashMap::new();
    for case in cases {
        let name = case.get("name").and_then(DslValue::as_str).expect("name");
        let decoded = <Expr as semio_framework_value::FromValue>::from_value(case.get("expr").expect("expr").clone());
        let expect = case.get("expect").expect("expect");
        if expect.get("decodeError").is_some() {
            assert!(decoded.is_err(), "{name}: must refuse to decode, got {decoded:?}");
            continue;
        }
        let expr = decoded.unwrap_or_else(|error| panic!("{name}: {error}"));
        let context = context_of(case.get("context"));
        let env = ExprEnv { context: &context, event: case.get("event"), definitions: None, result: None };
        let got = evaluate_expr(&expr, &env, &vars);
        let want = expect.get("value").expect("value");
        assert!(close(want, &got, tolerance), "{name}: want {want:?}, got {got:?}");
    }
}

fn over(function: &str, points: &str) -> DslValue {
    let source = format!(r#"{{"kind":"call","function":"{function}","args":[{{"kind":"const","value":{points}}}]}}"#);
    let expr: Expr = semio_framework_pack_json::from_json_str(&source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("call");
    let context = std::collections::HashMap::new();
    evaluate_expr(&expr, &ExprEnv { context: &context, event: None, definitions: None, result: None }, &std::collections::HashMap::new())
}

#[semio_framework_async_macros::async_test]
async fn an_outline_has_an_area_in_its_own_plane_or_names_why_not() {
    for (points, defect, area) in [
        ("[[0,0,0],[2,0,0],[2,2,0],[0,2,0]]", "", Some(4.0)),
        ("[[0,0,0],[3,0,0],[3,0,2],[0,0,2]]", "", Some(6.0)),
        ("[[0,0,0],[2,2,0],[2,0,0],[0,2,0]]", "selfIntersecting", None),
        ("[[0,0,0],[1,0,0],[1,1,0],[0,1,0.5]]", "nonPlanar", None),
    ] {
        assert_eq!(over("polygonDefect", points), DslValue::String(defect.into()), "{points}");
        assert_eq!(over("polygonArea", points).as_f64(), area, "{points}");
    }
    assert!(over("polygonDefect", "[[0,0,0],[1,0,0]]").is_null());
}

fn spec_with(definitions: &str, guard: &str) -> Result<InteractionSpec, semio_framework_value::ValueError> {
    let raw = format!(
        r#"{{"schema":"spatial.interaction","id":"t","version":"1","definitions":{definitions},"guards":[{{"name":"g","expr":{guard}}}],"machine":{{"initial":"s","states":[{{"name":"s"}}]}},"commit":{{"operation":{{"kind":"action","action":"construct.parts"}}}}}}"#
    );
    semio_framework_pack_json::from_json_str(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject)
}

#[semio_framework_async_macros::async_test]
async fn definitions_resolve_earlier_names_and_refuse_unknown_later_and_duplicate_ones() {
    let reference = |name: &str| format!(r#"{{"kind":"definition","name":"{name}"}}"#);
    let one = r#"{"name":"one","value":{"kind":"const","value":1}}"#;
    let twice = format!(r#"[{one},{{"name":"two","value":{{"kind":"binop","operation":"+","left":{0},"right":{0}}}}}]"#, reference("one"));
    let spec = spec_with(&twice, &format!(r#"{{"kind":"binop","operation":"==","left":{},"right":{{"kind":"const","value":2}}}}"#, reference("two"))).expect("decodes");
    let context = std::collections::HashMap::new();
    let env = ExprEnv { context: &context, event: None, definitions: None, result: None };
    let before = definition_evaluations();
    assert!(spec.guard("g", &env));
    assert_eq!(definition_evaluations() - before, 2);
    assert!(spec_with(&format!("[{one}]"), &reference("missing")).is_err());
    assert!(spec_with(&format!(r#"[{{"name":"early","value":{}}},{one}]"#, reference("one")), &reference("early")).is_err());
    assert!(spec_with(&format!("[{one},{one}]"), &reference("one")).is_err());
}

#[semio_framework_async_macros::async_test]
async fn a_definition_never_sees_outer_variables() {
    let spec = spec_with(
        r#"[{"name":"outer","value":{"kind":"var","name":"x"}}]"#,
        r#"{"kind":"let","bindings":[{"name":"x","value":{"kind":"const","value":true}}],"in":{"kind":"definition","name":"outer"}}"#,
    )
    .expect("decodes");
    let context = std::collections::HashMap::new();
    assert!(!spec.guard("g", &ExprEnv { context: &context, event: None, definitions: None, result: None }));
}
