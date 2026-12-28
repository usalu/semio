//! 🧩️ Process3d editor unit tests: the real contribution pack admission and the host contribution output cap.

use super::*;
use semio_s_artifact_process_process3d_config::{SharedUtf8, Process3dConfigAddContributions, workshop_catalog_bytes};

//#region 🧩️RealContributionsPackAdmission
/// ⚖️ A demonstrator-shaped pack crosses this app's registered `setContributions` admission, distils
/// to the four `process.machines` entries addressed to this app, and is retained inside the
/// contributions lane — every hop the live push actually takes.
///
/// 🏁️ Before the per-tool contract this app priced `setContributions` on its 8 KiB GESTURE envelope,
/// and the live push died with `typed command raw JSON exceeds its registered retained-page
/// admission` the moment the host stopped cutting capability packs to `[]` (2026-09-16, ticket
/// 26/08/28/DEMONSTRATOR-END-TO-END-ALL-APPS).
#[test]
fn the_real_demonstrator_pack_is_admitted_distilled_and_retained() {
    let pack = context::demonstrator_contributions_pack();
    let wire = semio_framework_pack_json::to_json_string(&("setContributions", semio_framework::DslValue::object([("json".to_string(), semio_framework::DslValue::String(pack.clone()))])));
    println!("[STATS] process3d demonstrator pack packChars={} wireChars={}", pack.len(), wire.len());
    assert!(wire.len() > semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES, "the shipped pack ({} B) is delivered in bounded units because it exceeds one command", wire.len());
    let delivery = split_contribution_units(&pack, semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES);
    assert!(delivery.refused.is_empty(), "every shipped contribution fits one command: {:?}", delivery.refused);
    assert!(delivery.units.len() > 1, "the shipped pack needs several units");
    for unit in &delivery.units {
        let unit_wire = semio_framework_pack_json::to_json_string(&("setContributions", semio_framework::DslValue::object([("json".to_string(), semio_framework::DslValue::String(unit.clone()))])));
        assert!(unit_wire.len() <= semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES, "a unit's command wire ({} B) must fit the registered admission", unit_wire.len());
    }
    assert!(pack.len() > PROCESS3D_RETAINED_RAW_BYTES, "the real pack is past the gesture envelope — that is the whole point of its own lane");

    let distilled = installable_contributions(&pack, PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES);
    let kept = semio_framework::parse_contributions(&distilled);
    assert_eq!(kept.len(), 4, "only the process.machines entries addressed to this app are retained");
    assert!(kept.iter().all(|entry| entry.topic_contribution.as_ref().is_some_and(|topic| topic.topic == "process.machines")));
    assert!(distilled.len() <= PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES);

    let mutation = Process3dConfigMutation::SetContributions(Process3dConfigSetContributions{ json: distilled.clone() });
    assert!(admit_process3d_config_mutation(&mutation).is_ok(), "the distilled roster fits the retained contributions lane");
    let (post, _) = prepare_process3d_config(&Process3dConfig::default(), &mutation).expect("the retained config admits the real roster");
    assert_eq!(post.workshop_catalog, [SharedUtf8::from(distilled.as_str())]);

    let catalogs = installed_catalogs(&post.workshop_catalog);
    let ids: Vec<&str> = catalogs.iter().map(|catalog| catalog.catalog_id()).collect();
    assert_eq!(ids, ["wood", "concrete", "metal", "robotic"]);
}

/// 🎁️ The four active contributions each provide exactly one catalog section.
#[test]
fn active_contributions_install_one_section_each() {
    let pack = context::demonstrator_contributions_pack();
    let after: Vec<(String, String)> = installed_catalogs(&[SharedUtf8::from(pack.as_str())]).iter().map(|catalog| (catalog.catalog_id().to_string(), catalog.label().en.clone())).collect();
    for id in ["wood", "metal", "concrete", "robotic"] {
        assert_eq!(after.iter().filter(|(catalog_id, _)| catalog_id == id).count(), 1, "{id} must name exactly one section");
    }
}

