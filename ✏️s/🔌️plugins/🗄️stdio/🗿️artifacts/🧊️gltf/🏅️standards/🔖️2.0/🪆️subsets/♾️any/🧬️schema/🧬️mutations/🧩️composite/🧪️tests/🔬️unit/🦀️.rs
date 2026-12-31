//! 🔬️ Every composite applies without refusal, inverts to the exact snapshot and answers the facts that three.js and
//! @gltf-transform answer for the same case (`🟦️.ts`).

use super::matrix;
use super::unused::light_records;
use super::*;
use crate::standards::v2_0::subsets::any::io::text::mutations::apply_gltf_mutation;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::b64_decode;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::{decode_glb, parse_gltf_document};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::{assemble, GltfSeverity};
use serde_json::{json, Value};

const EXAMPLES: [&str; 5] = ["furnished-room", "figure-skin", "lights-cameras", "material-balls", "morph-weight"];

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).unwrap()
}

fn load(name: &str) -> GltfSnapshot {
    let glb: &[u8] = match name {
        "furnished-room" => include_bytes!("../../../../../📚️examples/🛋️furnished-room/🖼️assets/🧊️furnished-room.glb"),
        "figure-skin" => include_bytes!("../../../../../📚️examples/🦴️figure-skin/🖼️assets/🧊️figure-skin.glb"),
        "lights-cameras" => include_bytes!("../../../../../📚️examples/💡️lights-cameras/🖼️assets/🧊️lights-cameras.glb"),
        "material-balls" => include_bytes!("../../../../../📚️examples/⚪️material-balls/🖼️assets/🧊️material-balls.glb"),
        "morph-weight" => include_bytes!("../../../../../📚️examples/🫧️morph-weight/🖼️assets/🧊️morph-weight.glb"),
        other => return parse_gltf_document(fixture()["documents"][other].to_string().as_bytes()).unwrap(),
    };
    decode_glb(glb).unwrap()
}

fn errors(snapshot: &GltfSnapshot) -> Vec<String> {
    assemble(snapshot, None).findings.iter().filter(|finding| matches!(finding.severity, GltfSeverity::Error)).map(|finding| format!("{} {}", finding.code, finding.pointer)).collect()
}

#[track_caller]
fn run(base: &GltfSnapshot, planned: GltfCompositeResult) -> GltfSnapshot {
    let mutations = planned.unwrap_or_else(|error| panic!("refused: {} {}", error.code, error.pointer));
    let mut state = base.clone();
    let mut undo = Vec::new();
    for mutation in &mutations {
        undo.extend(<GltfMutation as protocol::ColdMutation<GltfSnapshot>>::inverse(mutation, &state).unwrap());
        state = apply_gltf_mutation(&state, mutation).unwrap_or_else(|refusal| panic!("{refusal}: {mutation:?}"));
    }
    let mut restored = state.clone();
    for mutation in undo.iter().rev() {
        restored = apply_gltf_mutation(&restored, mutation).unwrap_or_else(|refusal| panic!("undo {refusal}: {mutation:?}"));
    }
    assert_eq!(&restored, base, "the inverse does not restore the snapshot");
    if errors(base).is_empty() {
        assert_eq!(errors(&state), Vec::<String>::new());
    }
    state
}

fn named(snapshot: &GltfSnapshot, name: &str) -> usize {
    snapshot.document.nodes.iter().position(|node| node.name.as_deref() == Some(name)).unwrap_or_else(|| panic!("no node {name}"))
}

fn names(snapshot: &GltfSnapshot, row: &Value) -> Vec<usize> {
    row["nodes"].as_array().unwrap().iter().map(|name| named(snapshot, name.as_str().unwrap())).collect()
}

