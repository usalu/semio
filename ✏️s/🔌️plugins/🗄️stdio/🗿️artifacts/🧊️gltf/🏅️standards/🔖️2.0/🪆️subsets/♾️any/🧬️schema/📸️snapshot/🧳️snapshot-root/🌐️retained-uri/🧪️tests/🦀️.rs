use super::{BufferUriLens, input_uri};
use crate::standards::v2_0::subsets::any::schema::snapshot::GltfBuffer;
use crate::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use semio_framework_value::{NativeDecodeControl, RetainedCloneGrant, RetainedWorkPoll, retained_clone::RetainedCloneSource};

#[path = "../../../../../../../../../../../../../../🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🧪️tests/🧰️support/🔐️authorities/🦀️.rs"]
mod authorities;
use authorities::{Authorities, WORK};

fn grant(copy: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: copy, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 256 }
}

fn buffer(length: usize) -> GltfBuffer {
    GltfBuffer { byte_length: length, uri: None, name: None, extensions: None, extras: None }
}

#[test]
fn paid_buffer_lens_borrows_validated_original_and_closes_before_source() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("uri-lens.json")).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    let mut snapshot = GltfSnapshot::default();
    snapshot.document.buffers = cases.iter().map(|case| buffer(case["declared"].as_u64().unwrap() as usize)).collect();
    snapshot.document.buffers.push(buffer(1));
    snapshot.buffers = cases.iter().map(|case| serde_json::from_value(case["bytes"].clone()).unwrap()).collect();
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
        assert!(turn.result.unwrap().progress().fits(grant(1 << 20)));
        if admission.terminal_is_empty() { break; }
    }
    assert!(admission.terminal_is_empty());
    let mut source = output.expect("paid snapshot source");
    for invalid in [3, 4] {
        let answer = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| {
            BufferUriLens::admit(source.borrow(), invalid, effect)
        });
        assert!(answer.is_err());
    }
    let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| {
        BufferUriLens::admit(source.borrow(), 0, effect)
    }).unwrap();
    assert!(denied.is_none());
    for (index, case) in cases.iter().enumerate() {
      for stop in [0, 5, 20, usize::MAX] {
        let (mut lens, born) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| {
            BufferUriLens::admit(source.borrow(), index, effect)
        }).unwrap().expect("paid buffer lens");
        assert!(born.fits(grant(1 << 20)));
        assert_eq!(lens.source_ptr().unwrap(), pointers[index]);
        assert_eq!(lens.source_len(), case["bytes"].as_array().unwrap().len());
        let mut denied_page = [99; 2];
        let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| lens.advance(&mut denied_page, effect)).unwrap();
        assert_eq!(denied.written, 0);
        assert_eq!(denied.progress, Default::default());
        assert_eq!(denied_page, [99; 2]);
        assert_eq!(lens.position(), 0);
        assert_eq!(lens.source_ptr().unwrap(), pointers[index]);
        let mut result = Vec::new();
        for turn in 0..1024 {
            if lens.is_complete() || turn == stop { break; }
            let mut page = [0; 2];
            let before = lens.position();
            let (step, work) = payer.effect(&mut control, grant(64), WORK, |_, effect| {
                let before = effect.performed_work();
                let step = lens.advance(&mut page, effect).unwrap();
                (step, effect.performed_work() - before)
            });
            assert_eq!(work, if before < "data:application/octet-stream;base64,".len() { 2 } else { 3 });
            assert!(step.progress.fits(grant(64)));
            assert_eq!(lens.position() - before, step.written);
            result.extend_from_slice(&page[..step.written]);
        }
        let expected = case["uri"].as_str().unwrap().as_bytes();
        assert_eq!(result, expected[..result.len()]);
        if lens.is_complete() { assert_eq!(result, expected); }
        else { assert_ne!(stop, usize::MAX); }
        assert!(payer.effect(&mut control, grant(64), WORK, |_, effect| lens.finish_close(effect)).is_err());
        for _ in 0..1024 {
            if lens.alias_is_empty() { break; }
            let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| lens.close_alias(effect));
            let RetainedWorkPoll::Complete(turn) = turn else { panic!("alias close remained pending") };
            assert!(turn.result.unwrap().progress().fits(grant(1 << 20)));
        }
        assert!(lens.alias_is_empty());
        let closed = payer.effect(&mut control, grant(64), WORK, |_, effect| lens.finish_close(effect)).unwrap();
        assert!(closed.fits(grant(64)));
        assert!(lens.terminal_is_empty());
        drop(lens);
      }
    }
    assert_eq!(input_uri::EmbeddedBufferUri::new(&[]).unwrap().position(), 0);
    for _ in 0..100_000 {
        if source.terminal_is_empty() { break; }
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| source.close_step(effect.grant().maximum_copy_bytes, effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("source close remained pending") };
        assert!(turn.result.unwrap().progress().fits(grant(1 << 20)));
    }
    assert!(source.terminal_is_empty());
}

