use crate::contract::{component_invocation_arguments, component_stage_plan, read_facet, run_component_describe, DescribePorts, Stage};
use crate::plan::authority::{require_retained_component_build, RetainedBuild};
use crate::plan::closure::*;
use crate::plan::completion::prepared_browser_completion_enabled;
use crate::plan::component_pass::{run_plan, Built, ComponentPass};
use crate::plan::pass_plan::admission::{admit_plan, native_build_schema};
use crate::plan::pass_plan::{component_pass_plan, discover, locale_compare, LeanPolicy, MemoryTree, Pass, PlanInput, Workspace, POLICY_FILE};
use crate::plan::{component_snapshot_plan, independent_component_selections};
use crate::{Json, Stop, Text};
use semio_plugin_describe_emitter::contract::{same_value, Mode};
use std::cell::RefCell;
use std::collections::BTreeMap;

const FIXTURE: &str = include_str!("🧫️fixtures/🔣️.json");
const REAL: &str = include_str!("🧫️fixtures/🔣️real.json");
const POLICY: &str = r#"{"generatedDirectories":["target","node_modules","dist"]}"#;

fn fixture() -> Json { Json::parse(FIXTURE).expect("driver fixture") }
fn field<'a>(value: &'a Json, key: &str) -> &'a Json { value.get(key).unwrap_or_else(|| panic!("missing {key} in {}", value.compact())) }
fn rows<'a>(value: &'a Json, key: &str) -> &'a [Json] { field(value, key).as_array() }
fn strings(value: &Json) -> Vec<String> { value.as_array().iter().filter_map(Json::as_str).map(str::to_owned).collect() }
fn text(value: &Json, key: &str) -> String { field(value, key).as_str().unwrap_or_default().to_owned() }
fn flag(value: &Json, key: &str) -> bool { value.get(key).and_then(Json::as_bool).unwrap_or(false) }
fn option(value: &Json, key: &str) -> Option<String> { value.get(key).and_then(Json::as_str).map(str::to_owned) }
fn mode(value: &Json) -> Mode { Mode::parse(&text(value, "mode")).expect("mode") }
fn fill(value: &Json, pairs: &[(&str, &str)]) -> Json { Json::parse(&pairs.iter().fold(value.compact(), |text, (key, with)| text.replace(key, with))).expect("filled") }

fn expect(want: &Json, got: Result<Json, String>, note: &str) {
    match (want.get("ok"), want.get("error"), got) {
        (Some(ok), _, Ok(actual)) => assert!(same_value(ok, &actual), "{note}\nwant {}\ngot  {}", ok.compact(), actual.compact()),
        (_, Some(Json::Str(error)), Err(actual)) => assert_eq!(error, &actual, "{note}"),
        (_, _, got) => panic!("{note}\nwant {}\ngot  {got:?}", want.compact()),
    }
}

fn wire(stop: Stop) -> String { match stop { Stop::Refused(refusal) => refusal.wire, Stop::Cancelled => "cancelled".to_owned() } }

fn tree(root: &str, files: &Json) -> MemoryTree {
    let mut all = vec![(POLICY_FILE.to_owned(), POLICY.to_owned())];
    all.extend(files.entries().iter().map(|(path, body)| (path.clone(), body.as_str().unwrap_or_default().to_owned())));
    MemoryTree::new(root, all)
}

fn workspaces(tree: &MemoryTree, root: &str) -> Vec<Workspace> { discover(tree, root, None, &|| false).expect("discovery") }
fn workspace_rows(found: &[Workspace]) -> Json { Json::arr(found.iter().map(Workspace::json)) }

fn plan_of(tree: &MemoryTree, ids: Option<Vec<String>>, mode: Mode, groups: Option<&Json>, complete: bool) -> Result<Json, String> {
    let found = workspaces(tree, "/repo");
    component_pass_plan(&PlanInput { root: "/repo", plugin_ids: ids.as_deref(), mode, workspaces: &found, groups, inventory_complete: complete }, LeanPolicy::shipped()).map(|plan| plan.json()).map_err(|refusal| refusal.wire)
}

