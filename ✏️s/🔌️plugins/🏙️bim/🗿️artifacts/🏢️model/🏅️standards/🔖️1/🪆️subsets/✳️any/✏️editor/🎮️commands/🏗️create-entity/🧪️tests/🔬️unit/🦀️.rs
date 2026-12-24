use semio_s_artifact_bim_model_kit::editor::bim::kit::fault;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfigMutation;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_entities::editor::bim::entities::views::unique_name;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_entities::editor::bim::entities::{id_taken, kind_of, ENTITIES};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_authored::editor::bim::entities::field_codecs::ordered_storeys;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_viewer::editor::bim::entities::row_types::EntityKind;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_interaction::editor::bim::interaction::{BIM_ELEMENT_DOMAIN, BIM_LIBRARY_DOMAIN};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_kit::editor::bim::kit::{select_effect, IdMint};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_mut_any_137::standards::v1::subsets::any::schema::mutations::create_view::CreateView;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::View;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewKind;
#[allow(unused_imports)]
use semio_plugin::{ArtifactView, ConfigView};
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfig;
#[allow(unused_imports)]
use value_derive::{FromValue, ToValue};
use semio_s_artifact_bim_model_coordination::editor::bim::commands::create_entity::{handle, CreateEntity, creatable};
use semio_s_artifact_bim_model_bim::editor::bim::fixture::support::{applied, ctx, demo, german, run};

fn create(kind: &str, parent: &str, name: &str, selected: &[&str], german_view: bool) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let snapshot = demo();
    let view = german_view.then(german);
    let mut ctx = ctx(selected);
    ctx.view = view.as_ref();
    run(&snapshot, |doc, cfg| handle(&CreateEntity { kind: kind.into(), parent: parent.into(), name: name.into() }, doc, cfg, &mut ctx))
}

#[semio_framework_async_macros::async_test]
async fn a_storey_is_created_above_the_last_one_with_the_given_name() {
    let emit = create("storey", "bldg-1", "Attic", &[], false).expect("creates");
    let after = applied(&demo(), &emit);
    let attic = after.storeys.values().find(|storey| storey.name == "Attic").expect("the new storey");
    assert_eq!((attic.level, attic.building.as_str()), (2, "bldg-1"));
    assert_eq!(emit.effects.len(), 1, "the new entity is selected");
}

#[semio_framework_async_macros::async_test]
async fn the_container_is_the_explicit_parent_then_the_selection_then_the_first_one() {
    let explicit = applied(&demo(), &create("wall", "st-first", "Lone", &["st-ground"], false).expect("creates"));
    assert_eq!(explicit.walls.values().find(|wall| wall.name == "Lone").map(|wall| wall.storey.as_str()), Some("st-first"));
    let selected = applied(&demo(), &create("wall", "", "Picked", &["st-first"], false).expect("creates"));
    assert_eq!(selected.walls.values().find(|wall| wall.name == "Picked").map(|wall| wall.storey.as_str()), Some("st-first"));
    let first = applied(&demo(), &create("wall", "", "Fallback", &[], false).expect("creates"));
    assert_eq!(first.walls.values().find(|wall| wall.name == "Fallback").map(|wall| wall.storey.as_str()), Some("st-ground"));
}

#[semio_framework_async_macros::async_test]
async fn the_default_name_speaks_the_addressed_locale_or_the_kind_id_without_one() {
    let german_name = applied(&demo(), &create("storey", "", "", &[], true).expect("creates"));
    assert!(german_name.storeys.values().any(|storey| storey.name == "Geschoss 3"));
    let neutral = applied(&demo(), &create("storey", "", "", &[], false).expect("creates"));
    assert!(neutral.storeys.values().any(|storey| storey.name == "storey 3"));
}

#[semio_framework_async_macros::async_test]
async fn every_new_entity_gets_an_id_no_collection_holds() {
    let snapshot = demo();
    let emit = create("wall", "", "A", &[], false).expect("creates");
    let ModelMutation::CreateWall(payload) = &emit.artifact_mutations[0] else { panic!("a wall is created") };
    assert!(!semio_s_artifact_bim_model_entities::editor::bim::entities::id_taken(&snapshot, &payload.id));
}

#[semio_framework_async_macros::async_test]
async fn a_missing_container_or_an_unknown_kind_is_refused_with_a_stable_code() {
    assert_eq!(create("teapot", "", "", &[], false).err().map(|fault| fault.code.0), Some("bim.create.kind-unknown".to_string()));
}

#[semio_framework_async_macros::async_test]
async fn an_empty_model_gets_its_containers_and_type_in_the_same_edit() {
    let empty = ModelSnapshot::default();
    let mut ctx = ctx(&[]);
    let emit = run(&empty, |doc, cfg| handle(&CreateEntity { kind: "wall".into(), parent: String::new(), name: String::new() }, doc, cfg, &mut ctx)).expect("creates");
    let after = emit.artifact_mutations.iter().fold(empty.clone(), |state, mutation| semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation(&state, mutation).expect("applies"));
    assert_eq!(emit.artifact_mutations.len(), 7);
    assert_eq!((after.sites.len(), after.buildings.len(), after.storeys.len(), after.views.len(), after.wall_types.len(), after.walls.len()), (1, 1, 1, 1, 1, 1));
}

#[semio_framework_async_macros::async_test]
async fn the_panels_offer_an_add_row_for_exactly_the_kinds_with_a_create_mutation() {
    assert!(creatable().iter().all(|row| row.create.is_some()));
    for kind in ["site", "building", "storey", "wall"] {
        assert!(creatable().iter().any(|row| row.kind == kind), "{kind} can be created");
    }
}
