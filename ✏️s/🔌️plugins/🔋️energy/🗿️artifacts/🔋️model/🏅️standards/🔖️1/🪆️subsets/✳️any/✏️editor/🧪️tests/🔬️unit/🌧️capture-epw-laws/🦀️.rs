/// 🧪️ Exercises exact portable weather publication through the installed decoder, durable history and a new document actor.
mod portable_capture_laws {
    use super::*;
    use crate::editor_commands::{CAPTURE_PORTABLE_WEATHER_ACTION_ID as ACTION, CAPTURE_PORTABLE_WEATHER_MEDIA_TYPE as MEDIA_TYPE};
    use semio_plugin::{DslValue, artifact_app_laws as laws, kernel::CommandPageCursor};
    use semio_plugin::original_media::natural_source::{NaturalFileSourceGuest, NaturalSourceStatus as Status};
    use semio_plugin::original_media::natural_source_gate::{NATURAL_SOURCE_COMMAND_KIND, NATURAL_SOURCE_PAGE_BYTES, NaturalSourceBegin, NaturalSourceOffer, NaturalSourceOperation};

    async fn receive_epw(app: &mut EnergyEditorApp, text: &str, address: &str, pin: &str, size: u64, cancel_during_decode: bool) -> Status {
        let policy = laws::fixture_mounted_policy();
        let fuel = laws::OriginalFixtureCaller::turn_fuel();
        let (grant, _) = app.1.cx().original_turn_ceiling();
        macro_rules! settle {
            ($step:expr, $wanted:pat) => {{
                let mut settled = false;
                for _ in 0..200_000 {
                    laws::fixture_renew_turn(app.1.cx(), fuel, grant).unwrap();
                    if matches!($step, $wanted) { settled = true; break; }
                }
                assert!(settled, "portable EPW stage did not settle: {}", stringify!($step));
            }};
        }
        let instance = laws::meta("local").instance_id;
        let file = text.as_bytes();
        let extent = file.len() as u32;
        let (declaration, maximum) = app.0.file_action_capability(ACTION, ".epw", MEDIA_TYPE).expect("portable weather action declares its file channel");
        let live = NaturalSourceOperation { operation: 1, generation: 1, instance };
        let seq = 1;
        let mut slot = None;
        settle!(NaturalFileSourceGuest::prepare(live, true, declaration, maximum, seq, NaturalSourceOffer { declaration, extent }, &mut slot, app.1.cx()).unwrap(), Status::Accepted);
        let args = DslValue::object([("value".into(), DslValue::String(address.into())), ("hash".into(), DslValue::String(pin.into())), ("size".into(), DslValue::uint(size))]);
        app.0.retain_file_action(Some((ACTION.into(), store::pack_rt::encode_wire_value(&args))));
        let source = slot.as_mut().unwrap();
        let control = NaturalSourceBegin { loan: source.loan(), owner: u64::from(instance), seq, kind: NATURAL_SOURCE_COMMAND_KIND, extent };
        settle!(source.begin(control, live, true, app.1.cx()).unwrap(), Status::Accepted);
        let pages = file.chunks(NATURAL_SOURCE_PAGE_BYTES as usize);
        let page_count = pages.len() as u32;
        for (index, page) in pages.enumerate() {
            let path = CommandPageCursor { owner: u64::from(instance), generation: live.generation, command_index: 0, command_count: 1, instance, seq, kind: NATURAL_SOURCE_COMMAND_KIND, page_index: index as u32, page_count, item_count: 1, metadata: extent };
            let mut incoming = Some((path, page.to_vec()));
            settle!(source.stage_page(&mut incoming, live, true, app.1.cx()).unwrap(), Status::Pending);
            settle!(source.poll_page(live, true, app.1.cx()).unwrap(), Some(_));
        }
        settle!(source.complete(control, live, true, app.1.cx()).unwrap(), Status::Pending);
        let mut cancelled = false;
        for turn in 0..200_000 {
            laws::fixture_renew_turn(app.1.cx(), fuel, grant).unwrap();
            if cancel_during_decode && turn >= 64 && !cancelled {
                assert!(!app.0.natural_source_format_closed(), "the cancellation must reach an active decode owner");
                cancelled = source.cancel(control, live, false, app.1.cx()).unwrap() == Status::Pending;
                continue;
            }
            if source.format_runnable() || source.cancellation_pending() { app.0.advance_natural_source_format(source, app.1.cx()).await.unwrap(); }
            if let Err(failure) = laws::advance_registered_typed_operation_within(&mut app.0, instance, policy, &mut laws::fixture_identity(), app.1.cx(), 1).await {
                assert!(cancelled, "portable weather typed worker failed: {failure:?}");
            }
            if app.0.natural_source_format_closed() {
                laws::fixture_renew_turn(app.1.cx(), fuel, grant).unwrap();
                if cancelled { source.retire(true, app.1.cx()).unwrap(); }
                if let Some(status) = source.terminal_receipt(app.1.cx()).unwrap() {
                    assert_eq!(cancelled, cancel_during_decode);
                    return status;
                }
            }
        }
        panic!("portable EPW did not publish or retire");
    }

