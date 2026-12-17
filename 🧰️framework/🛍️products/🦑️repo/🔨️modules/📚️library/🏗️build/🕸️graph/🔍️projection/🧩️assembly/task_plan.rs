//! 🗓️ Plans one task and its dependency closure from the authenticated project frames of a current generation.

use super::{portable, record, sealed, Member, PROJECT};
use crate::projection::current::{planning_project, HeadError};
use semio_framework_repo_task_model::run_many_request::pinned_plan::SinglePlan;
use semio_framework_schema_validator::JsonValue;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};

#[derive(Deserialize)]
struct Edge {
    source: String,
    target: String,
}

#[derive(Deserialize)]
struct Tail {
    dependencies: Vec<Edge>,
}

fn status(error: HeadError) -> i32 {
    match error { HeadError::Cancelled => 130, HeadError::Corrupt => 2, _ => 75 }
}

fn glob(value: &str) -> bool {
    value.contains(['*', '?', '[', ']', '{', '}', '(', ')', '\\', '!'])
}

/// 🔒️ The projects the task and everything it can reach name but `declared` does not hold yet, or `None` when a selector is a glob or a list that only the whole graph resolves, which the render then asks for in full.
fn demand(declared: &Map<String, Value>, edges: &HashMap<&str, Vec<&str>>, project: &str, target: &str) -> Option<Vec<String>> {
    let mut missing: Vec<String> = Vec::new();
    let mut seen = HashSet::new();
    let mut stack = vec![(project.to_owned(), target.to_owned())];
    let need = |missing: &mut Vec<String>, name: &str| if !missing.iter().any(|row| row == name) { missing.push(name.to_owned()); };
    while let Some((name, task)) = stack.pop() {
        if !seen.insert((name.clone(), task.clone())) { continue; }
        let Some(owner) = declared.get(&name) else { need(&mut missing, &name); continue; };
        let Some(definition) = owner["targets"].get(&task).filter(|row| row.is_object()) else { continue; };
        for entry in definition["dependsOn"].as_array().into_iter().flatten() {
            let pattern = entry.as_str().or_else(|| entry["target"].as_str())?;
            let operation = pattern.strip_prefix('^').unwrap_or(pattern);
            if let Some((other, rest)) = operation.split_once(':') {
                if glob(other) { return None; }
                stack.push((other.to_owned(), rest.split(':').next().unwrap_or_default().to_owned()));
                continue;
            }
            if glob(operation) { return None; }
            if pattern.starts_with('^') || entry["projects"] == "dependencies" || entry["dependencies"] == true {
                let (mut walked, mut pending) = (HashSet::new(), edges.get(name.as_str()).cloned().unwrap_or_default());
                while let Some(candidate) = pending.pop() {
                    if !walked.insert(candidate) { continue; }
                    match declared.get(candidate) {
                        None => { need(&mut missing, candidate); pending.extend(edges.get(candidate).into_iter().flatten().copied()); }
                        Some(other) if other["targets"][operation].is_object() => stack.push((candidate.to_owned(), operation.to_owned())),
                        Some(_) => pending.extend(edges.get(candidate).into_iter().flatten().copied()),
                    }
                }
                continue;
            }
            match &entry["projects"] {
                Value::Null => stack.push((name.clone(), operation.to_owned())),
                Value::String(value) if value == "self" => stack.push((name.clone(), operation.to_owned())),
                Value::String(value) if !glob(value) => stack.push((value.clone(), operation.to_owned())),
                _ => return None,
            }
        }
    }
    Some(missing)
}

/// 🧠️ The validated project documents and planning views of the projects the rounds of one plan have read from one generation, so that a later round validates only the frames it newly asks for.
#[derive(Default)]
pub(crate) struct Cache {
    generation: Option<String>,
    entries: HashMap<String, Entry>,
}

struct Entry {
    fragment: String,
    project: Value,
    view: Value,
    order: Vec<String>,
}

enum Scope { Current { execute: bool }, Private }

