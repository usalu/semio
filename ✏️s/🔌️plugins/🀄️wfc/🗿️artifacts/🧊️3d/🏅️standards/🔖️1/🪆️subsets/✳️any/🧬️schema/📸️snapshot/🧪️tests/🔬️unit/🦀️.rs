//! 🧪️ The snapshot's own laws: a fresh document names its schema, the addressing helpers find what
//! exists and nothing else, and the canonical insertion index keeps a collection sorted.

use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use crate::standards::v1::subsets::any::schema::snapshot::*;

fn document() -> Wfc3dSnapshot {
    crate::examples::two_room_corridor::snapshot()
}

#[test]
fn a_default_document_is_empty_but_names_its_own_schema() {
    let snapshot = Wfc3dSnapshot::default();
    assert_eq!(snapshot.schema, WFC3D_DOCUMENT_SCHEMA);
    assert_eq!(snapshot.seed, 0);
    assert_eq!(snapshot.solver, Wfc3dSolver::default());
    assert!(snapshot.solver.is_default());
    assert!(snapshot.slots.is_empty() && snapshot.edges.is_empty() && snapshot.tiles.is_empty() && snapshot.rules.is_empty());
}

#[test]
fn the_addressing_helpers_find_every_member_by_id() {
    let document = document();
    assert_eq!(slot_index(&document, "room-a"), Some(1));
    assert_eq!(slot_index(&document, "ghost"), None);
    assert_eq!(edge_index(&document, "edge-corridor-b"), Some(1));
    assert_eq!(tile_index(&document, "room"), Some(1));
    assert_eq!(rule_index(&document, "rule-room-corridor"), Some(0));
    assert_eq!(rule_index(&document, "rule-room-room"), None, "the corridor example admits exactly one pair and states nothing else");
}

/// 🔤️ The canonical index is a count of strictly-smaller ids, so inserting there keeps the vector
/// sorted and makes the position an author-independent function of the id alone.
#[test]
fn the_canonical_index_is_where_the_id_belongs_in_sorted_order() {
    let document = document();
    assert_eq!(canonical_slot_index(&document, "aardvark"), 0);
    assert_eq!(canonical_slot_index(&document, "room-c"), 3);
    assert_eq!(canonical_slot_index(&document, "room-ab"), 2, "\"room-ab\" sorts after \"corridor\" and \"room-a\", but BEFORE \"room-b\"");
    assert_eq!(canonical_edge_index(&document, "edge-a-b"), 0);
    assert_eq!(canonical_tile_index(&document, "stair"), 2);
    assert_eq!(canonical_rule_index(&document, "rule-aa"), 0);
}

/// 🥽️ A tile's media defaults to inline geometry, never to a child handle — a document that authored
/// no media must still be self-contained.
#[test]
fn tile_media_defaults_to_inline_geometry() {
    assert!(matches!(TileMedia3d::default(), TileMedia3d::Mesh { .. }));
    assert_eq!(Tile::default().weight, 0.0, "the derived Default is the zero record; every authored tile sets a real weight");
}

#[test]
fn every_example_slot_carries_a_positive_box() {
    for slot in &document().slots {
        assert!(slot.width > 0.0 && slot.height > 0.0 && slot.depth > 0.0, "slot {} must have a positive extent", slot.id);
    }
}

