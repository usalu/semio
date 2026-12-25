/// 🌦️ The deciding law of imported weather: several imports, undo, redo, save and load, and two concurrent imports.
/// Included by the editor's unit tests, whose harness it uses. The file goes through the paged file route; the driver
/// follows the framework's own file-action law.
mod imported_weather_laws {
    use super::*;
    use crate::windows::simulation::own_weather::{ACCEPT, IMPORT_ACTION_ID, MEDIA_TYPE};
    use semio_framework_replication_command_ingress::CommandPageCursor;
    use semio_plugin::artifact_app_laws as laws;
    use semio_plugin::{DslValue, PluginApp as _};
    use semio_plugin_decl_media::original_media::natural_source::{NaturalFileSourceGuest, NaturalSourceStatus as Status};
    use semio_plugin_decl_media::original_media::natural_source_gate::{NaturalSourceBegin, NaturalSourceOffer, NaturalSourceOperation, NATURAL_SOURCE_COMMAND_KIND, NATURAL_SOURCE_PAGE_BYTES};

    const DENVER: &str = include_str!("../../../🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw");

    /// 🗓️ The Denver year under another station name, so each round imports a different file of full size.
    fn year(round: usize) -> String {
        DENVER.replacen("DENVER INTL AP", &format!("DENVER INTL AP {round}"), 1)
    }

    /// 🚚️ Takes one file from the offer to its terminal receipt, the way the reactor drives the same owners.
    async fn import(app: &mut EnergyEditorApp, name: &str, text: &str, seq: u64) -> Status {
        const TURNS: usize = 200_000;
        let policy = laws::fixture_mounted_policy();
        let fuel = laws::OriginalFixtureCaller::turn_fuel();
        let (grant, _) = app.1.cx().original_turn_ceiling();
        macro_rules! turns {
            ($step:expr, $done:pat) => {{
                let mut done = false;
                for _ in 0..TURNS {
                    laws::fixture_renew_turn(app.1.cx(), fuel, grant).expect("the turn is funded");
                    if matches!($step, $done) {
                        done = true;
                        break;
                    }
                }
                assert!(done, "{name}: {} never finished", stringify!($step));
            }};
        }
        let instance = laws::meta("local").instance_id;
        let file = text.as_bytes();
        let extent = file.len() as u32;
        let (declaration, maximum) = app.0.file_action_capability(IMPORT_ACTION_ID, ACCEPT, MEDIA_TYPE).expect("the action is declared");
        let live = NaturalSourceOperation { operation: seq, generation: 5, instance };
        let mut slot: Option<NaturalFileSourceGuest> = None;
        turns!(NaturalFileSourceGuest::prepare(live, true, declaration, maximum, seq, NaturalSourceOffer { declaration, extent }, &mut slot, app.1.cx()).expect("prepare"), Status::Accepted);
        let args = DslValue::Object(vec![("fileName".into(), DslValue::String(name.into())), ("historyBytes".into(), DslValue::String("0".into()))]);
        app.0.retain_file_action(Some((IMPORT_ACTION_ID.to_string(), store::pack_rt::encode_wire_value(&args))));
        let source = slot.as_mut().expect("the source is issued");
        let control = NaturalSourceBegin { loan: source.loan(), owner: u64::from(instance), seq, kind: NATURAL_SOURCE_COMMAND_KIND, extent };
        turns!(source.begin(control, live, true, app.1.cx()).expect("begin"), Status::Accepted);
        let pages = file.chunks(NATURAL_SOURCE_PAGE_BYTES as usize).collect::<Vec<_>>();
        for (index, page) in pages.iter().enumerate() {
            let cursor = CommandPageCursor { owner: u64::from(instance), generation: live.generation, command_index: 0, command_count: 1, instance, seq, kind: NATURAL_SOURCE_COMMAND_KIND, page_index: index as u32, page_count: pages.len() as u32, item_count: 1, metadata: extent };
            let mut incoming = Some((cursor, page.to_vec()));
            turns!(source.stage_page(&mut incoming, live, true, app.1.cx()).expect("stage"), Status::Pending);
            turns!(source.poll_page(live, true, app.1.cx()).expect("poll"), Some(_));
        }
        turns!(source.complete(control, live, true, app.1.cx()).expect("complete"), Status::Pending);
        for _ in 0..TURNS {
            laws::fixture_renew_turn(app.1.cx(), fuel, grant).expect("the turn is funded");
            if source.format_runnable() || source.cancellation_pending() {
                app.0.advance_natural_source_format(source, app.1.cx()).await.expect("the format owner advances");
            }
            let _ = laws::advance_registered_typed_operation_within(&mut app.0, instance, policy, &mut laws::fixture_identity(), app.1.cx(), 1).await;
            if app.0.natural_source_format_closed() {
                laws::fixture_renew_turn(app.1.cx(), fuel, grant).expect("the turn is funded");
                if let Some(status) = source.terminal_receipt(app.1.cx()).expect("receipt") {
                    return status;
                }
            }
        }
        panic!("{name}: no terminal receipt");
    }

