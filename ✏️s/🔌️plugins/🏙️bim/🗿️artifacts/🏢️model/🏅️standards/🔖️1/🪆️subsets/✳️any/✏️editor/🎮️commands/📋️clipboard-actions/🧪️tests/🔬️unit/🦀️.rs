use semio_s_artifact_bim_model_bim::editor::bim::fixture::model;
use semio_s_artifact_bim_model_bim::editor::bim::fixture::support::{applied, ctx, english, german, run};
use semio_s_artifact_bim_model_commands::editor::bim::commands::clipboard_actions::{handle, DuplicateSelection};
use semio_s_artifact_bim_model_entities::editor::bim::entities::kind_of;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{CeilingType, ModelSnapshot};
use semio_plugin::{Emit, ViewModel};
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfigMutation;

fn typed() -> ModelSnapshot {
    let mut snapshot = model();
    let layers = snapshot.slab_types["sl-200"].layers.clone();
    snapshot.ceiling_types.cold_insert("ceil-1".into(), CeilingType { name: "Ceiling".into(), layers });
    snapshot
}

fn duplicate(snapshot: &ModelSnapshot, ids: &[String], library: &[String], view: &ViewModel) -> Emit<ModelMutation, BimConfigMutation> {
    let mut ctx = ctx(&[]);
    ctx.view = Some(view);
    ctx.library_selected = library.to_vec();
    run(snapshot, |doc, cfg| handle(&DuplicateSelection { ids: ids.to_vec() }, doc, cfg, &mut ctx)).expect("duplicates")
}

/// 🧾️ The records of one family as third-party JSON, by id.
fn records(snapshot: &ModelSnapshot, collection: &str) -> serde_json::Map<String, serde_json::Value> {
    let text = semio_framework_pack_json::to_json_string(snapshot);
    serde_json::from_str::<serde_json::Value>(&text).expect("json")[collection].as_object().cloned().expect("the family")
}

#[semio_framework_async_macros::async_test]
async fn every_type_is_copied_with_all_its_values_under_a_new_id_and_a_localised_name_in_one_step() {
    let table: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("the table");
    for (locale, view) in [("en", english()), ("de", german())] {
        for case in table["kinds"].as_array().expect("kinds") {
            let (kind, collection) = (case["kind"].as_str().expect("a kind"), case["collection"].as_str().expect("a collection"));
            let mut snapshot = typed();
            let source = (kind_of(kind).expect("a kind").ids)(&snapshot).into_iter().next().expect("a type of every family");
            let original = records(&snapshot, collection)[&source].clone();
            for (round, name) in table["names"][locale].as_array().expect("names").iter().enumerate() {
                let emit = if round == 0 { duplicate(&snapshot, &[source.clone()], &[], &view) } else { duplicate(&snapshot, &[], &[source.clone()], &view) };
                assert_eq!(emit.artifact_mutations.len(), 1, "{kind}");
                let after = applied(&snapshot, &emit);
                let (before, now) = (records(&snapshot, collection), records(&after, collection));
                let added: Vec<&String> = now.keys().filter(|id| !before.contains_key(*id)).collect();
                assert_eq!(added.len(), 1, "{kind}");
                let mut expected = original.clone();
                expected["name"] = name.as_str().expect("a name").replace("{name}", original["name"].as_str().expect("a name")).into();
                assert_eq!(now[added[0]], expected, "{kind} {locale}");
                assert_eq!(now[&source], original, "{kind}");
                snapshot = after;
            }
        }
    }
}