#[test]
fn paid_buffer_lens_batches_original_bytes_and_closes_after_partial_output() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../🚪️io/🧵️json-source/🧪️tests/uri-throughput.json")).unwrap();
    let pattern: Vec<u8> = serde_json::from_value(law["bytes"].clone()).unwrap();
    let count = law["repeat"].as_u64().unwrap() as usize;
    let bytes = pattern.repeat(count);
    let expected = format!("data:application/octet-stream;base64,{}", law["encodedQuantum"].as_str().unwrap().repeat(count));
    let prefix = "data:application/octet-stream;base64,".len();
    let mut snapshot = GltfSnapshot::default();
    snapshot.document.buffers = vec![buffer(bytes.len())];
    snapshot.buffers = vec![bytes];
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
    assert!(admission.terminal_is_empty());
    let mut source = output.unwrap();
    for stop in [2, usize::MAX] {
        let (mut lens, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| BufferUriLens::admit(source.borrow(), 0, effect)).unwrap().unwrap();
        assert_eq!(lens.source_ptr().unwrap(), pointer);
        let mut output = Vec::new();
        let mut page = vec![0; law["page"].as_u64().unwrap() as usize];
        let mut turns = 0;
        while !lens.is_complete() && turns < stop {
            let before = lens.position();
            let (step, work) = payer.effect(&mut control, grant(1024), WORK, |_, effect| {
                let before = effect.performed_work(); let step = lens.advance(&mut page, effect).unwrap(); (step, effect.performed_work() - before)
            });
            let groups = if before < prefix { 0 } else { ((before - prefix) % 4 + step.written).div_ceil(4) };
            assert_eq!(work, 2 + groups as u128);
            assert!(step.progress.fits(grant(1024)));
            assert!(step.written <= page.len());
            output.extend_from_slice(&page[..step.written]);
            turns += 1;
            assert!(turns < 40);
        }
        assert_eq!(output, expected.as_bytes()[..output.len()]);
        if stop == usize::MAX { assert!(lens.is_complete()); assert_eq!(output, expected.as_bytes()); }
        else { assert!(!lens.is_complete()); }
        for _ in 0..1024 {
            if lens.alias_is_empty() { break; }
            let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| lens.close_alias(effect));
            let RetainedWorkPoll::Complete(turn) = turn else { panic!("alias close remained pending") };
            turn.result.unwrap();
        }
        assert!(lens.alias_is_empty());
        payer.effect(&mut control, grant(64), WORK, |_, effect| lens.finish_close(effect)).unwrap();
        assert!(lens.terminal_is_empty());
    }
    for _ in 0..100_000 {
        if source.terminal_is_empty() { break; }
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| source.close_step(effect.grant().maximum_copy_bytes, effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("source close remained pending") };
        turn.result.unwrap();
    }
    assert!(source.terminal_is_empty());
}

#[test]
fn paid_gltf_buffer_supplies_canonical_uri_and_retries_alias_close() {
    use semio_framework_pack_json::ArtifactCanonicalJsonTextCursor;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("uri-lens.json")).unwrap();
    let case = &fixture["cases"][1];
    let bytes: Vec<u8> = serde_json::from_value(case["bytes"].clone()).unwrap();
    let expected = serde_json::to_string(case["uri"].as_str().unwrap()).unwrap();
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
    let mut source = output.expect("snapshot source");
    let (mut lens, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| BufferUriLens::admit(source.borrow(), 0, effect)).unwrap().unwrap();
    assert_eq!(lens.source_ptr().unwrap(), pointer);
    {
        let text = lens.canonical_text().unwrap();
        let (mut cursor, _) = ArtifactCanonicalJsonTextCursor::admit(text, grant(1 << 20)).unwrap();
        let mut page = [0; 1];
        let blocked = cursor.advance(&mut page, grant(0)).unwrap();
        assert_eq!(blocked.written_bytes, 0);
        let mut actual = Vec::new();
        for _ in 0..10000 {
            if cursor.is_complete() { break; }
            let step = payer.effect(&mut control, grant(64), WORK, |_, effect| {
                assert!(effect.performed(1).unwrap());
                cursor.advance(&mut page, effect.grant()).unwrap()
            });
            assert!(step.step.progress().fits(grant(64)));
            actual.extend_from_slice(&page[..step.written_bytes]);
        }
        assert!(cursor.is_complete());
        assert_eq!(actual, expected.as_bytes());
        cursor.begin_close();
        assert_eq!(cursor.close_step(grant(0)).unwrap().progress(), Default::default());
        assert!(!cursor.terminal_is_empty());
        cursor.close_step(grant(1 << 20)).unwrap();
        assert!(cursor.terminal_is_empty());
    }
    let denied = payer.effect(&mut control, RetainedCloneGrant::default(), WORK, |_, effect| lens.close_alias(effect));
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("denied alias close remained pending") };
    assert_eq!(denied.result.unwrap().progress(), Default::default());
    assert!(!lens.alias_is_empty());
    for _ in 0..1024 {
        if lens.alias_is_empty() { break; }
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| lens.close_alias(effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("alias close remained pending") };
        turn.result.unwrap();
    }
    assert!(lens.alias_is_empty());
    payer.effect(&mut control, grant(64), WORK, |_, effect| lens.finish_close(effect)).unwrap();
    assert!(lens.terminal_is_empty());
    for _ in 0..100_000 {
        if source.terminal_is_empty() { break; }
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| source.close_step(effect.grant().maximum_copy_bytes, effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("source close remained pending") };
        turn.result.unwrap();
    }
    assert!(source.terminal_is_empty());
}

