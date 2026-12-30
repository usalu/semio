//! 🧪️ The clipboard cases of the shared fixture: what a copy holds, what paste and cut do in one undo step, and what an
//! independent reader makes of the result.

use super::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::decode_glb;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("fixture")
}

fn base() -> GltfSnapshot {
    parse_gltf_document(fixture()["document"].to_string().as_bytes()).expect("opens")
}

fn strings(value: &serde_json::Value) -> Vec<String> {
    serde_json::from_value(value.clone()).expect("strings")
}

fn names(snapshot: &GltfSnapshot) -> Vec<String> {
    snapshot.document.nodes.iter().map(|node| node.name.clone().unwrap_or_default()).collect()
}

fn applied(base: &GltfSnapshot, mutations: &[GltfMutation]) -> GltfSnapshot {
    let mut after = base.clone();
    let mut inverses = Vec::new();
    for mutation in mutations {
        inverses.extend(<GltfMutation as protocol::ColdMutation<GltfSnapshot>>::inverse(mutation, &after).expect("inverse"));
        assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut after, mutation).messages().is_empty(), "{mutation:?}");
    }
    let mut restored = after.clone();
    for mutation in inverses.iter().rev() {
        assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut restored, mutation).messages().is_empty(), "undo {mutation:?}");
    }
    assert_eq!(&restored, base, "one undo step restores the document");
    after
}

fn read_independently(snapshot: &GltfSnapshot) -> GltfSnapshot {
    let glb = encode_glb(snapshot).expect("glb encodes");
    decode_glb(&semio_s_artifact_stdio_gltf_test_oracle::standards::v2_0::subsets::any::round_trip(&glb).expect("the independent reader accepts it")).expect("reopens")
}

#[test]
fn a_copy_holds_only_the_selected_subtrees_and_what_they_use() {
    let base = base();
    for case in fixture()["copies"].as_array().expect("copies") {
        let fragment = copy(&base, &strings(&case["selected"]), "test").expect("copies");
        let held = read_independently(&parse_gltf_document(fragment.dsl_text.as_bytes()).expect("the fragment is a glTF document"));
        assert_eq!(names(&held), strings(&case["nodes"]));
        assert_eq!(held.document.scenes[0].nodes, serde_json::from_value::<Vec<usize>>(case["roots"].clone()).expect("roots"));
        assert_eq!(held.document.nodes[0].translation, serde_json::from_value::<Option<[f64; 3]>>(case["translation"].clone()).expect("translation"));
        assert_eq!(held.document.meshes.iter().filter_map(|mesh| mesh.name.clone()).collect::<Vec<_>>(), strings(&case["meshes"]));
        assert_eq!(held.document.materials.iter().filter_map(|material| material.name.clone()).collect::<Vec<_>>(), strings(&case["materials"]));
        assert_eq!(held.buffers.iter().map(Vec::len).sum::<usize>() as u64, case["bytes"].as_u64().expect("bytes"));
    }
}

#[test]
fn a_paste_adds_the_copy_with_unique_names_and_selects_it() {
    let (base, case) = (base(), fixture()["paste"].clone());
    let fragment = copy(&base, &strings(&case["selected"]), "test").expect("copies");
    let emit = paste::<()>(&base, &fragment).expect("pastes");
    let after = read_independently(&applied(&base, &emit.artifact_mutations));
    assert_eq!(names(&after), strings(&case["nodes"]));
    assert_eq!(after.document.meshes.len() as u64, case["meshes"].as_u64().expect("meshes"));
    assert_eq!(after.document.materials.len() as u64, case["materials"].as_u64().expect("materials"));
    assert_eq!(emit.interaction_writes, vec![selection_write(strings(&case["select"]))]);
}

#[test]
fn a_cut_removes_the_nodes_in_one_step_and_leaves_nothing_selected() {
    let (base, case) = (base(), fixture()["cut"].clone());
    let selected = strings(&case["selected"]);
    cut_copy(&base, &selected, "test").expect("copies");
    let emit = cut::<()>(&base, &selected);
    assert_eq!(names(&applied(&base, &emit.artifact_mutations)), strings(&case["nodes"]));
    assert_eq!(emit.interaction_writes, vec![selection_write(Vec::new())]);
}

#[test]
fn nothing_selected_and_foreign_fragments_are_refused() {
    let base = base();
    assert!(matches!(copy(&base, &["material-0".to_string()], "test"), Err(ClipboardError::EmptySelection)));
    let mut fragment = copy(&base, &["node-0".to_string()], "test").expect("copies");
    fragment.schema = "stdio.dwg".to_string();
    assert!(matches!(paste::<()>(&base, &fragment), Err(ClipboardError::IncompatibleMediaType(_))));
}

#[test]
fn a_copy_too_large_for_the_platform_clipboard_stays_in_the_session() {
    let document = base();
    let text = String::from_utf8(serialize_gltf_document(&document)).expect("text");
    let token = carried(text.clone(), 16);
    assert!(token.starts_with(SESSION));
    assert_eq!(document_of(&token).expect("held"), text);
    let Err(ClipboardError::Refused(fault)) = document_of(&format!("{SESSION}0")) else { panic!("an unknown digest is refused") };
    assert_eq!(fault.code.as_str(), "gltf.command.the-clipboard-content-is-from-another-session");
}
