use crate::Puzzle5dSnapshot;
use crate::standards::v1::subsets::any::schema::document_records::Puzzle5dPart;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale;
#[allow(unused_imports)]
use semio_plugin::app::{MeshView, MeshWindowKit, WindowKit};
#[allow(unused_imports)]
use semio_plugin::{world3d_mesh_id_from_url, world3d_meshes_json_from_urls, world3d_selection_json, WindowKindDefinition};
use crate::viewer::puzzle5d::modes::view::windows::world3d::{instances_json};

use crate::viewer::puzzle5d::modes::view::windows::world3d::*;

#[test]
fn definition_uses_the_frozen_mesh_window_kit_id() {
    let def = definition();
    assert_eq!(def.id, "framework.window.mesh");
    assert_eq!(def.id, BODY_KEY);
}

#[test]
fn render_produces_a_scene_node_for_the_default_document() {
    let document = Puzzle5dSnapshot::default();
    let _node = render(&document, semio_plugin::Locale::En);
}

#[test]
fn render_places_one_instance_per_part() {
    let document = Puzzle5dSnapshot { parts: [Puzzle5dPart { id: "p1".into(), ..Default::default() }].into_iter().collect(), ..Default::default() };
    assert!(instances_json(&document).contains("\"p1\""));
}

#[test]
fn catalog_meshes_resolve_and_include_the_mixed_fallback() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("catalog-meshes.json")).unwrap();
    use crate::standards::v1::subsets::any::schema::document_records::Puzzle5dRepresentation;
    use crate::standards::v1::subsets::any::schema::kind_catalogs::{Puzzle5dCatalogPartKindExtra, Puzzle5dKindCatalogsExtra};
    let parts: Vec<Puzzle5dPart> = fixture["parts"].as_array().unwrap().iter().map(|value| {
        let mut part = Puzzle5dPart { id: value["id"].as_str().unwrap().into(), part_kind: value["partKind"].as_str().map(str::to_string), ..Default::default() };
        part.part_3d.mesh_url = value["3d"]["meshUrl"].as_str().map(str::to_string);
        part.part_3d.representation_id = value["3d"]["representationId"].as_str().map(str::to_string);
        part
    }).collect();
    let row = &fixture["catalog"]["parts"][0];
    let catalog = Puzzle5dKindCatalogsExtra { parts: vec![Puzzle5dCatalogPartKindExtra {
        id: row["id"].as_str().unwrap().into(),
        representations: row["representations"].as_array().unwrap().iter().map(|value| Puzzle5dRepresentation { id: value["id"].as_str().unwrap().into(), url: value["url"].as_str().unwrap().into(), ..Default::default() }).collect(),
        ..Default::default()
    }], ..Default::default() };
    let document = Puzzle5dSnapshot { parts: parts.into_iter().collect(), kind_catalogs_extra: Some(catalog), ..Default::default() };
    let expected = fixture["resolved"].as_array().unwrap();
    for (part, url) in document.parts.iter().zip(expected) {
        assert_eq!(document.part_mesh_url(part), url.as_str());
    }
    let meshes: serde_json::Value = serde_json::from_str(&meshes_json(&document)).unwrap();
    let instances: serde_json::Value = serde_json::from_str(&instances_json(&document)).unwrap();
    let ids: Vec<&str> = meshes.as_array().unwrap().iter().map(|mesh| mesh["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), 4);
    for instance in instances.as_array().unwrap() {
        assert!(ids.contains(&instance["meshId"].as_str().unwrap()));
    }
    assert!(ids.contains(&"box"));
}