fn summary(snapshot: &GltfSnapshot) -> Value {
    let document = &snapshot.document;
    let count = |primitive: &GltfPrimitive| document.accessors[primitive.indices.unwrap_or_else(|| primitive.attributes.iter().find(|(name, _)| name == "POSITION").unwrap().1)].count / 3;
    let triangles: usize = document.nodes.iter().filter_map(|node| node.mesh).map(|mesh| document.meshes[mesh].primitives.iter().map(count).sum::<usize>()).sum();
    let variants: Vec<Option<String>> = document
        .meshes
        .iter()
        .flat_map(|mesh| &mesh.primitives)
        .flat_map(|primitive| items(member(member(primitive.extensions.as_ref(), VARIANTS), "mappings")))
        .map(|mapping| document.materials[index_of(member(Some(mapping), "material")).unwrap()].name.clone())
        .collect();
    json!({
        "nodes": document.nodes.len(),
        "meshes": document.meshes.len(),
        "materials": document.materials.len(),
        "images": document.images.len(),
        "accessors": document.accessors.len(),
        "cameras": document.cameras.len(),
        "skins": document.skins.len(),
        "animations": document.animations.len(),
        "channels": document.animations.iter().map(|animation| animation.channels.len()).sum::<usize>(),
        "lights": light_records(document).len(),
        "triangles": triangles,
        "variants": variants,
    })
}

#[test]
fn model_cases_answer_the_oracle_facts() {
    for row in fixture()["models"].as_array().unwrap() {
        let base = load(row["model"].as_str().unwrap());
        let planned = match row["operation"].as_str().unwrap() {
            "delete" => delete_nodes(&base, &names(&base, row), true),
            "duplicate" => duplicate_nodes(&base, &names(&base, row)),
            _ => append_snapshot(&base, &load(row["source"].as_str().unwrap())),
        };
        assert_eq!(summary(&run(&base, planned)), row["expected"], "{}", row["name"]);
    }
}

#[test]
fn hierarchy_cases_keep_nodes_in_place_as_three_js_attach_does() {
    for row in fixture()["hierarchy"].as_array().unwrap() {
        let base = load("hierarchy");
        let nodes = names(&base, row);
        let planned = match row["operation"].as_str().unwrap() {
            "group" => group_nodes(&base, &nodes, Some("Group")),
            "ungroup" => ungroup_nodes(&base, &nodes),
            _ => reparent_node(&base, nodes[0], row["parent"].as_str().map_or(GltfNodeParent::Scene(0), |name| GltfNodeParent::Node(named(&base, name)))),
        };
        let state = run(&base, planned);
        let expected = row["expected"].as_object().unwrap();
        assert_eq!(state.document.nodes.len(), expected.len(), "{}", row["name"]);
        for (name, values) in expected {
            let local = matrix::local(&state.document.nodes[named(&state, name)]);
            for (actual, value) in local.iter().zip(values.as_array().unwrap()) {
                assert!((actual - value.as_f64().unwrap()).abs() < 1e-7, "{}: {name} {local:?}", row["name"]);
            }
        }
    }
}

fn floats(snapshot: &GltfSnapshot, accessor: usize) -> Vec<f64> {
    let accessor = &snapshot.document.accessors[accessor];
    let view = &snapshot.document.buffer_views[accessor.buffer_view.unwrap()];
    let bytes = &snapshot.buffers[view.buffer][view.byte_offset..view.byte_offset + view.byte_length];
    match accessor.component_type {
        GltfComponentType::Float => bytes.as_chunks::<4>().0.iter().map(|chunk| f64::from(f32::from_le_bytes(*chunk))).collect(),
        GltfComponentType::UnsignedShort => bytes.as_chunks::<2>().0.iter().map(|chunk| f64::from(u16::from_le_bytes(*chunk))).collect(),
        _ => bytes.as_chunks::<4>().0.iter().map(|chunk| f64::from(u32::from_le_bytes(*chunk))).collect(),
    }
}

