use super::{authorities::{Authorities, WORK}, grant, buffer};
use crate::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use semio_framework_pack_json::retained_alias;
use semio_framework_value::{NativeDecodeControl, RetainedWorkPoll, retained_clone::RetainedCloneSource};

#[test]
fn nested_alias_retires_before_the_original_snapshot() {
    let mut snapshot = GltfSnapshot::default();
    snapshot.document.buffers.push(buffer(3));
    snapshot.buffers.push(vec![1, 2, 3]);
    let original = snapshot.buffers[0].as_ptr();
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
    let mut source = output.expect("original snapshot");
    let bytes = source.borrow().project(0, |snapshot| snapshot.buffers[0].as_slice());
    let (alias, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| retained_alias(bytes, effect)).unwrap().unwrap();
    assert_eq!(alias.borrow().unwrap().get().as_ptr(), original);
    let mut nested = RetainedCloneSource::admission_owned(alias, ());
    let mut nested_output = None;
    for _ in 0..64 {
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| match nested.phase() {
            "ready" => nested.take_output(&mut nested_output, effect),
            "projectionStart" => nested.project_owned(effect),
            _ => nested.advance(effect),
        });
        turn.result.unwrap();
        if nested.terminal_is_empty() { break; }
    }
    let mut wrapper = nested_output.expect("retained alias wrapper");
    assert_eq!(wrapper.borrow().get().borrow().unwrap().get().as_ptr(), original);
    let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| wrapper.close_step(0, effect));
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("denied close pending") };
    assert_eq!(denied.result.unwrap().progress(), Default::default());
    assert!(!wrapper.terminal_is_empty());
    for _ in 0..100_000 {
        if wrapper.terminal_is_empty() { break; }
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| wrapper.close_step(effect.grant().maximum_copy_bytes, effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("wrapper close pending") };
        turn.result.unwrap();
    }
    assert!(wrapper.terminal_is_empty());
    for _ in 0..100_000 {
        if source.terminal_is_empty() { break; }
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| source.close_step(effect.grant().maximum_copy_bytes, effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("snapshot close pending") };
        turn.result.unwrap();
    }
    assert!(source.terminal_is_empty());
}

#[derive(semio_framework_value::RetireOwned)]
struct SourceDocument { uri: super::super::RetainedBufferUriNode }
impl semio_framework_pack_json::ArtifactCanonicalJsonTree for SourceDocument {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> {
        Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Object(1))
    }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>, semio_framework_value::ValueError> {
        if ordinal == 0 { Ok("uri".into()) } else { Err(semio_framework_value::ValueError::invariant("key absent")) }
    }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree, semio_framework_value::ValueError> {
        if ordinal == 0 { Ok(&self.uri) } else { Err(semio_framework_value::ValueError::invariant("child absent")) }
    }
}