fn ids_of(value: &Json) -> Option<Vec<String>> { (!value.is_null()).then(|| strings(value)) }

#[test]
fn the_lean_policy_and_schema_constants_are_the_recorded_ones() {
    let fx = fixture();
    assert_eq!(&LeanPolicy::from_json(field(&fx, "leanPolicy")), LeanPolicy::shipped());
    assert_eq!(semio_plugin_describe_stage::schemas().target, text(&fx, "passTarget"));
    assert_eq!(semio_plugin_describe_stage::schemas().feature_unification, text(&fx, "featureUnification"));
    assert!(native_build_schema().get("definitions").and_then(|rows| rows.get("PipelineV1")).is_some());
}

#[test]
fn the_component_invocation_arguments_follow_the_typescript() {
    for row in rows(&fixture(), "invocationArguments") {
        let args = strings(field(row, "args"));
        expect(field(row, "result"), component_invocation_arguments(&args).map(|found| found.json()).map_err(|refusal| refusal.wire), &row.compact());
    }
}

#[test]
fn the_stage_graph_is_closed_and_follows_the_facet() {
    for row in rows(&fixture(), "stagePlan") {
        let value = Json::obj().with("version", Json::Int(1)).with("facet", Json::str(text(row, "facet")));
        let got = component_stage_plan(&value, flag(row, "deployable")).map(|stages: Vec<Stage>| Json::arr(stages.iter().map(Stage::json))).map_err(|refusal| refusal.wire);
        expect(field(row, "result"), got, &row.compact());
    }
}

struct Recorder<'a> { calls: &'a RefCell<Vec<&'static str>> }

impl DescribePorts<String> for Recorder<'_> {
    fn support(&mut self) -> Result<(), Stop> { self.calls.borrow_mut().push("support"); Ok(()) }
    fn prepare(&mut self) -> Result<(), Stop> { self.calls.borrow_mut().push("prepare"); Ok(()) }
    fn build(&mut self) -> Result<String, Stop> { self.calls.borrow_mut().push("build"); Ok("built".to_owned()) }
}

#[test]
fn a_describe_run_publishes_support_before_it_prepares_and_builds() {
    for row in rows(&fixture(), "describeSupport") {
        let calls = RefCell::new(Vec::new());
        let got = run_component_describe(field(row, "value"), &mut Recorder { calls: &calls}, &|_| {}, &|| false).map(Json::str).map_err(wire);
        expect(field(row, "result"), got, &row.compact());
        assert_eq!(calls.borrow().iter().map(|call| Json::str(*call)).collect::<Vec<_>>(), field(row, "calls").as_array(), "{}", row.compact());
    }
}

#[test]
fn a_cancelled_describe_run_stops_before_its_next_effect_and_reports_progress() {
    let calls = RefCell::new(Vec::new());
    let value = Json::obj().with("version", Json::Int(1)).with("facet", Json::str("browser"));
    let seen = RefCell::new(Vec::<Text>::new());
    let steps = RefCell::new(0);
    let cancelled = || { *steps.borrow_mut() += 1; *steps.borrow() > 1 };
    let got = run_component_describe(&value, &mut Recorder { calls: &calls}, &|text| seen.borrow_mut().push(text.clone()), &cancelled);
    assert_eq!(got, Err(Stop::Cancelled));
    assert_eq!(*calls.borrow(), vec!["support"]);
    assert_eq!(seen.borrow().len(), 1);
    assert!(!seen.borrow()[0].en.is_empty() && !seen.borrow()[0].de.is_empty());
    assert!(read_facet(&value).is_ok());
}

