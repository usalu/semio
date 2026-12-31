use super::{project, BufferUri};
use super::super::{GltfSourceForm, encode_data_uri};
use crate::standards::v2_0::subsets::any::io::import::parse_gltf_document;

#[test]
fn buffer_overlay_matches_self_contained_neutral_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧵️json-source/🧪️tests/🌐️self-contained.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let input = &case["snapshot"];
        let mut snapshot = parse_gltf_document(&serde_json::to_vec(&input["document"]).unwrap()).unwrap();
        snapshot.buffers = serde_json::from_value(input["buffers"].clone()).unwrap();
        for (format, key) in [(GltfSourceForm::Json, "expectedGltfJson"), (GltfSourceForm::Glb, "expectedGlbJson")] {
            for (index, expected) in case[key]["buffers"].as_array().unwrap().iter().enumerate() {
                let view = project(&snapshot, format, None, index, false).unwrap();
                assert_eq!(view.source_index, index);
                assert_eq!(view.byte_length, expected["byteLength"].as_u64().unwrap() as usize);
                let uri = match view.uri {
                    BufferUri::Absent => None,
                    BufferUri::Original(value) => Some(value.to_owned()),
                    BufferUri::Embedded(bytes) => Some(encode_data_uri("application/octet-stream", bytes)),
                };
                assert_eq!(uri.as_deref(), expected.get("uri").and_then(serde_json::Value::as_str));
                assert_eq!(view.bin, if format == GltfSourceForm::Glb && index == 0 { Some(snapshot.buffers[0].as_slice()) } else { None });
            }
        }
    }
}

#[test]
fn primary_permutation_keeps_the_placeholder_and_uses_original_real_bytes() {
    let mut snapshot = parse_gltf_document(include_str!("🔬️unit/meshopt-placeholder.json").as_bytes()).unwrap();
    snapshot.document.buffers.swap(0, 1);
    snapshot.buffers.swap(0, 1);
    let primary = project(&snapshot, GltfSourceForm::Glb, Some(1), 0, false).unwrap();
    assert_eq!(primary.source_index, 1);
    assert_eq!(primary.bin, Some(snapshot.buffers[1].as_slice()));
    assert_eq!(primary.uri, BufferUri::Absent);
    let fallback = project(&snapshot, GltfSourceForm::Glb, Some(1), 1, true).unwrap();
    assert_eq!(fallback.source_index, 0);
    assert_eq!(fallback.byte_length, snapshot.document.buffers[0].byte_length);
    assert_eq!(fallback.uri, BufferUri::Absent);
    assert_eq!(fallback.bin, None);
}

#[path = "../../../../../../../../../../../../🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🧪️tests/🧰️support/🔐️authorities/🦀️.rs"]
mod authorities;

