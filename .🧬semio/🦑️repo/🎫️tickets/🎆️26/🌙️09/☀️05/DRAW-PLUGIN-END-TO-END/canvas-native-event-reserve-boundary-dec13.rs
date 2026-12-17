#[cfg(test)]
mod canvas_native_event_reserve_boundary {
    use super::*;
    use semio_framework_job::{InteractiveJobCloseStep,OriginalSourceRetirementReserve};

    fn clock()->Option<u64>{Some(1)}

    #[test]
    #[ignore = "requires admitted real native actor and original Source retirement"]
    fn live_hold_survives_native_event_continuations_and_blocks_finish() {
        let mut root=NativeFrameEventIssuer::new(clock,NativeFrameRootPolicyV1::initiating_event(),None).unwrap();
        assert!(root.observe_event().unwrap());
        for _ in 0..4096 {
            if root.ready(){break}
            root.admit_step().unwrap().result.unwrap();
        }
        assert!(root.ready());
        let clock_binding=root.original_clock_binding().unwrap();
        let mut slot:Box<Option<OriginalSourceRetirementReserve>>=Box::new(None);
        let floor=RetainedCloneGrant{maximum_items:1024,maximum_copy_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:16,..Default::default()};
        let mut first=None;let mut first_epoch=None;
        for _ in 0..128 {
            let turn=root.dispatch_step(|cx|{let done=cx.reserve_original_source_retirement(&mut slot,floor,10000)?;if done{first=cx.original_source_turn_identity();}Ok(done)}).unwrap();
            if turn.result.unwrap(){first_epoch=Some(turn.input.epoch);break}
        }
        let first=first.expect("admitted Original Source turn");let first_epoch=first_epoch.expect("admitted epoch");
        assert!(slot.is_some());
        assert!(!root.observe_event().unwrap());
        assert_eq!(root.original_clock_binding(),Some(clock_binding));
        let mut later=None;
        let turn=root.dispatch_step(|cx|{later=cx.original_source_turn_identity();Ok(())}).unwrap();
        assert!(turn.result.is_ok());assert!(turn.input.epoch>first_epoch);
        let later=later.expect("later Original Source turn");
        assert_eq!(first.issuer(),later.issuer());
        assert_eq!(first,later);
        assert!(!root.finish_event_step().unwrap());
        assert!(!root.terminal_is_empty());
        assert!(!root.observe_event().unwrap());
        let quote=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_depth:1,..Default::default()};
        let mut finished=false;
        for _ in 0..128 {
            let turn=root.dispatch_cleanup_step(|cx|cx.with_original_retirement(|cx|cx.retire_from_original_source_reserve(&mut slot,quote,4,|effect|{assert!(effect.performed(1)?);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:64,..Default::default()}))}))).unwrap();
            if matches!(turn.result.unwrap(),InteractiveJobCloseStep::Complete{..}){finished=true;break}
        }
        assert!(finished&&slot.is_none());
        for _ in 0..4096 {if root.finish_event_step().unwrap(){break}}
        assert!(root.terminal_is_empty());
    }
}
