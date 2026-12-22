use super::*;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const FIXTURE: &str = include_str!("../../../🧪️tests/🧫️fixtures/🎮️registry/🏗️workspace.json");

fn materialise(name: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from).join(format!("semio-inventory-{name}-{nanos}"));
    let document: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    for file in document["files"].as_array().unwrap() { write(&root, file["path"].as_str().unwrap(), &file.get("json").map_or_else(|| file["text"].as_str().unwrap().to_string(), |json| serde_json::to_string_pretty(json).unwrap())); }
    root
}

fn write(root: &Path, path: &str, text: &str) {
    let target = path.split('/').fold(root.to_path_buf(), |path, part| path.join(part));
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(target, text).unwrap();
}

fn ids(registry: &Registry) -> Vec<String> { registry.entries().iter().map(|entry| entry.id.clone()).collect() }

fn never() -> AtomicBool { AtomicBool::new(false) }

#[test]
fn known_projection_rechecks_the_configured_catalog() {
    let root = materialise("catalog-known");
    let isolated = root.join("catalog");
    let snapshot = cache_path(&root);
    let vector: serde_json::Value = serde_json::from_str(include_str!("catalog-failure.json")).unwrap();
    let file = isolated.join("🚀️playgrounds.json");
    let variant = format!("removed-playground-{}", std::process::id());
    let mut rows: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    rows[0]["variant"] = serde_json::json!(variant);
    std::fs::write(&file, rows.to_string()).unwrap();
    let command = format!("playground:{variant}");
    assert!(registry_at_with_catalog(&root, &snapshot, Some(&isolated)).find(&command).is_some());
    std::fs::remove_file(file).unwrap();
    let job = start_projected_at(root.clone(), snapshot, false, None, |registry, _| Some(registry));
    let Update::Ready(first, phase) = job.receiver.recv_timeout(Duration::from_secs(8)).unwrap() else { panic!("missing known projection") };
    assert_eq!(phase, Phase::Known.key());
    assert!(first.find(vector["independent"].as_str().unwrap()).is_some());
    assert!(first.find(&command).is_none());
    while !matches!(job.receiver.recv_timeout(Duration::from_secs(8)).unwrap(), Update::Finished) {}
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn damaged_catalog_reports_a_problem_and_recovers_independently() {
    let root = materialise("catalog-recovery");
    let publication = root.join("catalog");
    let catalog = publication.join("🚀️playgrounds.json");
    let healthy = std::fs::read(&catalog).unwrap();
    let vector: serde_json::Value = serde_json::from_str(include_str!("catalog-failure.json")).unwrap();
    let snapshot = cache_path(&root);
    let check = |registry: Registry| {
        assert!(registry.find(vector["independent"].as_str().unwrap()).is_some());
        assert!(registry.find(vector["playground"].as_str().unwrap()).is_none());
        assert!(registry.problems().iter().any(|problem| problem.file.ends_with("🚀️playgrounds.json")));
    };
    std::fs::remove_file(&catalog).unwrap();
    check(seed_with_catalog(&root, Some(&publication)));
    for invalid in vector["invalid"].as_array().unwrap() {
        std::fs::write(&catalog, invalid.as_str().unwrap()).unwrap();
        check(registry_at_with_catalog(&root, &snapshot, Some(&publication)));
    }
    std::fs::write(&catalog, healthy).unwrap();
    let recovered = registry_at_with_catalog(&root, &snapshot, Some(&publication));
    assert!(recovered.find(vector["playground"].as_str().unwrap()).is_some());
    assert!(recovered.problems().is_empty());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn discovery_reads_manifests_the_graph_the_catalog_and_the_open_tickets_and_nothing_else() {
    let root = materialise("sources");
    let registry = discover_with_catalog(&root,&never(),Some(&root.join("catalog")));
    assert_eq!(registry.problems(), &[] as &[Problem]);
    let ids = ids(&registry);
    for expected in ["workspace:verify", "hub:serve-docs", "@fixture/quiz:materialize", "@fixture/artifact-wav:check", "@fixture/artifact-pdf:watch-tests", "playground:shell", "tool:workspace/inspector", "ticket:26/09/23/OPEN-PROBE/probe"] { assert!(ids.contains(&expected.to_string()), "{expected}"); }
    assert!(!ids.iter().any(|id| id.starts_with("script:") || id.contains("vanished") || id.contains("CLOSED-PROBE/stale")));
    let wav = registry.find("@fixture/artifact-wav:check").unwrap();
    assert_eq!(wav.source, format!("{} (project @fixture/artifact-wav)", graph_file()), "a graph-only target names the graph as its source");
    assert_eq!(registry.find("hub:dev").unwrap().source, "🌎️hub/📦️packages/🟦️typescript/📋️project.json");
    assert!(registry.find("@fixture/artifact-pdf:watch-tests").unwrap().long_running, "Nx `continuous` makes a target long-running");
    assert!(registry.find("hub:serve-docs").unwrap().long_running, "the graph's `continuous` reaches the registry");
    fs_remove(&root);
}

fn fs_remove(root: &Path) { std::fs::remove_dir_all(root).ok(); }

#[test]
fn the_catalog_facts_of_a_playground_are_read_with_the_row() {
    let root = materialise("catalog");
    let facts = read_playgrounds(Some(&root.join("catalog"))).unwrap();
    let shell = facts.iter().find(|row| row.variant == "shell").unwrap();
    assert_eq!((shell.hub.as_deref(), shell.data_dir.as_deref(), shell.user_data_dir.as_deref(), shell.local_only, shell.user_react.clone()), (Some("http://127.0.0.1:8787"), Some(".data/shell-base"), Some(".data/shell-user{N}"), true, vec![6072, 6073]));
    assert_eq!(facts.iter().find(|row| row.variant == "cad").unwrap().viewer_path.as_deref(), Some("/?plugin=cad&role=viewer"));
    fs_remove(&root);
}

#[test]
fn a_snapshot_serves_an_unchanged_workspace_and_gives_way_to_any_changed_source() {
    let root = materialise("snapshot");
    let snapshot = root.join(".snapshot/commands.json");
    let first = registry_at_with_catalog(&root,&snapshot,Some(&root.join("catalog")));
    assert!(snapshot.exists(), "the first call writes the snapshot");
    let written = std::fs::metadata(&snapshot).unwrap().modified().unwrap();
    let second = registry_at_with_catalog(&root,&snapshot,Some(&root.join("catalog")));
    assert_eq!(ids(&first), ids(&second));
    assert_eq!(std::fs::metadata(&snapshot).unwrap().modified().unwrap(), written, "an unchanged workspace does not rewrite the snapshot");
    write(&root, "🎓️teaching/❓️quiz/📦️packages/🟦️typescript/📋️project.json", &serde_json::json!({ "name": "@fixture/quiz", "targets": { "dev": {}, "added-later": {} } }).to_string());
    let third = registry_at_with_catalog(&root,&snapshot,Some(&root.join("catalog")));
    assert!(ids(&third).contains(&"@fixture/quiz:added-later".to_string()), "a changed manifest is read again");
    assert!(!ids(&first).contains(&"@fixture/quiz:added-later".to_string()));
    write(&root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/OPEN-PROBE/🎮️commands.json", r#"{ "tools": [{ "id": "second", "command": ["x"] }] }"#);
    assert!(ids(&registry_at_with_catalog(&root,&snapshot,Some(&root.join("catalog")))).contains(&"ticket:26/09/23/OPEN-PROBE/second".to_string()), "a changed ticket command document is read again");
    fs_remove(&root);
}

#[test]
fn warm_ticket_discovery_notices_first_and_nested_tickets_and_preserves_known_projects() {
    let root = materialise("tk");
    let date = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️24";
    std::fs::remove_dir_all(root.join(".🧬semio/🦑️repo/🎫️tickets")).unwrap();
    std::fs::create_dir_all(root.join(date)).unwrap();
    let cache = cache_path(&root);
    let first = registry_at_with_catalog(&root, &cache, None);
    assert!(first.find("tool:workspace/inspector").is_some());
    let mut document = serde_json::json!({"title":"Ticket parent","status":"open","goal":"TEST","client":"claude-code"});
    let ticket = |slug: &str, document: &serde_json::Value| {
        write(&root, &format!("{date}/{slug}/🎫️ticket.json"), &document.to_string());
        write(&root, &format!("{date}/{slug}/🎮️commands.json"), r#"{"tools":[{"id":"observe","command":["probe"]}]}"#);
    };
    ticket("PARENT", &document);
    assert!(registry_at_with_catalog(&root, &cache, None).find("ticket:26/09/24/PARENT/observe").is_some());
    document["title"] = "Ticket child".into();
    document["parent"] = "PARENT".into();
    ticket("PARENT/CHILD", &document);
    assert!(dashboard_repo_domain::ticket_index(&root).iter().any(|entry| entry.id == "26/09/24/PARENT/CHILD"));
    write(&root, "🧰️sandbox/unrelated/📋️project.json", r#"{"name":"outside-ticket-refresh","targets":{"build":{}}}"#);
    let job = refresh_ticket_commands(&root, |registry, _| Some(registry));
    let found = match job.receiver.recv_timeout(Duration::from_secs(8)).unwrap() { Update::Ready(registry, _) => registry, _ => panic!("the child did not reach the scoped publication") };
    assert!(found.find("ticket:26/09/24/PARENT/CHILD/observe").is_some(), "{:?}: {:?}", ids(&found), found.problems());
    assert!(found.find("tool:workspace/inspector").is_some());
    assert!(found.find("outside-ticket-refresh:build").is_none());
    assert!(matches!(job.receiver.recv_timeout(Duration::from_secs(8)).unwrap(), Update::Finished));
    let command = "ticket:26/09/24/PARENT/CHILD/observe";
    assert!(found.ticket_command_is_current(command));
    document["status"] = "closed".into();
    ticket("PARENT/CHILD", &document);
    assert!(!found.ticket_command_is_current(command));
    assert!(found.ticket_command_is_current("ticket:26/09/24/PARENT/observe"));
    fs_remove(&root);
}

#[test]
fn a_corrupt_snapshot_or_one_of_another_workspace_is_ignored() {
    let root = materialise("corrupt");
    let snapshot = root.join(".snapshot/commands.json");
    std::fs::create_dir_all(snapshot.parent().unwrap()).unwrap();
    std::fs::write(&snapshot, "{ not json").unwrap();
    assert!(ids(&registry_at_with_catalog(&root,&snapshot,Some(&root.join("catalog")))).contains(&"hub:dev".to_string()));
    let other = materialise("other");
    registry_at_with_catalog(&other,&snapshot,Some(&other.join("catalog")));
    assert_eq!(read_snapshot(&snapshot, &root), None, "a snapshot belongs to the workspace it was read from");
    fs_remove(&root);
    fs_remove(&other);
}

#[test]
fn the_walk_enters_neither_hidden_folders_build_output_nor_fixtures() {
    let root = materialise("walk");
    for folder in [".hidden", "node_modules/pkg", "target", "🧫️fixtures/sample", "📦️build"] { write(&root, &format!("{folder}/📋️project.json"), r#"{"name":"intruder","targets":{"build":{}}}"#); }
    write(&root, "🧰️tools/found/📋️project.json", r#"{"name":"found-by-walk","targets":{"build":{}}}"#);
    let ids = ids(&discover_with_catalog(&root,&never(),Some(&root.join("catalog"))));
    assert!(ids.contains(&"found-by-walk:build".to_string()));
    assert!(!ids.iter().any(|id| id.starts_with("intruder:")));
    fs_remove(&root);
}

#[test]
fn graph_aliases_follow_manifest_ownership() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🎮️registry/project-aliases.json")).unwrap();
    let rows = |value: &serde_json::Value| -> Vec<[String; 2]> { value.as_array().unwrap().iter().map(|row| [row[0].as_str().unwrap().to_string(), row[1].as_str().unwrap().to_string()]).collect() };
    for case in contract["cases"].as_array().unwrap() {
        let (projects, conflicts) = fold_projects(&rows(&contract["graph"]), &rows(&case["manifests"]));
        assert_eq!(serde_json::json!(projects), case["expected"]);
        assert_eq!(serde_json::json!(conflicts), case["conflicts"]);
    }
}

#[test]
fn a_second_project_with_a_taken_name_is_reported_and_never_replaces_the_first() {
    let root = materialise("duplicate");
    write(&root, "🧰️tools/impostor/📋️project.json", &serde_json::json!({ "name": "workspace", "targets": { "alien": {} }, "metadata": { "semio": { "dashboard": { "tools": [{ "id": "alien-tool", "command": ["x"] }] } } } }).to_string());
    let registry = discover_with_catalog(&root,&never(),Some(&root.join("catalog")));
    assert!(registry.problems().iter().any(|problem| problem.file == "🧰️tools/impostor/📋️project.json" && problem.message.en.contains("already used by the project in \".\"")), "{:?}", registry.problems());
    let ids = ids(&registry);
    assert!(ids.contains(&"tool:workspace/inspector".to_string()) && !ids.contains(&"workspace:alien".to_string()) && !ids.contains(&"tool:workspace/alien-tool".to_string()));
    fs_remove(&root);
}

#[test]
fn a_broken_manifest_is_a_problem_naming_its_file_and_costs_nothing_else() {
    let root = materialise("broken");
    write(&root, "🧰️tools/broken/📋️project.json", "{ \"name\": ");
    write(&root, "🧰️tools/odd/📋️project.json", &serde_json::json!({ "name": "odd", "targets": { "dev": { "metadata": { "semio": { "dashboard": { "ready": { "port": 99999 } } } } } } }).to_string());
    let registry = discover_with_catalog(&root,&never(),Some(&root.join("catalog")));
    let problems: Vec<String> = registry.problems().iter().map(|problem| problem.render(dashboard_registry::Locale::En)).collect();
    assert!(problems.iter().any(|problem| problem.starts_with("🧰️tools/broken/📋️project.json")), "{problems:?}");
    let german: Vec<String> = registry.problems().iter().map(|problem| problem.render(dashboard_registry::Locale::De)).collect();
    assert!(german.iter().any(|problem| problem.starts_with("🧰️tools/broken/📋️project.json: Manifest nicht lesbar: ")) && problems.iter().any(|problem| problem.starts_with("🧰️tools/broken/📋️project.json: unreadable manifest: ")), "{german:?} {problems:?}");
    assert!(problems.iter().any(|problem| problem.starts_with("🧰️tools/odd/📋️project.json: targets.dev.metadata.semio.dashboard.ready: `port` must be between 1 and 65535")), "{problems:?}");
    assert!(ids(&registry).contains(&"hub:dev".to_string()));
    fs_remove(&root);
}

#[test]
fn unchanged_catalogue_keeps_the_projection_across_discovery() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🎮️registry/catalogue-publication.json")).unwrap();
    for case in contract["cases"].as_array().unwrap() {
        let root = materialise(case["name"].as_str().unwrap());
        let snapshot = root.join(".snapshot/commands.json");
        if case["warm"] == true { registry_at(&root,&snapshot); }
        if let Some(addition) = case["addition"].as_object() {
            write(&root,addition["path"].as_str().unwrap(),&addition["manifest"].to_string());
        }
        let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observed = count.clone();
        let job = start_projected_at(root.clone(),snapshot,false,None,move |registry,_| {
            observed.fetch_add(1,Ordering::Relaxed);
            Some(registry)
        });
        let mut phases = Vec::new();
        loop {
            match job.receiver.recv_timeout(Duration::from_secs(30)).unwrap() {
                Update::Ready(registry,phase) => phases.push((phase,registry)),
                Update::Failed(error) => panic!("{error}"),
                Update::Finished => break,
            }
        }
        let (first,last) = (phases.first().unwrap(),phases.last().unwrap());
        let names: Vec<_> = phases.iter().map(|(phase,_)| phase).collect();
        assert_eq!(serde_json::json!(names),case["phases"],"{}",case["name"]);
        for (index,pair) in phases.windows(2).enumerate() {
            assert_eq!(Arc::ptr_eq(&pair[0].1,&pair[1].1),case["generation"][index]==case["generation"][index+1]);
        }
        assert_eq!(Arc::ptr_eq(&first.1,&last.1),case["shared"].as_bool().unwrap());
        assert_eq!(count.load(Ordering::Relaxed) as u64,case["projections"].as_u64().unwrap());
        fs_remove(&root);
    }
}

#[test]
fn the_job_publishes_the_known_commands_first_then_the_result_of_the_walk_and_finishes() {
    let root = materialise("job");
    let snapshot = root.join(".snapshot/commands.json");
    let job = start_at(root.clone(), snapshot.clone(), false);
    let mut phases = Vec::new();
    let mut known: Vec<String> = Vec::new();
    let mut finished = false;
    while let Ok(update) = job.receiver.recv_timeout(Duration::from_secs(30)) {
        match update {
            Update::Ready(rows, phase) => {
                assert!(!rows.is_empty());
                if phase == "known" && known.is_empty() { known = rows.iter().map(|row| row.leaf.id.clone()).collect(); }
                phases.push(phase);
            }
            Update::Finished => { finished = true; break; }
            Update::Failed(error) => panic!("{error}"),
        }
    }
    assert!(finished);
        assert_eq!((phases.first().map(String::as_str), phases.last().map(String::as_str)), (Some("known"), Some("complete")));
    for id in ["workspace:dev", "workspace:build"] { assert!(known.iter().any(|row| row == id), "{id} is dispatchable before the walk: {known:?}"); }
    assert!(!known.iter().any(|row| row == "hub:dev"), "a child command waits for the walk");
    assert_eq!(job.progress.phase(), Phase::Complete);
    assert!(job.registry().is_some_and(|registry| registry.find("hub:dev").is_some()));
    assert!(snapshot.exists());
    fs_remove(&root);
}

#[test]
fn a_partially_published_graph_is_a_problem_per_recorded_plugin_error() {
    let root = materialise("graph-errors");
    let path = root.join(graph_file());
    let mut graph: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(discover_with_catalog(&root,&never(),Some(&root.join("catalog"))).check().is_empty(), "a graph without an errors array is healthy");
    graph["errors"] = serde_json::json!([]);
    std::fs::write(&path, graph.to_string()).unwrap();
    assert!(discover_with_catalog(&root,&never(),Some(&root.join("catalog"))).check().is_empty(), "an empty errors array is healthy");
    graph["errors"] = serde_json::json!(["first build graph error", "second build graph error", "third build graph error"]);
    std::fs::write(&path, graph.to_string()).unwrap();
    let problems = discover_with_catalog(&root,&never(),Some(&root.join("catalog"))).check();
    let wanted = [("errors[0]", "first build graph error"), ("errors[1]", "second build graph error"), ("errors[2]", "third build graph error")];
    assert_eq!(problems.len(), 3, "{problems:?}");
    for (problem, (at, what)) in problems.iter().zip(wanted) {
        assert_eq!((problem.file.as_str(), problem.at.as_str()), (graph_file(), at));
        assert_eq!(problem.message.en, format!("build graph error: {what}"));
        assert_eq!(problem.message.de, format!("Build-Graph-Fehler: {what}"));
    }
    fs_remove(&root);
}

#[test]
fn a_cancelled_discovery_returns_nothing_and_leaves_no_snapshot() {
    let root = materialise("cancel");
    let cancelled = AtomicBool::new(true);
    assert!(gather(&root, None, &cancelled, &Progress::default(), &mut |_, _, _| {},Some(&root.join("catalog"))).is_none());
    let seeded = discover_with_catalog(&root,&cancelled,Some(&root.join("catalog")));
    assert!(seeded.find("workspace:build").is_some(), "a cancelled discovery falls back to the seed");
    assert!(seeded.find("hub:dev").is_none(), "the seed only knows the root manifest and the playgrounds");
    fs_remove(&root);
}

#[test]
fn a_task_label_tells_whether_it_starts_from_the_published_graph() {
    let root = materialise("graph-label");
    let registry = discover_with_catalog(&root,&never(),Some(&root.join("catalog")));
    let (build, dev) = (registry.find("workspace:build").unwrap().label.clone(), registry.find("workspace:dev").unwrap().label.clone());
    *PUBLISHED.lock().unwrap() = Some(Arc::new(registry));
    assert!(starts_from_published_graph(&build), "finite targets may reuse the graph");
    assert!(!starts_from_published_graph(&dev), "continuous targets build their own graph");
    assert!(!starts_from_published_graph("unheard of"));
    fs_remove(&root);
}

#[test]
fn workspace_editor_publication_becomes_dev_entries() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("../../../🧱️invocation-catalog/🧪️tests/🔬️unit/workspace-playgrounds.json")).unwrap();
    let root = materialise("workspace-editors");
    let provider = contract["providers"][0]["sourcePath"].as_str().unwrap();
    write(&root, provider, "");
    write(&root, &provider.replace("🟦️.ts", "🔣️.json"), &contract["publication"].to_string());
    write(&root, "📋️build-owners.json", &serde_json::json!({"version":1,"owners":[],"catalogProviders":contract["providers"]}).to_string());
    let rows = contract["variants"].as_array().unwrap().iter().map(|variant| serde_json::json!({
        "variant":variant,"pluginId":variant,"ports":{"react":6060,"wgpu":6160}
    })).collect::<Vec<_>>();
    let output = contract["publication"]["outputRoot"].as_str().unwrap();
    write(&root, &format!("{output}/🚀️playgrounds.json"), &serde_json::to_string(&rows).unwrap());
    let actual = seed(&root);
    let mut entries = actual.entries().iter().filter(|entry| entry.verb == "dev" && entry.id.starts_with("playground:")).map(|entry| entry.id.as_str()).collect::<Vec<_>>();
    entries.sort_unstable();
    let mut expected = contract["variants"].as_array().unwrap().iter().map(|variant| format!("playground:{}", variant.as_str().unwrap())).collect::<Vec<_>>();
    expected.sort_unstable();
    assert_eq!(entries, expected);
    fs_remove(&root);
}