fn shape_of(row: &Value) -> GltfShape {
    let number = |key: &str| row[key].as_f64().unwrap();
    let count = |key: &str| u32::try_from(row[key].as_u64().unwrap()).unwrap();
    match row["shape"].as_str().unwrap() {
        "box" => GltfShape::Box { size: std::array::from_fn(|axis| row["size"][axis].as_f64().unwrap()) },
        "plane" => GltfShape::Plane { width: number("width"), depth: number("depth") },
        "sphere" => GltfShape::Sphere { radius: number("radius"), segments: count("segments"), rings: count("rings") },
        "cylinder" => GltfShape::Cylinder { radius: number("radius"), height: number("height"), segments: count("segments") },
        "cone" => GltfShape::Cone { radius: number("radius"), height: number("height"), segments: count("segments") },
        _ => GltfShape::Torus { radius: number("radius"), tube: number("tube"), segments: count("segments"), sides: count("sides") },
    }
}

#[test]
fn shapes_measure_like_the_three_js_geometries() {
    for row in fixture()["shapes"].as_array().unwrap() {
        let base = GltfSnapshot::default();
        let state = run(&base, add_shape(&base, shape_of(row), None, None));
        let primitive = &state.document.meshes[0].primitives[0];
        let attribute = |semantic: &str| primitive.attributes.iter().find(|(name, _)| name == semantic).unwrap().1;
        let (positions, normals, uvs) = (floats(&state, attribute("POSITION")), floats(&state, attribute("NORMAL")), floats(&state, attribute("TEXCOORD_0")));
        let indices: Vec<usize> = floats(&state, primitive.indices.unwrap()).into_iter().map(|index| index as usize).collect();
        let at = |values: &[f64], index: usize| -> [f64; 3] { std::array::from_fn(|axis| values[index * 3 + axis]) };
        let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let (mut area, mut volume, mut low, mut high) = (0.0, 0.0, [f64::MAX; 3], [f64::MIN; 3]);
        for triangle in indices.chunks_exact(3) {
            let [a, b, c] = std::array::from_fn(|corner| at(&positions, triangle[corner]));
            let normal = cross(std::array::from_fn(|i| b[i] - a[i]), std::array::from_fn(|i| c[i] - a[i]));
            area += dot(normal, normal).sqrt() / 2.0;
            volume += dot(a, cross(b, c)) / 6.0;
            for index in triangle {
                assert!(dot(normal, at(&normals, *index)) > 0.0, "{row}: a triangle faces inward");
                let position = at(&positions, *index);
                low = std::array::from_fn(|i| low[i].min(position[i]));
                high = std::array::from_fn(|i| high[i].max(position[i]));
            }
        }
        let expected = &row["expected"];
        assert_eq!(indices.len() / 3, expected["triangles"].as_u64().unwrap() as usize, "{row}");
        let close = |actual: f64, value: &Value| assert!((actual - value.as_f64().unwrap()).abs() < 1e-4, "{row}: {actual}");
        close(area, &expected["area"]);
        close(volume, &expected["volume"]);
        let accessor = &state.document.accessors[attribute("POSITION")];
        for axis in 0..3 {
            close(low[axis], &expected["min"][axis]);
            close(high[axis], &expected["max"][axis]);
            close(accessor.min.as_ref().unwrap()[axis], &expected["min"][axis]);
            close(accessor.max.as_ref().unwrap()[axis], &expected["max"][axis]);
        }
        assert!(uvs.iter().all(|value| (-1e-6..=1.000001).contains(value)), "{row}");
    }
}

#[test]
fn every_node_action_on_every_example_inverts() {
    for name in EXAMPLES {
        let base = load(name);
        for node in 0..base.document.nodes.len() {
            run(&base, delete_nodes(&base, &[node], true));
            run(&base, delete_nodes(&base, &[node], false));
            run(&base, duplicate_nodes(&base, &[node]));
            run(&base, group_nodes(&base, &[node], None));
            run(&base, ungroup_nodes(&base, &[node]));
            run(&base, reparent_node(&base, node, GltfNodeParent::Scene(0)));
        }
        let all: Vec<usize> = (0..base.document.nodes.len()).collect();
        let empty = run(&base, delete_nodes(&base, &all, true));
        assert!(empty.document.nodes.is_empty() && empty.document.meshes.is_empty() && empty.document.accessors.is_empty() && empty.document.buffer_views.is_empty(), "{name}");
        run(&base, append_snapshot(&base, &base));
        run(&base, remove_unused(&base));
        run(&GltfSnapshot::default(), append_snapshot(&GltfSnapshot::default(), &base));
    }
}