#[derive(semio_framework_value::RetireOwned)]
struct SnapshotUriNode { snapshot: GltfSnapshot }

impl semio_framework_pack_json::ArtifactCanonicalJsonTree for SnapshotUriNode {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> {
        let bytes = self.snapshot.buffers.first().ok_or_else(|| semio_framework_value::ValueError::invariant("fixture buffer absent"))?;
        Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Text(semio_framework_pack_json::ArtifactCanonicalJsonText::PrefixedOctets {
            prefix: input_uri::PREFIX_TEXT, source: semio_framework_pack_json::ArtifactCanonicalOctetSource::Slice(bytes),
        }))
    }
}

#[derive(semio_framework_value::RetireOwned)]
struct SnapshotUriDocument { uri: SnapshotUriNode }

impl semio_framework_pack_json::ArtifactCanonicalJsonTree for SnapshotUriDocument {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> { Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Object(1)) }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>, semio_framework_value::ValueError> {
        if ordinal == 0 { Ok("uri".into()) } else { Err(semio_framework_value::ValueError::invariant("fixture key absent")) }
    }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree, semio_framework_value::ValueError> {
        if ordinal == 0 { Ok(&self.uri) } else { Err(semio_framework_value::ValueError::invariant("fixture child absent")) }
    }
}

#[test]
fn canonical_tree_streams_actual_gltf_buffer_child_and_retries_close() {
    use semio_framework_pack_json::{retained_alias, ArtifactCanonicalJsonTree, ArtifactCanonicalJsonTreeCursor};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("uri-lens.json")).unwrap();
    let case = &fixture["cases"][1];
    let bytes: Vec<u8> = serde_json::from_value(case["bytes"].clone()).unwrap();
    let expected = serde_json::to_string(&serde_json::json!({ "uri": case["uri"].as_str().unwrap() })).unwrap();
    let mut snapshot = GltfSnapshot::default();
    snapshot.document.buffers.push(buffer(bytes.len()));
    snapshot.buffers.push(bytes);
    let pointer = snapshot.buffers[0].as_ptr();
    let mut payer = Authorities::new();
    let mut observe = |_| true;
    let mut control = NativeDecodeControl::new(1 << 24, &mut observe);
    let mut admission = RetainedCloneSource::<SnapshotUriDocument>::admission_owned(SnapshotUriDocument { uri: SnapshotUriNode { snapshot } }, ());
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
    let mut source = output.expect("glTF synthetic document source");
    assert_eq!(source.borrow().get().uri.snapshot.buffers[0].as_ptr(), pointer);
    let reference = source.borrow().project(0, |value| value as &dyn ArtifactCanonicalJsonTree);
    let (alias, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| retained_alias(reference, effect)).unwrap().unwrap();
    let (mut cursor, _) = ArtifactCanonicalJsonTreeCursor::admit(alias, grant(1 << 20)).unwrap_or_else(|(error, _)| panic!("cursor admission: {error}"));
    let mut page = [0; 1];
    let blocked = payer.effect(&mut control, grant(0), WORK, |_, effect| cursor.advance(&mut page, effect)).unwrap();
    assert_eq!(blocked.written_bytes, 0);
    let mut actual = Vec::new();
    for _ in 0..100_000 {
        if cursor.terminal_is_empty() { break; }
        let step = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| cursor.advance(&mut page, effect)).unwrap();
        assert!(step.ownership.progress().fits(grant(1 << 20)));
        actual.extend_from_slice(&page[..step.written_bytes]);
    }
    assert!(cursor.is_complete());
    assert_eq!(actual, expected.as_bytes());
    let denied = payer.effect(&mut control, RetainedCloneGrant::default(), WORK, |_, effect| source.close_step(effect.grant().maximum_copy_bytes, effect));
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("denied source close remained pending") };
    assert_eq!(denied.result.unwrap().progress(), Default::default());
    assert!(!source.terminal_is_empty());
    for _ in 0..100_000 {
        if source.terminal_is_empty() { break; }
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| source.close_step(effect.grant().maximum_copy_bytes, effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("source close remained pending") };
        turn.result.unwrap();
    }
    assert!(source.terminal_is_empty());
}

#[path = "nested-alias.rs"]
mod nested_alias;
