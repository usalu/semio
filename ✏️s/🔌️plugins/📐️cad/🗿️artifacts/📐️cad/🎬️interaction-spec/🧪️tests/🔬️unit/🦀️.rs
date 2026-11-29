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
        assert!(spec.commit.operation.action.ends_with("From2PointsAndHeight") || spec.commit.operation.action.ends_with("FromSurface"));
        assert!(spec.commit.operation.params.contains_key("pointA"));
        assert!(spec.commit.operation.params.contains_key("pointB"));
        assert!(spec.commit.operation.params.contains_key("height"));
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
    let env = ExprEnv { context: &context, event: None };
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
    let env_without = ExprEnv { context: &context, event: None };
    assert!(!spec.guard("hasConstructMode", &env_without));
    context.insert("constructMode".to_string(), DslValue::String("2PointsAndHeight".to_string()));
    let env_with = ExprEnv { context: &context, event: None };
    assert!(spec.guard("hasConstructMode", &env_with));
}

#[semio_framework_async_macros::async_test]
async fn expression_operator_fixture_evaluates_known_operators_and_refuses_unknown_ones() {
    let raw = std::fs::read_to_string(fixture_path!("../../🧪️tests/🧫️fixtures/🧮️expression-operators/🔣️.json")).expect("operator fixture");
    let fixture = semio_framework_pack_json::parse(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture json");
    let cases = fixture.get("cases").and_then(semio_framework_pack_json::Value::as_array).expect("cases");
    assert!(cases.len() >= 20);
    let context = std::collections::HashMap::new();
    let env = ExprEnv { context: &context, event: None };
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
