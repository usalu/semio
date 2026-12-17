/// 🧪️ Mounted selection intents invalidate their original local owner witness.
#[semio_framework_async_macros::async_test]
async fn local_selection_intent_witness_tracks_same_value_and_owner_close() {
    let mut caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("caller admission");
    let mut context=caller.context();let cx=&mut context;
    let result=async {
        let grant=semio_framework_value::retained_clone::RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:32_768,maximum_capacity_bytes:262_144,maximum_release_bytes:1_048_576,maximum_depth:4_096};
        let policy=semio_plugin_mounted_owner::MountedOwnerPolicyV1 {preparation:grant,maintenance:grant,close:grant};
        let started=std::time::Instant::now();let mut progress=|value:semio_framework_value::native_encoding::NativeEncodeProgress|value.owned_bytes<=1_048_576&&started.elapsed()<std::time::Duration::from_secs(60);
        let mut identity=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576,&mut progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("identity");
        let fixture:serde_json::Value=serde_json::from_str(include_str!("intent.json")).unwrap();
        let mut app=interaction_app_under_test(policy,&mut identity).await;
        let original=app.interaction.selection_intents.capture().expect("owner witness");
        reserved_action(&mut app,INTERACTION_HOVER_ACTION_ID,Some(&interaction_target_args(json!({"domainId":"items","channel":"pointer"}),"item-1")),&mut identity,cx).await;
        assert_eq!(app.interaction.selection_intents.is_current(original),fixture["hoverPreserves"].as_bool().unwrap(),"hover is not selection intent");
        reserved_action(&mut app,INTERACTION_SELECT_ACTION_ID,Some(&interaction_target_args(json!({"domainId":"items","merge":"replace","method":"pick"}),"item-1")),&mut identity,cx).await;
        assert_eq!(!app.interaction.selection_intents.is_current(original),fixture["selectionInvalidates"].as_bool().unwrap(),"selection invalidates witness");
        let selected=app.interaction.selection_intents.capture().unwrap();
        reserved_action(&mut app,INTERACTION_SELECT_ACTION_ID,Some(&interaction_target_args(json!({"domainId":"items","merge":"replace","method":"pick"}),"item-1")),&mut identity,cx).await;
        assert_eq!(!app.interaction.selection_intents.is_current(selected),fixture["sameValueInvalidates"].as_bool().unwrap(),"same-value selection invalidates witness");
        let latest=app.interaction.selection_intents.capture().unwrap();
        let mut other=interaction_app_under_test(policy,&mut identity).await;
        assert_eq!(!other.interaction.selection_intents.is_current(latest),fixture["foreignOwnerRejected"].as_bool().unwrap(),"foreign owner cannot accept witness");
        close_reserved_app(&mut other,policy,cx);
        close_reserved_app(&mut app,policy,cx);
        assert_eq!(!app.interaction.selection_intents.is_current(latest),fixture["closeInvalidates"].as_bool().unwrap(),"owner close retires witness");
    }.await;
    let fuel=cx.fuel_remaining();drop(context);caller.retire(fuel).expect("caller retirement");result
}