#[test]
fn duplicates_are_numbered_and_copy_skin_and_animation() {
    let base = load("furnished-room");
    let first = duplicate_nodes(&base, &[named(&base, "chair-0")]).unwrap();
    assert_eq!(created_roots(&base, &first), vec![base.document.nodes.len() + 6]);
    let state = run(&base, Ok(first));
    assert_eq!(state.document.nodes.last().unwrap().name.as_deref(), Some("chair-0 2"));
    let again = run(&state, duplicate_nodes(&state, &[named(&state, "chair-0 2")]));
    assert_eq!(again.document.nodes.last().unwrap().name.as_deref(), Some("chair-0 3"));
    let figure = load("figure-skin");
    let copied = run(&figure, duplicate_nodes(&figure, &[named(&figure, "hips"), named(&figure, "figure")]));
    assert_eq!((copied.document.skins.len(), copied.document.nodes.len()), (2, 24));
    assert_ne!(copied.document.skins[1].joints, copied.document.skins[0].joints);
    assert_eq!(copied.document.animations.iter().map(|animation| animation.channels.len()).sum::<usize>(), 18);
}

#[test]
fn materials_pictures_lights_cameras_and_cleanup_invert() {
    let base = load("material-balls");
    let png = b64_decode(fixture()["png"].as_str().unwrap()).unwrap();
    let sampler = GltfSampler { wrap_s: 33071, ..GltfSampler::default() };
    let slots = [GltfMaterialTextureSlot::BaseColor, GltfMaterialTextureSlot::Normal, GltfMaterialTextureSlot::Occlusion, GltfMaterialTextureSlot::Emissive, GltfMaterialTextureSlot::MetallicRoughness];
    for slot in slots {
        let state = run(&base, add_image(&base, &png, Some("dot"), Some((0, slot)), Some(sampler.clone())));
        assert_eq!((state.document.images.len(), state.document.textures.len(), state.document.samplers.len()), (6, 6, 2));
    }
    let replaced = run(&base, replace_image(&base, 0, &png));
    assert_eq!((replaced.document.images.len(), replaced.document.buffer_views.len()), (5, base.document.buffer_views.len()));
    let painted = run(&base, create_material(&base, GltfMaterial::default(), &[(0, 0), (1, 0)]));
    assert_eq!(painted.document.meshes[0].primitives[0].material, Some(8));
    let copied = run(&base, duplicate_material(&base, 0, &[]));
    assert_eq!(copied.document.materials[8].name, Some(format!("{} 2", base.document.materials[0].name.as_deref().unwrap())));
    run(&base, assign_material(&base, None, &[(0, 0)]));
    run(&base, assign_material(&base, Some(1), &[(0, 0)]));
    let orphaned = run(&base, add_image(&base, &png, None, None, Some(sampler)));
    let cleaned = run(&orphaned, remove_unused(&orphaned));
    assert_eq!((cleaned.document.images.len(), cleaned.document.textures.len(), cleaned.document.samplers.len()), (5, 5, 1));
    assert!(cleaned.buffers[0].len() <= orphaned.buffers[0].len() - png.len());

    let empty = GltfSnapshot::default();
    for kind in [GltfLightKind::Directional, GltfLightKind::Point, GltfLightKind::Spot] {
        let lit = run(&empty, add_light(&empty, &GltfLight::new(kind), None));
        assert_eq!(light_records(&lit.document).len(), 1);
        let dark = run(&lit, delete_nodes(&lit, &[0], true));
        assert!(light_records(&dark.document).is_empty() && dark.document.extensions_used.is_empty());
    }
    let projection = GltfCameraProjection::Perspective(GltfPerspective { aspect_ratio: None, yfov: 0.8, zfar: None, znear: 0.01, extensions: None, extras: None });
    let viewed = run(&empty, add_camera(&empty, projection, None));
    assert_eq!((viewed.document.cameras.len(), viewed.document.scenes.len(), viewed.document.scene), (1, 1, Some(0)));
    for name in ["box", "sphere", "cylinder", "plane", "cone", "torus"] {
        run(&base, add_shape(&base, GltfShape::named(name).unwrap(), Some(GltfNodeParent::Node(0)), Some(0)));
    }
}