/// 🔄️ An installed extension supplies its own machine data for its catalog id.
#[test]
fn a_contribution_supplies_its_catalog() {
    let machine = WorkshopMachine { id: "customWoodMachine".into(), label: CatalogText::new("Custom Wood Machine", "Custom Wood Machine"), description: CatalogText::default(), icon_id: "wrench".into(), catalog_id: None, capabilities: Vec::new() };
    let entry = semio_framework::ProgramContributionEntry {
        plugin_id: "custom-wood".into(),
        topic_contribution: Some(semio_framework::TopicContribution::new("process.machines", DslValue::object([
            ("appId".into(), DslValue::String(PROCESS_3D_PLAY_APP_ID.into())),
            ("moduleId".into(), DslValue::String("wood".into())),
            ("label".into(), DslValue::object([("en".into(), DslValue::String("Custom Wood".into())), ("de".into(), DslValue::String("Eigenes Holz".into()))])),
            ("iconId".into(), DslValue::String("wrench".into())),
            ("machinesJson".into(), DslValue::String(semio_framework_pack_json::to_json_string(&vec![machine]))),
        ]))),
    };
    let pack = semio_framework_pack_json::to_json_string(&vec![entry]);
    assert!(catalog_machine(&[SharedUtf8::from(pack.as_str())], "wood", "customWoodMachine").is_some());
    assert!(catalog_machine(&[SharedUtf8::from(pack.as_str())], "wood", "circularSaw").is_none());
    assert_eq!(installed_catalogs(&[SharedUtf8::from(pack.as_str())]).iter().filter(|catalog| catalog.catalog_id() == "wood").count(), 1);
}

/// ✨️ A genuinely new catalog id still installs — dedupe drops repeats, never the contribution
/// channel itself — and its machines are reachable through the add-machine lookup.
#[test]
fn a_pack_with_a_new_catalog_id_appends_one_section_with_its_machines() {
    let machine = WorkshopMachine { id: "glassCutter".into(), label: CatalogText::new("Glass Cutter", "Glass Cutter"), description: CatalogText::default(), icon_id: "scissors".into(), catalog_id: None, capabilities: Vec::new() };
    let entry = semio_framework::ProgramContributionEntry {
        plugin_id: "process-extension-glass".into(),
        topic_contribution: Some(semio_framework::TopicContribution::new(
            "process.machines",
            semio_framework::DslValue::object([
                ("appId".to_string(), semio_framework::DslValue::String(PROCESS_3D_PLAY_APP_ID.to_string())),
                ("moduleId".to_string(), semio_framework::DslValue::String("glass".to_string())),
                ("label".to_string(), semio_framework::DslValue::object([("en".to_string(), semio_framework::DslValue::String("Glass".to_string())), ("de".to_string(), semio_framework::DslValue::String("Glas".to_string()))])),
                ("iconId".to_string(), semio_framework::DslValue::String("wrench".to_string())),
                ("machinesJson".to_string(), semio_framework::DslValue::String(semio_framework_pack_json::to_json_string(&vec![machine]))),
            ]),
        )),
    };
    let mut entries = semio_framework::parse_contributions(&context::demonstrator_contributions_pack());
    entries.push(entry);
    let pack = semio_framework_pack_json::to_json_string(&entries);
    let catalogs = installed_catalogs(&[SharedUtf8::from(pack.as_str())]);
    let ids: Vec<&str> = catalogs.iter().map(|catalog| catalog.catalog_id()).collect();
    let expected = vec!["wood", "concrete", "metal", "robotic", "glass"];
    assert_eq!(ids, expected, "a new catalog id appends one section after the built-ins, in host order");
    assert_eq!(catalog_machine(&[SharedUtf8::from(pack.as_str())], "glass", "glassCutter").expect("the new catalog's machine").catalog_id.as_deref(), Some("glass"));
}
//#endregion 🧩️RealContributionsPackAdmission

//#region 🧩️HostContributionsOutputCap
/// 🏠️ LAW: the host's REAL `setContributions` push crosses this app's host-configuration gate. The
/// gate prices the op-encoded config mutation against the proof contract's `max_output_bytes`; that
/// cap used to be the 16 KiB gesture output while the contributions lane beside it admits 24 KiB, so
/// the distilled four-extension roster was refused with `host configuration command
/// 'setContributions' exceeds its exact output cap` at every boot (ticket
/// 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP). Drives the registry-backed action path end to end.
#[test]
fn the_real_contributions_push_passes_the_host_configuration_output_gate() {
    use protocol::OpBinary;
    let pack = context::demonstrator_contributions_pack();
    let delivery = split_contribution_units(&pack, semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES);
    for unit in &delivery.units {
        let distilled = installable_contributions(unit, PROCESS3D_CONFIG_CONTRIBUTIONS_UNIT_BYTES);
        let encoded = Process3dConfigMutation::SetContributions(Process3dConfigSetContributions{ json: distilled.clone() }).encode_op().expect("encode real unit");
        println!("[STATS] process3d contributions unit={} encoded={} cap={PROCESS3D_RESUMABLE_OUTPUT_BYTES}", distilled.len(), encoded.len());
        assert!(encoded.len() > 16_384, "a real unit is past the gesture output — the regression this law guards");
        assert!(encoded.len() <= process3d_resumable_contract().max_output_bytes, "a real unit must fit the declared output cap");
    }
    let worst = Process3dConfigMutation::SetContributions(Process3dConfigSetContributions{ json: "x".repeat(PROCESS3D_CONFIG_CONTRIBUTIONS_UNIT_BYTES) }).encode_op().expect("encode unit-sized roster");
    assert!(worst.len() <= PROCESS3D_RESUMABLE_OUTPUT_BYTES, "a unit-filling roster encodes to {} B, past the declared {PROCESS3D_RESUMABLE_OUTPUT_BYTES} B", worst.len());

    let mut app = context::unseeded_app_with_registry();
    let receipt = context::install_contributions(&mut app, pack);
    assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Config));
    assert!(app.0.tools.original_scrub_dispatch.is_none(), "the host-action ingress takes its tool dispatch shell on re-entry");
    assert!(app.0.tools.original_emission_receipt.is_none() && app.0.tools.original_emission_construction.as_ref().is_none_or(|construction| construction.terminal_is_empty()), "the host emission hands back its receipt with its construction retired");
    assert!(PluginApp::maintenance_terminal_is_empty(&app.0), "no host-action owner lingers for maintenance after the command settled");
}