    async fn history(app: &mut EnergyEditorApp, verb: &str) {
        laws::settle_history_verb(&mut app.0, verb, laws::meta("local").instance_id, laws::fixture_mounted_policy(), &mut laws::fixture_identity(), app.1.cx()).await;
    }

    fn held(app: &EnergyEditorApp) -> Option<crate::snapshot::imported_weather::ImportedWeather> {
        app.snapshot().unwrap().imported_weather.as_ref().clone()
    }

    fn expected(name: &str, text: &str) -> Option<crate::snapshot::imported_weather::ImportedWeather> {
        Some(crate::session::weather_imported::imported(&semio_s_plugin_energy_epw::embedded::read(name, text.as_bytes()).unwrap()))
    }

    /// 💽️ Saves, loads into a fresh editor and continues there, which every accepted state must allow.
    async fn carried_over(mut app: EnergyEditorApp) -> EnergyEditorApp {
        let weather = held(&app);
        let files = app.document_pack().await.expect("save");
        let mut fresh = dispatchable_app().await;
        laws::load_document(&mut fresh.0, &files, &mut laws::fixture_identity(), fresh.1.cx()).await.expect("the saved document loads");
        assert_eq!(held(&fresh), weather);
        close(app);
        fresh
    }

    #[semio_framework_async_macros::async_test]
    async fn several_imports_with_undo_and_redo_always_save_and_load() {
        let mut app = dispatchable_app().await;
        let mut seq = 0;
        for round in 0..4 {
            let (before, name, text) = (held(&app), format!("year-{round}.epw"), year(round));
            seq += 1;
            assert_eq!(import(&mut app, &name, &text, seq).await, Status::Accepted);
            assert_eq!(held(&app), expected(&name, &text));
            app = carried_over(app).await;
            history(&mut app, "undo").await;
            assert_eq!(held(&app), before, "one undo restores the earlier weather");
            app = carried_over(app).await;
            history(&mut app, "redo").await;
            assert_eq!(held(&app), expected(&name, &text));
            app = carried_over(app).await;
        }
        close(app);
    }

    #[semio_framework_async_macros::async_test]
    async fn a_refused_file_and_the_held_file_change_nothing() {
        let mut app = dispatchable_app().await;
        let text = year(0);
        assert_eq!(import(&mut app, "a.epw", &text, 1).await, Status::Accepted);
        let saved = app.document_pack().await.expect("save");
        assert_eq!(import(&mut app, "a.epw", &text, 2).await, Status::Refused);
        assert_eq!(import(&mut app, "broken.epw", "not a weather file", 3).await, Status::Refused);
        let again = app.document_pack().await.expect("save");
        assert_eq!((again.pack, again.spr), (saved.pack, saved.spr));
        close(app);
    }

    #[semio_framework_async_macros::async_test]
    async fn two_concurrent_imports_converge_on_one_whole_file_and_load() {
        let (mut local, mut local_probe) = energy_history_replica("actor-a", "energy-weather-local", None).await;
        let initial = local.document_pack().await.unwrap();
        let (mut remote, mut remote_probe) = energy_history_replica("actor-b", "energy-weather-remote", Some(&initial)).await;
        let (first, second) = (year(1), year(2));
        assert_eq!(import(&mut local, "first.epw", &first, 1).await, Status::Accepted);
        assert_eq!(import(&mut remote, "second.epw", &second, 1).await, Status::Accepted);
        energy_history_relay(&mut local_probe, &mut remote_probe, &mut remote).await;
        energy_history_relay(&mut remote_probe, &mut local_probe, &mut local).await;
        assert_eq!(held(&local), held(&remote));
        assert!([expected("first.epw", &first), expected("second.epw", &second)].contains(&held(&local)), "never a mix of two files");
        drop((local_probe, remote_probe));
        close(carried_over(local).await);
        close(carried_over(remote).await);
    }
}
