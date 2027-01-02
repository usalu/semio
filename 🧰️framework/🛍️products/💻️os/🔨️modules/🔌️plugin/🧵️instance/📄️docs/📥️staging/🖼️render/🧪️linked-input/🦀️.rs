use super::LinkedMediaInput;
use semio_framework::kernel::Effect;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;
use semio_plugin_reactor_tasks::{REGISTRY, tasks_extension_continuation::drain_queued_effects};

#[test]
fn original_link_pack_moves_once_and_cancellation_withdraws_only_the_owner() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).unwrap();
    let wire = fixture["link"].to_string();
    let instance = fixture["instance"].as_u64().unwrap() as u32;
    let sibling = fixture["sibling"].as_u64().unwrap() as u32;
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
    for cancel in [false, true] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), grant, || Some(0), u64::MAX, 1_000_000);
        let mut input = LinkedMediaInput::default();
        let refused = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
        assert!(!caller.turn(refused, |cx| input.advance(instance, &wire, cx)).unwrap());
        assert!(input.is_empty());
        assert!(drain_queued_effects(instance).is_empty());
        assert!(!caller.turn(grant, |cx| input.advance(instance, &wire, cx)).unwrap());
        assert!(!input.is_empty());
        if cancel {
            REGISTRY.with(|registry| registry.for_instance(sibling).emit(Effect::Notify { message: "other instance".into() }));
            caller.cancel().cancel_now();
            for _ in 0..2048 {
                if input.is_empty() { break; }
                caller.turn(grant, |cx| cx.with_original_retirement(|cx| input.close(instance, cx))).unwrap();
            }
            assert!(input.is_empty());
            assert!(drain_queued_effects(instance).is_empty());
            assert!(matches!(drain_queued_effects(sibling).as_slice(), [Effect::Notify { .. }]));
        } else {
            let effects = drain_queued_effects(instance);
            let [Effect::LinkResolve { req, link }] = effects.as_slice() else { panic!("expected exactly one linked request"); };
            assert_eq!(*link, wire);
            let decoded: semio_os_kernel::ArtifactLink = semio_framework_pack_json::from_json_str(link, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            assert_eq!(decoded.target.artifact_id, fixture["link"]["target"]["artifactId"].as_str().unwrap());
            let pack: Vec<u8> = serde_json::from_value(fixture["pack"].clone()).unwrap();
            let address = pack.as_ptr();
            REGISTRY.with(|registry| registry.resolve(*req, Ok(pack)));
            let mut ready = false;
            for _ in 0..2048 {
                ready = caller.turn(grant, |cx| input.advance(instance, link, cx)).unwrap();
                if ready { break; }
            }
            assert!(ready);
            let pack = input.pack.take().unwrap();
            assert_eq!(pack.as_ptr(), address);
            assert!(input.is_empty());
        }
        caller.retire(grant);
    }
}