/// 🧊️ LAW (browser hang 2026-11-22): a scrub-tagged host-configuration press reached while a history edit freezes the
/// document answers `timeTravel.frozen` and retires its tool dispatch shell with the refusal. No shell, emission receipt or
/// held result lingers, maintenance turns terminal once the edit exits, and the next host command still installs.
#[test]
fn a_frozen_scrub_tagged_host_configuration_press_retires_its_dispatch_shell() {
    let mut app = context::app();
    let (_, receipt) = context::settled_dispatch(&mut app, context::add_fitting_step(None));
    assert!(context::published_a_document_mutation(&receipt), "the history edit needs one committed document mutation");
    let target = app.0.stores.store.mutation_ops().expect("committed mutation log").last().expect("the committed step").mutation_id.0.clone();
    action(&mut app, semio_framework::history_edit::HISTORY_EDIT_BEGIN_ACTION_ID, Some(&DslValue::object([(semio_framework::history_edit::HISTORY_EDIT_ARG_MUTATION_ID.into(), DslValue::String(target))])));
    assert!(app.0.time_travel.editor().is_some(), "the history edit freezes the document");
    let pack = context::demonstrator_contributions_pack();
    let press = DslValue::object([("json".into(), DslValue::String(installable_contributions(&pack, PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES))), (semio_plugin::SCRUB_GESTURE_ARG.into(), DslValue::String("frozen-press".into()))]);
    let failure = context::contributions_command(&mut app, press).expect_err("a frozen document refuses the scrub-tagged host press");
    assert!(format!("{failure:?}").contains("timeTravel.frozen"), "the refusal is the frozen-press fault: {failure:?}");
    app.1.retire_failure(failure);
    assert!(app.0.tools.original_scrub_dispatch.is_none(), "the frozen tool dispatch shell retires with its refusal");
    assert!(app.0.tools.original_emission_receipt.is_none() && app.0.tools.original_emission_result.is_none(), "the refused press leaves no emission handoff behind");
    action(&mut app, semio_framework::history_edit::HISTORY_EDIT_EXIT_ACTION_ID, None);
    assert!(app.0.time_travel.editor().is_none(), "the history edit exits");
    let installed = context::install_contributions(&mut app, pack);
    assert!(installed.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Config), "the next host command still installs after the frozen press");
    assert!(app.0.tools.original_scrub_dispatch.is_none() && PluginApp::maintenance_terminal_is_empty(&app.0), "no host-action owner lingers for maintenance");
}
//#endregion 🧩️HostContributionsOutputCap

//#region 🧱️ContributionDeliveryUnits
/// 🧱️ Bounded Store units preserve all four extension catalogs in host order.
#[test]
fn the_four_shipped_extensions_install_as_successive_bounded_units() {
    let pack = context::demonstrator_contributions_pack();
    let delivery = split_contribution_units(&pack, semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES);
    assert!(delivery.refused.is_empty());
    assert!(delivery.units.len() > 1, "{} bytes cannot travel as one command", pack.len());
    let mut config = Process3dConfig::default();
    let mut installed = 0usize;
    for (index, unit) in delivery.units.iter().enumerate() {
        let mutation = if index == 0 {
            Process3dConfigMutation::SetContributions(Process3dConfigSetContributions { json: unit.clone() })
        } else {
            Process3dConfigMutation::AddContributions(Process3dConfigAddContributions { json: unit.clone() })
        };
        config = prepare_process3d_config(&config, &mutation).expect("a bounded catalog unit prepares").0;
        installed += semio_framework::parse_contributions(unit).len();
        let roster: usize = config.workshop_catalog.iter().map(|stored| semio_framework::parse_contributions(stored.as_str()).len()).sum();
        assert_eq!(roster, installed, "unit {index} extends the installed roster");
        assert!(workshop_catalog_bytes(&config.workshop_catalog).unwrap() <= PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES);
    }
    let ids: Vec<String> = installed_catalogs(&config.workshop_catalog).iter().map(|catalog| catalog.catalog_id().to_string()).collect();
    assert_eq!(ids, ["wood", "concrete", "metal", "robotic"]);
}