#[test]
fn unusable_input_is_refused_without_a_panic() {
    let base = load("hierarchy");
    let refused = |result: GltfCompositeResult| result.unwrap_err().code;
    assert_eq!(refused(delete_nodes(&base, &[99], true)), "gltf.composite.missing");
    assert_eq!(refused(reparent_node(&base, 0, GltfNodeParent::Node(2))), "gltf.composite.cycle");
    assert_eq!(refused(add_shape(&base, GltfShape::Plane { width: f64::NAN, depth: 1.0 }, None, None)), "gltf.composite.invalid-size");
    assert_eq!(refused(add_image(&base, b"not a picture", None, None, None)), "gltf.composite.image-format");
    assert_eq!(refused(create_material(&base, GltfMaterial { emissive_texture: Some(GltfTextureInfo { index: 7, tex_coord: 0, extensions: None, extras: None }), ..GltfMaterial::default() }, &[])), "gltf.composite.missing");
    let mut cyclic = base.clone();
    cyclic.document.nodes[2].children = vec![0];
    assert_eq!(refused(duplicate_nodes(&cyclic, &[0])), "gltf.composite.invalid-hierarchy");
    let mut dangling = load("furnished-room");
    dangling.document.meshes[0].primitives[0].material = Some(1000);
    assert_eq!(refused(append_snapshot(&base, &dangling)), "gltf.composite.invalid-source");
    remove_unused(&dangling).unwrap();
}

#[test]
fn a_document_without_scenes_keeps_its_nodes_in_view_when_content_is_added() {
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{"children":[1]},{},{}]}"#).unwrap();
    let state = run(&base, add_shape(&base, GltfShape::named("box").unwrap(), None, None));
    assert_eq!((state.document.scene, state.document.scenes[0].nodes.clone()), (Some(0), vec![0, 2, 3]));
}

#[test]
fn a_dangling_scene_index_shows_the_first_scene_and_content_joins_it() {
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"scene":7,"scenes":[{"nodes":[0]}],"nodes":[{}]}"#).unwrap();
    assert_eq!(shown_scene(&base.document), Some(0));
    assert!(errors(&base).iter().any(|finding| finding.ends_with(" /scene")));
    let projection = GltfCameraProjection::Perspective(GltfPerspective { aspect_ratio: None, yfov: 0.8, zfar: None, znear: 0.01, extensions: None, extras: None });
    let state = run(&base, add_camera(&base, projection, None));
    assert_eq!(state.document.scenes[0].nodes, vec![0, 1]);
}

#[test]
fn append_preserves_opaque_chunk_provenance_without_changing_source_form() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("omitted-glb.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut base = GltfSnapshot::default();
        base.omitted_opaque_glb_chunks = row["base"].as_bool().unwrap();
        let mut source = GltfSnapshot::default();
        source.omitted_opaque_glb_chunks = row["source"].as_bool().unwrap();
        let result = run(&base, append_snapshot(&base, &source));
        assert_eq!(result.omitted_opaque_glb_chunks, row["expected"].as_bool().unwrap());
        assert_eq!(result.source_form, base.source_form);
    }
}
