use crate::*;

const VECTORS: &str = include_str!("🧫️fixtures/🔣️.json");

fn vectors() -> Json { Json::parse(VECTORS).expect("vectors") }
fn field<'a>(value: &'a Json, key: &str) -> &'a Json { value.get(key).unwrap_or_else(|| panic!("missing {key}")) }
fn rows<'a>(value: &'a Json, key: &str) -> &'a [Json] { let found = field(value, key).as_array(); assert!(!found.is_empty(), "no rows for {key}"); found }
fn strings(value: &Json) -> Vec<String> { value.as_array().iter().filter_map(Json::as_str).map(str::to_owned).collect() }
fn text(value: &Json, key: &str) -> String { field(value, key).as_str().unwrap_or_default().to_owned() }
fn expect<T: std::fmt::Debug + PartialEq>(row: &Json, got: Result<T, String>, ok: impl Fn(&Json) -> T) {
    let result = field(row, "result");
    match (result.get("ok"), result.get("error")) {
        (Some(value), _) => assert_eq!(got, Ok(ok(value)), "{}", row.compact().chars().take(300).collect::<String>()),
        (None, Some(error)) => assert_eq!(got, Err(error.as_str().unwrap_or_default().to_owned()), "{}", row.compact().chars().take(300).collect::<String>()),
        _ => panic!("result without ok or error"),
    }
}
fn kind(value: &str) -> Kind { if value == "repository" { Kind::Repository } else { Kind::Isolated } }

#[test]
fn the_selectors_follow_the_typescript_policy_for_every_request_and_workspace() {
    let rows = rows(&vectors(), "renders").to_vec();
    assert!(rows.len() > 400);
    for row in &rows {
        let got = render_json(field(row, "request"), &text(row, "owner"), kind(&text(row, "kind")), &[]).map(|rendered| rendered.selectors);
        expect(row, got, |ok| strings(field(ok, "selectors")));
    }
}

#[test]
fn the_derived_facts_follow_the_typescript_policy() {
    for row in rows(&vectors(), "renders") {
        let Some(ok) = field(row, "result").get("ok") else { continue };
        let rendered = render_json(field(row, "request"), &text(row, "owner"), kind(&text(row, "kind")), &[]).expect("rendered");
        assert_eq!(rendered.profile, text(ok, "profile"));
        assert_eq!(rendered.role, text(ok, "role"));
        assert_eq!(rendered.target.opt_level, text(field(ok, "target"), "optLevel"));
        assert_eq!(rendered.target.lto.as_ref(), field(ok, "target").get("lto"));
        assert_eq!(rendered.host.codegen_units as f64, field(field(ok, "host"), "codegenUnits").as_f64().unwrap());
        let overrides: Vec<(String, String)> = field(ok, "packageOverrides").as_array().iter().map(|pair| (pair.as_array()[0].as_str().unwrap().to_owned(), pair.as_array()[1].as_str().unwrap().to_owned())).collect();
        assert_eq!(rendered.package_overrides, overrides);
    }
}

#[test]
fn a_typed_request_renders_what_its_json_renders() {
    let request = Request::new("release", "wasm32-wasip2", "artifact", "build").with_compositions(["b-component", "a-component"]);
    let typed = render(&request, "🌎️hub/Cargo.toml", Kind::Repository, &[]).expect("typed");
    let json = render_json(&request.to_json(), "🌎️hub/Cargo.toml", Kind::Repository, &[]).expect("json");
    assert_eq!(typed, json);
    assert!(typed.selectors.iter().any(|row| row == "profile.release.lto=\"off\""));
    assert!(render(&Request::new("release", "wasm32-wasip2", "artifact", "build").with_manifest(""), "Cargo.toml", Kind::Repository, &[]).is_err());
}

#[test]
fn the_lean_component_decision_follows_the_typescript() {
    for row in rows(&vectors(), "leans") { expect(row, uses_lean_component_profile(&text(row, "mode"), &text(row, "name")), |ok| ok.as_bool().unwrap()); }
}

#[test]
fn flow_extension_prototypes_follow_the_shared_lean_fixture() {
    let fixture = Json::parse(include_str!("../🪶️regular-wasi-lean/🔣️.json")).expect("Flow profile fixture");
    let flow = strings(field(&fixture, "prototypeLeanFlow"));
    assert_eq!(flow.len(), 9);
    for name in flow {
        assert_eq!(uses_lean_component_profile("prototype", &name), Ok(true), "{name}");
        assert_eq!(artifact_profile_lto("prototype", "wasm32-wasip2", &[name.clone()]), Ok(Json::str("off")), "{name}");
    }
    let thin = strings(field(&fixture, "prototypeThin"));
    assert_eq!(uses_lean_component_profile("prototype", &thin[0]), Ok(false));
}

#[test]
fn the_artifact_lto_forecast_follows_the_typescript() {
    for row in rows(&vectors(), "ltos") { expect(row, artifact_profile_lto(&text(row, "mode"), &text(row, "target"), &strings(field(row, "compositions"))), Json::clone); }
}

#[test]
fn the_selected_compositions_follow_the_typescript() {
    for row in rows(&vectors(), "compositionsOf") {
        let got = selected_compositions(&strings(field(row, "args")));
        let want = field(field(row, "result"), "ok");
        assert_eq!(got.map(|names| Json::arr(names.iter().map(Json::str))).unwrap_or(Json::Null), *want, "{}", row.compact());
    }
}

#[test]
fn the_selector_arguments_follow_the_typescript() {
    for row in rows(&vectors(), "appends") { expect(row, append_selector_arguments(&strings(field(row, "args")), &text(row, "mode"), &strings(field(row, "selectors"))), |ok| strings(ok)); }
}

#[test]
fn the_configuration_arguments_follow_the_typescript() {
    for row in rows(&vectors(), "config") { expect(row, configuration_arguments(&strings(field(row, "args")), field(row, "configuration").as_str(), &text(row, "buildDirectory")), |ok| strings(ok)); }
}

#[test]
fn the_requested_profile_follows_the_typescript() {
    for row in rows(&vectors(), "requestedProfiles") { expect(row, requested_profile(&strings(field(row, "args"))), |ok| ok.as_str().map(str::to_owned)); }
}

#[test]
fn the_artifact_arguments_follow_the_typescript() {
    for row in rows(&vectors(), "artifactArguments") {
        let args = strings(field(row, "args"));
        let got = profile_arguments(&args, &text(row, "mode")).and_then(|selected| configuration_arguments(&selected, field(row, "configuration").as_str(), &text(row, "buildDirectory")));
        expect(row, got, |ok| strings(ok));
    }
}

#[test]
fn one_invocation_carries_the_profile_the_selectors_and_the_build_directory() {
    let rendered = render(&Request::new("prototype", "wasm32-wasip2", "artifact", "build").with_compositions(["dag-component"]), "🌎️hub/Cargo.toml", Kind::Repository, &[]).expect("rendered");
    let args: Vec<String> = ["build", "--locked", "--", "x"].map(str::to_owned).to_vec();
    let got = invocation_arguments(&args, "prototype", &rendered.selectors, None, "/b/build").expect("arguments");
    assert_eq!(&got[..4], ["build", "--locked", "--profile", "prototype"]);
    assert_eq!(got.iter().filter(|row| row.starts_with("--config=profile.")).count(), rendered.selectors.len());
    assert_eq!(got.iter().filter(|row| *row == "--config").count(), 1);
    assert_eq!(&got[got.len() - 4..], ["--config".to_owned(), "build.build-dir=\"/b/build\"".to_owned(), "--".to_owned(), "x".to_owned()]);
}

#[test]
fn the_session_builds_the_cargo_profile_of_its_mode_with_the_typescript_values() {
    let mut checked = 0;
    for row in rows(&vectors(), "renders") {
        let Some(ok) = field(row, "result").get("ok") else { continue };
        let typescript = strings(field(ok, "selectors"));
        let rendered = render_json(field(row, "request"), &text(row, "owner"), kind(&text(row, "kind")), &[]).unwrap();
        let (from, to) = if text(field(row, "request"), "mode") == "prototype" { ("profile.prototype.", "profile.dev.") } else { ("profile.release.", "profile.release.") };
        let expected: Vec<String> = typescript.iter().filter(|selector| !selector.contains(".inherits=")).map(|selector| selector.replacen(from, to, 1)).collect();
        let session = session_selectors(&rendered);
        assert_eq!(session, expected, "{row:?}");
        let arguments = append_profile_selectors(&["build".into(), "-p".into(), "dag".into(), "--".into(), "--x".into()], to.trim_end_matches('.').trim_start_matches("profile."), &session).unwrap();
        assert_eq!(arguments.iter().filter(|argument| argument.starts_with("--config=profile.")).count(), session.len());
        assert_eq!(arguments[arguments.len() - 2..], ["--".to_owned(), "--x".to_owned()]);
        checked += 1;
    }
    assert_eq!(checked, 296);
}

#[test]
fn compact_profile_arguments_follow_the_neutral_fixture_and_byte_limit() {
    let data = Json::parse(include_str!("../../../../../../../../../🔨️modules/🏃️process/🏗️build/🎚️mode/⚙️cargo/🧪️tests/selector-arguments.json")).expect("fixture");
    for row in data.as_array() {
        let args = strings(field(row, "args"));
        let selectors = strings(field(row, "selectors"));
        assert_eq!(append_profile_selectors(&args, "prototype", &selectors).unwrap(), strings(field(row, "expected")));
    }
    let selector = format!("profile.prototype.x=\"{}\"", "x".repeat(4096 - "--config=profile.prototype.x=\"\"".len()));
    assert_eq!(append_profile_selectors(&[], "prototype", &[selector.clone()]).unwrap()[0].len(), 4096);
    let too_long = format!("{}x\"", &selector[..selector.len() - 1]);
    assert!(append_profile_selectors(&[], "prototype", &[too_long]).unwrap_err().contains("bytes per argument"));
}

#[test]
fn a_release_component_builds_the_declared_compute_packages_at_level_three() {
    let law = Json::parse(include_str!("../🧮️compute/🔣️.json")).expect("compute law");
    let compute = strings(field(field(field(field(field(&law, "manifest"), "workspace"), "metadata"), "semio"), "compute").get("packages").unwrap());
    let owner = text(&law, "owner");
    for row in field(&law, "cases").as_array() {
        let request = Request::new(&text(row, "mode"), &text(row, "target"), "artifact", "build");
        let plain = render(&request, &owner, Kind::Repository, &[]).expect("plain").selectors;
        let declared = render(&request, &owner, Kind::Repository, &compute).expect("declared").selectors;
        let added: Vec<String> = declared.iter().filter(|selector| !plain.contains(selector)).cloned().collect();
        assert_eq!(added, strings(field(row, "fragment")));
        assert!(plain.iter().all(|selector| declared.contains(selector)));
    }
}