/// 🔁️ LAW: a new run replaces what an earlier run installed (unit `0` opens it), and extending an empty roster keeps just the unit.
#[test]
fn a_new_unit_run_replaces_the_previous_roster() {
    let pack = context::demonstrator_contributions_pack();
    let delivery = split_contribution_units(&pack, semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES);
    let mut app = context::unseeded_app_with_registry();
    context::install_contributions(&mut app, delivery.units[0].clone());
    let first = app.rendered_config().workshop_catalog.clone();
    context::install_contributions(&mut app, delivery.units[1].clone());
    assert_eq!(app.rendered_config().workshop_catalog, [SharedUtf8::from(delivery.units[1].as_str())]);
    assert_ne!(first, app.rendered_config().workshop_catalog);
}

/// 🚧️ LAW: a single contribution above the command cap is refused by name with a notice in English and German — never dropped silently —
/// while the other contributions still install.
#[test]
fn an_oversize_single_contribution_is_refused_with_a_localized_notice() {
    let mut entries: Vec<serde_json::Value> = serde_json::from_str(&context::demonstrator_contributions_pack()).expect("pack is a JSON array");
    let mut giant = entries.iter().find(|entry| entry["topicContribution"]["topic"] == "process.machines").cloned().expect("a machines contribution");
    giant["pluginId"] = "giant-extension".into();
    giant["topicContribution"]["payload"]["machinesJson"] = "x".repeat(semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES).into();
    entries.push(giant);
    let pack = serde_json::to_string(&entries).unwrap();
    let delivery = split_contribution_units(&pack, semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES);
    assert_eq!(delivery.refused.len(), 1);
    assert_eq!(delivery.refused[0].extension, "giant-extension");
    let delivered: usize = delivery.units.iter().map(|unit| semio_framework::parse_contributions(unit).len()).sum();
    assert_eq!(delivered, entries.len() - 1, "every other contribution is still delivered");

    let refusal = &delivery.refused[0];
    let fault = contribution_refusal_fault(refusal, semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES);
    assert_eq!(fault.code.as_str(), "process3d.contributions.too-large");
    assert!(fault.message.contains("giant-extension"), "{}", fault.message);
    let (_, label) = process3d_fault_notices().iter().find(|(code, _)| *code == "process3d.contributions.too-large").expect("the notice is declared");
    let german = label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De).to_string();
    assert!(german.contains("{extension}") && german.contains("Erweiterung"), "{german}");

    let oversize_unit = serde_json::to_string(&entries[entries.len() - 1..]).unwrap();
    assert_eq!(contribution_refusals(&oversize_unit, semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES).len(), 1);
}

/// 🌍️ LAW (language-agnostic): the Rust splitter cuts the shared fixture exactly like the TypeScript `splitContributionsPack`.
#[test]
fn the_unit_splitter_matches_the_shared_delivery_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🧾️contributions-json/🧪️tests/🧫️fixtures/🔣️.json")).expect("delivery fixture");
    for law in fixture["cases"].as_array().unwrap() {
        let texts: Vec<String> = law["entries"].as_array().unwrap().iter().map(|entry| {
            let [plugin, topic, fill, count] = entry.as_array().unwrap().as_slice() else { panic!("entry row") };
            serde_json::json!({"pluginId": plugin, "topicContribution": {"topic": topic, "payload": {"pad": fill.as_str().unwrap().repeat(count.as_u64().unwrap() as usize)}}}).to_string()
        }).collect();
        let delivery = split_contribution_units(&format!("[{}]", texts.join(",")), law["cap"].as_u64().unwrap() as usize);
        let expected: Vec<String> = law["units"].as_array().unwrap().iter().map(|unit| format!("[{}]", unit.as_array().unwrap().iter().map(|index| texts[index.as_u64().unwrap() as usize].clone()).collect::<Vec<_>>().join(","))).collect();
        assert_eq!(delivery.units, expected, "{}", law["name"]);
        let refused: Vec<&str> = delivery.refused.iter().map(|refusal| refusal.extension.as_str()).collect();
        assert_eq!(refused, law["refused"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>(), "{}", law["name"]);
    }
}
//#endregion 🧱️ContributionDeliveryUnits
