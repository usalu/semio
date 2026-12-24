use semio_s_artifact_bim_model_entities::editor::bim::entities::ENTITIES;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_authored::editor::bim::entities::field_codecs::ordered_storeys;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
#[allow(unused_imports)]
use semio_plugin::DomainTopology;
#[allow(unused_imports)]
use semio_plugin::GranularityDefinition;
#[allow(unused_imports)]
use semio_plugin::HierarchyProvider;
#[allow(unused_imports)]
use semio_plugin::HoverSpec;
#[allow(unused_imports)]
use semio_plugin::InteractionDefinition;
#[allow(unused_imports)]
use semio_plugin::InteractionTopology;
#[allow(unused_imports)]
use semio_plugin::MergeMode;
#[allow(unused_imports)]
use semio_plugin::SelectionMethod;
#[allow(unused_imports)]
use semio_plugin::SelectionMode;
#[allow(unused_imports)]
use semio_plugin::SelectionSpec;
#[allow(unused_imports)]
use semio_plugin::TopologyNode;
use crate::editor::bim::interaction::*;

fn demo() -> ModelSnapshot {
    semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::default_snapshot()
}

#[semio_framework_async_macros::async_test]
async fn the_manifest_declares_both_domains_with_one_granularity_per_kind() {
    let definitions = definitions();
    assert_eq!(definitions.iter().map(|definition| definition.id.as_str()).collect::<Vec<_>>(), vec![BIM_ELEMENT_DOMAIN, BIM_LIBRARY_DOMAIN]);
    assert_eq!(definitions[0].granularities.len(), ENTITIES.iter().filter(|row| !row.library).count());
    assert_eq!(definitions[1].granularities.len(), ENTITIES.iter().filter(|row| row.library).count() + 1, "the library kinds and the classification entry");
    assert!(definitions[0].granularities.iter().any(|granularity| granularity.id == "wall-sweep"));
}

#[semio_framework_async_macros::async_test]
async fn a_wall_sweep_is_a_node_of_the_element_domain_under_its_wall() {
    let create = semio_s_artifact_bim_model_entities::editor::bim::entities::kind_of("wall-sweep").and_then(|row| row.create).expect("wall sweep create");
    let snapshot = demo();
    let snapshot = semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation(&snapshot, &create(&snapshot, "sw-1", "w-south", "Baseboard").expect("creates")).expect("applies");
    let topology = element_topology(&snapshot);
    let position = |id: &str| topology.ordered.iter().position(|node| node.id == id).unwrap_or_else(|| panic!("{id} in topology"));
    assert!(position("w-south") < position("sw-1") && position("sw-1") < position("st-first"));
    let sweep = &topology.ordered[position("sw-1")];
    assert_eq!((sweep.granularity.as_str(), sweep.parent.as_deref()), ("wall-sweep", Some("w-south")));
}

#[semio_framework_async_macros::async_test]
async fn the_element_topology_nests_site_building_storey_wall_in_tree_order() {
    let topology = element_topology(&demo());
    let position = |id: &str| topology.ordered.iter().position(|node| node.id == id).unwrap_or_else(|| panic!("{id} in topology"));
    assert!(position("site-1") < position("bldg-1") && position("bldg-1") < position("st-ground") && position("st-ground") < position("w-south") && position("w-south") < position("st-first"));
    let wall = &topology.ordered[position("w-south")];
    assert_eq!((wall.granularity.as_str(), wall.parent.as_deref()), ("wall", Some("st-ground")));
}

#[semio_framework_async_macros::async_test]
async fn the_library_topology_lists_materials_and_types_flat() {
    let topology = library_topology(&demo());
    assert!(topology.ordered.iter().all(|node| node.parent.is_none()));
    assert!(topology.ordered.iter().any(|node| node.id == "wt-300" && node.granularity == "wall-type"));
    assert!(topology.ordered.iter().any(|node| node.id == "m-brick" && node.granularity == "material"));
}

#[semio_framework_async_macros::async_test]
async fn both_domains_are_published_for_pick_revalidation() {
    assert_eq!(topology(&demo()).domains.keys().cloned().collect::<Vec<_>>(), vec![BIM_ELEMENT_DOMAIN.to_string(), BIM_LIBRARY_DOMAIN.to_string()]);
}

#[semio_framework_async_macros::async_test]
async fn the_topology_reads_every_element_once_however_many_storeys_and_hosts_there_are() {
    let template = demo();
    let grown = |copies: usize| {
        let mut snapshot = template.clone();
        for copy in 0..copies {
            let storey = format!("st-probe-{copy:04}");
            snapshot.storeys.cold_insert(storey.clone(), snapshot.storeys["st-ground"].clone());
            let wall = format!("w-probe-{copy:04}");
            let mut row = snapshot.walls["w-south"].clone();
            row.storey = storey;
            snapshot.walls.cold_insert(wall.clone(), row);
            let mut opening = snapshot.openings.values().next().expect("an opening").clone();
            opening.host = wall;
            snapshot.openings.cold_insert(format!("o-probe-{copy:04}"), opening);
        }
        snapshot
    };
    let (small, read_small) = walked_element_topology(&grown(10));
    let (large, read_large) = walked_element_topology(&grown(1010));
    assert_eq!(read_large - read_small, 2 * 1000, "one read for each added wall and opening");
    assert_eq!(large.ordered.len() - small.ordered.len(), 3 * 1000, "a storey, a wall and an opening each");
    let position = |id: &str| large.ordered.iter().position(|node| node.id == id).unwrap_or_else(|| panic!("{id} in topology"));
    assert_eq!(position("o-probe-0007"), position("w-probe-0007") + 1);
}

#[semio_framework_async_macros::async_test]
async fn both_domains_forget_an_id_the_model_no_longer_holds() {
    assert!(definitions().iter().all(|definition| definition.hierarchy == HierarchyProvider::Topology), "a flat domain keeps a selection an undo removed");
    let mut snapshot = demo();
    let added = snapshot.materials.values().next().expect("a material").clone();
    let known = |snapshot: &ModelSnapshot| library_topology(snapshot).ordered.iter().any(|node| node.id == "m-probe");
    assert!(!known(&snapshot));
    snapshot.materials.cold_insert("m-probe".to_string(), added);
    assert!(known(&snapshot));
}