/// 🧸️ Every nested mesh identity reaches capture while inline coordinates remain unchanged.
#[test]
fn declared_nested_mesh_child_projection_preserves_full_identity_and_inline_media(){
 use semio_framework_schema_composition::{ArtifactCompositionFields,ChildRefFields,ChildRefVisitor};
 let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/📸️snapshot/🪆️mesh-child/🔣️.json")).expect("closed nested media contract");
 let text=|value:&serde_json::Value|value.as_str().expect("text").to_string();
 let tiles=fixture["tiles"].as_array().expect("tiles").iter().map(|row|{let media=&row["media"];Tile{id:text(&row["id"]),label:None,weight:1.0,media:match media["kind"].as_str().expect("kind"){
 "mesh"=>TileMedia3d::Mesh{positions:media["positions"].as_array().expect("positions").iter().map(|v|v.as_f64().expect("coordinate")).collect(),indices:media["indices"].as_array().expect("indices").iter().map(|v|u32::try_from(v.as_u64().expect("index")).expect("u32")).collect(),color:None},
 "meshChild"=>TileMedia3d::MeshChild{child:store::os_store::artifact_child::ArtifactChild::new(text(&media["childId"]),semio_framework_artifact_reference::ArtifactRef{artifact_id:text(&media["artifactId"]),dialect:semio_framework_artifact_reference::ArtifactDialect{artifact_kind:text(&media["artifactKind"]),standard:text(&media["standard"]),subset:text(&media["subset"])}})},
 _=>panic!("closed media branch"),}}}).collect();
 let document=Wfc3dSnapshot{tiles,..Wfc3dSnapshot::default()};
 struct Projection{rows:Vec<serde_json::Value>}
 impl<'a> ChildRefVisitor<'a> for Projection{type Error=();fn step(&mut self)->Result<(),Self::Error>{Ok(())}fn child(&mut self,slot:&'static str,value:ChildRefFields<'a>)->Result<(),Self::Error>{self.rows.push(serde_json::json!([slot,value.child_id,value.artifact_id,value.artifact_kind,value.standard,value.subset]));Ok(())}}
 let mut projection=Projection{rows:Vec::new()};document.visit_child_refs(&mut projection).expect("bounded projection");
 assert_eq!(serde_json::json!(projection.rows),fixture["expected"]);
 let slots=Wfc3dSnapshot::child_slots();assert_eq!(slots.len(),1);assert_eq!(slots[0].name,fixture["slot"].as_str().expect("slot"));assert_eq!(slots[0].selection.artifact_kind(),Some(fixture["kind"].as_str().expect("kind")));assert_eq!(slots[0].many,fixture["many"].as_bool().expect("many"));
 let TileMedia3d::Mesh{positions,indices,color}=&document.tiles[0].media else{panic!("original inline branch");};assert_eq!(serde_json::json!(positions),fixture["tiles"][0]["media"]["positions"]);assert_eq!(serde_json::json!(indices),fixture["tiles"][0]["media"]["indices"]);assert_eq!(*color,None);
 let oracle:Vec<serde_json::Value>=fixture["tiles"].as_array().expect("tiles").iter().filter_map(|row|{let media=&row["media"];(media["kind"]=="meshChild").then(||serde_json::json!([fixture["slot"],media["childId"],media["artifactId"],media["artifactKind"],media["standard"],media["subset"]]))}).collect();assert_eq!(serde_json::json!(oracle),serde_json::json!(projection.rows));
}


/// 👁️ Typed nested admission preserves exact identities and the original refusal.
#[test]
fn declared_nested_mesh_child_admission_requires_exact_type_dialect_and_retained_prefix() {
    use semio_framework_schema_composition::{ChildFieldReadAdmission,ChildReadSource,ChildRefFields};
    use semio_framework_value::ValueRefusalKind;
    #[derive(Debug,PartialEq)]
    struct Refusal { kind:ValueRefusalKind, ordinal:usize }
    struct Source { accepted:Vec<serde_json::Value>, maximum:usize }
    impl ChildReadSource for Source {
        type Error=Refusal;
        fn step(&mut self)->Result<(),Self::Error>{Ok(())}
        fn child<S:Send+Sync+'static>(&mut self,slot:&'static str,fields:ChildRefFields<'_>)->Result<(),Self::Error>{
            let ordinal=self.accepted.len();
            if std::any::TypeId::of::<S>()!=std::any::TypeId::of::<SemioMeshSnapshot>()||fields.artifact_kind!="s.stdio.semio"||fields.standard!="v1"||fields.subset!="mesh"{return Err(Refusal{kind:ValueRefusalKind::InvalidValue,ordinal});}
            if ordinal==self.maximum{return Err(Refusal{kind:ValueRefusalKind::OwnershipLimit,ordinal});}
            self.accepted.push(serde_json::json!([slot,fields.child_id,fields.artifact_id,fields.artifact_kind,fields.standard,fields.subset]));
            Ok(())
        }
    }
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/📸️snapshot/🪆️mesh-child/🔣️.json")).expect("closed admission contract");
    let row=&fixture["tiles"][1]["media"];
    let text=|value:&serde_json::Value|value.as_str().expect("identity").to_string();
    let child=store::os_store::artifact_child::ArtifactChild::new(text(&row["childId"]),semio_framework_artifact_reference::ArtifactRef{artifact_id:text(&row["artifactId"]),dialect:semio_framework_artifact_reference::ArtifactDialect{artifact_kind:text(&row["artifactKind"]),standard:text(&row["standard"]),subset:text(&row["subset"])}});
    let mut second=child.clone();second.child_id="second-mesh-child引用😀".to_string();second.target.artifact_id="second-mesh-artifact引用😀".to_string();
    let second_expected=serde_json::json!(["tiles","second-mesh-child引用😀","second-mesh-artifact引用😀","s.stdio.semio","v1","mesh"]);
    let mut tiles=vec![Tile{media:TileMedia3d::default(),..Tile::default()},Tile{media:TileMedia3d::MeshChild{child:child.clone()},..Tile::default()},Tile{media:TileMedia3d::MeshChild{child:second},..Tile::default()}];
    for maximum in [0,1] {
        let mut source=Source{accepted:Vec::new(),maximum};
        assert_eq!(tiles.admit_child_field("tiles",&mut source),Err(Refusal{kind:ValueRefusalKind::OwnershipLimit,ordinal:maximum}));
        assert_eq!(source.accepted.len(),maximum);
        if maximum==1{assert_eq!(source.accepted[0],fixture["expected"][0]);}
    }
    let mut source=Source{accepted:Vec::new(),maximum:2};
    tiles.admit_child_field("tiles",&mut source).expect("exact snapshot source");
    assert_eq!(source.accepted,vec![fixture["expected"][0].clone(),second_expected]);
    let TileMedia3d::MeshChild{child}=&mut tiles[2].media else{panic!("second declared child");};
    child.target.dialect.subset="image".to_string();
    let mut source=Source{accepted:Vec::new(),maximum:2};
    assert_eq!(tiles.admit_child_field("tiles",&mut source),Err(Refusal{kind:ValueRefusalKind::InvalidValue,ordinal:1}));
    assert_eq!(source.accepted,vec![fixture["expected"][0].clone()]);
}

fn restart(kind: Wfc3dRestartKind, base: Option<u64>, factor: Option<f64>) -> Wfc3dRestart {
    Wfc3dRestart { kind, base, factor }
}

#[test]
fn the_solver_validation_refuses_what_the_engine_could_not_run() {
    assert_eq!(Wfc3dSolver::default().validate(), Ok(()));
    let refused = [
        Wfc3dSolver { max_attempts: 0, ..Wfc3dSolver::default() },
        Wfc3dSolver { restart: restart(Wfc3dRestartKind::Fixed, None, None), ..Wfc3dSolver::default() },
        Wfc3dSolver { restart: restart(Wfc3dRestartKind::Fixed, Some(0), None), ..Wfc3dSolver::default() },
        Wfc3dSolver { restart: restart(Wfc3dRestartKind::Luby, Some(0), None), ..Wfc3dSolver::default() },
        Wfc3dSolver { restart: restart(Wfc3dRestartKind::Geometric, Some(2), None), ..Wfc3dSolver::default() },
        Wfc3dSolver { restart: restart(Wfc3dRestartKind::Geometric, Some(2), Some(1.0)), ..Wfc3dSolver::default() },
        Wfc3dSolver { restart: restart(Wfc3dRestartKind::Geometric, Some(2), Some(f64::NAN)), ..Wfc3dSolver::default() },
        Wfc3dSolver { restart: restart(Wfc3dRestartKind::Geometric, Some(2), Some(f64::INFINITY)), ..Wfc3dSolver::default() },
        Wfc3dSolver { restart: restart(Wfc3dRestartKind::Geometric, Some(0), Some(2.0)), ..Wfc3dSolver::default() },
        Wfc3dSolver { restart: restart(Wfc3dRestartKind::Never, Some(2), None), ..Wfc3dSolver::default() },
    ];
    for solver in refused {
        assert!(solver.validate().is_err(), "{solver:?}");
    }
    assert_eq!(Wfc3dSolver { restart: restart(Wfc3dRestartKind::Geometric, Some(2), Some(1.5)), max_attempts: 4, ..Wfc3dSolver::default() }.validate(), Ok(()));
}

#[test]
fn the_solver_canonical_text_round_trips_and_refuses_anything_else() {
    let solver = Wfc3dSolver { heuristic: Wfc3dHeuristic::Mrv, max_backtracks: Some(1000), restart: restart(Wfc3dRestartKind::Geometric, Some(8), Some(1.5)), max_attempts: 3 };
    assert_eq!(solver.to_canonical_text(), "mrv;1000;geometric;8;1.5;3");
    assert_eq!(Wfc3dSolver::from_parts("mrv", Some(1000), "geometric", Some(8), Some(1.5), 3), Ok(solver));
    assert!(Wfc3dSolver::from_parts("mrv", None, "never", Some(8), None, 1).is_err());
    assert!(Wfc3dSolver::from_parts("mrv", None, "never", None, None, u64::from(u32::MAX) + 1).is_err());
    assert_eq!(Wfc3dSolver::from_canonical_text(&solver.to_canonical_text()), Ok(solver));
    assert_eq!(Wfc3dSolver::from_canonical_text(&Wfc3dSolver::default().to_canonical_text()), Ok(Wfc3dSolver::default()));
    for text in ["", "mrv;;never;;;0", "mrv;;never;;;01", "bogus;;never;;;1", "mrv;;fixed;;;1", "mrv;;never;;;1;", "mrv;+5;never;;;1"] {
        assert!(Wfc3dSolver::from_canonical_text(text).is_err(), "{text:?}");
    }
}

#[test]
fn the_default_solver_is_omitted_from_the_json_and_a_tuned_one_is_kept() {
    let mut snapshot = document();
    assert!(!semio_framework_pack_json::to_json_string(&snapshot).contains("solver"));
    snapshot.solver = Wfc3dSolver { heuristic: Wfc3dHeuristic::Scanline, ..Wfc3dSolver::default() };
    let json = semio_framework_pack_json::to_json_string(&snapshot);
    assert!(json.contains("\"solver\":{\"heuristic\":\"scanline\""), "{json}");
    assert_eq!(semio_framework_pack_json::from_json_str::<Wfc3dSnapshot>(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("decodes"), snapshot);
}