#[test]
fn retained_builds_are_restricted_to_the_issued_release_model_and_emitter() {
    for row in rows(&fixture(), "retainedBuild") {
        let input = field(row, "input");
        let build = RetainedBuild { retained: flag(input, "retained"), emitter: flag(input, "emitter"), mode: text(input, "mode"), facet: text(input, "facet"), emitter_held: flag(input, "emitterHeld"), emitter_pin: flag(input, "emitterPin") };
        expect(field(row, "result"), require_retained_component_build(&build).map(|()| Json::Null).map_err(|refusal| refusal.wire), &row.compact());
    }
}

#[test]
fn browser_completion_is_enabled_for_sourcing_and_independent_singletons() {
    for row in rows(&fixture(), "browserCompletion") {
        let count = |key: &str| field(row, key).as_f64().unwrap_or(0.0) as usize;
        assert_eq!(prepared_browser_completion_enabled(&text(row, "variant"), count("passes"), count("packages"), count("jobs"), count("dependencies")), field(row, "result").as_bool().unwrap_or(false), "{}", row.compact());
    }
}

#[test]
fn the_repository_is_discovered_like_the_typescript() {
    for row in rows(&fixture(), "discovery") {
        let found = workspaces(&tree("/repo", field(row, "files")), "/repo");
        let want = fill(field(row, "workspaces"), &[("{root}", "/repo")]);
        assert!(same_value(&want, &workspace_rows(&found)), "{}\nwant {}\ngot  {}", text(row, "name"), want.compact(), workspace_rows(&found).compact());
    }
}

#[test]
fn the_pass_plans_follow_the_typescript() {
    let fx = fixture();
    let repos: BTreeMap<String, Json> = rows(&fx, "discovery").iter().map(|row| (text(row, "name"), field(row, "files").clone())).collect();
    assert!(!rows(&fx, "plans").is_empty());
    for row in rows(&fx, "plans") {
        let got = plan_of(&tree("/repo", &repos[&text(row, "repo")]), ids_of(field(row, "ids")), mode(row), None, true);
        expect(&fill(field(row, "result"), &[("{root}", "/repo")]), got, &row.compact());
    }
}

fn group_repo() -> Json {
    let manifest = |name: &str, id: &str| format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n\n[package.metadata.component]\npackage = \"semio:{id}\"\n[package.metadata.semio]\ncomponent-kind = \"plugin\"\n");
    Json::obj().with("Cargo.toml", Json::str("[workspace]\n")).with("a/Cargo.toml", Json::str(manifest("g-a", "g-a"))).with("b/Cargo.toml", Json::str(manifest("g-b", "g-b")))
        .with("c/Cargo.toml", Json::str(manifest("g-c", "g-c"))).with("d/Cargo.toml", Json::str(manifest("semio-hub-bim-component", "bim")))
}

#[test]
fn primary_groups_split_the_passes_and_refuse_invalid_members() {
    let fx = fixture();
    let source = tree("/repo", &group_repo());
    assert!(!rows(&fx, "primaryGroups").is_empty());
    for row in rows(&fx, "primaryGroups") {
        let got = plan_of(&source, ids_of(field(row, "ids")), mode(row), Some(field(row, "groups")), flag(row, "inventoryComplete"));
        expect(&fill(field(row, "result"), &[("{root}", "/repo")]), got, &row.compact());
    }
}

#[test]
fn plan_admission_refuses_with_the_message_of_the_typescript_validator() {
    for row in rows(&fixture(), "admit") {
        expect(field(row, "result"), admit_plan(field(row, "plan")).map(Json::clone).map_err(|refusal| refusal.wire), &row.compact());
    }
}