#[test]
fn paid_overlay_rejects_foreign_source_and_denied_grants() {
    use super::BufferOverlay;
    use super::super::GltfSnapshot;
    use authorities::{Authorities, WORK};
    use semio_framework_value::{NativeDecodeControl, RetainedCloneGrant, RetainedWorkPoll, retained_clone::RetainedCloneSource};
    let grant = |copy| RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: copy, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 256 };
    let mut snapshot = GltfSnapshot::default();
    snapshot.document.buffers.push(crate::standards::v2_0::subsets::any::schema::snapshot::GltfBuffer { byte_length: 3, uri: None, name: None, extensions: None, extras: None });
    snapshot.buffers.push(vec![1, 2, 3]);
    let mut payer = Authorities::new();
    let mut observe = |_| true;
    let mut control = NativeDecodeControl::new(1 << 24, &mut observe);
    let mut foreign_admission = RetainedCloneSource::<GltfSnapshot>::admission_owned(snapshot.clone(), ());
    let mut admission = RetainedCloneSource::<GltfSnapshot>::admission_owned(snapshot, ());
    let mut output = None;
    for _ in 0..64 {
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| match admission.phase() {
            "ready" => admission.take_output(&mut output, effect),
            "projectionStart" => admission.project_owned(effect),
            _ => admission.advance(effect),
        });
        turn.result.unwrap();
        if admission.terminal_is_empty() { break; }
    }
    let mut source = output.expect("snapshot source");
    let mut foreign_output = None;
    for _ in 0..64 {
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| match foreign_admission.phase() {
            "ready" => foreign_admission.take_output(&mut foreign_output, effect),
            "projectionStart" => foreign_admission.project_owned(effect),
            _ => foreign_admission.advance(effect),
        });
        turn.result.unwrap();
        if foreign_admission.terminal_is_empty() { break; }
    }
    let mut foreign = foreign_output.expect("foreign snapshot source");
    let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| BufferOverlay::admit(source.borrow(), GltfSourceForm::Glb, None, effect)).unwrap();
    assert!(denied.is_none());
    let (overlay, progress) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| BufferOverlay::admit(source.borrow(), GltfSourceForm::Glb, None, effect)).unwrap().unwrap();
    assert!(progress.fits(grant(1 << 20)));
    assert!(payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| overlay.view(foreign.borrow(), 0, false, effect)).is_err());
    let (mut selection, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| super::super::buffer_selection::BufferSelection::admit(source.borrow(), effect)).unwrap().unwrap();
    assert!(payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| selection.advance(foreign.borrow(), effect)).is_err());
    let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| overlay.view(source.borrow(), 0, false, effect)).unwrap();
    assert!(denied.is_none());
    let (view, progress) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| overlay.view(source.borrow(), 0, false, effect)).unwrap().unwrap();
    assert_eq!(view.bin, Some([1, 2, 3].as_slice()));
    assert!(progress.fits(grant(1 << 20)));
    use crate::standards::v2_0::subsets::any::schema::snapshot_root::retained_uri::RetainedBufferList;
    let (mut list, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| RetainedBufferList::admit(source.borrow(), true, None, effect)).unwrap().unwrap();
    assert_eq!(list.next_source_index(), Some(overlay.remap(0)));
    assert!(payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| list.advance(foreign.borrow(), 0, false, effect)).is_err());
    assert!(payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| list.advance(source.borrow(), 1, false, effect)).is_err());
    for _ in 0..1024 {
        if list.is_complete() { break; }
        let index = list.next_source_index().unwrap();
        let (view, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| overlay.view(source.borrow(), 0, false, effect)).unwrap().unwrap();
        assert_eq!(index, view.source_index);
        payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| list.advance(source.borrow(), index, false, effect)).unwrap();
    }
    assert!(list.is_complete());
    let mut list_admission = RetainedCloneSource::<RetainedBufferList>::admission_owned(list, ());
    let mut list_output = None;
    for _ in 0..64 {
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| match list_admission.phase() {
            "ready" => list_admission.take_output(&mut list_output, effect),
            "projectionStart" => list_admission.project_owned(effect),
            _ => list_admission.advance(effect),
        });
        turn.result.unwrap();
        if list_admission.terminal_is_empty() { break; }
    }
    let mut list_source = list_output.expect("retained buffer list");
    for _ in 0..100_000 {
        if list_source.terminal_is_empty() { break; }
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| list_source.close_step(effect.grant().maximum_copy_bytes, effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("list close remained pending") };
        turn.result.unwrap();
    }
    assert!(list_source.terminal_is_empty());
    for _ in 0..100_000 {
        if source.terminal_is_empty() { break; }
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| source.close_step(effect.grant().maximum_copy_bytes, effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("source close remained pending") };
        turn.result.unwrap();
    }
    assert!(source.terminal_is_empty());
    for _ in 0..100_000 {
        if foreign.terminal_is_empty() { break; }
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| foreign.close_step(effect.grant().maximum_copy_bytes, effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("foreign source close remained pending") };
        turn.result.unwrap();
    }
    assert!(foreign.terminal_is_empty());
}