#[test]
fn canonical_child_uses_the_retained_app_snapshot_and_retires_in_order() {
    use semio_framework_pack_json::{ArtifactCanonicalJsonTree, ArtifactCanonicalJsonTreeCursor};
    use super::super::RetainedBufferUriNode;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("uri-lens.json")).unwrap();
    let case = &fixture["cases"][1];
    let bytes: Vec<u8> = serde_json::from_value(case["bytes"].clone()).unwrap();
    let expected = serde_json::to_string(&serde_json::json!({"uri": case["uri"].as_str().unwrap()})).unwrap();
    let mut snapshot = GltfSnapshot::default();
    snapshot.document.buffers.push(buffer(bytes.len()));
    snapshot.buffers.push(bytes);
    let pointer = snapshot.buffers[0].as_ptr();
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
    let mut source = output.expect("app snapshot");
    let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| RetainedBufferUriNode::admit(source.borrow(), 0, effect)).unwrap();
    assert!(denied.is_none());
    let (node, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| RetainedBufferUriNode::admit(source.borrow(), 0, effect)).unwrap().unwrap();
    assert_eq!(node.bytes.borrow().unwrap().get().as_ptr(), pointer);
    let mut admission = RetainedCloneSource::<SourceDocument>::admission_owned(SourceDocument { uri: node }, ());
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
    let mut wrapper = output.expect("stable synthetic owner");
    let reference = wrapper.borrow().project(0, |value| value as &dyn ArtifactCanonicalJsonTree);
    let (alias, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| retained_alias(reference, effect)).unwrap().unwrap();
    let (mut cursor, _) = ArtifactCanonicalJsonTreeCursor::admit(alias, grant(1 << 20)).unwrap_or_else(|(error, _)| panic!("cursor admission: {error}"));
    let mut page = [0; 1];
    let blocked = payer.effect(&mut control, grant(0), WORK, |_, effect| cursor.advance(&mut page, effect)).unwrap();
    assert_eq!(blocked.written_bytes, 0);
    let mut actual = Vec::new();
    for _ in 0..100_000 {
        if cursor.terminal_is_empty() { break; }
        let step = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| cursor.advance(&mut page, effect)).unwrap();
        actual.extend_from_slice(&page[..step.written_bytes]);
    }
    assert!(cursor.is_complete());
    assert_eq!(actual, expected.as_bytes());
    let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| wrapper.close_step(0, effect));
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("denied wrapper close pending") };
    assert_eq!(denied.result.unwrap().progress(), Default::default());
    assert!(!wrapper.terminal_is_empty());
    for _ in 0..100_000 {
        if wrapper.terminal_is_empty() { break; }
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| wrapper.close_step(effect.grant().maximum_copy_bytes, effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("wrapper close pending") };
        turn.result.unwrap();
    }
    assert!(wrapper.terminal_is_empty());
    for _ in 0..100_000 {
        if source.terminal_is_empty() { break; }
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| source.close_step(effect.grant().maximum_copy_bytes, effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("snapshot close pending") };
        turn.result.unwrap();
    }
    assert!(source.terminal_is_empty());
}

#[test]
fn retained_buffer_objects_match_independent_json_for_all_uri_policies() {
    use semio_framework_pack_json::{ArtifactCanonicalJsonTree, ArtifactCanonicalJsonTreeCursor};
    use super::super::RetainedBufferObject;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("buffer-object.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut metadata: crate::standards::v2_0::subsets::any::schema::snapshot::GltfBuffer = serde_json::from_value(case["metadata"].clone()).unwrap();
        if case["metadata"].get("extras").is_some_and(serde_json::Value::is_null) { metadata.extras = Some(crate::standards::v2_0::subsets::any::schema::snapshot::GltfJson::Null); }
        let mut snapshot = GltfSnapshot::default();
        snapshot.document.buffers.push(metadata);
        if let Some(bytes) = case.get("bytes") { snapshot.buffers.push(serde_json::from_value(bytes.clone()).unwrap()); }
        let pointer = snapshot.buffers.first().map(|bytes| bytes.as_ptr());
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
        let mut source = output.expect("original snapshot");
        let bin = case.get("bin").and_then(serde_json::Value::as_bool).unwrap_or(false);
        let placeholder = case["suppress"].as_bool().unwrap() && !bin;
        let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| RetainedBufferObject::admit(source.borrow(), 0, bin, placeholder, effect)).unwrap();
        assert!(denied.is_none());
        let (object, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| RetainedBufferObject::admit(source.borrow(), 0, bin, placeholder, effect)).unwrap().unwrap();
        assert_eq!(object.uri.source.borrow().unwrap().get().buffers.first().map(|bytes| bytes.as_ptr()), pointer);
        let keys: Vec<_> = object.fields().unwrap().into_iter().flatten().map(|(key, _)| key).collect();
        let expected_keys: Vec<_> = case["keys"].as_array().unwrap().iter().map(|key| key.as_str().unwrap()).collect();
        assert_eq!(keys, expected_keys);
        let mut admission = RetainedCloneSource::<RetainedBufferObject>::admission_owned(object, ());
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
        let mut wrapper = output.expect("buffer object");
        let reference = wrapper.borrow().project(0, |value| value as &dyn ArtifactCanonicalJsonTree);
        let (alias, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| retained_alias(reference, effect)).unwrap().unwrap();
        let (mut cursor, _) = ArtifactCanonicalJsonTreeCursor::admit(alias, grant(1 << 20)).unwrap_or_else(|(error, _)| panic!("cursor admission: {error}"));
        let mut output = Vec::new();
        let mut page = [0; 1];
        for _ in 0..100_000 {
            if cursor.terminal_is_empty() { break; }
            let step = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| cursor.advance(&mut page, effect)).unwrap();
            output.extend_from_slice(&page[..step.written_bytes]);
        }
        assert!(cursor.is_complete());
        let parsed: serde_json::Value = serde_json::from_slice(&output).unwrap();
        assert_eq!(parsed, case["expected"]);
        for _ in 0..100_000 {
            if wrapper.terminal_is_empty() { break; }
            let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| wrapper.close_step(effect.grant().maximum_copy_bytes, effect));
            let RetainedWorkPoll::Complete(turn) = turn else { panic!("wrapper close pending") };
            turn.result.unwrap();
        }
        assert!(wrapper.terminal_is_empty());
        for _ in 0..100_000 {
            if source.terminal_is_empty() { break; }
            let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| source.close_step(effect.grant().maximum_copy_bytes, effect));
            let RetainedWorkPoll::Complete(turn) = turn else { panic!("snapshot close pending") };
            turn.result.unwrap();
        }
        assert!(source.terminal_is_empty());
    }
}

