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
    let mut snapshot = GltfSnapshot::default();
    snapshot.document.buffers = vec![buffer(3), buffer(4), buffer(1)];
    snapshot.buffers = vec![vec![0, 255, 42], vec![8, 9]];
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
        assert!(turn.result.unwrap().progress().fits(grant(1 << 20)));
        if admission.terminal_is_empty() { break; }
    }
    assert!(admission.terminal_is_empty());
    let mut source = output.expect("paid snapshot source");
    for invalid in [1, 2, 3] {
        let answer = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| {
            BufferUriLens::admit(source.borrow(), invalid, effect)
        });
        assert!(answer.is_err());
    }
    let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| {
        BufferUriLens::admit(source.borrow(), 0, effect)
    }).unwrap();
    assert!(denied.is_none());
    let (mut lens, born) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| {
        BufferUriLens::admit(source.borrow(), 0, effect)
    }).unwrap().expect("paid buffer lens");
    assert!(born.fits(grant(1 << 20)));
    assert_eq!(lens.source_ptr().unwrap(), pointer);

    let mut result = Vec::new();
    for _ in 0..1024 {
        if lens.is_complete() { break; }
        let mut page = [0; 2];
        let before = lens.position();
        let (step, work) = payer.effect(&mut control, grant(64), WORK, |_, effect| {
            let before = effect.performed_work();
            let step = lens.advance(&mut page, effect).unwrap();
            (step, effect.performed_work() - before)
        });
        assert_eq!(work, 2);
        assert!(step.progress.fits(grant(64)));
        assert_eq!(lens.position() - before, step.written);
        result.extend_from_slice(&page[..step.written]);
    }
    assert!(lens.is_complete());
    assert_eq!(result, b"data:application/octet-stream;base64,AP8q");
    assert_eq!(input_uri::EmbeddedBufferUri::new(&[]).unwrap().position(), 0);

    for _ in 0..1024 {
        if lens.alias_is_empty() { break; }
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| lens.close_alias(effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("alias close remained pending") };
        assert!(turn.result.unwrap().progress().fits(grant(1 << 20)));
    }
    assert!(lens.alias_is_empty());
    let closed = payer.effect(&mut control, grant(64), WORK, |_, effect| lens.finish_close(effect)).unwrap();
    assert!(closed.fits(grant(64)));
    drop(lens);
    for _ in 0..100_000 {
        if source.terminal_is_empty() { break; }
        let turn = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| source.close_step(effect.grant().maximum_copy_bytes, effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("source close remained pending") };
        assert!(turn.result.unwrap().progress().fits(grant(1 << 20)));
    }
    assert!(source.terminal_is_empty());
}
