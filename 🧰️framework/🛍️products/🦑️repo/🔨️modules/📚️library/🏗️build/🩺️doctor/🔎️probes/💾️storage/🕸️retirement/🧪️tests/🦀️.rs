//! 🧪️ The graph retirement check of the storage probe against the language-agnostic vectors that the Ajv test of the same folder reads too: every vector is accepted or refused like the closed intent schema says, a retired directory that is not the one the plan binds is refused, and the catalog scan, the plan and the repair of a graph image.

use super::*;
use std::sync::Arc;

fn vectors() -> Json { Json::parse(include_str!("🔣️.json")).expect("authored retirement vectors") }

fn text(case: &Json) -> String { match case.g("raw").as_str() { Some(raw) => raw.to_owned(), None => case.g("intent").compact() } }

fn find(id: &str) -> Json { vectors().g("cases").as_array().iter().find(|case| case.g("id").s() == id).expect("vector").clone() }

fn fresh(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("dr-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    fs::canonicalize(&path).unwrap()
}

fn id_for(index: u8) -> String { format!("{index:02x}").repeat(32) }

#[test]
fn every_vector_is_accepted_or_refused_like_the_closed_intent_schema() {
    for case in vectors().g("cases").as_array() {
        let id = case.g("id").s();
        let expected = match case.g("verdict").s() { "ok" => None, "closed-intent" => Some("closed-intent"), other => panic!("{id}: {other}") };
        assert_eq!(refusal(&text(case), None), expected, "{id}");
        assert_eq!(expected.is_none(), case.g("schemaValid").as_bool().unwrap(), "{id}");
    }
}

#[cfg(unix)]
#[test]
fn a_retired_directory_that_is_not_the_bound_one_is_refused_and_the_bound_one_survives_a_remount() {
    use std::os::unix::fs::MetadataExt;
    let root = fresh("bound");
    let data = root.join("x.d");
    fs::create_dir_all(&data).unwrap();
    let facts = fs::symlink_metadata(&data).unwrap();
    let intent = vectors().g("cases").as_array().iter().find(|case| case.g("id").s() == "current-committed").expect("vector").g("intent").clone();
    let bound = |identity: &str| { let mut value = intent.clone(); let plan = value.g("plan").clone().with("identity", Json::str(identity)).with("directories", Json::arr([Json::obj().with("path", Json::str("")).with("identity", Json::str(identity))])); value.set("plan", plan); value.compact() };
    assert_eq!(refusal(&bound(&format!("{}:{}", facts.ino(), facts.mode())), Some(data.as_path())), None);
    assert_eq!(refusal(&bound(&format!("{}:{}", facts.ino() + 1, facts.mode())), Some(data.as_path())), Some("bound-namespace"));
    assert_eq!(refusal(&bound("1:1"), Some(root.join("absent.d").as_path())), None);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_catalog_below_a_mount_point_is_read_without_touching_it_and_only_refused_intents_are_named() {
    let mount = fresh("scan");
    let directory = mount.join("retired");
    assert_eq!(read(&mount), Retirement::None);
    fs::create_dir_all(&directory).unwrap();
    assert_eq!(read(&mount), Retirement::None);
    fs::write(directory.join(format!("{}.json", id_for(1))), text(&find("current-committed"))).unwrap();
    fs::write(directory.join("note.json"), "{").unwrap();
    assert_eq!(read(&mount), Retirement::Ok);
    fs::write(directory.join(format!("{}.json", id_for(2))), text(&find("legacy-device-identity"))).unwrap();
    fs::write(directory.join(format!("{}.json", id_for(3))), text(&find("not-json"))).unwrap();
    assert_eq!(read(&mount), Retirement::Refused(id_for(2), "closed-intent"));
    let found = scan(&mount);
    assert_eq!((found.seen, found.refused.iter().map(|intent| (intent.id.clone(), intent.committed)).collect::<Vec<_>>()), (3, vec![(id_for(2), true), (id_for(3), false)]));
    assert!(directory.join(format!("{}.json", id_for(2))).exists());
    let _ = fs::remove_dir_all(&mount);
}

#[test]
fn the_plan_names_only_a_readable_graph_image_with_a_refused_catalog() {
    let part = |id: &str, state: &str, retirement: &str| Json::obj().with("id", Json::str(id)).with("state", Json::str(state)).with("retirement", Json::str(retirement));
    let storage = Json::obj().with("partitions", Json::Arr(vec![part("graph", "mounted", "refused"), part("nx", "mounted", "refused"), Json::obj().with("id", Json::str("graph")).with("state", Json::str("detached")).with("retirement", Json::str("refused")), part("graph", "mounted", "ok")]));
    assert_eq!(plan(&storage), ["graph"]);
    assert!(plan(&Json::Null).is_empty());
}

fn context(root: &Path) -> Ctx { Ctx { root: root.to_path_buf(), cancelled: Arc::new(|| false), progress: Arc::new(|_| {}), images: Arc::new(super::super::ports::Hdiutil) } }

fn seeded(name: &str) -> (PathBuf, PathBuf) {
    let root = fresh(name);
    let directory = partition_directory(&root, BUDGET.g("partitions").g("graph").g("directory").s());
    let catalog = directory.join("m").join("retired");
    fs::create_dir_all(&catalog).unwrap();
    let write = |id: &str, case: &str| fs::write(catalog.join(format!("{id}.json")), text(&find(case))).unwrap();
    write(&id_for(1), "current-committed");
    write(&id_for(2), "legacy-device-identity");
    write(&id_for(3), "not-json");
    fs::create_dir_all(catalog.join(format!("{}.d", id_for(2)))).unwrap();
    fs::write(catalog.join(format!("{}.d", id_for(2))).join("member"), "retired").unwrap();
    (root, catalog)
}

#[test]
fn a_committed_refused_pair_is_settled_with_its_data_while_accepted_and_uncommitted_intents_stay() {
    let (root, catalog) = seeded("settle");
    let ctx = context(&root);
    let stop = || false;
    assert!(matches!(settle(&ctx, &stop), Ok(Settled::Done { pairs: 1, left: 1, bytes }) if bytes > 0));
    assert!(!catalog.join(format!("{}.json", id_for(2))).exists() && !catalog.join(format!("{}.d", id_for(2))).exists());
    assert!(catalog.join(format!("{}.json", id_for(1))).exists() && catalog.join(format!("{}.json", id_for(3))).exists());
    assert!(matches!(settle(&ctx, &stop), Ok(Settled::Done { pairs: 0, left: 1, bytes: 0 })));
    fs::remove_file(catalog.join(format!("{}.json", id_for(3)))).unwrap();
    assert!(matches!(settle(&ctx, &stop), Ok(Settled::Nothing)));
    assert!(catalog.join(format!("{}.json", id_for(1))).exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_machine_without_images_reads_the_refused_catalog_as_a_fact_and_repairs_it_while_a_dry_run_changes_nothing() {
    if cfg!(target_os = "macos") { return; }
    let (root, catalog) = seeded("repair");
    let ctx = context(&root);
    let facts = read_storage(&ctx);
    let part = facts.g("partitions").as_array().iter().find(|row| row.g("id").s() == "graph").expect("partition").clone();
    assert_eq!((part.g("retirement").s(), part.g("retirementIntent").s(), part.g("retirementReason").s()), ("refused", id_for(2).as_str(), "closed-intent"));
    assert_eq!(repair(&ctx, true).map(|run| (run.removed, run.status)), Ok((1, None)));
    assert!(catalog.join(format!("{}.json", id_for(2))).exists());
    let run = repair(&ctx, false).unwrap();
    assert_eq!((run.removed, run.status, run.bytes > 0), (1, None, true));
    assert!(run.reason.is_some());
    assert!(!catalog.join(format!("{}.json", id_for(2))).exists());
    fs::remove_file(catalog.join(format!("{}.json", id_for(3)))).unwrap();
    assert_eq!(repair(&ctx, false).map(|run| (run.removed, run.status)), Ok((0, Some("nothing"))));
    let _ = fs::remove_dir_all(&root);
}
