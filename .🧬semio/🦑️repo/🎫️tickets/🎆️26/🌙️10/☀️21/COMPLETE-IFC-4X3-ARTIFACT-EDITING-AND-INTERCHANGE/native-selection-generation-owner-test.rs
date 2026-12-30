    #[semio_framework_async_macros::async_test]
    async fn selection_authority_rejects_away_and_back_with_identical_text() {
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{
        let mounted_grant=semio_framework_value::retained_clone::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32_768,maximum_capacity_bytes:262_144,maximum_release_bytes:1_048_576,maximum_depth:4_096};
        let mounted_policy=semio_plugin_mounted_owner::MountedOwnerPolicyV1{preparation:mounted_grant,maintenance:mounted_grant,close:mounted_grant};
        let identity_started=std::time::Instant::now();
        let mut identity_progress=|progress:semio_framework_value::native_encoding::NativeEncodeProgress|progress.owned_bytes<=1_048_576&&identity_started.elapsed()<std::time::Duration::from_secs(60);
        let mut identity=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576,&mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("original fixture identity");
        let mut app=semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::flat_interaction_app_under_test(mounted_policy,&mut identity).await;
        let target=|id|interaction_target_args(json!({"domainId":"items","merge":"replace","method":"pick"}),id);
        reserved_action(&mut app,INTERACTION_SELECT_ACTION_ID,Some(&target("item-1")),&mut identity,cx).await;
        let first=app.interaction.try_interaction_selection_snapshot(&app.stores).expect("owned store read");
        assert_eq!(first.selection.get("items").map(|selection|selection.ids.as_slice()),Some(["item-1".to_string()].as_slice()));
        let stamp=app.interaction.local_interaction_authority.selection_epoch().expect("live epoch");
        let store_generation=app.stores.interaction_store.generation_now();
        reserved_action(&mut app,INTERACTION_SELECT_ACTION_ID,Some(&target("item-2")),&mut identity,cx).await;
        let away=app.interaction.try_interaction_selection_snapshot(&app.stores).expect("owned store read");
        assert_eq!(away.selection.get("items").map(|selection|selection.ids.as_slice()),Some(["item-2".to_string()].as_slice()));
        assert_ne!(app.interaction.local_interaction_authority.selection_epoch(),Some(stamp));
        reserved_action(&mut app,INTERACTION_SELECT_ACTION_ID,Some(&target("item-1")),&mut identity,cx).await;
        let restored=app.interaction.try_interaction_selection_snapshot(&app.stores).expect("owned store read");
        assert_eq!(first.selection.get("items").map(|selection|&selection.ids),restored.selection.get("items").map(|selection|&selection.ids));
        assert!(app.interaction.local_interaction_authority.selection_epoch()!=Some(stamp)||app.stores.interaction_store.generation_now()!=store_generation);
        close_reserved_app(&mut app,mounted_policy,cx);
        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }
