//! 🧪️ Retained document substitution, source identity and retirement laws.
use super::{RetainedDocumentRoot, RetainedViewList};
use super::super::retained_buffer_view::BufferViewNode;
use crate::standards::v2_0::subsets::any::io::import::parse_gltf_document;
use crate::standards::v2_0::subsets::any::schema::snapshot_root::{GltfSnapshot, retained_uri::RetainedBufferList};
use semio_framework_pack_json::{retained_alias, ArtifactCanonicalJsonNode, ArtifactCanonicalJsonText, ArtifactCanonicalJsonTree, ArtifactCanonicalJsonTreeCursor};
use semio_framework_value::{NativeDecodeControl, RetainedCloneGrant, RetainedWorkPoll, retirement::RetireOwned, retained_clone::RetainedCloneSource};

#[path = "../../../../../../../../../../../../🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🧪️tests/🧰️support/🔐️authorities/🦀️.rs"]
mod authorities;
use authorities::{Authorities, WORK};

fn grant(copy: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: copy, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 256 }
}
fn owned<T: RetireOwned + Sync>(value: T, payer: &mut Authorities, control: &mut NativeDecodeControl<'_>) -> RetainedCloneSource<T> {
    let mut admission = RetainedCloneSource::<T>::admission_owned(value, ());
    let mut output = None;
    for _ in 0..64 {
        let turn = payer.effect(control, grant(1 << 20), WORK, |_, effect| match admission.phase() {
            "ready" => admission.take_output(&mut output, effect),
            "projectionStart" => admission.project_owned(effect),
            _ => admission.advance(effect),
        });
        turn.result.unwrap();
        if admission.terminal_is_empty() { break; }
    }
    assert!(admission.terminal_is_empty());
    output.expect("retained source")
}
fn retire<T: RetireOwned + Sync>(source: &mut RetainedCloneSource<T>, payer: &mut Authorities, control: &mut NativeDecodeControl<'_>) {
    let denied = payer.effect(control, grant(0), WORK, |_, effect| source.close_step(0, effect));
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("denied retirement pending") };
    assert_eq!(denied.result.unwrap().progress(), Default::default());
    for _ in 0..100_000 {
        if source.terminal_is_empty() { break; }
        let turn = payer.effect(control, grant(1 << 20), WORK, |_, effect| source.close_step(effect.grant().maximum_copy_bytes, effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("retirement pending") };
        turn.result.unwrap();
    }
    assert!(source.terminal_is_empty());
}

#[test]
fn document_root_matches_independent_fixture_and_retires_originals_in_order() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("document-root.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut snapshot = parse_gltf_document(&serde_json::to_vec(&case["document"]).unwrap()).unwrap();
        snapshot.buffers = serde_json::from_value(case["bytes"].clone()).unwrap();
        let pointers: Vec<_> = snapshot.buffers.iter().map(|bytes| bytes.as_ptr()).collect();
        let mut payer = Authorities::new();
        let mut observe = |_| true;
        let mut control = NativeDecodeControl::new(1 << 24, &mut observe);
        let mut foreign = owned(snapshot.clone(), &mut payer, &mut control);
        let mut source = owned(snapshot, &mut payer, &mut control);
        let glb = case["glb"].as_bool().unwrap();
        let primary = case.get("primary").map(|value| value.as_u64().unwrap() as usize);
        let (mut list, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| RetainedBufferList::admit(source.borrow(), glb, primary, effect)).unwrap().unwrap();
        for _ in 0..100_000 {
            let Some(index) = list.next_source_index() else { break; };
            let placeholder = primary.is_some() && index == 0;
            let progress = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| list.advance(source.borrow(), index, placeholder, effect)).unwrap();
            assert!(progress.fits(grant(1 << 20)));
        }
        assert!(list.is_complete());
        let mut buffers = Some(list);
        let mut views = if let Some(primary) = primary {
            let (mut list, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| RetainedViewList::admit(source.borrow(), primary, effect)).unwrap().unwrap();
            while let Some(index) = list.next_ordinal() {
                let reference = source.borrow().project(index, |snapshot| &snapshot.document.buffer_views[index]);
                let mut extensions = None;
                let (node, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| BufferViewNode::admit(reference, primary, &mut extensions, effect)).unwrap().unwrap();
                let mut donor = Some(node);
                let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| list.append(source.borrow(), index, &mut donor, effect)).unwrap();
                assert_eq!(denied, Default::default());
                assert!(donor.is_some());
                for _ in 0..1000 {
                    if donor.is_none() { break; }
                    let progress = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| list.append(source.borrow(), index, &mut donor, effect)).unwrap();
                    assert!(progress.fits(grant(1 << 20)));
                }
                assert!(donor.is_none());
            }
            assert!(list.is_complete());
            Some(list)
        } else { None };
        assert!(payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| RetainedDocumentRoot::admit(foreign.borrow(), glb, primary, &mut buffers, &mut views, effect)).is_err());
        assert!(buffers.is_some());
        if primary.is_some() { assert!(views.is_some()); }
        let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| RetainedDocumentRoot::admit(source.borrow(), glb, primary, &mut buffers, &mut views, effect)).unwrap();
        assert!(denied.is_none());
        assert!(buffers.is_some());
        let (root, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| RetainedDocumentRoot::admit(source.borrow(), glb, primary, &mut buffers, &mut views, effect)).unwrap().unwrap();
        assert!(buffers.is_none() && views.is_none());
        let original = &source.borrow().get().document;
        let ArtifactCanonicalJsonNode::Object(count) = original.canonical_tree_node().unwrap() else { panic!("document object") };
        for ordinal in 0..count {
            let ArtifactCanonicalJsonText::Contiguous(expected) = original.canonical_tree_key(ordinal).unwrap() else { panic!("original key") };
            let ArtifactCanonicalJsonText::Contiguous(actual) = root.canonical_tree_key(ordinal).unwrap() else { panic!("root key") };
            assert_eq!(actual, expected);
        }
        for (index, pointer) in pointers.iter().enumerate() { assert_eq!(source.borrow().get().buffers[index].as_ptr(), *pointer); }
        let mut wrapper = owned(root, &mut payer, &mut control);
        let reference = wrapper.borrow().project(0, |value| value as &dyn ArtifactCanonicalJsonTree);
        let (alias, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| retained_alias(reference, effect)).unwrap().unwrap();
        let (mut cursor, _) = ArtifactCanonicalJsonTreeCursor::admit(alias, grant(1 << 20)).unwrap_or_else(|(error, _)| panic!("cursor admission: {error}"));
        let mut bytes = Vec::new();
        let mut page = [0; 1];
        for _ in 0..100_000 {
            if cursor.terminal_is_empty() { break; }
            let step = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| cursor.advance(&mut page, effect)).unwrap();
            bytes.extend_from_slice(&page[..step.written_bytes]);
        }
        assert!(cursor.is_complete());
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(), case["expected"]);
        retire(&mut wrapper, &mut payer, &mut control);
        retire(&mut foreign, &mut payer, &mut control);
        retire(&mut source, &mut payer, &mut control);
    }
}