    #[semio_framework_async_macros::async_test]
    async fn a_picked_epw_and_exact_pin_publish_together_and_survive_archive_reload() {
        let epw = include_str!("../../../../🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw").replacen("DENVER INTL AP", "Zürich private station", 1);
        let authored = "private-station!s.stdio.epw@energyplus/*";
        let pin = "79".repeat(32);
        let mut app = dispatchable_app().await;
        let prior = app.snapshot().unwrap().weather_link.get().clone();
        assert_eq!(receive_epw(&mut app, &epw, authored, &pin, 1234, false).await, Status::Accepted);
        let assert_weather = |app: &EnergyEditorApp| {
            let snapshot = app.snapshot().unwrap();
            let capture = snapshot.selected_portable_weather().expect("the exact authored pin and source were published");
            let store::LinkPin::Snapshot { blob } = &capture.link.pin else { panic!("capture did not publish a snapshot pin") };
            assert_eq!(blob.hash, pin);
            assert_eq!(blob.size, 1234);
            assert!(capture.source.bytes().eq(epw.bytes()));
        };
        assert_weather(&app);
        let policy = laws::fixture_mounted_policy();
        let instance = laws::meta("local").instance_id;
        laws::settle_history_verb(&mut app.0, "undo", instance, policy, &mut laws::fixture_identity(), app.1.cx()).await;
        let undone = app.snapshot().unwrap();
        assert_eq!(undone.weather_link.get(), &prior);
        assert!(undone.selected_portable_weather().is_none());
        drop(undone);
        laws::settle_history_verb(&mut app.0, "redo", instance, policy, &mut laws::fixture_identity(), app.1.cx()).await;
        assert_weather(&app);
        let saved = app.document_pack().await.unwrap();
        let mut reopened = dispatchable_app().await;
        laws::load_document(&mut reopened.0, &saved, &mut laws::fixture_identity(), reopened.1.cx()).await.unwrap();
        assert_weather(&reopened);
        close(app);
        close(reopened);
    }

    #[semio_framework_async_macros::async_test]
    async fn a_refused_epw_retires_its_source_without_changing_the_weather() {
        let mut app = dispatchable_app().await;
        let prior = app.snapshot().unwrap().weather_link.get().clone();
        let malformed = "LOCATION,Bad Station,CO,USA,TMY3,725650,NaN,-104.65,-7.0,1650.0\r\n";
        assert_eq!(receive_epw(&mut app, malformed, "invalid!s.stdio.epw@energyplus/*", &"ab".repeat(32), 1234, false).await, Status::Refused);
        let snapshot = app.snapshot().unwrap();
        assert_eq!(snapshot.weather_link.get(), &prior);
        assert!(snapshot.selected_portable_weather().is_none());
        drop(snapshot);
        close(app);
    }

    #[semio_framework_async_macros::async_test]
    async fn cancelling_an_epw_decode_retires_its_source_without_an_edit() {
        let epw = include_str!("../../../../🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw");
        let mut app = dispatchable_app().await;
        let prior = app.snapshot().unwrap().weather_link.get().clone();
        assert_eq!(receive_epw(&mut app, epw, "interrupted!s.stdio.epw@energyplus/*", &"78".repeat(32), 1234, true).await, Status::Accepted);
        let snapshot = app.snapshot().unwrap();
        assert_eq!(snapshot.weather_link.get(), &prior);
        assert!(snapshot.selected_portable_weather().is_none());
        drop(snapshot);
        close(app);
    }
}