#[test]
fn paid_selection_matches_existing_meshopt_export_policy() {
    use super::super::{buffer_selection::BufferSelection, export_self_contained};
    use super::super::GltfSnapshot;
    use authorities::{Authorities, WORK};
    use semio_framework_value::{NativeDecodeControl, RetainedCloneGrant, RetainedWorkPoll, retained_clone::RetainedCloneSource};
    let grant = |copy| RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: copy, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 256 };
    for case in ["unchanged", "promoted", "unknown", "missing"] {
        let mut snapshot = parse_gltf_document(include_str!("🔬️unit/meshopt-placeholder.json").as_bytes()).unwrap();
        if case != "unchanged" { snapshot.document.buffers.swap(0, 1); snapshot.buffers.swap(0, 1); }
        if case == "unknown" { snapshot.document.extensions_used.push("VENDOR_unknown".into()); }
        if case == "missing" { snapshot.buffers[1].clear(); }
        let expected = export_self_contained(&snapshot, GltfSourceForm::Glb).is_ok();
        let mut payer = Authorities::new();
        let mut observe = |_| true;
        let mut control = NativeDecodeControl::new(1 << 24, &mut observe);
        let mut admission = RetainedCloneSource::<GltfSnapshot>::admission_owned(snapshot, ());
        let mut output = None;
        for _ in 0..64 {
            let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| match admission.phase() {
                "ready" => admission.take_output(&mut output, effect),
                "projectionStart" => admission.project_owned(effect),
                _ => admission.advance(effect),
            });
            turn.result.unwrap();
            if admission.terminal_is_empty() { break; }
        }
        let mut source = output.expect("snapshot source");
        for index in 0..=source.borrow().get().document.buffers.len() {
            use super::super::buffer_selection::PlaceholderSelection;
            let expected_placeholder = crate::standards::v2_0::subsets::any::io::export::is_absent_required_meshopt_fallback(source.borrow().get(), index);
            assert!(payer.effect(&mut control, grant(0), WORK, |_, effect| PlaceholderSelection::admit(source.borrow(), index, effect)).unwrap().is_none());
            let (mut scan, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| PlaceholderSelection::admit(source.borrow(), index, effect)).unwrap().unwrap();
            assert_eq!(scan.placeholder(), None);
            assert_eq!(payer.effect(&mut control, grant(0), WORK, |_, effect| scan.advance(source.borrow(), effect)).unwrap(), Default::default());
            for _ in 0..100 {
                if scan.ready() { break; }
                let progress = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| scan.advance(source.borrow(), effect)).unwrap();
                assert!(progress.fits(grant(1 << 20)));
            }
            assert_eq!(scan.placeholder(), Some(expected_placeholder), "{case} buffer {index}");
        }
        assert!(payer.effect(&mut control, grant(0), WORK, |_, effect| BufferSelection::admit(source.borrow(), effect)).unwrap().is_none());
        let (mut selection, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| BufferSelection::admit(source.borrow(), effect)).unwrap().unwrap();
        assert_eq!(payer.effect(&mut control, grant(0), WORK, |_, effect| selection.advance(source.borrow(), effect)).unwrap(), Default::default());
        let mut refused = false;
        for _ in 0..100 {
            if selection.ready() { break; }
            match payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| selection.advance(source.borrow(), effect)) {
                Ok(progress) => assert!(progress.fits(grant(1 << 20))),
                Err(_) => { refused = true; break; },
            }
        }
        assert_eq!(!refused && selection.ready(), expected, "{case}");
        if expected { assert_eq!(selection.primary(), if case == "promoted" { Some(1) } else { None }); }
        for _ in 0..100_000 {
            if source.terminal_is_empty() { break; }
            let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| source.close_step(effect.grant().maximum_copy_bytes, effect));
            let RetainedWorkPoll::Complete(turn) = turn else { panic!("source close remained pending") };
            turn.result.unwrap();
        }
        assert!(source.terminal_is_empty());
    }
}
