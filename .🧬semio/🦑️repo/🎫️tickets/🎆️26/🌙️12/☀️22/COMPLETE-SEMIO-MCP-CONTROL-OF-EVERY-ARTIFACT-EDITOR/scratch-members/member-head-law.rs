    /// 📇️ A composed document saved and reopened: its members open by their heads as they open by replay, with the same
    /// state and the same undo and redo, in fewer units; a member whose head does not read replays, and only it.
    #[semio_framework_async_macros::async_test]
    async fn members_of_a_saved_document_open_by_their_heads_as_they_open_by_replay() {
        let law: Value = serde_json::from_str(include_str!("members.json")).expect("member head law");
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;
        let result = async {
        let mounted_policy = artifact_app_laws::fixture_mounted_policy();
        let mut identity = semio_plugin_testing_laws::artifact_app_laws::fixture_identity();
        let edits = |member: &str| i32::try_from(law["edits"][member].as_u64().expect("edit count")).expect("edit count fits");
        let mut source = contract_composed_app(mounted_policy, &mut identity).await;
        for member in ["child-1", "child-2"] {
            register_test_child(&mut source, member).await;
        }
        for member in ["child-2", "child-1"] {
            for value in 1..=edits(member) {
                source.dispatch_typed(TestCommand::CompositeEdit { slot: "slot".into(), child_id: member.into(), child_value: value }, &meta(), &mut identity, cx).await.expect("member edit");
            }
        }
        let admitted = artifact_app_laws::dispatch_fixture_action(&mut *source, "undo", None, &meta(), &mut identity, cx, mounted_policy.maintenance).await.expect("undo admission");
        artifact_app_laws::settle_framework_reserved_admission(&mut *source, admitted, cx).await.expect("undo commit");
        artifact_app_laws::settle_registered_typed_operation(&mut *source, meta().instance_id, artifact_app_laws::fixture_mounted_policy(), &mut identity, cx).await.expect("undo publication");
        let saved = source.child_composition.document_archive(&source.stores).await.expect("the composed document saves");
        artifact_app_laws::close_registered_fixture_app(&mut source.0,source.1,cx).expect("source fixture paid terminal close");

        let mut without_heads = saved.clone();
        let mut damaged = saved.clone();
        for (index, member) in saved.members.iter().enumerate() {
            let (pack, spr) = store::os_store::serialization::decode_document_pack_bytes(&member.envelope_pack).await.expect("member pair");
            assert!(matches!(store::os_spr::history_head(&spr).await, Ok(store::os_spr::HistoryHead::Current { .. })), "{}: a saved member carries its head", member.child_id);
            let log = store::os_spr::decode_history(&spr, &store::os_spr::DecodeOptions::default()).await.expect("member history");
            let options = store::os_spr::EncodeOptions { write_backwards_section: true, ..Default::default() };
            let plain = store::os_spr::encode_history(&log, &options).await.expect("member history without a head");
            without_heads.members[index].envelope_pack = store::os_store::serialization::encode_document_pack_bytes(&pack, &plain).await;
            if member.child_id == "child-2" {
                let seal = store::os_spr::HistorySeal { state: b"not a head state", edits: log.edits.len(), transitions: log.transitions.len() };
                let unreadable = store::os_spr::encode_history_sealed(&log, Some(seal), &options).await.expect("member history with an unreadable head");
                damaged.members[index].envelope_pack = store::os_store::serialization::encode_document_pack_bytes(&pack, &unreadable).await;
            }
        }

        let mut opened = Vec::new();
        for archive in [saved, damaged, without_heads] {
            let mut app = contract_composed_app(mounted_policy, &mut identity).await;
            let before = cx.original_work_units_spent();
            artifact_app_laws::admit_document_archive_load(&mut *app, 41, archive, cx).expect("load admission");
            artifact_app_laws::settle_document_archive_load(&mut *app, 41, &mut identity, cx).await.expect("load");
            let units = cx.original_work_units_spent() - before;
            let mut states = Vec::new();
            for verb in [None, Some("undo"), Some("redo")] {
                if let Some(verb) = verb {
                    let admitted = artifact_app_laws::dispatch_fixture_action(&mut *app, verb, None, &meta(), &mut identity, cx, mounted_policy.maintenance).await.expect("history admission");
                    artifact_app_laws::settle_framework_reserved_admission(&mut *app, admitted, cx).await.expect("history commit");
                    artifact_app_laws::settle_registered_typed_operation(&mut *app, meta().instance_id, artifact_app_laws::fixture_mounted_policy(), &mut identity, cx).await.expect("history publication");
                }
                let view = ChildContentView::clone(&app.child_composition.child_content_root);
                let member = |id: &str| view.typed_read::<TestSnapshot>("slot", id).expect("member readable").count;
                states.push((app.snapshot().expect("projection").count, member("child-1"), member("child-2")));
            }
            opened.push((units, states));
            artifact_app_laws::close_registered_fixture_app(&mut app.0,app.1,cx).expect("loaded fixture paid terminal close");
        }
        let (headed, damaged, replayed) = (&opened[0], &opened[1], &opened[2]);
        eprintln!("member load: {} units by head, {} with one unreadable head, {} by replay", headed.0, damaged.0, replayed.0);
        assert_eq!(headed.1, replayed.1, "both openings give the same members before and after undo and redo");
        assert_eq!(damaged.1, replayed.1, "an unreadable head changes nothing but the cost");
        assert!(headed.0 < damaged.0, "only the member with the unreadable head replays: {} is not below {}", headed.0, damaged.0);
        assert!(damaged.0 < replayed.0, "the other member still opens by its head: {} is not below {}", damaged.0, replayed.0);
        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }

