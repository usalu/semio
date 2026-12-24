mod tests {
    use super::*;
    use crate::linked_edit::transfer_primitives;
    use crate::primitive_hash::{primitive_hashes, CadPrimitiveHashes};
    use semio_s_artifact_cad_cad_model::geometry::{parse_geometry, CadShell};

    fn parse(text: &str) -> DslValue {
        semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("json"))
    }

    fn shape() -> CadGeometry {
        parse_geometry(parse(include_str!("../../../../🧪️tests/🧫️fixtures/🔗️linked-editing/🔣️.json")).get("shape"))
    }

    fn cases() -> DslValue {
        parse(include_str!("../../../../🧪️tests/🧫️fixtures/🔁️apply-transformation/🔣️.json"))
    }

    fn object(id: &str, typology: &str, solid: &str) -> CadObject {
        CadObject { id: id.into(), label: CadObjectName::Typology { ordinal: None }, typology: typology.into(), visible: true, locked: false, origin: [0.0; 3], orientation: None, scale: None, mesh_url: None, extent: None, solid_handle: None, primitives: vec![CadPrimitiveSlot { slot: "solid".into(), primitive_id: solid.into(), kind: "solid".into() }], styling: Default::default() }
    }

    fn stacked() -> (CadGeometry, Vec<CadObject>) {
        let lower = shape();
        let face_ids: Vec<String> = lower.faces.iter().map(|face| face.id.clone()).collect();
        let mut upper = transfer_primitives(&lower, &face_ids, "up:");
        upper.vertices.iter_mut().for_each(|vertex| vertex.position[2] += 3.0);
        upper.faces.iter_mut().for_each(|face| face.surface.origin[2] += 3.0);
        upper.shells.push(CadShell { id: "up:shell-box".into(), face_ids: face_ids.iter().map(|id| format!("up:{id}")).collect() });
        upper.solids.push(CadSolid { id: "up:solid-box".into(), shell_ids: vec!["up:shell-box".into()] });
        let mut both = lower.clone();
        both.vertices.extend(upper.vertices);
        both.edges.extend(upper.edges);
        both.wires.extend(upper.wires);
        both.faces.extend(upper.faces);
        both.shells.extend(upper.shells);
        both.solids.extend(upper.solids);
        (both, vec![object("lower", "spatial.shape.primitive.box", "solid-box"), object("upper", "spatial.shape.primitive.box", "up:solid-box")])
    }

    fn counts(objects: &[CadObject]) -> BTreeMap<String, usize> {
        let mut counts = BTreeMap::new();
        for object in objects {
            *counts.entry(object.typology.clone()).or_insert(0) += 1;
        }
        counts
    }

    fn wanted(case: &DslValue) -> BTreeMap<String, usize> {
        let mut wanted = BTreeMap::new();
        for (typology, count) in case.get("expect").and_then(|expect| expect.get("counts")).and_then(DslValue::as_object).expect("counts") {
            wanted.insert(typology.to_string(), count.as_f64().expect("count") as usize);
        }
        wanted
    }

    #[test]
    fn every_bundled_asset_parses_and_only_from_geometry_derives() {
        let specs = bundled_transformations();
        assert_eq!(specs.len(), CAD_TRANSFORMATION_ASSETS.len());
        let deriving: Vec<String> = specs.iter().filter(|spec| spec.derive.is_some()).map(CadTransformationSpec::qualified_id).collect();
        assert_eq!(deriving, vec!["aec.building.energy.from_geometry".to_string()]);
        let energy = bundled_transformation("aec.building.energy.from_geometry").expect("from_geometry");
        assert_eq!((energy.source_model_definition.as_str(), energy.target_model_definition.as_str()), ("spatial.shape", "aec.building.energy"));
        let derive = energy.derive.expect("derive");
        assert_eq!(derive.rules.len(), 5);
        assert_eq!(derive.contact_pairs.len(), 2);
        assert_eq!(derive.opening.expect("opening").values, vec!["window".to_string(), "door".to_string(), "true".to_string()]);
    }

    #[test]
    fn from_geometry_derives_the_fixture_counts_and_keeps_every_primitive_hash() {
        let spec = bundled_transformation("aec.building.energy.from_geometry").expect("from_geometry");
        let fixture = cases();
        for case in fixture.get("cases").and_then(DslValue::as_array).expect("cases") {
            let name = case.get("id").and_then(DslValue::as_str).expect("id");
            let (geometry, objects) = match name {
                "single-box" => (shape(), vec![object("box", "spatial.shape.primitive.box", "solid-box")]),
                _ => stacked(),
            };
            let outcome = apply_transformation(&spec, &objects, &geometry, &CadFaceFields::new());
            assert_eq!(counts(&outcome.objects), wanted(case), "{name}: object counts");
            let before = primitive_hashes(&geometry);
            let after = primitive_hashes(&outcome.geometry);
            for kind in CadPrimitiveHashes::all_kinds() {
                for (id, hash) in before.of_kind(kind) {
                    assert_eq!(after.of_kind(kind).get(id), Some(hash), "{name}: {id} keeps its hash");
                }
            }
        }
    }

    #[test]
    fn single_box_classifies_roof_baseplate_and_walls_by_face() {
        let spec = bundled_transformation("aec.building.energy.from_geometry").expect("from_geometry");
        let outcome = apply_transformation(&spec, &[object("box", "spatial.shape.primitive.box", "solid-box")], &shape(), &CadFaceFields::new());
        let face_of = |typology: &str| -> Vec<String> { outcome.objects.iter().filter(|object| object.typology == typology).filter_map(|object| object.primitives.first().map(|slot| slot.primitive_id.clone())).collect() };
        assert_eq!(face_of("energy.energy.roof"), vec!["face-top".to_string()]);
        assert_eq!(face_of("energy.energy.baseplate"), vec!["face-bottom".to_string()]);
        let mut walls = face_of("energy.energy.externalwall");
        walls.sort();
        assert_eq!(walls, vec!["face-east".to_string(), "face-north".to_string(), "face-south".to_string(), "face-west".to_string()]);
        assert_eq!(face_of("energy.energy.hull"), vec!["solid-box".to_string()]);
        assert!(face_of("energy.energy.windows").is_empty());
    }

    #[test]
    fn stacked_boxes_fuse_into_a_hull_and_drop_the_contact_faces() {
        let spec = bundled_transformation("aec.building.energy.from_geometry").expect("from_geometry");
        let (geometry, objects) = stacked();
        let outcome = apply_transformation(&spec, &objects, &geometry, &CadFaceFields::new());
        let hull = outcome.geometry.solids.iter().find(|solid| solid.id == "from_geometry-hull").expect("hull solid");
        assert!(hull.shell_ids.is_empty());
        let roof = outcome.objects.iter().find(|object| object.typology == "energy.energy.roof").expect("roof");
        assert_eq!(roof.primitives[0].primitive_id, "up:face-top");
        let base = outcome.objects.iter().find(|object| object.typology == "energy.energy.baseplate").expect("base plate");
        assert_eq!(base.primitives[0].primitive_id, "face-bottom");
        let faces: Vec<&str> = outcome.objects.iter().filter_map(|object| object.primitives.first()).map(|slot| slot.primitive_id.as_str()).collect();
        assert!(!faces.contains(&"face-top") && !faces.contains(&"up:face-bottom"));
    }

    #[test]
    fn a_transformation_without_derive_keeps_only_its_listed_typologies() {
        let fixture = cases();
        let kept = fixture.get("keptTypologies").expect("kept");
        let spec = bundled_transformation(kept.get("transformation").and_then(DslValue::as_str).expect("id")).expect("spec");
        let listed = kept.get("typologies").and_then(DslValue::as_array).expect("typologies")[0].as_str().expect("typology").to_string();
        let objects = vec![object("column", &listed, "solid-box"), object("stranger", "spatial.shape.primitive.box", "solid-box")];
        let outcome = apply_transformation(&spec, &objects, &shape(), &CadFaceFields::new());
        assert_eq!(outcome.objects.iter().map(|object| object.id.as_str()).collect::<Vec<_>>(), vec!["column"]);
        assert_eq!(outcome.geometry, shape());
    }

    #[test]
    fn an_opening_face_becomes_a_window() {
        let spec = bundled_transformation("aec.building.energy.from_geometry").expect("from_geometry");
        let mut fields = CadFaceFields::new();
        fields.insert("face-south".into(), BTreeMap::from([("opening".to_string(), "window".to_string())]));
        let outcome = apply_transformation(&spec, &[object("box", "spatial.shape.primitive.box", "solid-box")], &shape(), &fields);
        let windows: Vec<&CadObject> = outcome.objects.iter().filter(|object| object.typology == "energy.energy.windows").collect();
        assert_eq!(windows.len(), 1);
        assert_eq!(windows[0].primitives[0].primitive_id, "face-south");
    }
}