#[test]
fn snapshot_plans_project_the_source_image_to_its_origin() {
    let fx = fixture();
    assert!(!rows(&fx, "snapshotPlans").is_empty());
    for row in rows(&fx, "snapshotPlans") {
        let mut all = vec![(POLICY_FILE.to_owned(), r#"{"generatedDirectories":[]}"#.to_owned()), ("Cargo.toml".to_owned(), "[workspace]\nmembers=[\"guest\"]\n".to_owned())];
        all.extend(field(row, "cut").entries().iter().map(|(path, body)| (path.clone(), body.as_str().unwrap_or_default().to_owned())));
        let ids = ids_of(field(row, "ids"));
        let got = component_snapshot_plan(&MemoryTree::new("/cut", all), "/live", "/cut", ids.as_deref(), mode(row), LeanPolicy::shipped(), &|| false).map(|plan| plan.json()).map_err(wire);
        expect(&fill(field(row, "result"), &[("{live}", "/live"), ("{cut}", "/cut")]), got, &row.compact());
    }
}

#[test]
fn independent_selections_follow_the_pass_order_of_the_full_plan() {
    let fx = fixture();
    assert!(!rows(&fx, "independent").is_empty());
    for row in rows(&fx, "independent") {
        let plans = field(row, "plans");
        let select = |ids: &[String]| { let mut key = ids.to_vec(); key.sort(); plans.get(&key.join(",")).cloned().unwrap_or(Json::Null) };
        let got = independent_component_selections(&strings(field(row, "ids")), &select).map(|found| Json::arr(found.iter().map(|set| Json::arr(set.iter().map(Json::str))))).map_err(|refusal| refusal.wire);
        expect(field(row, "result"), got, &text(row, "name"));
    }
}

#[test]
fn the_snapshot_lock_scope_follows_the_live_and_captured_plans() {
    for row in rows(&fixture(), "lockScope") {
        let staged = row.get("staged").filter(|value| !value.is_null());
        let scope = component_snapshot_lock_scope(&text(row, "repoRoot"), field(row, "ids").as_array().is_empty(), field(row, "live"), staged, &strings(field(row, "extra")));
        assert!(same_value(field(row, "result"), &scope.json()), "{}\ngot {}", row.compact(), scope.json().compact());
    }
}

fn snapshot_sources(value: Option<&Json>) -> Option<SnapshotSources> {
    match value { Some(Json::Bool(true)) => Some(SnapshotSources::Capture), Some(Json::Str(path)) => Some(SnapshotSources::Root(path.clone())), _ => None }
}

#[test]
fn a_closure_run_admits_its_source_before_anything_is_prepared() {
    for row in rows(&fixture(), "closureStart") {
        let input = field(row, "input");
        let start = ClosureStart {
            repo_root: text(input, "repoRoot"), authority_source_root: text(input, "authoritySourceRoot"), mode: text(input, "mode"), facet: text(input, "facet"),
            retained_claim: flag(input, "retainedClaim"), retained_emitter: flag(input, "retainedEmitter"), emitter_held: flag(input, "emitterHeld"), emitter_pin: flag(input, "emitterPin"),
            cut_source_root: option(input, "cutSourceRoot"), snapshot_sources: snapshot_sources(input.get("snapshotSources")),
        };
        let managed = flag(row, "managed");
        expect(field(row, "result"), component_closure_start(&start, None, &|_| managed).map(|source| source.json()).map_err(|refusal| refusal.wire), &row.compact());
    }
}

#[test]
fn a_retained_emitter_admission_runs_after_the_claim_and_can_refuse() {
    let start = ClosureStart { repo_root: "/live".into(), authority_source_root: "/live".into(), mode: "release".into(), facet: "model".into(), retained_claim: true, retained_emitter: true, emitter_held: false, emitter_pin: false, cut_source_root: Some("/cut".into()), snapshot_sources: None };
    let refuse = || Err(crate::Refusal::plain("emitter refused", "Emitter abgelehnt"));
    assert_eq!(component_closure_start(&start, Some(&refuse), &|_| true).map_err(|refusal| refusal.wire), Err("emitter refused".to_owned()));
    assert!(component_closure_start(&start, Some(&|| Ok(())), &|_| true).is_ok());
}

#[test]
fn the_closure_run_fixes_the_driver_options_once_its_plan_is_known() {
    for row in rows(&fixture(), "closureRun") {
        let input = field(row, "input");
        let sources = snapshot_sources(input.get("snapshotSources"));
        let got = component_closure_run(&text(input, "repoRoot"), &text(input, "authoritySourceRoot"), &text(input, "mode"), &text(input, "sourceRoot"), sources.as_ref(), flag(input, "retainedClaim"), field(input, "plan")).map(|run| run.json()).map_err(|refusal| refusal.wire);
        expect(field(row, "result"), got, &row.compact());
    }
}

#[test]
fn the_plan_source_names_the_authority_the_snapshot_or_the_live_tree() {
    for row in rows(&fixture(), "closurePlanSource") {
        assert_eq!(component_closure_plan_source(&text(row, "repoRoot"), &text(row, "sourceRoot"), flag(row, "authority")).as_str(), text(row, "result"));
    }
}

#[test]
fn iterate_requires_its_prototype_original_and_the_summaries_are_one_line() {
    let fx = fixture();
    for row in rows(&fx, "iterateOriginal") {
        expect(field(row, "result"), require_iterate_component_original(flag(row, "sameCheckout"), &text(row, "buildMode")).map(|()| Json::Null).map_err(|refusal| refusal.wire), &row.compact());
    }
    let summaries = field(&fx, "summaries");
    assert_eq!(components_describe_summary(3, "release", "/r/report.json"), text(summaries, "describe"));
    assert_eq!(iterated_component_summary("draw", "/r/report.json"), text(summaries, "iterate"));
}

const COMPONENT: &str = "[package]\nname = \"alpha-component\"\nversion = \"0.1.0\"\n\n[package.metadata.component]\npackage = \"semio:alpha\"\n[package.metadata.semio]\ncomponent-kind = \"plugin\"\n";

#[test]
fn describe_plans_admit_only_their_actual_original_and_plan_the_selection() {
    let files = Json::obj().with("Cargo.toml", Json::str("[workspace]\n")).with("a/Cargo.toml", Json::str(COMPONENT));
    let source = tree("/repo", &files);
    let words = |rows: &[&str]| rows.iter().map(|row| row.to_string()).collect::<Vec<_>>();
    let planned = components_describe_plan(&source, LeanPolicy::shipped(), "/repo", Mode::Release, true, "linux", &words(&["alpha"]), &|| false).expect("plan");
    assert_eq!(planned.selected, Some(words(&["alpha"])));
    assert_eq!(planned.plan.passes.len(), 1);
    assert_eq!(planned.plan.passes[0].id, "release-00-lean");
    assert!(!planned.snapshot_lock_scoped && planned.snapshot_sources.is_none());
    let captured = components_describe_plan(&source, LeanPolicy::shipped(), "/repo", Mode::Release, true, "linux", &words(&["alpha", "--snapshot-sources"]), &|| false).expect("captured");
    assert!(captured.snapshot_lock_scoped);
    assert_eq!(captured.snapshot_sources, Some(SnapshotSources::Capture));
    let all = components_describe_plan(&source, LeanPolicy::shipped(), "/repo", Mode::Release, true, "linux", &words(&["--all"]), &|| false).expect("all");
    assert_eq!(all.selected, None);
    assert!(components_describe_plan(&source, LeanPolicy::shipped(), "/repo", Mode::Release, false, "linux", &words(&["alpha"]), &|| false).is_err());
    assert!(components_describe_plan(&source, LeanPolicy::shipped(), "/repo", Mode::Release, true, "linux", &words(&["alpha", "--profile", "prototype"]), &|| false).is_err());
    assert!(components_describe_plan(&source, LeanPolicy::shipped(), "/repo", Mode::Release, true, "linux", &words(&["missing"]), &|| false).is_err());
    assert_eq!(components_describe_plan(&source, LeanPolicy::shipped(), "/repo", Mode::Release, true, "linux", &words(&["alpha"]), &|| true), Err(Stop::Cancelled));
}

struct Recording<'a> { runs: &'a RefCell<Vec<String>>, stop_on: Option<&'a str> }

impl ComponentPass for Recording<'_> {
    fn run(&self, pass: &Pass, _: &dyn Fn(&Text), _: &dyn Fn() -> bool) -> Result<Vec<Built>, Stop> {
        self.runs.borrow_mut().push(pass.id.clone());
        if self.stop_on == Some(pass.id.as_str()) { return Err(Stop::Cancelled); }
        Ok(pass.packages.iter().map(|row| Built { package: row.name.clone(), component: format!("{}.wasm", row.name) }).collect())
    }
}

#[test]
fn the_component_pass_boundary_runs_the_passes_in_plan_order() {
    let files = Json::obj().with("Cargo.toml", Json::str("[workspace]\n")).with("a/Cargo.toml", Json::str(COMPONENT));
    let found = workspaces(&tree("/repo", &files), "/repo");
    let plan = component_pass_plan(&PlanInput { root: "/repo", plugin_ids: None, mode: Mode::Prototype, workspaces: &found, groups: None, inventory_complete: true }, LeanPolicy::shipped()).expect("plan");
    let runs = RefCell::new(Vec::new());
    let progress = RefCell::new(Vec::<Text>::new());
    let built = run_plan(&plan, &Recording { runs: &runs, stop_on: None }, &|text| progress.borrow_mut().push(text.clone()), &|| false).expect("built");
    assert_eq!(built, vec![Built { package: "alpha-component".into(), component: "alpha-component.wasm".into() }]);
    assert_eq!(runs.borrow().len(), plan.passes.len());
    assert_eq!(progress.borrow().len(), plan.passes.len());
    let stopped = RefCell::new(Vec::new());
    assert_eq!(run_plan(&plan, &Recording { runs: &stopped, stop_on: Some(plan.passes[0].id.as_str()) }, &|_| {}, &|| false), Err(Stop::Cancelled));
    assert_eq!(run_plan(&plan, &Recording { runs: &RefCell::new(Vec::new()), stop_on: None }, &|_| {}, &|| true), Err(Stop::Cancelled));
}

#[test]
fn the_recorded_collation_orders_repository_paths_like_icu() {
    let real = Json::parse(REAL).expect("real fixture");
    let sample = field(&real, "collationSample");
    let mut shuffled = strings(field(sample, "reversed"));
    shuffled.sort_by(|left, right| locale_compare(left, right));
    assert_eq!(shuffled, strings(field(sample, "sorted")));
    assert_eq!(locale_compare("a", "B"), std::cmp::Ordering::Less);
    assert_eq!(locale_compare("a", "A"), std::cmp::Ordering::Less);
    assert_eq!(locale_compare("x️", "x"), std::cmp::Ordering::Equal);
}

#[test]
fn the_real_plugin_and_extension_manifests_plan_like_the_typescript() {
    let real = Json::parse(REAL).expect("real fixture");
    let source = tree("/repo", field(&real, "files"));
    let found = workspaces(&source, "/repo");
    let want = fill(field(&real, "workspaces"), &[("{root}", "/repo")]);
    assert!(same_value(&want, &workspace_rows(&found)), "discovery differs from the typescript");
    assert_eq!(found.iter().map(|row| row.packages.len()).sum::<usize>() as f64, field(&real, "componentCount").as_f64().unwrap_or(-1.0));
    for name in ["release", "prototype"] {
        let got = plan_of(&source, None, Mode::parse(name).expect("mode"), None, true);
        expect(&Json::obj().with("ok", fill(field(field(&real, "plans"), name), &[("{root}", "/repo")])), got, name);
    }
    assert!(!rows(&real, "selections").is_empty());
    for selection in rows(&real, "selections") {
        for name in ["release", "prototype"] {
            let got = plan_of(&source, ids_of(field(selection, "ids")), Mode::parse(name).expect("mode"), None, true);
            expect(&Json::obj().with("ok", fill(field(selection, name), &[("{root}", "/repo")])), got, &selection.compact());
        }
    }
}