#[test]
fn retained_buffer_list_replays_paid_selection_and_canonical_output() {
    use semio_framework_pack_json::{ArtifactCanonicalJsonTree, ArtifactCanonicalJsonTreeCursor};
    use super::super::RetainedBufferList;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("buffer-list.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut snapshot = GltfSnapshot::default();
        snapshot.document.buffers = serde_json::from_value(case["buffers"].clone()).unwrap();
        snapshot.buffers = serde_json::from_value(case["bytes"].clone()).unwrap();
        let pointers: Vec<_> = snapshot.buffers.iter().map(|bytes| bytes.as_ptr()).collect();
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
        let mut source = output.expect("original snapshot");
        let primary = case.get("primary").map(|index| index.as_u64().unwrap() as usize);
        let glb = case["glb"].as_bool().unwrap();
        let (mut list, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| RetainedBufferList::admit(source.borrow(), glb, primary, effect)).unwrap().unwrap();
        if !list.is_complete() {
            let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| list.advance(source.borrow(), list.next_source_index().unwrap(), false, effect)).unwrap();
            assert_eq!(denied, Default::default());
        }
        for _ in 0..100_000 {
            let Some(index) = list.next_source_index() else { break; };
            let placeholder = case["placeholders"][index].as_bool().unwrap();
            let progress = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| list.advance(source.borrow(), index, placeholder, effect)).unwrap();
            assert!(progress.fits(grant(1 << 20)));
        }
        assert!(list.is_complete());
        for i in 0..pointers.len() {
            assert_eq!(source.borrow().get().buffers[i].as_ptr(), pointers[i]);
        }
        let mut admission = RetainedCloneSource::<RetainedBufferList>::admission_owned(list, ());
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
        let mut wrapper = output.expect("buffer list");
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
        let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| wrapper.close_step(0, effect));
        let RetainedWorkPoll::Complete(denied) = denied else { panic!("denied close pending") };
        assert_eq!(denied.result.unwrap().progress(), Default::default());
        for _ in 0..100_000 {
            if wrapper.terminal_is_empty() { break; }
            let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| wrapper.close_step(effect.grant().maximum_copy_bytes, effect));
            let RetainedWorkPoll::Complete(turn) = turn else { panic!("wrapper close pending") };
            turn.result.unwrap();
        }
        assert!(wrapper.terminal_is_empty());
        for _ in 0..100_000 {
            if source.terminal_is_empty() { break; }
            let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| source.close_step(effect.grant().maximum_copy_bytes, effect));
            let RetainedWorkPoll::Complete(turn) = turn else { panic!("snapshot close pending") };
            turn.result.unwrap();
        }
        assert!(source.terminal_is_empty());
    }
}