/// 🧮️ Answers the dry-run plan of the single task, or with `execute` the plan together with each planned task's declaration.
pub(crate) fn render(frames: &[u8], manifest: &JsonValue, single: &SinglePlan, request: Value, execute: bool, limit: usize, missing: &std::cell::RefCell<Vec<String>>, cache: &std::cell::RefCell<Cache>, cancelled: &dyn Fn() -> bool) -> Result<String, i32> {
    render_scoped(frames, manifest, single, request, Scope::Current { execute }, limit, missing, cache, cancelled)
}

pub(crate) fn render_private(frames: &[u8], manifest: &JsonValue, single: &SinglePlan, request: Value, limit: usize, cancelled: &dyn Fn() -> bool) -> Result<String, i32> {
    render_scoped(frames, manifest, single, request, Scope::Private, limit, &std::cell::RefCell::new(Vec::new()), &std::cell::RefCell::new(Cache::default()), cancelled)
}

fn render_scoped(frames: &[u8], manifest: &JsonValue, single: &SinglePlan, mut request: Value, scope: Scope, limit: usize, missing: &std::cell::RefCell<Vec<String>>, cache: &std::cell::RefCell<Cache>, cancelled: &dyn Fn() -> bool) -> Result<String, i32> {
    let private = matches!(scope, Scope::Private);
    let owners = manifest["owners"].as_object().ok_or(2)?;
    let text = std::str::from_utf8(frames).map_err(|_| 2)?;
    let (members, tail) = text.trim_end_matches('\n').rsplit_once('\n').ok_or(2)?;
    if private {
        let checked = sealed::checked_document(&super::TAIL, tail, sealed::Origin::Unsealed, cancelled)?;
        if checked["externalNodes"].as_object().is_none_or(|rows| rows.iter().next().is_some()) { return Err(75); }
    }
    let tail: Tail = record(tail)?;
    let generation = manifest["assembly"]["sha256"].as_str().map(str::to_owned);
    let mut cache = cache.borrow_mut();
    if cache.generation != generation { cache.entries.clear(); cache.generation = generation; }
    let mut seen = HashSet::new();
    for line in members.split('\n') {
        if cancelled() { return Err(130); }
        let member: Member = record(line)?;
        let owner = owners.get(member.name.as_str()).filter(|row| row["kind"] == "project").ok_or(2)?;
        if member.kind != "member" || owner["fragment"] != member.fragment.as_str() || !seen.insert(member.name.clone()) { return Err(2); }
        if cache.entries.get(&member.name).is_some_and(|entry| entry.fragment == member.fragment) { continue; }
        let origin = if private { sealed::Origin::Unsealed } else { sealed::Origin::Sealed };
        let validated = sealed::checked_document(&PROJECT, member.project.get(), origin, cancelled)?;
        portable(&validated, cancelled)?;
        if validated["name"] != member.name.as_str() || validated["root"] != owner["root"] { return Err(2); }
        let project: Value = serde_json::from_str(member.project.get()).map_err(|_| 2)?;
        let mut order = Vec::new();
        let view = planning_project(&project, &|_| false, &mut order).map_err(status)?;
        cache.entries.insert(member.name.clone(), Entry { fragment: member.fragment.clone(), project, view, order });
    }
    let position = |name: &str| manifest["assembly"]["projectFrames"][name]["offset"].as_u64().unwrap_or(u64::MAX);
    let index: HashMap<&str, usize> = owners.iter().enumerate().map(|(index, (name, _))| (name, index)).collect();
    let mut held: Vec<(usize, &String, &Entry)> = cache.entries.iter()
        .filter_map(|(name, entry)| index.get(name.as_str()).filter(|&&at| owners.member_at(at).is_some_and(|(_, row)| row["kind"] == "project" && row["fragment"] == entry.fragment.as_str())).map(|&at| (at, name, entry))).collect();
    held.sort_by_key(|(index, name, _)| (position(name), *index));
    let mut projects = Map::new();
    let mut declared = Map::new();
    let mut targets_order = Vec::new();
    for (_, name, entry) in held {
        for key in &entry.order { if !targets_order.contains(key) { targets_order.push(key.clone()); } }
        projects.insert(name.clone(), entry.view.clone());
        declared.insert(name.clone(), entry.project.clone());
    }
    let mut edges: HashMap<&str, Vec<&str>> = HashMap::new();
    for edge in &tail.dependencies { edges.entry(edge.source.as_str()).or_default().push(edge.target.as_str()); }
    let is_project = |name: &str| owners.get(name).is_some_and(|row| row["kind"] == "project");
    if private && (declared.len() != owners.iter().count() || !declared.contains_key(&single.project)
        || tail.dependencies.iter().any(|edge| !declared.contains_key(&edge.source) || !declared.contains_key(&edge.target))) {
        return Err(75);
    }
    let direct = private && request["excludeDependencies"] == true;
    let absent: Vec<String> = if direct { Vec::new() } else { match demand(&declared, &edges, &single.project, &single.target) {
        Some(named) => named.into_iter().filter(|name| private || is_project(name)).collect(),
        None if private => return Err(75),
        None => owners.iter().map(|(name, _)| name).filter(|name| is_project(name) && !declared.contains_key(*name)).map(str::to_owned).collect(),
    }};
    if !absent.is_empty() {
        *missing.borrow_mut() = absent;
        return Err(75);
    }
    let target = &declared[&single.project]["targets"][&single.target];
    if !target.is_object() { return Err(75); }
    let fixed = target["metadata"]["semio"]["buildMode"]["fixed"].as_str();
    let default = target["defaultConfiguration"].as_str();
    let pick = |value: Option<&str>| match value { Some("prototype") => Some(Some("prototype")), Some("release") => Some(Some("release")), None => Some(None), _ => None };
    let mode = single.mode(pick(fixed).ok_or(75)?, pick(default).ok_or(75)?).ok_or(75)?;
    request["authority"] = json!(mode);
    request["selection"]["mode"] = json!(mode);
    let mut names: Vec<_> = projects.keys().cloned().collect();
    names.sort_by_cached_key(|name| name.parse::<u32>().ok().filter(|value| value.to_string() == *name).unwrap_or(u32::MAX));
    let dependencies: Vec<_> = tail.dependencies.iter().filter(|edge| projects.contains_key(&edge.source)).map(|edge| json!({"source":edge.source,"target":edge.target})).collect();
    request["projectOrder"] = json!(names);
    request["targetOrder"] = json!(targets_order);
    let graph = json!({"version":1,"projects":projects,"dependencies":dependencies});
    let plan = semio_framework_repo_task_model::dry_run_document(&graph, &request, 75, cancelled)?;
    if plan.len() > limit { return Err(75); }
    if !matches!(scope, Scope::Current { execute: true }) {
        let mut document = super::super::write_project_text(&plan, limit.checked_sub(1).ok_or(75)?, cancelled).map_err(super::render_status)?;
        document.push('\n');
        return Ok(document);
    }
    let document: Value = serde_json::from_str(&plan).map_err(|_| 2)?;
    let mut tasks = Vec::new();
    for (id, task) in document["tasks"]["tasks"].as_object().ok_or(2)? {
        let (name, key) = (task["target"]["project"].as_str().ok_or(2)?, task["target"]["target"].as_str().ok_or(2)?);
        let mut definition = declared[name]["targets"][key].clone();
        definition.as_object_mut().ok_or(2)?.remove("inputs");
        let mut row = json!({"id":id,"project":name,"target":key,"root":declared[name]["root"],"definition":definition});
        if let Some(configuration) = task["target"].get("configuration") { row["configuration"] = configuration.clone(); }
        tasks.push(row);
    }
    let slice = json!({"version":1,"projects":declared,"dependencies":dependencies});
    serde_json::to_string(&json!({"plan":document,"tasks":tasks,"graph":slice,"assembly":manifest["assembly"]["sha256"].as_str()})).map(|text| text + "\n").map_err(|_| 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_repo_task_model::run_many_request::pinned_plan::Plan;
    use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds};

    fn fixture() -> Value { serde_json::from_str(include_str!("../🧪️tests/task-plan.json")).unwrap() }

    fn read_in(fixture: &Value, names: &[&str], generation: Option<&str>) -> (Vec<u8>, JsonValue) {
        let (mut owners, mut text) = (Map::new(), String::new());
        for (index, (name, project)) in fixture["graph"]["projects"].as_object().unwrap().iter().enumerate() {
            let fragment = format!("{index:064x}");
            owners.insert(name.clone(), json!({"kind":"project","fragment":fragment,"root":project["root"],"targets":project["targets"].as_object().unwrap().keys().collect::<Vec<_>>()}));
            if names.contains(&name.as_str()) { text += &(json!({"kind":"member","name":name,"fragment":fragment,"project":project}).to_string() + "\n"); }
        }
        text += &(json!({"kind":"end","dependencies":fixture["graph"]["edges"],"namedInputs":{},"externalNodes":{},"unavailable":[]}).to_string() + "\n");
        let mut manifest = json!({"owners":owners});
        if let Some(sha) = generation { manifest["assembly"] = json!({"sha256": sha}); }
        let manifest = manifest.to_string();
        (text.into_bytes(), parse_bounded_buffer(&manifest, JsonBufferBounds::for_bytes(manifest.len()), &|| false).unwrap())
    }

    fn read(fixture: &Value, names: &[&str]) -> (Vec<u8>, JsonValue) { read_in(fixture, names, None) }

    fn plan(task: &str) -> Plan { Plan::parse_current(&["run", task], None, &|| false).unwrap().unwrap() }

    fn run(fixture: &Value, task: &str, names: &[&str], execute: bool, missing: &std::cell::RefCell<Vec<String>>) -> Result<String, i32> {
        let (frames, manifest) = read(fixture, names);
        let plan = plan(task);
        render(&frames, &manifest, plan.single.as_ref().unwrap(), plan.request.clone(), execute, 1 << 20, missing, &std::cell::RefCell::new(Cache::default()), &|| false)
    }

    fn reachable(fixture: &Value, root: &str) -> Vec<String> {
        let (mut seen, mut stack) = (vec![root.to_owned()], vec![root.to_owned()]);
        while let Some(name) = stack.pop() {
            for edge in fixture["graph"]["edges"].as_array().unwrap().iter().filter(|edge| edge["source"] == name.as_str()) {
                let target = edge["target"].as_str().unwrap().to_owned();
                if !seen.contains(&target) { seen.push(target.clone()); stack.push(target); }
            }
        }
        seen
    }

    #[test]
    fn demand_driven_rounds_plan_exactly_the_typescript_plan_over_the_closure_they_need() {
        let fixture = fixture();
        for case in fixture["cases"].as_array().unwrap() {
            let task = case["task"].as_str().unwrap();
            let mut names = vec![task.split(':').next().unwrap().to_owned()];
            let mut rounds = 0;
            let text = loop {
                let missing = std::cell::RefCell::new(Vec::new());
                let loaded: Vec<&str> = names.iter().map(String::as_str).collect();
                match run(&fixture, task, &loaded, false, &missing) {
                    Ok(text) => break text,
                    Err(75) if !missing.borrow().is_empty() => { names.extend(missing.take()); rounds += 1; }
                    Err(code) => panic!("{case} exits {code}"),
                }
            };
            let root = task.split(':').next().unwrap().to_owned();
            let mut closure: Vec<_> = case["closure"].as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect();
            names.sort_unstable();
            closure.sort_unstable();
            let reachable = reachable(&fixture, &root);
            assert!(closure.iter().all(|name| names.contains(name)), "{case}");
            assert!(names.iter().all(|name| closure.contains(name) || reachable.contains(name)), "{case}");
            assert!(rounds <= 3, "{case} took {rounds} rounds");
            assert_eq!(text.trim_end(), case["expected"].as_str().unwrap(), "{case}");
            let missing = std::cell::RefCell::new(Vec::new());
            let loaded: Vec<&str> = names.iter().map(String::as_str).collect();
            let document: Value = serde_json::from_str(&run(&fixture, task, &loaded, true, &missing).unwrap()).unwrap();
            assert_eq!(document["plan"], serde_json::from_str::<Value>(case["expected"].as_str().unwrap()).unwrap(), "{case}");
            let mut ids: Vec<_> = document["tasks"].as_array().unwrap().iter().map(|row| row["id"].as_str().unwrap()).collect();
            ids.sort_unstable();
            let expected: Vec<_> = document["plan"]["tasks"]["tasks"].as_object().unwrap().keys().map(String::as_str).collect();
            assert_eq!(ids, expected, "{case}");
            let mut slice: Vec<_> = document["graph"]["projects"].as_object().unwrap().keys().cloned().collect();
            slice.sort_unstable();
            assert_eq!(slice, names, "{case}");
            assert_eq!(document["graph"]["version"], 1, "{case}");
            assert!(document["graph"]["dependencies"].as_array().unwrap().iter().all(|edge| slice.contains(&edge["source"].as_str().unwrap().to_owned())), "{case}");
            assert!(document["tasks"].as_array().unwrap().iter().all(|row| row["definition"].get("inputs").is_none() && row["definition"]["execution"].is_object()), "{case}");
        }
    }

    #[test]
    fn rounds_that_read_only_the_new_frames_plan_what_reading_all_frames_plans() {
        let fixture = fixture();
        for case in fixture["cases"].as_array().unwrap() {
            let task = case["task"].as_str().unwrap();
            let cache = std::cell::RefCell::new(Cache::default());
            let (mut fresh, mut loaded_once, mut rounds) = (vec![task.split(':').next().unwrap().to_owned()], Vec::<String>::new(), 0);
            let text = loop {
                let missing = std::cell::RefCell::new(Vec::new());
                let loaded: Vec<&str> = fresh.iter().map(String::as_str).collect();
                let (frames, manifest) = read(&fixture, &loaded);
                let single = plan(task);
                loaded_once.extend(fresh.iter().cloned());
                match render(&frames, &manifest, single.single.as_ref().unwrap(), single.request.clone(), false, 1 << 20, &missing, &cache, &|| false) {
                    Ok(text) => break text,
                    Err(75) if !missing.borrow().is_empty() => { fresh = missing.take(); rounds += 1; }
                    Err(code) => panic!("{case} exits {code}"),
                }
            };
            let mut once = loaded_once.clone();
            once.sort_unstable();
            once.dedup();
            assert_eq!(once.len(), loaded_once.len(), "{case}: a frame was read twice");
            assert!(rounds <= 3, "{case}");
            assert_eq!(text.trim_end(), case["expected"].as_str().unwrap(), "{case}");
        }
    }

    #[test]
    fn a_cache_of_another_generation_is_dropped_before_it_is_used() {
        let fixture = fixture();
        let cache = std::cell::RefCell::new(Cache::default());
        let missing = std::cell::RefCell::new(Vec::new());
        let single = plan("core:build");
        let render_in = |generation: &str, names: &[&str]| {
            let (frames, manifest) = read_in(&fixture, names, Some(generation));
            render(&frames, &manifest, single.single.as_ref().unwrap(), single.request.clone(), false, 1 << 20, &missing, &cache, &|| false)
        };
        let (a, f) = ("a".repeat(64), "f".repeat(64));
        let first = render_in(&a, &["core"]).unwrap();
        assert_eq!((cache.borrow().generation.clone(), cache.borrow().entries.len()), (Some(a.clone()), 1));
        cache.borrow_mut().entries.get_mut("core").unwrap().fragment = "marker".to_owned();
        assert_eq!(render_in(&a, &["core"]).unwrap(), first);
        assert_ne!(cache.borrow().entries["core"].fragment, "marker");
        assert_eq!(render_in(&f, &["core"]).unwrap(), first);
        assert_eq!((cache.borrow().generation.clone(), cache.borrow().entries.len()), (Some(f), 1));
    }

    #[test]
    fn a_glob_or_list_selector_reads_the_whole_graph_once_and_plans_what_the_whole_graph_plans() {
        let mut fixture = fixture();
        fixture["graph"]["projects"]["other"]["targets"]["build"]["dependsOn"] = json!([{"target": "c*", "projects": ["app", "co*"]}, {"target": "build", "projects": ["lib"]}]);
        let all = ["app", "lib", "core", "beyond", "other"];
        let whole = run(&fixture, "beyond:build", &all, false, &std::cell::RefCell::new(Vec::new())).unwrap();
        let (mut names, mut rounds) = (vec!["beyond".to_owned()], 0);
        let text = loop {
            let missing = std::cell::RefCell::new(Vec::new());
            let loaded: Vec<&str> = names.iter().map(String::as_str).collect();
            match run(&fixture, "beyond:build", &loaded, false, &missing) {
                Ok(text) => break text,
                Err(75) if !missing.borrow().is_empty() => { names.extend(missing.take()); rounds += 1; }
                Err(code) => panic!("exits {code}"),
            }
        };
        names.sort_unstable();
        let mut expected: Vec<String> = all.iter().map(|name| (*name).to_owned()).collect();
        expected.sort_unstable();
        assert_eq!((names, rounds <= 2, text), (expected, true, whole));
    }

    #[test]
    fn edits_of_unrelated_files_while_the_rounds_run_neither_restart_nor_change_the_plan() {
        let fixture = fixture();
        let live = std::env::temp_dir().join(format!("task-plan-churn-{}", std::process::id()));
        std::fs::create_dir_all(&live).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let task = case["task"].as_str().unwrap();
            let mut names = vec![task.split(':').next().unwrap().to_owned()];
            let (mut rounds, mut edits) = (0, 0);
            let text = loop {
                std::fs::write(live.join(format!("unrelated-{edits}.txt")), edits.to_string()).unwrap();
                edits += 1;
                let missing = std::cell::RefCell::new(Vec::new());
                let loaded: Vec<&str> = names.iter().map(String::as_str).collect();
                match run(&fixture, task, &loaded, false, &missing) {
                    Ok(text) => break text,
                    Err(75) if !missing.borrow().is_empty() => { names.extend(missing.take()); rounds += 1; }
                    Err(code) => panic!("{case} exits {code} after {edits} edits"),
                }
            };
            assert!(edits > rounds, "{case}");
            assert_eq!(text.trim_end(), case["expected"].as_str().unwrap(), "{case}");
        }
        std::fs::remove_dir_all(&live).unwrap();
    }

    #[test]
    fn five_thousand_tasks_plan_in_a_constant_number_of_rounds_within_the_time_bound() {
        let (projects, targets) = (500usize, 10usize);
        let template = fixture()["graph"]["projects"]["lib"]["targets"]["build"].clone();
        let mut graph = serde_json::Map::new();
        let mut edges = Vec::new();
        for index in 0..projects {
            let mut owned = serde_json::Map::new();
            for target in 0..targets {
                let mut definition = template.clone();
                let mut depends = vec![json!(format!("^t{target}"))];
                if target > 0 { depends.push(json!(format!("t{}", target - 1))); }
                definition["dependsOn"] = json!(depends);
                owned.insert(format!("t{target}"), definition);
            }
            graph.insert(format!("p{index}"), json!({"name":format!("p{index}"),"root":format!("pkg/p{index}"),"targets":owned}));
            for back in 1..=2 { if index >= back { edges.push(json!({"source":format!("p{index}"),"target":format!("p{}", index - back)})); } }
        }
        let fixture = json!({"graph":{"projects":graph,"edges":edges}});
        let task = format!("p{}:t{}", projects - 1, targets - 1);
        let start = std::time::Instant::now();
        let (mut names, mut rounds) = (vec![format!("p{}", projects - 1)], 0);
        let text = loop {
            let missing = std::cell::RefCell::new(Vec::new());
            let loaded: Vec<&str> = names.iter().map(String::as_str).collect();
            let (frames, manifest) = read(&fixture, &loaded);
            let single = plan(&task);
            match render(&frames, &manifest, single.single.as_ref().unwrap(), single.request.clone(), false, 64 << 20, &missing, &std::cell::RefCell::new(Cache::default()), &|| false) {
                Ok(text) => break text,
                Err(75) if !missing.borrow().is_empty() => { names.extend(missing.take()); rounds += 1; }
                Err(code) => panic!("exits {code}"),
            }
        };
        let planned: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(planned["tasks"]["tasks"].as_object().unwrap().len(), projects * targets);
        assert!(rounds <= 3, "{rounds} rounds");
        let bound = std::time::Duration::from_secs(if cfg!(debug_assertions) { 30 } else { 3 });
        assert!(start.elapsed() < bound, "planning took {:?}", start.elapsed());
    }

    #[test]
    fn terminal_refusals_and_cancellation_leave_the_typescript_door_to_answer() {
        let fixture = fixture();
        let missing = std::cell::RefCell::new(Vec::new());
        let refused = fixture["refused"]["task"].as_str().unwrap();
        assert_eq!(run(&fixture, refused, &["app", "lib", "core"], false, &missing), Err(75));
        let (frames, manifest) = read(&fixture, &["core"]);
        let plan = plan("core:build");
        assert_eq!(render(&frames, &manifest, plan.single.as_ref().unwrap(), plan.request.clone(), false, 1 << 20, &missing, &std::cell::RefCell::new(Cache::default()), &|| true), Err(130));
        assert_eq!(render(&frames, &manifest, plan.single.as_ref().unwrap(), plan.request.clone(), false, 16, &missing, &std::cell::RefCell::new(Cache::default()), &|| false), Err(75));
    }

    /// ⏱️ Offline cost of the frame phases for a closure shaped like `stdio-js:build` (about 3866 projects of a dozen targets each); run with `cargo test --release -- --ignored --nocapture frame_phase_cost`.
    #[test]
    #[ignore]
    fn frame_phase_cost_of_a_closure_shaped_like_the_large_real_target() {
        let fixture = fixture();
        let template = fixture["graph"]["projects"]["app"].clone();
        let (projects, targets) = (3866usize, 12usize);
        let mut documents = Vec::new();
        for index in 0..projects {
            let mut owned = serde_json::Map::new();
            for target in 0..targets {
                let mut definition = template["targets"]["build"].clone();
                definition["dependsOn"] = json!(["^build"]);
                definition["inputs"] = json!((0..40).map(|file| format!("{{projectRoot}}/src/module{file}/**/*.ts")).collect::<Vec<_>>());
                definition["outputs"] = json!([format!("{{projectRoot}}/dist/t{target}")]);
                owned.insert(format!("t{target}"), definition);
            }
            documents.push(json!({"name":format!("p{index}"),"root":format!("pkg/p{index}"),"targets":owned}).to_string());
        }
        let bytes: usize = documents.iter().map(String::len).sum();
        let (mut validate, mut authenticated, mut walk, mut parse, mut view) = (std::time::Duration::ZERO, std::time::Duration::ZERO, std::time::Duration::ZERO, std::time::Duration::ZERO, std::time::Duration::ZERO);
        for text in &documents {
            let clock = std::time::Instant::now();
            sealed::validated_document(&PROJECT, text, &|| false).unwrap();
            validate += clock.elapsed();
            let clock = std::time::Instant::now();
            let validated = sealed::authenticated_document(text, &|| false).unwrap();
            authenticated += clock.elapsed();
            let clock = std::time::Instant::now();
            portable(&validated, &|| false).unwrap();
            walk += clock.elapsed();
            let clock = std::time::Instant::now();
            let project: Value = serde_json::from_str(text).unwrap();
            parse += clock.elapsed();
            let clock = std::time::Instant::now();
            planning_project(&project, &|_| false, &mut Vec::new()).unwrap();
            view += clock.elapsed();
        }
        eprintln!("[frame-phase-cost] projects={projects} bytes={bytes} schema-validate={validate:?} authenticated-parse={authenticated:?} portable={walk:?} parse={parse:?} view={view:?}");
    }
}
