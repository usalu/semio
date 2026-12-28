//! 🧩️ Published Process3d extensions installed and exercised through the mounted workshop.

use crate::context::{self, published_a_document_mutation, settled_action};
use semio_framework::DslValue;
use semio_plugin::PluginApp;
use semio_s_artifact_process_process3d_kit::{SharedUtf8, catalog_machine, installable_contributions, PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES, PROCESS_3D_PLAY_APP_ID};
use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe, Process3dSnapshot, ProcessMeasure, WorkingSolid, WorkshopMachine};
use semio_s_artifact_process_process3d_panels::workshop::PROCESS_3D_PLAY_BODY_WORKSHOP;
include!("../../../../../🧰️kit/🧪️tests/🔧️capability-recipes/🧩️law/🦀️.rs");



/// 🧱️ The DSL tag of a stock material key: the document text spells enum tags in kebab case.
fn dsl_material(key: &str) -> String {
    key.chars().flat_map(|c| if c.is_ascii_uppercase() { vec!['-', c.to_ascii_lowercase()] } else { vec![c] }).collect()
}

/// 🧩️ The published extension descriptors deliver the same machines the editor installs.
#[test]
fn shipped_extension_descriptors_deliver_installable_machines() {
    let (pack, expected) = shipped_extension_inputs();
    let distilled = installable_contributions(&pack, PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES);
    assert_eq!(semio_framework::parse_contributions(&distilled).len(), 4);
    let mut app = context::unseeded_app_with_registry();
    let receipt = context::install_contributions(&mut app, pack);
    assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Config));
    let stock_id = app.snapshot().expect("document").stock_id.clone();
    for (field, value) in [("width", 0.2), ("depth", 0.2), ("height", 0.05)] {
        let args = DslValue::object([("target".into(), DslValue::String(stock_id.clone())), ("field".into(), DslValue::String(field.into())), ("value".into(), DslValue::float(value))]);
        settled_action(&mut app, "patchInspector", Some(&args));
    }
    assert_eq!(app.snapshot().expect("document").stock_payload.solid, WorkingSolid::Box { width: 0.2, depth: 0.2, height: 0.05 });
    for (catalog_id, machines) in expected {
        let available = machines.iter().find(|machine| !machine.capabilities.is_empty()).expect("machine with a capability").clone();
        for mut machine in machines {
            let installed = catalog_machine(&[SharedUtf8::from(distilled.as_str())], catalog_id, &machine.id).expect("extension machine is installable");
            machine.catalog_id = Some(catalog_id.into());
            assert_eq!(installed, machine, "{catalog_id} payload differs from the installed machine");
        }
        if app.snapshot().expect("document").workshop.machines.iter().any(|existing| existing.id == available.id) {
            let args = DslValue::object([("id".into(), DslValue::String(available.id.clone()))]);
            assert!(published_a_document_mutation(&settled_action(&mut app, "removeWorkshopMachine", Some(&args)).1));
        }
        let args = DslValue::object([("catalogId".into(), DslValue::String(catalog_id.into())), ("machineId".into(), DslValue::String(available.id.clone()))]);
        assert!(published_a_document_mutation(&settled_action(&mut app, "addWorkshopMachine", Some(&args)).1));
        let mut expected_machine = available.clone();
        expected_machine.catalog_id = Some(catalog_id.into());
        assert_eq!(app.snapshot().expect("document").workshop.machines.iter().find(|machine| machine.id == available.id), Some(&expected_machine));
        let capability = &available.capabilities[0];
        let args = DslValue::object([("machineId".into(), DslValue::String(available.id.clone())), ("capabilityId".into(), DslValue::String(capability.id.clone()))]);
        if catalog_id == "wood" {
            let height = |value| DslValue::object([("target".into(), DslValue::String(stock_id.clone())), ("field".into(), DslValue::String("height".into())), ("value".into(), DslValue::float(value))]);
            assert!(published_a_document_mutation(&settled_action(&mut app, "patchInspector", Some(&height(0.2))).1));
            let before = app.snapshot().expect("document").step_payloads.len();
            let meta = semio_plugin::artifact_app_laws::meta("local");
            let address = semio_framework::manifest::CommandAddress {
                owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "process".into(), app_id: semio_s_artifact_process_process3d_kit::PROCESS_3D_PLAY_CONTROLLER_ID.into() },
                command_id: "addStep".into(),
            };
            let cx = app.1.cx();
            semio_framework_job::testkit::issue_initiating_event(cx, semio_plugin::artifact_app_laws::OriginalFixtureCaller::event_stock()).expect("fund the command event");
            let admission = ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args.clone()), None, &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), cx, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close));
            let outcome = match admission {
                Err(fault) => format!("{fault:?}"),
                Ok(admitted) => match ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx())) {
                    Err(fault) => format!("{fault:?}"),
                    Ok(result) => {
                        let settled = ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()));
                        format!("{result:?} {:?}", settled.err())
                    }
                },
            };
            assert!(outcome.contains("process3d.capability.stock-limit"), "expected stock-limit refusal: {outcome}");
            assert_eq!(app.snapshot().expect("document").step_payloads.len(), before);
            assert!(published_a_document_mutation(&settled_action(&mut app, "patchInspector", Some(&height(0.05))).1));
        }
        assert!(published_a_document_mutation(&settled_action(&mut app, "addStep", Some(&args)).1));
        let snapshot = app.snapshot().expect("document");
        let (index, step) = snapshot.step_payloads.iter().enumerate().find(|(_, step)| step.origin.as_ref().is_some_and(|origin| origin.machine_id == available.id && origin.capability_id == capability.id)).expect("catalog step");
        let mut expected = step.clone();
        let ProcessMeasure::Cut { tool, .. } = &mut expected.measure else { panic!("expected a catalog cut") };
        let (field, size) = match tool {
            WorkingSolid::Cylinder { height, .. } => ("height", height),
            WorkingSolid::Box { width, .. } => ("width", width),
            _ => panic!("expected an analytic catalog tool"),
        };
        *size *= 0.75;
        let edit = DslValue::object([("target".into(), DslValue::String(step.id.clone())), ("field".into(), DslValue::String(field.into())), ("value".into(), DslValue::float(*size))]);
        assert!(published_a_document_mutation(&settled_action(&mut app, "patchInspector", Some(&edit)).1));
        assert_eq!(app.snapshot().expect("edited document").step_payloads[index], expected);
        assert!(!published_a_document_mutation(&settled_action(&mut app, "patchInspector", Some(&edit)).1));
    }
    let before = app.snapshot().expect("document before uninstall");
    context::install_contributions(&mut app, "[]".into());
    assert!(catalog_machine(&[], "wood", "circularSaw").is_none());
    let rendered = context::render(&mut app, PROCESS_3D_PLAY_BODY_WORKSHOP);
    assert!(!rendered.contains("process3d-play-workshop.catalog.wood"), "the removed provider no longer appears in the mounted catalog");
    let after = app.snapshot().expect("document after uninstall");
    assert_eq!(after.workshop, before.workshop);
    assert_eq!(after.step_payloads, before.step_payloads);
    let args = DslValue::object([("id".into(), DslValue::String("circularSaw".into()))]);
    assert!(published_a_document_mutation(&settled_action(&mut app, "removeWorkshopMachine", Some(&args)).1));
    let args = DslValue::object([("catalogId".into(), DslValue::String("wood".into())), ("machineId".into(), DslValue::String("circularSaw".into()))]);
    assert!(!published_a_document_mutation(&settled_action(&mut app, "addWorkshopMachine", Some(&args)).1));
    assert!(!app.snapshot().expect("document").workshop.machines.iter().any(|machine| machine.id == "circularSaw"));
}

/// 🪚️ One pointer station authors a validated horizontal steel-band cut.
#[test]
fn horizontal_band_installed_one_click_and_refusals() {
    use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::replay_tree;
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;

    let fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::HORIZONTAL_BAND).unwrap();
    let [min,max]:[[f64;3];2]=[serde_json::from_value(fixture["stock"]["min"].clone()).unwrap(),serde_json::from_value(fixture["stock"]["max"].clone()).unwrap()];
    let dimensions:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);
    let (pack,_)=shipped_extension_inputs();
    let mut app=context::unseeded_app_with_registry();
    let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).expect("document");
    let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=mild-steel ",1);
    assert_ne!(dsl,boot.dsl);
    let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};
    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).expect("steel document");
    context::install_contributions(&mut app,pack);
    for step in app.snapshot().expect("document").step_payloads {
        settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));
    }
    let stock=app.snapshot().expect("document").stock_id.clone();
    for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip([dimensions[0],dimensions[1],dimensions[2],0.0,0.0,0.0]) {
        let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);
        settled_action(&mut app,"patchInspector",Some(&args));
    }
    if app.snapshot().expect("workshop").workshop.machines.iter().any(|m|m.id=="metalBandSaw") {
        settled_action(&mut app,"removeWorkshopMachine",Some(&DslValue::object([("id".into(),DslValue::String("metalBandSaw".into()))])));
    }
    let install=DslValue::object([("catalogId".into(),DslValue::String("metal".into())),("machineId".into(),DslValue::String("metalBandSaw".into()))]);
    assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&install)).1));
    let installed=app.snapshot().expect("installed workshop");
    let cap=installed.workshop.machines.iter().find(|m|m.id=="metalBandSaw").unwrap().capabilities.iter().find(|c|c.id=="bandCut").unwrap();
    let MeasureRecipe::HorizontalBandCrosscut {kerf,blade_width,throat_depth,max_cut_height,minimum_clamp_length,minimum_offcut_length,approach_clearance}= &cap.recipe else {panic!("installed horizontal band recipe")};
    let throat_rule=|width,depth| {
        let context=semio_s_artifact_process_process3d_inferences::ValidationContext {stock_width:width,stock_depth:depth,stock_height:0.05,placement:None};
        semio_s_artifact_process_process3d_inferences::evaluate_capability(cap,&context).into_iter().find(|outcome|outcome.rule_id=="stockWidth").expect("installed throat rule").passed
    };
    assert!(throat_rule(0.4,0.08),"a long bar within the Y throat must pass");
    assert!(!throat_rule(0.08,0.4),"a bar exceeding the Y throat must fail");

    let bindings=[(kerf,"kerf"),(blade_width,"bladeWidth"),(throat_depth,"throatDepth"),(max_cut_height,"maxCutHeight"),(minimum_clamp_length,"minimumClampLength"),(minimum_offcut_length,"minimumOffcutLength"),(approach_clearance,"approachClearance")];
    let mut actual=[0.0;7];
    for (index,(id,key)) in bindings.into_iter().enumerate() {
        let param=cap.parameters.iter().find(|p|&p.id==id).expect("bound parameter");
        let requested=fixture["machine"][key].as_f64().unwrap();
        let value=if requested>=param.min && requested<=param.max {requested}else{param.value};
        actual[index]=value;
        let args=DslValue::object([("target".into(),DslValue::String("machine:metalBandSaw".into())),("field".into(),DslValue::String(format!("bandCut.{id}"))),("value".into(),DslValue::String(value.to_string()))]);
        settled_action(&mut app,"patchInspector",Some(&args));
    }
    let fixture_station=fixture["cut"]["x"].as_f64().unwrap()-min[0];
    assert!(actual[2]>=dimensions[1] && actual[3]>=dimensions[2] && fixture_station-actual[0]/2.0>=actual[4] && dimensions[0]-fixture_station-actual[0]/2.0>=actual[5],"fixture is outside installed ratings");
    let args=DslValue::object([("machineId".into(),DslValue::String("metalBandSaw".into())),("capabilityId".into(),DslValue::String("bandCut".into()))]);
    let before=app.snapshot().expect("before").step_payloads.len();
    let meta=semio_plugin::artifact_app_laws::meta("local");
    let address=semio_framework::manifest::CommandAddress {owner:semio_framework::manifest::CommandOwnerAddress::App {plugin_id:"process".into(),app_id:semio_s_artifact_process_process3d_kit::PROCESS_3D_PLAY_CONTROLLER_ID.into()},command_id:"addStep".into()};
    let cx=app.1.cx();
    semio_framework_job::testkit::issue_initiating_event(cx,semio_plugin::artifact_app_laws::OriginalFixtureCaller::event_stock()).expect("fund event");
    let admitted=::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0,&address,Some(args),None,&meta,&mut semio_plugin::artifact_app_laws::fixture_identity(),cx,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close));
    let result=match admitted {
        Err(fault)=>format!("{fault:?}"),
        Ok(admitted)=>match ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0,admitted,app.1.cx())) {
            Err(fault)=>format!("{fault:?}"),
            Ok(result)=>format!("{result:?} {:?}",::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0,meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).err()),
        },
    };
    assert!(result.contains("process3d.band.station-required"),"{result}");
    assert_eq!(app.snapshot().expect("unchanged").step_payloads.len(),before);
    let arm=||Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:"metalBandSaw".into(),capability_id:"bandCut".into(), piece_id: None });
    let click=|app:&mut context::Process3dApp,position| {
        let command=Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position});
        published_a_document_mutation(&context::settled_dispatch_with_utility(app,command,PLACE_CAPABILITY_UTILITY).1)
    };
    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,arm()).1));
    let invalid=[dimensions[0]/2.0-actual[5]/2.0,0.0,dimensions[2]/2.0];
    assert!(!click(&mut app,invalid),"insufficient offcut must not publish");
    assert_eq!(app.snapshot().expect("unchanged").step_payloads.len(),before);
    let station=fixture["cut"]["x"].as_f64().unwrap()-(min[0]+max[0])/2.0;
    assert!(click(&mut app,[station,0.0,dimensions[2]/2.0]),"valid station must publish");
    let after=app.snapshot().expect("band step");
    let step=after.step_payloads.last().expect("band step");
    assert!(matches!(&step.measure,ProcessMeasure::HorizontalBandCrosscut {station:placed,..} if (*placed-station).abs()<1e-12));
    let scene=process_working_scene_from_snapshot(&after);
    let mut replay=semio_s_artifact_process_process3d_inferences::ProcessKernelReplay::new();
    let tree=replay_tree(&mut replay,&scene,None).expect("replay");
    tree.require_no_failure().expect("two valid output pieces");
    let mut volumes:Vec<_>=tree.leaves().map(|piece|piece.volume).collect();volumes.sort_by(f64::total_cmp);
    assert_eq!(volumes.len(),2);
    let expected_total=dimensions[0]*dimensions[1]*dimensions[2]-actual[0]*dimensions[1]*dimensions[2];
    assert!((volumes.iter().sum::<f64>()-expected_total).abs()<1e-10);
}

/// ⛓️ The installed chain family authors one complete bar crosscut by a world pick.
#[test]
fn chain_bar_installed_one_click_and_refusals() {
    use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe,ChainBarFamily};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;

    let fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::CHAIN_SAW_SQUARE_CUT).unwrap();
    for (case_id,catalog,machine,capability,material,family) in [
        ("timber-pass","wood","chainSaw","roughCut","timber",ChainBarFamily::Timber),
        ("concrete-pass","concrete","diamondChainSaw","chainCut","concrete",ChainBarFamily::DiamondConcrete),
    ] {
        let case=fixture["cases"].as_array().unwrap().iter().find(|c|c["id"]==case_id).unwrap();
        let [min,max]:[[f64;3];2]=[serde_json::from_value(case["stock"]["min"].clone()).unwrap(),serde_json::from_value(case["stock"]["max"].clone()).unwrap()];
        let dimensions:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);
        let (pack,_)=shipped_extension_inputs();
        let mut app=context::unseeded_app_with_registry();
        let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).expect("document");
        let dsl=boot.dsl.replacen("stock-payload=",&format!("stock-payload=material={} ", dsl_material(material)),1);assert_ne!(dsl,boot.dsl);
        let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};
        ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).expect("stock document");
        context::install_contributions(&mut app,pack);
        for step in app.snapshot().expect("document").step_payloads {
            settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));
        }
        let stock=app.snapshot().expect("document").stock_id.clone();
        for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip([dimensions[0],dimensions[1],dimensions[2],0.0,0.0,0.0]) {
            let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);
            settled_action(&mut app,"patchInspector",Some(&args));
        }
        if app.snapshot().expect("workshop").workshop.machines.iter().any(|m|m.id==machine) {
            settled_action(&mut app,"removeWorkshopMachine",Some(&DslValue::object([("id".into(),DslValue::String(machine.into()))])));
        }
        let install=DslValue::object([("catalogId".into(),DslValue::String(catalog.into())),("machineId".into(),DslValue::String(machine.into()))]);
        assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&install)).1));
        let snapshot=app.snapshot().expect("installed workshop");
        let cap=snapshot.workshop.machines.iter().find(|m|m.id==machine).unwrap().capabilities.iter().find(|c|c.id==capability).unwrap();
        let MeasureRecipe::ChainBarCrosscut {family:installed_family,..}=&cap.recipe else {panic!("installed chain recipe")};
        assert_eq!(*installed_family,family);
        let before=snapshot.step_payloads.len();
        let args=DslValue::object([("machineId".into(),DslValue::String(machine.into())),("capabilityId".into(),DslValue::String(capability.into()))]);
        let meta=semio_plugin::artifact_app_laws::meta("local");
        let address=semio_framework::manifest::CommandAddress {owner:semio_framework::manifest::CommandOwnerAddress::App {plugin_id:"process".into(),app_id:semio_s_artifact_process_process3d_kit::PROCESS_3D_PLAY_CONTROLLER_ID.into()},command_id:"addStep".into()};
        let cx=app.1.cx();semio_framework_job::testkit::issue_initiating_event(cx,semio_plugin::artifact_app_laws::OriginalFixtureCaller::event_stock()).expect("fund event");
        let admitted=::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0,&address,Some(args),None,&meta,&mut semio_plugin::artifact_app_laws::fixture_identity(),cx,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close));
        let result=match admitted {Err(fault)=>format!("{fault:?}"),Ok(admitted)=>match ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0,admitted,app.1.cx())) {Err(fault)=>format!("{fault:?}"),Ok(result)=>format!("{result:?} {:?}",::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0,meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).err())}};
        assert!(result.contains("process3d.chain.station-required"),"{result}");
        assert_eq!(app.snapshot().expect("unchanged").step_payloads.len(),before);
        let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:machine.into(),capability_id:capability.into(), piece_id: None });
        assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,arm).1));
        let click=|app:&mut context::Process3dApp,position| {
            let command=Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position});
            published_a_document_mutation(&context::settled_dispatch_with_utility(app,command,PLACE_CAPABILITY_UTILITY).1)
        };
        assert!(!click(&mut app,[0.0,dimensions[1]/2.0,dimensions[2]/2.0]),"edge station must be refused");
        assert_eq!(app.snapshot().expect("unchanged").step_payloads.len(),before);
        let station=case["station"].as_f64().unwrap()-(min[1]+max[1])/2.0;
        assert!(click(&mut app,[0.0,station,dimensions[2]/2.0]),"valid station must publish");
        let after=app.snapshot().expect("chain step");let step=after.step_payloads.last().expect("chain step");
        let ProcessMeasure::ChainBarCrosscut {family:placed_family,kerf,station:placed,..}=&step.measure else {panic!("chain cut")};
        assert_eq!(*placed_family,family);assert!((*placed-station).abs()<1e-12);
        let expected=dimensions[0]*dimensions[1]*dimensions[2]-dimensions[0]**kerf*dimensions[2];
        let scene=process_working_scene_from_snapshot(&after);let mut replay=ProcessKernelReplay::new();
        let tree=replay_tree(&mut replay,&scene,None).expect("replay");tree.require_no_failure().expect("valid cut");
        let pieces:Vec<_>=tree.leaves().collect();assert_eq!(pieces.len(),2);
        assert!((pieces.iter().map(|p|p.volume).sum::<f64>()-expected).abs()<1e-10);
    }
}

/// 💎️ One selected concrete face station authors a complete physical wire split.
#[test]
fn diamond_wire_installed_one_click_and_edge_refusal() {
    use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
    let fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::DIAMOND_WIRE_SQUARE_CUT).unwrap();
    let [min,max]:[[f64;3];2]=[serde_json::from_value(fixture["stock"]["min"].clone()).unwrap(),serde_json::from_value(fixture["stock"]["max"].clone()).unwrap()];
    let dimensions:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);
    let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();
    let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).expect("document");
    let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=concrete ",1);assert_ne!(dsl,boot.dsl);
    let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};
    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).expect("concrete document");
    context::install_contributions(&mut app,pack);
    for step in app.snapshot().expect("document").step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
    let stock=app.snapshot().expect("document").stock_id.clone();
    for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip([dimensions[0],dimensions[1],dimensions[2],0.0,0.0,0.0]) {
        let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);
        settled_action(&mut app,"patchInspector",Some(&args));
    }
    if app.snapshot().expect("workshop").workshop.machines.iter().any(|m|m.id=="wireSaw") {
        settled_action(&mut app,"removeWorkshopMachine",Some(&DslValue::object([("id".into(),DslValue::String("wireSaw".into()))])));
    }
    let install=DslValue::object([("catalogId".into(),DslValue::String("concrete".into())),("machineId".into(),DslValue::String("wireSaw".into()))]);
    assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&install)).1));
    let snapshot=app.snapshot().expect("installed workshop");
    let cap=snapshot.workshop.machines.iter().find(|m|m.id=="wireSaw").unwrap().capabilities.iter().find(|c|c.id=="wireCut").unwrap();
    assert!(matches!(cap.recipe,MeasureRecipe::DiamondWireCrosscut {..}));
    let before=snapshot.step_payloads.len();
    let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:"wireSaw".into(),capability_id:"wireCut".into(), piece_id: None });
    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,arm).1));
    let click=|app:&mut context::Process3dApp,position| {
        let command=Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position});
        published_a_document_mutation(&context::settled_dispatch_with_utility(app,command,PLACE_CAPABILITY_UTILITY).1)
    };
    assert!(!click(&mut app,[dimensions[0]/2.0,0.0,dimensions[2]/2.0]),"edge station must be refused");
    assert_eq!(app.snapshot().expect("unchanged").step_payloads.len(),before);
    let station=fixture["rig"]["station"].as_f64().unwrap()-(min[0]+max[0])/2.0;
    assert!(click(&mut app,[station,0.0,dimensions[2]/2.0]),"valid station must publish");
    let after=app.snapshot().expect("wire step");
    let ProcessMeasure::DiamondWireCrosscut {wire_diameter,station:placed,..}=&after.step_payloads.last().expect("wire step").measure else {panic!("wire cut")};
    assert!((*placed-station).abs()<1e-12);
    let expected=dimensions[0]*dimensions[1]*dimensions[2]-*wire_diameter*dimensions[1]*dimensions[2];
    let scene=process_working_scene_from_snapshot(&after);let mut replay=ProcessKernelReplay::new();
    let tree=replay_tree(&mut replay,&scene,None).expect("replay");tree.require_no_failure().expect("valid split");
    let pieces:Vec<_>=tree.leaves().collect();assert_eq!(pieces.len(),2);
    assert!((pieces.iter().map(|p|p.volume).sum::<f64>()-expected).abs()<1e-10);
}

/// 💎️ One selected steel face station authors a complete square cold saw split.
#[test]
fn cold_saw_installed_one_click_and_edge_refusal() {
    use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
    let fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::COLD_SAW_SQUARE_CUT).unwrap();
    let [min,max]:[[f64;3];2]=[serde_json::from_value(fixture["stock"]["min"].clone()).unwrap(),serde_json::from_value(fixture["stock"]["max"].clone()).unwrap()];
    let dimensions:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);
    let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();
    let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).expect("document");
    let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=mild-steel ",1);assert_ne!(dsl,boot.dsl);
    let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};
    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).expect("concrete document");
    context::install_contributions(&mut app,pack);
    for step in app.snapshot().expect("document").step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
    let stock=app.snapshot().expect("document").stock_id.clone();
    for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip([dimensions[0],dimensions[1],dimensions[2],0.0,0.0,0.0]) {
        let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);
        settled_action(&mut app,"patchInspector",Some(&args));
    }
    if app.snapshot().expect("workshop").workshop.machines.iter().any(|m|m.id=="coldSaw") {
        settled_action(&mut app,"removeWorkshopMachine",Some(&DslValue::object([("id".into(),DslValue::String("coldSaw".into()))])));
    }
    let install=DslValue::object([("catalogId".into(),DslValue::String("metal".into())),("machineId".into(),DslValue::String("coldSaw".into()))]);
    assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&install)).1));
    let snapshot=app.snapshot().expect("installed workshop");
    let cap=snapshot.workshop.machines.iter().find(|m|m.id=="coldSaw").unwrap().capabilities.iter().find(|c|c.id=="coldCut").unwrap();
    assert!(matches!(cap.recipe,MeasureRecipe::ColdSawCrosscut {..}));
    let before=snapshot.step_payloads.len();
    let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:"coldSaw".into(),capability_id:"coldCut".into(), piece_id: None });
    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,arm).1));
    let click=|app:&mut context::Process3dApp,position| {
        let command=Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position});
        published_a_document_mutation(&context::settled_dispatch_with_utility(app,command,PLACE_CAPABILITY_UTILITY).1)
    };
    assert!(!click(&mut app,[0.0,dimensions[1]/2.0,dimensions[2]/2.0]),"edge station must be refused");
    assert_eq!(app.snapshot().expect("unchanged").step_payloads.len(),before);
    let station=fixture["cut"]["station"].as_f64().unwrap()-(min[1]+max[1])/2.0;
    assert!(click(&mut app,[0.0,station,dimensions[2]/2.0]),"valid station must publish");
    let after=app.snapshot().expect("cold saw step");
    let ProcessMeasure::ColdSawCrosscut {kerf,station:placed,..}=&after.step_payloads.last().expect("cold saw step").measure else {panic!("cold saw cut")};
    assert!((*placed-station).abs()<1e-12);
    let expected=dimensions[0]*dimensions[1]*dimensions[2]-*kerf*dimensions[0]*dimensions[2];
    let scene=process_working_scene_from_snapshot(&after);let mut replay=ProcessKernelReplay::new();
    let tree=replay_tree(&mut replay,&scene,None).expect("replay");tree.require_no_failure().expect("valid split");
    let pieces:Vec<_>=tree.leaves().collect();assert_eq!(pieces.len(),2);
    assert!((pieces.iter().map(|p|p.volume).sum::<f64>()-expected).abs()<1e-10);
}

/// 🪚️ Installed table rip routes the ordinary pointer and explicit command through the same admission.
#[test]
fn table_rip_installed_pointer_and_direct_command() {
    use semio_s_artifact_process_process3d_commands::{world::{place_capability,world_pointer_down},step::add_table_rip};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
    let fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::TABLE_RIP_CUT).unwrap();
    let case=&fixture["cases"][0];let [min,max]:[[f64;3];2]=serde_json::from_value(case["stock"].clone()).unwrap();
    let dimensions:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();
    let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).expect("document");let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=timber ",1);assert_ne!(dsl,boot.dsl);
    let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).expect("timber document");
    context::install_contributions(&mut app,pack);
    for step in app.snapshot().expect("document").step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
    let stock=app.snapshot().expect("document").stock_id.clone();
    for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip([dimensions[0],dimensions[1],dimensions[2],0.0,0.0,0.0]) {let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);settled_action(&mut app,"patchInspector",Some(&args));}
    if app.snapshot().expect("workshop").workshop.machines.iter().any(|m|m.id=="tableSaw") {settled_action(&mut app,"removeWorkshopMachine",Some(&DslValue::object([("id".into(),DslValue::String("tableSaw".into()))])));}
    let install=DslValue::object([("catalogId".into(),DslValue::String("wood".into())),("machineId".into(),DslValue::String("tableSaw".into()))]);
    assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&install)).1));
    let snapshot=app.snapshot().expect("installed workshop");let cap=snapshot.workshop.machines.iter().find(|m|m.id=="tableSaw").unwrap().capabilities.iter().find(|c|c.id=="rip").unwrap();assert!(matches!(cap.recipe,MeasureRecipe::TableRip {..}));
    let before=snapshot.step_payloads.len();let station=case["station"].as_f64().unwrap()-(min[1]+max[1])*0.5;let position=[0.0,station,dimensions[2]*0.5];
    let direct=|position|Process3dCommand::AddTableRip(add_table_rip::AddTableRip {machine_id:"tableSaw".into(),capability_id:"rip".into(),position});
    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,direct([0.0,dimensions[1]*0.5,position[2]])).1));
    let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:"tableSaw".into(),capability_id:"rip".into(), piece_id: None });assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,arm).1));
    let click=|app:&mut context::Process3dApp,position|published_a_document_mutation(&context::settled_dispatch_with_utility(app,Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position}),PLACE_CAPABILITY_UTILITY).1);
    assert!(!click(&mut app,[0.0,dimensions[1]*0.5,position[2]]));assert_eq!(app.snapshot().expect("unchanged").step_payloads.len(),before);
    assert!(click(&mut app,position),"ordinary pointer publishes a valid rip");
    let after=app.snapshot().expect("rip");let step=after.step_payloads.last().unwrap();let ProcessMeasure::TableRip {kerf,station:placed,..}=&step.measure else {panic!("rip measure")};assert!((*placed-station).abs()<1e-12);
    let expected=dimensions[0]*dimensions[1]*dimensions[2]-dimensions[0]**kerf*dimensions[2];let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&process_working_scene_from_snapshot(&after),None).unwrap();tree.require_no_failure().unwrap();let pieces:Vec<_>=tree.leaves().collect();assert_eq!(pieces.len(),2);assert!((pieces.iter().map(|p|p.volume).sum::<f64>()-expected).abs()<1e-10);
    settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id.clone()))])));
    assert!(published_a_document_mutation(&context::settled_dispatch(&mut app,direct(position)).1),"direct command publishes the same valid rip");
}

/// 💎️ One selected timber face station authors a complete square circular saw split.
#[test]
fn circular_installed_one_click_and_edge_refusal() {
    use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
    let fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::HANDHELD_CIRCULAR_CROSSCUT).unwrap();
    let sample=&fixture["cases"][0];
    let [min,max]:[[f64;3];2]=serde_json::from_value(sample["stock"].clone()).unwrap();
    let dimensions:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);
    let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();
    let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).expect("document");
    let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=timber ",1);assert_ne!(dsl,boot.dsl);
    let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};
    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).expect("concrete document");
    context::install_contributions(&mut app,pack);
    for step in app.snapshot().expect("document").step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
    let stock=app.snapshot().expect("document").stock_id.clone();
    for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip([dimensions[0],dimensions[1],dimensions[2],0.0,0.0,0.0]) {
        let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);
        settled_action(&mut app,"patchInspector",Some(&args));
    }
    if app.snapshot().expect("workshop").workshop.machines.iter().any(|m|m.id=="circularSaw") {
        settled_action(&mut app,"removeWorkshopMachine",Some(&DslValue::object([("id".into(),DslValue::String("circularSaw".into()))])));
    }
    let install=DslValue::object([("catalogId".into(),DslValue::String("wood".into())),("machineId".into(),DslValue::String("circularSaw".into()))]);
    assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&install)).1));
    let snapshot=app.snapshot().expect("installed workshop");
    let cap=snapshot.workshop.machines.iter().find(|m|m.id=="circularSaw").unwrap().capabilities.iter().find(|c|c.id=="crosscut").unwrap();
    assert!(matches!(cap.recipe,MeasureRecipe::CircularCrosscut {..}));
    let before=snapshot.step_payloads.len();
    let missing=DslValue::object([("machineId".into(),DslValue::String("circularSaw".into())),("capabilityId".into(),DslValue::String("crosscut".into()))]);
    assert!(!published_a_document_mutation(&settled_action(&mut app,"addStep",Some(&missing)).1),"direct command requires a station");
    let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:"circularSaw".into(),capability_id:"crosscut".into(), piece_id: None });
    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,arm).1));
    let click=|app:&mut context::Process3dApp,position| {
        let command=Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position});
        published_a_document_mutation(&context::settled_dispatch_with_utility(app,command,PLACE_CAPABILITY_UTILITY).1)
    };
    assert!(!click(&mut app,[dimensions[0]/2.0,0.0,dimensions[2]/2.0]),"edge station must be refused");
    assert_eq!(app.snapshot().expect("unchanged").step_payloads.len(),before);
    let station=sample["station"].as_f64().unwrap()-(min[0]+max[0])/2.0;
    assert!(click(&mut app,[station,0.0,dimensions[2]/2.0]),"valid station must publish");
    let after=app.snapshot().expect("circular saw step");
    let ProcessMeasure::CircularCrosscut {kerf,station:placed,..}=&after.step_payloads.last().expect("circular saw step").measure else {panic!("circular saw cut")};
    assert!((*placed-station).abs()<1e-12);
    let expected=dimensions[0]*dimensions[1]*dimensions[2]-*kerf*dimensions[1]*dimensions[2];
    let scene=process_working_scene_from_snapshot(&after);let mut replay=ProcessKernelReplay::new();
    let tree=replay_tree(&mut replay,&scene,None).expect("replay");tree.require_no_failure().expect("valid split");
    let pieces:Vec<_>=tree.leaves().collect();assert_eq!(pieces.len(),2);
    assert!((pieces.iter().map(|p|p.volume).sum::<f64>()-expected).abs()<1e-10);
}

/// 🪚️ Installed sliding miter routes the ordinary pointer and explicit command through the same admission.
#[test]
fn sliding_miter_installed_pointer_and_direct_command() {
    use semio_s_artifact_process_process3d_commands::{world::{place_capability,world_pointer_down},step::add_sliding_miter};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
    let fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::SLIDING_MITER_CUT).unwrap();
    let case=&fixture["cases"][0];let [min,max]:[[f64;3];2]=serde_json::from_value(case["stock"].clone()).unwrap();
    let dimensions:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();
    let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).expect("document");let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=timber ",1);assert_ne!(dsl,boot.dsl);
    let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).expect("timber document");
    context::install_contributions(&mut app,pack);
    for step in app.snapshot().expect("document").step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
    let stock=app.snapshot().expect("document").stock_id.clone();
    for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip([dimensions[0],dimensions[1],dimensions[2],0.0,0.0,0.0]) {let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);settled_action(&mut app,"patchInspector",Some(&args));}
    if app.snapshot().expect("workshop").workshop.machines.iter().any(|m|m.id=="miterSaw") {settled_action(&mut app,"removeWorkshopMachine",Some(&DslValue::object([("id".into(),DslValue::String("miterSaw".into()))])));}
    let install=DslValue::object([("catalogId".into(),DslValue::String("wood".into())),("machineId".into(),DslValue::String("miterSaw".into()))]);
    assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&install)).1));
    let authored=case["angle"].as_f64().unwrap();let setting=DslValue::object([("target".into(),DslValue::String("machine:miterSaw".into())),("field".into(),DslValue::String("miterCut.miterAngle".into())),("value".into(),DslValue::String(authored.to_string()))]);settled_action(&mut app,"patchInspector",Some(&setting));
    let snapshot=app.snapshot().expect("installed workshop");let cap=snapshot.workshop.machines.iter().find(|m|m.id=="miterSaw").unwrap().capabilities.iter().find(|c|c.id=="miterCut").unwrap();assert!(matches!(cap.recipe,MeasureRecipe::SlidingMiter {..}));
    let before=snapshot.step_payloads.len();let station=case["station"].as_f64().unwrap()-(min[0]+max[0])*0.5;let position=[station,0.0,dimensions[2]*0.5];
    let direct=|position,angle|Process3dCommand::AddSlidingMiter(add_sliding_miter::AddSlidingMiter {machine_id:"miterSaw".into(),capability_id:"miterCut".into(),position,angle});
    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,direct([dimensions[0]*0.5,0.0,position[2]],authored)).1));
    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,direct(position,2.0)).1));
    let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:"miterSaw".into(),capability_id:"miterCut".into(), piece_id: None });assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,arm).1));
    let click=|app:&mut context::Process3dApp,position|published_a_document_mutation(&context::settled_dispatch_with_utility(app,Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position}),PLACE_CAPABILITY_UTILITY).1);
    assert!(!click(&mut app,[dimensions[0]*0.5,0.0,position[2]]));assert_eq!(app.snapshot().expect("unchanged").step_payloads.len(),before);
    assert!(click(&mut app,position),"ordinary pointer publishes a valid miter");
    let after=app.snapshot().expect("miterCut");let step=after.step_payloads.last().unwrap();let ProcessMeasure::SlidingMiter {kerf,station:placed,angle:chosen,..}=&step.measure else {panic!("rip measure")};assert!((*placed-station).abs()<1e-12);assert!((*chosen-authored).abs()<1e-12);
    let expected=dimensions[0]*dimensions[1]*dimensions[2]-dimensions[1]**kerf*dimensions[2]/authored.cos();let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&process_working_scene_from_snapshot(&after),None).unwrap();tree.require_no_failure().unwrap();let pieces:Vec<_>=tree.leaves().collect();assert_eq!(pieces.len(),2);assert!((pieces.iter().map(|p|p.volume).sum::<f64>()-expected).abs()<1e-10);
    settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id.clone()))])));
    assert!(published_a_document_mutation(&context::settled_dispatch(&mut app,direct(position,0.0)).1),"direct command publishes the explicit square angle");
    let snapshot=app.snapshot().expect("direct");assert!(matches!(&snapshot.step_payloads.last().unwrap().measure,ProcessMeasure::SlidingMiter {angle,..} if *angle==0.0));
}

/// 🪵️ Installed thicknesser and jointer admit the same timber through pointer and direct command.
#[test]
fn drum_planers_installed_world_and_direct_admission() {
    exercise_installed_drum_planer("thicknesser", "plane", "thicknesser-pass");
    exercise_installed_drum_planer("jointer", "joint", "jointer-pass");
}

fn exercise_installed_drum_planer(machine: &str, capability: &str, case_id: &str) {
    use semio_s_artifact_process_process3d_commands::world::{place_capability, world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay, replay_tree};
    use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe, process_working_scene_from_snapshot};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
    let fixture: serde_json::Value = serde_json::from_str(context::workshop_fixtures::DRUM_PLANER_PASS).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|row| row["id"] == case_id).unwrap();
    let [min, max]: [[f64; 3]; 2] = serde_json::from_value(case["stock"].clone()).unwrap();
    let dimensions: [f64; 3] = std::array::from_fn(|i| max[i] - min[i]);
    let (pack, _) = shipped_extension_inputs();
    let mut app = context::unseeded_app_with_registry();
    let boot = ::semio_framework_async::poll::resolve_ready(app.0.document_text()).expect("document");
    let dsl = boot.dsl.replacen("stock-payload=", "stock-payload=material=timber ", 1);
    assert_ne!(dsl, boot.dsl);
    let text = semio_os_kernel::os_store::text_format::ArtifactTextFiles { dsl, ops: boot.ops };
    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0, &text, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())).expect("timber document");
    context::install_contributions(&mut app, pack);
    for step in app.snapshot().expect("document").step_payloads {
        settled_action(&mut app, "removeStep", Some(&DslValue::object([("id".into(), DslValue::String(step.id))])));
    }
    let stock = app.snapshot().expect("document").stock_id.clone();
    for (field, value) in ["width", "depth", "height", "posX", "posY", "posZ"].into_iter().zip([dimensions[0], dimensions[1], dimensions[2], 0.0, 0.0, 0.0]) {
        let args = DslValue::object([("target".into(), DslValue::String(stock.clone())), ("field".into(), DslValue::String(field.into())), ("value".into(), DslValue::float(value))]);
        settled_action(&mut app, "patchInspector", Some(&args));
    }
    if app.snapshot().unwrap().workshop.machines.iter().any(|m| m.id == machine) {
        settled_action(&mut app, "removeWorkshopMachine", Some(&DslValue::object([("id".into(), DslValue::String(machine.into()))])));
    }
    let install = DslValue::object([("catalogId".into(), DslValue::String("wood".into())), ("machineId".into(), DslValue::String(machine.into()))]);
    assert!(published_a_document_mutation(&settled_action(&mut app, "addWorkshopMachine", Some(&install)).1));
    let snapshot = app.snapshot().unwrap();
    let cap = snapshot.workshop.machines.iter().find(|m| m.id == machine).unwrap().capabilities.iter().find(|c| c.id == capability).unwrap();
    assert!(match (&cap.recipe, machine) {
        (MeasureRecipe::ThicknesserPass { .. }, "thicknesser") | (MeasureRecipe::JointerPass { .. }, "jointer") => true,
        _ => false,
    });
    let before = snapshot.step_payloads.len();
    let position = [0.0, 0.0, dimensions[2] * 0.5];
    let direct = |p: Option<[f64; 3]>| {
        let mut args = vec![("machineId".into(), DslValue::String(machine.into())), ("capabilityId".into(), DslValue::String(capability.into()))];
        if let Some(p) = p {
            args.push(("position".into(), DslValue::Array(p.into_iter().map(DslValue::float).collect())));
        }
        DslValue::object(args)
    };
    assert!(!published_a_document_mutation(&settled_action(&mut app, "addStep", Some(&direct(None))).1));
    assert!(!published_a_document_mutation(&settled_action(&mut app, "addStep", Some(&direct(Some([dimensions[0], 0.0, position[2]])))).1));
    let arm = Process3dCommand::PlaceCapability(place_capability::PlaceCapability { machine_id: machine.into(), capability_id: capability.into(), piece_id: None });
    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app, arm).1));
    let click = |app: &mut context::Process3dApp, p| published_a_document_mutation(&context::settled_dispatch_with_utility(app, Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { position: p }), PLACE_CAPABILITY_UTILITY).1);
    assert!(!click(&mut app, [dimensions[0], 0.0, position[2]]));
    assert_eq!(app.snapshot().unwrap().step_payloads.len(), before);
    assert!(click(&mut app, position));
    let after = app.snapshot().unwrap();
    let step = after.step_payloads.last().unwrap();
    let (axis, feed, depth) = match &step.measure {
        ProcessMeasure::ThicknesserPass { axis_x, feed, depth, .. } | ProcessMeasure::JointerPass { axis_x, feed, depth, .. } => (*axis_x, *feed, *depth),
        _ => panic!("planer pass"),
    };
    assert!(axis.abs() < 1e-12 && feed[0] < -dimensions[1] / 2.0 && feed[1] > dimensions[1] / 2.0);
    let mut replay = ProcessKernelReplay::new();
    let tree = replay_tree(&mut replay, &process_working_scene_from_snapshot(&after), None).unwrap();
    tree.require_no_failure().unwrap();
    let pieces: Vec<_> = tree.leaves().collect();
    assert_eq!(pieces.len(), 1);
    assert!((pieces[0].volume - dimensions[0] * dimensions[1] * (dimensions[2] - depth)).abs() < 1e-10);
    settled_action(&mut app, "removeStep", Some(&DslValue::object([("id".into(), DslValue::String(step.id.clone()))])));
    assert!(published_a_document_mutation(&settled_action(&mut app, "addStep", Some(&direct(Some(position)))).1));
}

/// 🪵️ Explicit assumed hold admits modeled interior coverage without changing material volume.
#[test]
fn orbital_sand_requires_assumed_hold_and_preserves_member() {
    use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
    let fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::ORBITAL_SANDER_RASTER).unwrap();
    let stock_fixture=&fixture["cases"][0]["stock"];let [min,max]:[[f64;3];2]=serde_json::from_value(stock_fixture.clone()).unwrap();let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);
    let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=timber ",1);assert_ne!(dsl,boot.dsl);let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();context::install_contributions(&mut app,pack);
    for step in app.snapshot().unwrap().step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
    let stock=app.snapshot().unwrap().stock_id;for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip([dims[0],dims[1],dims[2],0.0,0.0,0.0]) {let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);settled_action(&mut app,"patchInspector",Some(&args));}
    if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id=="orbitalSander") {let args=DslValue::object([("catalogId".into(),DslValue::String("wood".into())),("machineId".into(),DslValue::String("orbitalSander".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));}
    let installed=app.snapshot().unwrap();let cap=installed.workshop.machines.iter().find(|m|m.id=="orbitalSander").unwrap().capabilities.iter().find(|c|c.id=="sand").unwrap();assert!(matches!(cap.recipe,MeasureRecipe::OrbitalSand {..}));
    let targets=serde_json::to_string(&[serde_json::json!({"granularity":"object","id":stock})]).unwrap();let select=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(targets))]);settled_action(&mut app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&select));
    let before=app.snapshot().unwrap();let count=before.step_payloads.len();let scene=process_working_scene_from_snapshot(&before);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let prior=tree.leaves().next().unwrap();let volume=prior.volume;assert!(prior.orbital_coverage.is_empty());
    let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:"orbitalSander".into(),capability_id:"sand".into(), piece_id: None });context::settled_dispatch(&mut app,arm);let pointer=Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position:[0.0,0.0,dims[2]/2.0]});assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer,PLACE_CAPABILITY_UTILITY).1),"pointer without hold must fail closed");assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
    let vec=|v:&[f64]|DslValue::Array(v.iter().copied().map(DslValue::float).collect());let action=|pressure:f64|DslValue::object([("machineId".into(),DslValue::String("orbitalSander".into())),("capabilityId".into(),DslValue::String("sand".into())),("position".into(),vec(&[0.0,0.0,dims[2]/2.0])),("cup0".into(),vec(&[-0.06,0.0])),("cup1".into(),vec(&[0.06,0.0])),("cupRadius".into(),DslValue::float(0.025)),("pressureDelta".into(),DslValue::float(pressure)),("friction".into(),DslValue::float(0.5)),("lateralLoad".into(),DslValue::float(15.0)),("upwardLoad".into(),DslValue::float(10.0)),("safetyFactor".into(),DslValue::float(2.0))]);
    settled_action(&mut app,"armOrbitalSand",Some(&action(1000.0)));let pointer=||Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position:[0.0,0.0,dims[2]/2.0]});assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);settled_action(&mut app,"armOrbitalSand",Some(&action(50000.0)));assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));
    let after=app.snapshot().unwrap();let measure=&after.step_payloads.last().unwrap().measure;let ProcessMeasure::OrbitalSand {coverage,..}=measure else{panic!("modeled orbital coverage")};assert!(coverage[0][0]>-dims[0]/2.0&&coverage[1][0]<dims[0]/2.0);
    let scene=process_working_scene_from_snapshot(&after);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let leaf=tree.leaves().next().unwrap();assert!((leaf.volume-volume).abs()<1e-12);assert_eq!(leaf.orbital_coverage.len(),1);
}

/// 🪛 Verifies pocket-jig placement and the resulting through-end piloted bore.
#[test]
fn pocket_jig_installed_world_and_direct_admission() {
    use semio_s_artifact_process_process3d_commands::world::{place_capability, world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay, replay_tree};
    use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe, process_working_scene_from_snapshot};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;

    let fixture: serde_json::Value = serde_json::from_str(context::workshop_fixtures::POCKET_HOLE_JIG).unwrap();
    let nominal = &fixture["cases"][0];
    let [minimum, maximum]: [[f64; 3]; 2] =
        serde_json::from_value(nominal["stock"].clone()).unwrap();
    let [width, depth, height] = std::array::from_fn(|i| maximum[i] - minimum[i]);
    let target: [f64; 3] = serde_json::from_value(nominal["entry"].clone()).unwrap();
    let position = std::array::from_fn(|i| target[i] - (minimum[i] + maximum[i]) * 0.5);

    let (contributions, _) = shipped_extension_inputs();
    let mut app = context::unseeded_app_with_registry();
    let boot = ::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();
    let dsl = boot.dsl.replacen("stock-payload=", "stock-payload=material=timber ", 1);
    assert_ne!(dsl, boot.dsl);
    let text = semio_os_kernel::os_store::text_format::ArtifactTextFiles { dsl, ops: boot.ops };
    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(
        &mut app.0, &text, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()
    )).unwrap();
    context::install_contributions(&mut app, contributions);
    let initial = app.snapshot().unwrap();
    for step in initial.step_payloads {
        settled_action(&mut app, "removeStep", Some(&DslValue::object([("id".into(), DslValue::String(step.id))])));
    }
    for (field, value) in [("width", width), ("depth", depth), ("height", height), ("posX", 0.0), ("posY", 0.0), ("posZ", 0.0)] {
        let args = DslValue::object([
            ("target".into(), DslValue::String(initial.stock_id.clone())),
            ("field".into(), DslValue::String(field.into())),
            ("value".into(), DslValue::float(value)),
        ]);
        settled_action(&mut app, "patchInspector", Some(&args));
    }
    let add = DslValue::object([
        ("catalogId".into(), DslValue::String("wood".into())),
        ("machineId".into(), DslValue::String("pocketHoleJig".into())),
    ]);
    assert!(published_a_document_mutation(&settled_action(&mut app, "addWorkshopMachine", Some(&add)).1));
    let before = app.snapshot().unwrap();
    let installed = before.workshop.machines.iter().find(|machine| machine.id == "pocketHoleJig").unwrap();
    assert!(matches!(installed.capabilities[0].recipe, MeasureRecipe::PocketJigDrill { .. }));
    let direct = |pointer: Option<[f64; 3]>| {
        let mut fields = vec![
            ("machineId".into(), DslValue::String("pocketHoleJig".into())),
            ("capabilityId".into(), DslValue::String("pocketHole".into())),
        ];
        if let Some(point) = pointer {
            fields.push(("position".into(), DslValue::Array(point.into_iter().map(DslValue::float).collect())));
        }
        DslValue::object(fields)
    };
    assert!(!published_a_document_mutation(&settled_action(&mut app, "addStep", Some(&direct(None))).1));
    let arm = Process3dCommand::PlaceCapability(place_capability::PlaceCapability {
        machine_id: "pocketHoleJig".into(), capability_id: "pocketHole".into(), piece_id: None });
    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app, arm).1));
    let click = |app: &mut context::Process3dApp, position| {
        let pointer = Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { position });
        published_a_document_mutation(&context::settled_dispatch_with_utility(app, pointer, PLACE_CAPABILITY_UTILITY).1)
    };
    assert!(!click(&mut app, [position[0], position[1], position[2] - height / 4.0]));
    assert_eq!(app.snapshot().unwrap().step_payloads.len(), before.step_payloads.len());
    assert!(click(&mut app, position));
    let after = app.snapshot().unwrap();
    let step = after.step_payloads.last().unwrap();
    let ProcessMeasure::PocketJigDrill { entry, .. } = &step.measure else { panic!("stepped pocket-jig measure") };
    assert!(entry.iter().zip(position).all(|(stored, picked)| (*stored - picked).abs() < 1e-9));
    let mut replay = ProcessKernelReplay::new();
    let scene = process_working_scene_from_snapshot(&after);
    let tree = replay_tree(&mut replay, &scene, None).unwrap();
    tree.require_no_failure().unwrap();
    let pieces: Vec<_> = tree.leaves().collect();
    assert_eq!(pieces.len(), 1);
    let removal = width * depth * height - pieces[0].volume;
    assert!((removal - 2.1845826238942495e-6).abs() < 2.2e-9);
    settled_action(&mut app, "removeStep", Some(&DslValue::object([("id".into(), DslValue::String(step.id.clone()))])));
    assert!(published_a_document_mutation(&settled_action(&mut app, "addStep", Some(&direct(Some(position)))).1));
}

/// 🪵️ Explicit assumed hold admits modeled interior coverage without changing material volume.
#[test]
fn wall_saw_requires_authored_fixture_and_proves_cut() {
    use pack::snapshot::ArtifactPack;
    use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
    let fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::WALL_SAW_PANEL).unwrap();
    let stock_fixture=&fixture["cases"][0]["stock"];let [min,max]:[[f64;3];2]=serde_json::from_value(stock_fixture.clone()).unwrap();let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);
    let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=concrete ",1);assert_ne!(dsl,boot.dsl);let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();context::install_contributions(&mut app,pack);
    for step in app.snapshot().unwrap().step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
    let stock=app.snapshot().unwrap().stock_id;for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip([dims[0],dims[1],dims[2],0.0,0.0,0.0]) {let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);settled_action(&mut app,"patchInspector",Some(&args));}
    if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id=="wallSaw") {let args=DslValue::object([("catalogId".into(),DslValue::String("concrete".into())),("machineId".into(),DslValue::String("wallSaw".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));}
    let installed=app.snapshot().unwrap();let cap=installed.workshop.machines.iter().find(|m|m.id=="wallSaw").unwrap().capabilities.iter().find(|c|c.id=="wallCut").unwrap();assert!(matches!(cap.recipe,MeasureRecipe::WallSawPanel {..}));
    let targets=serde_json::to_string(&[serde_json::json!({"granularity":"object","id":stock.clone()})]).unwrap();let select=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(targets))]);settled_action(&mut app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&select));
    let before=app.snapshot().unwrap();let count=before.step_payloads.len();let scene=process_working_scene_from_snapshot(&before);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let prior=tree.leaves().next().unwrap();let volume=prior.volume;
    let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:"wallSaw".into(),capability_id:"wallCut".into(), piece_id: None });context::settled_dispatch(&mut app,arm);let pointer=Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position:[0.0,-dims[1]/2.0,0.0]});assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer,PLACE_CAPABILITY_UTILITY).1),"pointer without authored fixture must fail closed");assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
    let vec=|v:&[f64]|DslValue::Array(v.iter().copied().map(DslValue::float).collect());let action=|bad:bool|DslValue::object([("machineId".into(),DslValue::String("wallSaw".into())),("capabilityId".into(),DslValue::String("wallCut".into())),("feed".into(),vec(&[-0.88,0.88])),("rail".into(),vec(&[-1.0,1.0])),("anchors".into(),vec(&[-0.3,0.3])),("leftSupportMin".into(),vec(&[-0.5,0.1,-0.4])),("leftSupportMax".into(),vec(&[-0.4,0.2,-0.3])),("rightSupportMin".into(),vec(&[0.4,0.1,-0.4])),("rightSupportMax".into(),vec(&[if bad {0.4}else{0.5},0.2,-0.3]))]);
    settled_action(&mut app,"armWallSawPanel",Some(&action(true)));let pointer=||Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position:[0.0,-dims[1]/2.0,0.0]});assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);settled_action(&mut app,"armWallSawPanel",Some(&action(false)));let changed=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String("width".into())),("value".into(),DslValue::float(dims[0]+0.01))]);settled_action(&mut app,"patchInspector",Some(&changed));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1),"changed selected source must invalidate authored fixture");let restored=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String("width".into())),("value".into(),DslValue::float(dims[0]))]);settled_action(&mut app,"patchInspector",Some(&restored));settled_action(&mut app,"armWallSawPanel",Some(&action(false)));assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));
    let after=app.snapshot().unwrap();assert!(matches!(after.step_payloads.last().unwrap().measure,ProcessMeasure::WallSawPanel {..}));let scene=process_working_scene_from_snapshot(&after);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let leaves:Vec<_>=tree.leaves().collect();assert_eq!(leaves.len(),2);assert!((leaves.iter().map(|p|p.volume).sum::<f64>()-(volume-0.0009)).abs()<1e-10);
    let cut=after.step_payloads.last().unwrap().id.clone();settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(cut))])));
    let obstacle=DslValue::object([("dimensions".into(),vec(&[0.004,0.05,0.05])),("position".into(),vec(&[-0.002,-0.5,-0.1])),("material".into(),DslValue::String("concrete".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"placeMember",Some(&obstacle)).1));let placed=app.snapshot().unwrap();let placement=placed.step_payloads.last().unwrap().id.clone();let retained=semio_s_artifact_process_process3d_model::snapshot::piece_id(&placement,0);let obstruction=semio_s_artifact_process_process3d_model::snapshot::piece_id(&placement,1);
    let packed=placed.encode_pack();let reopened=Process3dSnapshot::decode_pack(&packed).unwrap();let scene=process_working_scene_from_snapshot(&reopened);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();assert!(tree.leaves().any(|piece|piece.id==retained));assert!(tree.leaves().any(|piece|piece.id==obstruction));let mut foil=reopened.clone();let mut attempted=after.step_payloads.last().unwrap().clone();attempted.id="wall-saw-obstruction-foil".into();attempted.input=retained.clone();foil.step_payloads.push(attempted);let scene=process_working_scene_from_snapshot(&foil);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();assert!(tree.require_no_failure().is_err(),"persisted obstacle must refuse saved replay");
    let targets=serde_json::to_string(&[serde_json::json!({"granularity":"object","id":retained})]).unwrap();let select=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(targets))]);settled_action(&mut app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&select));let before=app.snapshot().unwrap().step_payloads.len();settled_action(&mut app,"armWallSawPanel",Some(&action(false)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1),"persisted live wheel obstruction must block");assert_eq!(app.snapshot().unwrap().step_payloads.len(),before);
}

/// 🪵️ Explicit assumed hold admits modeled interior coverage without changing material volume.
#[test]
fn diamond_power_requires_live_authored_supports() {
    use pack::snapshot::ArtifactPack;
    use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
    let fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::DIAMOND_POWER_CROSSCUT).unwrap();
    let stock_fixture=&fixture["cases"][0]["stock"];let [min,max]:[[f64;3];2]=serde_json::from_value(stock_fixture.clone()).unwrap();let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);
    let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=concrete ",1);assert_ne!(dsl,boot.dsl);let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();context::install_contributions(&mut app,pack);
    for step in app.snapshot().unwrap().step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
    let stock=app.snapshot().unwrap().stock_id;for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip([dims[0],dims[1],dims[2],0.16,0.12,0.04]) {let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);settled_action(&mut app,"patchInspector",Some(&args));}
    if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id=="diamondSaw") {let args=DslValue::object([("catalogId".into(),DslValue::String("concrete".into())),("machineId".into(),DslValue::String("diamondSaw".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));}
    let installed=app.snapshot().unwrap();let cap=installed.workshop.machines.iter().find(|m|m.id=="diamondSaw").unwrap().capabilities.iter().find(|c|c.id=="crosscut").unwrap();assert!(matches!(cap.recipe,MeasureRecipe::DiamondPowerCrosscut {..}));
    let select=|app:&mut _, id:&str| {let targets=serde_json::to_string(&[serde_json::json!({"granularity":"object","id":id})]).unwrap();let args=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(targets))]);settled_action(app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&args));};
    let vec=|v:&[f64]|DslValue::Array(v.iter().copied().map(DslValue::float).collect());let support_bounds:[[[f64;3];2];2]=serde_json::from_value(fixture["cases"][0]["supports"].clone()).unwrap();let mut input=stock.clone();
    for (i,[a,b]) in support_bounds.into_iter().enumerate(){select(&mut app,&input);let dims:[f64;3]=std::array::from_fn(|j|b[j]-a[j]);let args=DslValue::object([("dimensions".into(),vec(&dims)),("position".into(),vec(&a)),("material".into(),DslValue::String("mildSteel".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"placeMember",Some(&args)).1),"support {i}");let snap=app.snapshot().unwrap();let id=&snap.step_payloads.last().unwrap().id;input=semio_s_artifact_process_process3d_model::snapshot::piece_id(id,0);}
    select(&mut app,&input);let count=app.snapshot().unwrap().step_payloads.len();let pointer=||Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position:[0.15,0.12,0.08]});let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability{machine_id:"diamondSaw".into(),capability_id:"crosscut".into(), piece_id: None });context::settled_dispatch(&mut app,arm);assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
    let action=|bad:bool|DslValue::object([("machineId".into(),DslValue::String("diamondSaw".into())),("capabilityId".into(),DslValue::String("crosscut".into())),("support0Min".into(),vec(&support_bounds[0][0])),("support0Max".into(),vec(&support_bounds[0][1])),("support1Min".into(),vec(&support_bounds[if bad {0}else{1}][0])),("support1Max".into(),vec(&support_bounds[if bad {0}else{1}][1]))]);
    settled_action(&mut app,"armDiamondPowerCrosscut",Some(&action(true)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));settled_action(&mut app,"armDiamondPowerCrosscut",Some(&action(false)));assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));let after=app.snapshot().unwrap();assert!(matches!(after.step_payloads.last().unwrap().measure,ProcessMeasure::DiamondPowerCrosscut {..}));let scene=process_working_scene_from_snapshot(&after);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let leaves:Vec<_>=tree.leaves().filter(|p|p.declared_material()==Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Concrete)).collect();assert_eq!(leaves.len(),2);assert!((leaves.iter().map(|p|p.volume).sum::<f64>()-(0.32*0.24*0.08-0.004*0.24*0.08)).abs()<1e-10);
}

/// 📦️ The mounted palletizer admits only a certified three-member transfer.
#[test]
fn palletizer_installed_pointer_requires_live_supports_and_mass(){
 use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};use semio_s_artifact_process_process3d_editor::Process3dCommand;use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};use semio_s_artifact_process_process3d_model::snapshot::{piece_id,process_working_scene_from_snapshot,MeasureRecipe};use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
 let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=timber ",1);assert_ne!(dsl,boot.dsl);let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles{dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();context::install_contributions(&mut app,pack);for step in app.snapshot().unwrap().step_payloads{settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
 let stock=app.snapshot().unwrap().stock_id;for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip([0.4,0.4,0.2,0.35,0.4,(0.2_f64+0.4)*0.5]){settled_action(&mut app,"patchInspector",Some(&DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))])));}
 let select=|app:&mut context::Process3dApp,id:&str|{let targets=serde_json::to_string(&[serde_json::json!({"granularity":"object","id":id})]).unwrap();let args=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(targets))]);settled_action(app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&args));};let vec=|v:&[f64]|DslValue::Array(v.iter().copied().map(DslValue::float).collect());let place=|dims:&[f64],origin:&[f64]|DslValue::object([("dimensions".into(),vec(dims)),("position".into(),vec(origin)),("material".into(),DslValue::String("timber".into()))]);
 select(&mut app,&stock);assert!(published_a_document_mutation(&settled_action(&mut app,"placeMember",Some(&place(&[0.8,0.85,0.2],&[0.0,0.0,0.0]))).1));let pickup=app.snapshot().unwrap().step_payloads.last().unwrap().id.clone();let source=piece_id(&pickup,0);let pickup_bed=piece_id(&pickup,1);select(&mut app,&pickup_bed);assert!(published_a_document_mutation(&settled_action(&mut app,"placeMember",Some(&place(&[0.9,0.9,0.25],&[1.3,1.0,0.0]))).1));let pallet_step=app.snapshot().unwrap().step_payloads.last().unwrap().id.clone();let bed=piece_id(&pallet_step,0);let pallet=piece_id(&pallet_step,1);select(&mut app,&source);
 if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id=="palletisingRobot"){let args=DslValue::object([("catalogId".into(),DslValue::String("robotic".into())),("machineId".into(),DslValue::String("palletisingRobot".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));}let current=app.snapshot().unwrap();let cap=current.workshop.machines.iter().find(|m|m.id=="palletisingRobot").unwrap().capabilities.iter().find(|c|c.id=="stackLayer").unwrap();assert!(matches!(cap.recipe,MeasureRecipe::PalletizeLayer{..}));let count=current.step_payloads.len();
 let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability{machine_id:"palletisingRobot".into(),capability_id:"stackLayer".into(), piece_id: None });context::settled_dispatch(&mut app,arm);let pointer=||Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown{position:[1.7,1.45,0.25]});assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));
 let setup=|mass:f64,pallet_id:&str|DslValue::object([("machineId".into(),DslValue::String("palletisingRobot".into())),("capabilityId".into(),DslValue::String("stackLayer".into())),("pickupBed".into(),DslValue::String(bed.clone())),("destinationPallet".into(),DslValue::String(pallet_id.into())),("payloadMass".into(),DslValue::float(mass)),("liftZ".into(),DslValue::float(0.8)),("workcellOrigin".into(),vec(&[-0.2,-0.25,0.0]))]);
 settled_action(&mut app,"armPalletizeLayer",Some(&setup(29.0,&pallet)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);settled_action(&mut app,"armPalletizeLayer",Some(&setup(10.0,&bed)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));settled_action(&mut app,"armPalletizeLayer",Some(&setup(10.0,&pallet)));assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));
 let after=app.snapshot().unwrap();let scene=process_working_scene_from_snapshot(&after);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let live:Vec<_>=tree.leaves().collect();assert_eq!(live.len(),3);assert!(live.iter().any(|p|p.id==bed));assert!(live.iter().any(|p|p.id==pallet));let transported=after.step_payloads.last().unwrap();let moved=piece_id(&transported.id,0);assert!(live.iter().any(|p|p.id==moved));
}

/// 💠 The installed drill-press rim and spur replay from an admitted top-face pick.
#[test]
fn forstner_installed_pointer_places_flat_bore_and_spur() {
    use pack::snapshot::ArtifactPack;
    use semio_s_artifact_process_process3d_commands::world::{place_capability, world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay,replay_tree};
    use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe, process_working_scene_from_snapshot};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;

    let fixture: serde_json::Value = serde_json::from_str(context::workshop_fixtures::FORSTNER_PRESS).unwrap();
    let [min,max]:[[f64;3];2] = serde_json::from_value(fixture["stock"].clone()).unwrap();
    let entry:[f64;3] = serde_json::from_value(fixture["datum"].clone()).unwrap();
    let dimensions:[f64;3] = std::array::from_fn(|i| max[i]-min[i]);
    let center:[f64;3] = std::array::from_fn(|i| (min[i]+max[i])*0.5);
    let mut app = context::unseeded_app_with_registry();
    let (packs,_) = shipped_extension_inputs();
    let boot = ::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();
    let dsl = boot.dsl.replacen("stock-payload=","stock-payload=material=timber ",1);
    assert_ne!(dsl,boot.dsl);
    let files = semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};
    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&files,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();
    context::install_contributions(&mut app,packs);
    for step in app.snapshot().unwrap().step_payloads {
        settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));
    }
    let stock = app.snapshot().unwrap().stock_id;
    for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip(dimensions.into_iter().chain(center)) {
        let args = DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);
        settled_action(&mut app,"patchInspector",Some(&args));
    }
    if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id=="drillPress") {
        let args = DslValue::object([("catalogId".into(),DslValue::String("wood".into())),("machineId".into(),DslValue::String("drillPress".into()))]);
        assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));
    }
    let installed = app.snapshot().unwrap();
    let capability = installed.workshop.machines.iter().find(|m|m.id=="drillPress").unwrap().capabilities.iter().find(|c|c.id=="forstner").unwrap();
    assert!(matches!(capability.recipe,MeasureRecipe::ForstnerBore {..}));
    let count = installed.step_payloads.len();
    let select = serde_json::to_string(&[serde_json::json!({"granularity":"object","id":stock})]).unwrap();
    let selection = DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(select))]);
    settled_action(&mut app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&selection));
    context::settled_dispatch(&mut app,Process3dCommand::PlaceCapability(place_capability::PlaceCapability{machine_id:"drillPress".into(),capability_id:"forstner".into(), piece_id: None }));
    let pick = |position| Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown{position});
    let edge = [min[0],entry[1],entry[2]];
    assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pick(edge),PLACE_CAPABILITY_UTILITY).1));
    assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
    assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pick(entry),PLACE_CAPABILITY_UTILITY).1));
    let after=app.snapshot().unwrap();
    let restored=Process3dSnapshot::decode_pack(&after.encode_pack()).unwrap();
    assert!(matches!(restored.step_payloads.last().unwrap().measure,ProcessMeasure::ForstnerBore { entry:site,.. } if site==entry));
    let scene=process_working_scene_from_snapshot(&restored);
    let mut replay=ProcessKernelReplay::new();
    let tree=replay_tree(&mut replay,&scene,None).unwrap();
    tree.require_no_failure().unwrap();
    let leaf=tree.leaves().next().unwrap();
    let volume: f64 = dimensions.into_iter().product();
    let removed = fixture["nominal"]["volume"].as_f64().unwrap();
    assert!((leaf.volume-volume+removed).abs()<2.5e-8);
}

/// ⚙️ Clamp confirmation gates both authoring and the retained mild-steel split.
#[test]
fn grinder_requires_clamp_attestation_and_replays_two_members() {
 use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
 use semio_s_artifact_process_process3d_editor::Process3dCommand;
 use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
 use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe,StockMaterial};
 use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
 let fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::ANGLE_GRINDER_PARTING).unwrap();let sample=&fixture["cases"][0];let [min,max]:[[f64;3];2]=serde_json::from_value(sample["stock"].clone()).unwrap();let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let center:[f64;3]=std::array::from_fn(|i|(min[i]+max[i])*0.5);
 let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=mild-steel ",1);assert_ne!(dsl,boot.dsl);let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();context::install_contributions(&mut app,pack);
 for step in app.snapshot().unwrap().step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
 let stock=app.snapshot().unwrap().stock_id;for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip([dims[0],dims[1],dims[2],center[0],center[1],center[2]]) {let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);settled_action(&mut app,"patchInspector",Some(&args));}
 if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id=="angleGrinder") {let args=DslValue::object([("catalogId".into(),DslValue::String("metal".into())),("machineId".into(),DslValue::String("angleGrinder".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));}
 let installed=app.snapshot().unwrap();let cap=installed.workshop.machines.iter().find(|m|m.id=="angleGrinder").unwrap().capabilities.iter().find(|c|c.id=="grindCut").unwrap();assert!(matches!(cap.recipe,MeasureRecipe::AngleGrinderParting {..}));
 let targets=serde_json::to_string(&[serde_json::json!({"granularity":"object","id":stock})]).unwrap();let select=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(targets))]);settled_action(&mut app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&select));let count=app.snapshot().unwrap().step_payloads.len();
 let pointer=||Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position:[sample["station"].as_f64().unwrap(),center[1],max[2]]});let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability{machine_id:"angleGrinder".into(),capability_id:"grindCut".into(), piece_id: None });context::settled_dispatch(&mut app,arm);assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
 let action=|confirmed:bool|DslValue::object([("machineId".into(),DslValue::String("angleGrinder".into())),("capabilityId".into(),DslValue::String("grindCut".into())),("clampConfirmed".into(),DslValue::Bool(confirmed))]);settled_action(&mut app,"armAngleGrinderParting",Some(&action(false)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
 settled_action(&mut app,"armAngleGrinderParting",Some(&action(true)));settled_action(&mut app,"armAngleGrinderParting",Some(&action(false)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);settled_action(&mut app,"armAngleGrinderParting",Some(&action(true)));let bad=Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position:[min[0]+0.01,center[1],max[2]]});assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,bad,PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));let after=app.snapshot().unwrap();assert!(matches!(after.step_payloads.last().unwrap().measure,ProcessMeasure::AngleGrinderParting {..}));let scene=process_working_scene_from_snapshot(&after);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let leaves:Vec<_>=tree.leaves().filter(|p|p.declared_material()==Some(StockMaterial::MildSteel)).collect();assert_eq!(leaves.len(),2);let expected=sample["expected"]["volumes"].as_array().unwrap().iter().map(|x|x.as_f64().unwrap()).sum::<f64>();assert!((leaves.iter().map(|p|p.volume).sum::<f64>()-expected).abs()<1e-10);
}

/// 🌫️ A ready declaration is bound to the selected fresh member and its current revision.
#[test]
fn curing_compound_requires_current_ready_surface_and_preserves_volume(){
 use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
 use semio_s_artifact_process_process3d_editor::Process3dCommand;
 use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
 use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe,StockMaterial};
 use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
 let fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::CURING_COMPOUND_SPRAY).unwrap();
 let [min,max]:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();let station:[f64;3]=serde_json::from_value(fixture["start"].clone()).unwrap();let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let center:[f64;3]=std::array::from_fn(|i|(min[i]+max[i])*0.5);
 let (packs,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=fresh-concrete ",1);assert_ne!(dsl,boot.dsl);let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles{dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();context::install_contributions(&mut app,packs);
 for step in app.snapshot().unwrap().step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
 let stock=app.snapshot().unwrap().stock_id;for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip(dims.into_iter().chain(center)){let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);settled_action(&mut app,"patchInspector",Some(&args));}
 if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id=="curingSystem") {let args=DslValue::object([("catalogId".into(),DslValue::String("concrete".into())),("machineId".into(),DslValue::String("curingSystem".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));}
 let cap=app.snapshot().unwrap().workshop.machines.into_iter().find(|m|m.id=="curingSystem").unwrap().capabilities.into_iter().find(|c|c.id=="curingCompound").unwrap();assert!(matches!(cap.recipe,MeasureRecipe::CuringCompoundSpray{..}));
 let select=serde_json::to_string(&[serde_json::json!({"granularity":"object","id":stock})]).unwrap();let args=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(select))]);settled_action(&mut app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&args));let count=app.snapshot().unwrap().step_payloads.len();
 let pointer=||Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown{position:station});let action=|ready|DslValue::object([("machineId".into(),DslValue::String("curingSystem".into())),("capabilityId".into(),DslValue::String("curingCompound".into())),("surfaceReady".into(),DslValue::Bool(ready))]);
 context::settled_dispatch(&mut app,Process3dCommand::PlaceCapability(place_capability::PlaceCapability{machine_id:"curingSystem".into(),capability_id:"curingCompound".into(), piece_id: None }));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));
 settled_action(&mut app,"armCuringCompoundSpray",Some(&action(true)));settled_action(&mut app,"armCuringCompoundSpray",Some(&action(false)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
 settled_action(&mut app,"armCuringCompoundSpray",Some(&action(true)));let move_stock=|value|DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String("posX".into())),("value".into(),DslValue::float(value))]);settled_action(&mut app,"patchInspector",Some(&move_stock(center[0]+0.01)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);settled_action(&mut app,"patchInspector",Some(&move_stock(center[0])));
 settled_action(&mut app,"armCuringCompoundSpray",Some(&action(true)));assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(),PLACE_CAPABILITY_UTILITY).1));let saved=app.snapshot().unwrap();assert!(matches!(saved.step_payloads.last().unwrap().measure,ProcessMeasure::CuringCompoundSpray{surface_ready:true,..}));let scene=process_working_scene_from_snapshot(&saved);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let leaf=tree.leaves().find(|p|p.declared_material()==Some(StockMaterial::FreshConcrete)).unwrap();assert_eq!(leaf.membrane_coats.len(),1);assert!((leaf.volume-dims.into_iter().product::<f64>()).abs()<1e-10);
}

/// 🪵️ CNC routing binds vacuum confirmation to a selected timber revision and fixture.
#[test]
fn cnc_router_slot_vacuum_arm_and_pointer_are_revision_bound(){
 use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};use semio_s_artifact_process_process3d_editor::Process3dCommand;use semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe;use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/cnc-router-slot-route.json")).unwrap();let [min,max]:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();let datum:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();let [bed_min,bed_max]:[[f64;3];2]=serde_json::from_value(fixture["support"]["bed"].clone()).unwrap();let [cup_one,cup_two,cup_three]:[[f64;2];3]=serde_json::from_value(fixture["support"]["cups"].clone()).unwrap();let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let center:[f64;3]=std::array::from_fn(|i|(min[i]+max[i])*0.5);
 let (packs,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=timber ",1);assert_ne!(dsl,boot.dsl);let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles{dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();context::install_contributions(&mut app,packs);for step in app.snapshot().unwrap().step_payloads{settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}let stock=app.snapshot().unwrap().stock_id;
 for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip(dims.into_iter().chain(center)){let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);settled_action(&mut app,"patchInspector",Some(&args));}
 if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id=="cncRouter"){let args=DslValue::object([("catalogId".into(),DslValue::String("wood".into())),("machineId".into(),DslValue::String("cncRouter".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));}let cap=app.snapshot().unwrap().workshop.machines.into_iter().find(|m|m.id=="cncRouter").unwrap().capabilities.into_iter().find(|c|c.id=="slotRoute").unwrap();assert!(matches!(cap.recipe,MeasureRecipe::CncRouterSlotRoute{..}));
 let selection=serde_json::to_string(&[serde_json::json!({"granularity":"object","id":stock})]).unwrap();let args=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(selection))]);settled_action(&mut app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&args));let count=app.snapshot().unwrap().step_payloads.len();let pointer=|position|Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown{position});context::settled_dispatch(&mut app,Process3dCommand::PlaceCapability(place_capability::PlaceCapability{machine_id:"cncRouter".into(),capability_id:"slotRoute".into(), piece_id: None }));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));
 let p3=|v:[f64;3]|DslValue::Array(v.into_iter().map(DslValue::float).collect());let p2=|v:[f64;2]|DslValue::Array(v.into_iter().map(DslValue::float).collect());let arm=|confirmed|DslValue::object([("machineId".into(),DslValue::String("cncRouter".into())),("capabilityId".into(),DslValue::String("slotRoute".into())),("bedMin".into(),p3(bed_min)),("bedMax".into(),p3(bed_max)),("cupOne".into(),p2(cup_one)),("cupTwo".into(),p2(cup_two)),("cupThree".into(),p2(cup_three)),("vacuumConfirmed".into(),DslValue::Bool(confirmed))]);
 settled_action(&mut app,"armCncRouterSlotRoute",Some(&arm(true)));settled_action(&mut app,"armCncRouterSlotRoute",Some(&arm(false)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
 settled_action(&mut app,"armCncRouterSlotRoute",Some(&arm(true)));let move_stock=|value|DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String("posX".into())),("value".into(),DslValue::float(value))]);settled_action(&mut app,"patchInspector",Some(&move_stock(center[0]+0.01)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));settled_action(&mut app,"patchInspector",Some(&move_stock(center[0])));
 settled_action(&mut app,"armCncRouterSlotRoute",Some(&arm(true)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer([min[0],datum[1],datum[2]]),PLACE_CAPABILITY_UTILITY).1));assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));let saved=app.snapshot().unwrap();assert!(matches!(saved.step_payloads.last().unwrap().measure,ProcessMeasure::CncRouterSlotRoute{vacuum_confirmed:true,..}));
}

/// 🛞️ The installed floor saw requires assumed wheel-support strips and keeps two concrete remainders.
#[test]
fn floor_saw_assumed_supports_and_selected_slab(){
 use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};use semio_s_artifact_process_process3d_editor::Process3dCommand;use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe,StockMaterial};use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
 let fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::FLOOR_SAW_CROSSCUT).unwrap();let [min,max]:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();let datum:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();let left:[[f64;2];2]=serde_json::from_value(fixture["machine"]["supportLeft"].clone()).unwrap();let right:[[f64;2];2]=serde_json::from_value(fixture["machine"]["supportRight"].clone()).unwrap();let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let center:[f64;3]=std::array::from_fn(|i|(min[i]+max[i])*0.5);
 let (packs,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=concrete ",1);assert_ne!(dsl,boot.dsl);let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles{dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();context::install_contributions(&mut app,packs);for step in app.snapshot().unwrap().step_payloads{settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}let stock=app.snapshot().unwrap().stock_id;
 for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip(dims.into_iter().chain(center)){let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);settled_action(&mut app,"patchInspector",Some(&args));}
 if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id=="floorSaw"){let args=DslValue::object([("catalogId".into(),DslValue::String("concrete".into())),("machineId".into(),DslValue::String("floorSaw".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));}let cap=app.snapshot().unwrap().workshop.machines.into_iter().find(|m|m.id=="floorSaw").unwrap().capabilities.into_iter().find(|c|c.id=="floorCut").unwrap();assert!(matches!(cap.recipe,MeasureRecipe::FloorSawCrosscut{..}));
 let selection=serde_json::to_string(&[serde_json::json!({"granularity":"object","id":stock})]).unwrap();let args=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(selection))]);settled_action(&mut app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&args));let count=app.snapshot().unwrap().step_payloads.len();let pointer=|position|Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown{position});context::settled_dispatch(&mut app,Process3dCommand::PlaceCapability(place_capability::PlaceCapability{machine_id:"floorSaw".into(),capability_id:"floorCut".into(), piece_id: None }));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));
 let vec=|v:[f64;2]|DslValue::Array(v.into_iter().map(DslValue::float).collect());let arm=|l:[[f64;2];2]|DslValue::object([("machineId".into(),DslValue::String("floorSaw".into())),("capabilityId".into(),DslValue::String("floorCut".into())),("support0Min".into(),vec(l[0])),("support0Max".into(),vec(l[1])),("support1Min".into(),vec(right[0])),("support1Max".into(),vec(right[1]))]);settled_action(&mut app,"armFloorSawCrosscut",Some(&arm(left)));settled_action(&mut app,"armFloorSawCrosscut",Some(&arm([left[1],left[0]])));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
 settled_action(&mut app,"armFloorSawCrosscut",Some(&arm(left)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer([datum[0],min[1],datum[2]]),PLACE_CAPABILITY_UTILITY).1));assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));let saved=app.snapshot().unwrap();assert!(matches!(saved.step_payloads.last().unwrap().measure,ProcessMeasure::FloorSawCrosscut{..}));let scene=process_working_scene_from_snapshot(&saved);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let leaves:Vec<_>=tree.leaves().filter(|p|p.declared_material()==Some(StockMaterial::Concrete)).collect();assert_eq!(leaves.len(),2);let kerf=fixture["machine"]["kerf"].as_f64().unwrap();assert!((leaves.iter().map(|p|p.volume).sum::<f64>()-(dims.into_iter().product::<f64>()-dims[0]*dims[2]*kerf)).abs()<1e-10);
}

/// 🌙️ The installed biscuit joiner cuts a crescent from an admitted timber edge.
#[test]
fn biscuit_installed_pointer_places_edge_crescent() {
    use pack::snapshot::ArtifactPack;
    use semio_s_artifact_process_process3d_commands::world::{place_capability, world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay,replay_tree};
    use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe, process_working_scene_from_snapshot};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;

    let fixture: serde_json::Value = serde_json::from_str(context::workshop_fixtures::BISCUIT_JOINER_CRESCENT).unwrap();
    let [min,max]:[[f64;3];2] = serde_json::from_value(fixture["stock"].clone()).unwrap();
    let entry:[f64;3] = serde_json::from_value(fixture["datum"].clone()).unwrap();
    let dimensions:[f64;3] = std::array::from_fn(|i| max[i]-min[i]);
    let center:[f64;3] = std::array::from_fn(|i| (min[i]+max[i])*0.5);
    let mut app = context::unseeded_app_with_registry();
    let (packs,_) = shipped_extension_inputs();
    let boot = ::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();
    let dsl = boot.dsl.replacen("stock-payload=","stock-payload=material=timber ",1);
    assert_ne!(dsl,boot.dsl);
    let files = semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};
    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&files,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();
    context::install_contributions(&mut app,packs);
    for step in app.snapshot().unwrap().step_payloads {
        settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));
    }
    let stock = app.snapshot().unwrap().stock_id;
    for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip(dimensions.into_iter().chain(center)) {
        let args = DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);
        settled_action(&mut app,"patchInspector",Some(&args));
    }
    if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id=="biscuitJoiner") {
        let args = DslValue::object([("catalogId".into(),DslValue::String("wood".into())),("machineId".into(),DslValue::String("biscuitJoiner".into()))]);
        assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));
    }
    let installed = app.snapshot().unwrap();
    let capability = installed.workshop.machines.iter().find(|m|m.id=="biscuitJoiner").unwrap().capabilities.iter().find(|c|c.id=="biscuitSlot").unwrap();
    assert!(matches!(capability.recipe,MeasureRecipe::BiscuitJoinerSlot {..}));
    let count = installed.step_payloads.len();
    let select = serde_json::to_string(&[serde_json::json!({"granularity":"object","id":stock})]).unwrap();
    let selection = DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(select))]);
    settled_action(&mut app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&selection));
    context::settled_dispatch(&mut app,Process3dCommand::PlaceCapability(place_capability::PlaceCapability{machine_id:"biscuitJoiner".into(),capability_id:"biscuitSlot".into(), piece_id: None }));
    let pick = |position| Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown{position});
    let edge = [min[0],entry[1],entry[2]];
    assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pick(edge),PLACE_CAPABILITY_UTILITY).1));
    assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
    assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pick(entry),PLACE_CAPABILITY_UTILITY).1));
    let after=app.snapshot().unwrap();
    let restored=Process3dSnapshot::decode_pack(&after.encode_pack()).unwrap();
    assert!(matches!(restored.step_payloads.last().unwrap().measure,ProcessMeasure::BiscuitJoinerSlot { datum:site,.. } if site==entry));
    let scene=process_working_scene_from_snapshot(&restored);
    let mut replay=ProcessKernelReplay::new();
    let tree=replay_tree(&mut replay,&scene,None).unwrap();
    tree.require_no_failure().unwrap();
    let leaf=tree.leaves().next().unwrap();
    let volume: f64 = dimensions.into_iter().product();
    let removed = fixture["nominal"]["volume"].as_f64().unwrap();
    assert!((leaf.volume-volume+removed).abs()<2.5e-8);
}

/// 🔩️ Requires the selected live through-pilot and authored fixture for counterbore placement.
#[test]
fn pillar_counterbore_requires_the_selected_pilot_and_fixture() {
 use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
 use semio_s_artifact_process_process3d_editor::Process3dCommand;
 use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
 use semio_s_artifact_process_process3d_model::snapshot::{piece_id,process_working_scene_from_snapshot,MeasureRecipe,StockMaterial};
 use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
 let fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::PILLAR_DRILL_COUNTERBORE).unwrap();
 let [min,max]:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();let station:[f64;3]=serde_json::from_value(fixture["station"].clone()).unwrap();let table:[[f64;3];2]=serde_json::from_value(fixture["machine"]["table"].clone()).unwrap();let clamp:[[f64;3];2]=serde_json::from_value(fixture["machine"]["clamp"].clone()).unwrap();let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let center:[f64;3]=std::array::from_fn(|i|(min[i]+max[i])*0.5);
 let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=mild-steel ",1);assert_ne!(dsl,boot.dsl);let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();context::install_contributions(&mut app,pack);
 for step in app.snapshot().unwrap().step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
 let stock=app.snapshot().unwrap().stock_id;for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip([dims[0],dims[1],dims[2],center[0],center[1],center[2]]) {settled_action(&mut app,"patchInspector",Some(&DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))])));}
 if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id=="pillarDrill") {let args=DslValue::object([("catalogId".into(),DslValue::String("metal".into())),("machineId".into(),DslValue::String("pillarDrill".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));}
 let select=|app:&mut _,id:String|{let targets=serde_json::to_string(&[serde_json::json!({"granularity":"object","id":id})]).unwrap();let a=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(targets))]);settled_action(app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&a));};
 select(&mut app,stock.clone());let value=fixture["bore"]["radius"].as_f64().unwrap();let setting=DslValue::object([("target".into(),DslValue::String("machine:pillarDrill".into())),("field".into(),DslValue::String("bore.bitRadius".into())),("value".into(),DslValue::String(value.to_string()))]);settled_action(&mut app,"patchInspector",Some(&setting));
 let vec=|v:[f64;3]|DslValue::Array(v.into_iter().map(DslValue::float).collect());let bore=DslValue::object([("machineId".into(),DslValue::String("pillarDrill".into())),("capabilityId".into(),DslValue::String("bore".into())),("position".into(),vec(station))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addStep",Some(&bore)).1));let pilot=app.snapshot().unwrap().step_payloads.last().unwrap().id.clone();select(&mut app,piece_id(&pilot,0));
 let cap=app.snapshot().unwrap().workshop.machines.into_iter().find(|m|m.id=="pillarDrill").unwrap().capabilities.into_iter().find(|c|c.id=="counterbore").unwrap();assert!(matches!(cap.recipe,MeasureRecipe::PillarCounterbore{..}));let count=app.snapshot().unwrap().step_payloads.len();
 let pointer=|position|Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown{position});context::settled_dispatch(&mut app,Process3dCommand::PlaceCapability(place_capability::PlaceCapability{machine_id:"pillarDrill".into(),capability_id:"counterbore".into(), piece_id: None }));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(station),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
 let arm=DslValue::object([("machineId".into(),DslValue::String("pillarDrill".into())),("capabilityId".into(),DslValue::String("counterbore".into())),("tableMin".into(),vec(table[0])),("tableMax".into(),vec(table[1])),("clampMin".into(),vec(clamp[0])),("clampMax".into(),vec(clamp[1]))]);settled_action(&mut app,"armPillarCounterbore",Some(&arm));let invalid=DslValue::object([("machineId".into(),DslValue::String("pillarDrill".into())),("capabilityId".into(),DslValue::String("counterbore".into())),("tableMin".into(),vec(table[1])),("tableMax".into(),vec(table[0])),("clampMin".into(),vec(clamp[0])),("clampMax".into(),vec(clamp[1]))]);settled_action(&mut app,"armPillarCounterbore",Some(&invalid));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(station),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);settled_action(&mut app,"armPillarCounterbore",Some(&arm));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer([station[0]+0.04,station[1],station[2]]),PLACE_CAPABILITY_UTILITY).1));assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(station),PLACE_CAPABILITY_UTILITY).1));
 let after=app.snapshot().unwrap();assert!(matches!(after.step_payloads.last().unwrap().measure,ProcessMeasure::PillarCounterbore{..}));let scene=process_working_scene_from_snapshot(&after);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let leaves:Vec<_>=tree.leaves().filter(|p|p.declared_material()==Some(StockMaterial::MildSteel)).collect();assert_eq!(leaves.len(),1);
 let expected=dims.into_iter().product::<f64>()-std::f64::consts::PI*value*value*dims[2]-std::f64::consts::PI*(0.01_f64.powi(2)-value*value)*0.01;assert!((leaves[0].volume-expected).abs()<1e-10);
}

/// 🌙️ The installed wall chaser creates two stopped kerfs on certified concrete.
#[test]
fn wall_chaser_installed_pointer_places_twin_kerfs() {
    use pack::snapshot::ArtifactPack;
    use semio_s_artifact_process_process3d_commands::world::{place_capability, world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay,replay_tree};
    use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe, process_working_scene_from_snapshot};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;

    let fixture: serde_json::Value = serde_json::from_str(context::workshop_fixtures::WALL_CHASER_TWIN_DISC).unwrap();
    let [min,max]:[[f64;3];2] = serde_json::from_value(fixture["stock"].clone()).unwrap();
    let entry:[f64;3] = serde_json::from_value(fixture["station"].clone()).unwrap();
    let dimensions:[f64;3] = std::array::from_fn(|i| max[i]-min[i]);
    let center:[f64;3] = std::array::from_fn(|i| (min[i]+max[i])*0.5);
    let mut app = context::unseeded_app_with_registry();
    let (packs,_) = shipped_extension_inputs();
    let boot = ::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();
    let dsl = boot.dsl.replacen("stock-payload=","stock-payload=material=concrete ",1);
    assert_ne!(dsl,boot.dsl);
    let files = semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};
    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&files,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();
    context::install_contributions(&mut app,packs);
    for step in app.snapshot().unwrap().step_payloads {
        settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));
    }
    let stock = app.snapshot().unwrap().stock_id;
    for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip(dimensions.into_iter().chain(center)) {
        let args = DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);
        settled_action(&mut app,"patchInspector",Some(&args));
    }
    if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id=="wallChaser") {
        let args = DslValue::object([("catalogId".into(),DslValue::String("concrete".into())),("machineId".into(),DslValue::String("wallChaser".into()))]);
        assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));
    }
    let installed = app.snapshot().unwrap();
    let capability = installed.workshop.machines.iter().find(|m|m.id=="wallChaser").unwrap().capabilities.iter().find(|c|c.id=="chase").unwrap();
    assert!(matches!(capability.recipe,MeasureRecipe::WallChaserTwinKerf {..}));
    let count = installed.step_payloads.len();
    let missing=DslValue::object([("machineId".into(),DslValue::String("wallChaser".into())),("capabilityId".into(),DslValue::String("chase".into()))]);
    assert!(!published_a_document_mutation(&settled_action(&mut app,"addStep",Some(&missing)).1));
    assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
    let select = serde_json::to_string(&[serde_json::json!({"granularity":"object","id":stock})]).unwrap();
    let selection = DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(select))]);
    settled_action(&mut app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&selection));
    context::settled_dispatch(&mut app,Process3dCommand::PlaceCapability(place_capability::PlaceCapability{machine_id:"wallChaser".into(),capability_id:"chase".into(), piece_id: None }));
    let pick = |position| Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown{position});
    let edge = [min[0],entry[1],entry[2]];
    assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pick(edge),PLACE_CAPABILITY_UTILITY).1));
    assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
    assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pick([entry[0],entry[1],entry[2]+2e-8]),PLACE_CAPABILITY_UTILITY).1));
    let after=app.snapshot().unwrap();
    let restored=Process3dSnapshot::decode_pack(&after.encode_pack()).unwrap();
    assert!(matches!(restored.step_payloads.last().unwrap().measure,ProcessMeasure::WallChaserTwinKerf { datum:site,.. } if site==entry));
    let scene=process_working_scene_from_snapshot(&restored);
    let mut replay=ProcessKernelReplay::new();
    let tree=replay_tree(&mut replay,&scene,None).unwrap();
    tree.require_no_failure().unwrap();
    let leaf=tree.leaves().next().unwrap();
    let volume: f64 = dimensions.into_iter().product();
    let radius=fixture["machine"]["radius"].as_f64().unwrap();let kerf=fixture["machine"]["kerf"].as_f64().unwrap();let depth=fixture["cut"]["depth"].as_f64().unwrap();let length=fixture["cut"]["length"].as_f64().unwrap();let a=radius-depth;let chord=(2.0*radius*depth-depth*depth).sqrt();let removed=2.0*kerf*(depth*length+radius*radius*(a/radius).acos()-a*chord);
    assert!((leaf.volume-volume+removed).abs()<2.5e-8);
}

/// 🪵️ Mortiser placement requires the selected timber and all three authored virtual fixtures.
#[test]
fn mortiser_requires_selected_timber_and_virtual_fixtures(){
 use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
 use semio_s_artifact_process_process3d_editor::Process3dCommand;
 use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
 use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe,StockMaterial};
 use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
 let fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::HOLLOW_CHISEL_MORTISER).unwrap();let [min,max]:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();let datum:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();let [table,fence,clamp]:[[[f64;3];2];3]=["table","fence","clamp"].map(|key|serde_json::from_value(fixture["machine"][key].clone()).unwrap());let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let center:[f64;3]=std::array::from_fn(|i|(min[i]+max[i])*0.5);
 let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=timber ",1);assert_ne!(dsl,boot.dsl);let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();context::install_contributions(&mut app,pack);
 for step in app.snapshot().unwrap().step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}let stock=app.snapshot().unwrap().stock_id;for(field,value)in["width","depth","height","posX","posY","posZ"].into_iter().zip([dims[0],dims[1],dims[2],center[0],center[1],center[2]]){settled_action(&mut app,"patchInspector",Some(&DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))])));}
 if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id=="mortiser"){let args=DslValue::object([("catalogId".into(),DslValue::String("wood".into())),("machineId".into(),DslValue::String("mortiser".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));}
 let cap=app.snapshot().unwrap().workshop.machines.into_iter().find(|m|m.id=="mortiser").unwrap().capabilities.into_iter().find(|c|c.id=="mortise").unwrap();assert!(matches!(cap.recipe,MeasureRecipe::HollowChiselMortise{..}));let targets=serde_json::to_string(&[serde_json::json!({"granularity":"object","id":stock})]).unwrap();let select=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(targets))]);settled_action(&mut app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&select));let count=app.snapshot().unwrap().step_payloads.len();
 let pointer=|position|Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown{position});context::settled_dispatch(&mut app,Process3dCommand::PlaceCapability(place_capability::PlaceCapability{machine_id:"mortiser".into(),capability_id:"mortise".into(), piece_id: None }));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
 let vec=|v:[f64;3]|DslValue::Array(v.into_iter().map(DslValue::float).collect());let arm=|table:[[f64;3];2]|DslValue::object([("machineId".into(),DslValue::String("mortiser".into())),("capabilityId".into(),DslValue::String("mortise".into())),("tableMin".into(),vec(table[0])),("tableMax".into(),vec(table[1])),("fenceMin".into(),vec(fence[0])),("fenceMax".into(),vec(fence[1])),("clampMin".into(),vec(clamp[0])),("clampMax".into(),vec(clamp[1]))]);settled_action(&mut app,"armHollowChiselMortise",Some(&arm(table)));settled_action(&mut app,"armHollowChiselMortise",Some(&arm([table[1],table[0]])));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);settled_action(&mut app,"armHollowChiselMortise",Some(&arm(table)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer([min[0],datum[1],datum[2]]),PLACE_CAPABILITY_UTILITY).1));assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));
 let after=app.snapshot().unwrap();assert!(matches!(after.step_payloads.last().unwrap().measure,ProcessMeasure::HollowChiselMortise{..}));let scene=process_working_scene_from_snapshot(&after);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let leaves:Vec<_>=tree.leaves().filter(|p|p.declared_material()==Some(StockMaterial::Timber)).collect();assert_eq!(leaves.len(),1);let cut=&fixture["cut"];let expected=dims.into_iter().product::<f64>()-cut["width"].as_f64().unwrap()*cut["length"].as_f64().unwrap()*cut["depth"].as_f64().unwrap();assert!((leaves[0].volume-expected).abs()<1e-10);
}

/// 🪛️ Requires a real blind pilot and authored virtual fixtures before retaining a separate screw.
#[test]
fn screw_gun_requires_blind_pilot_and_virtual_fixtures(){
 use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};use semio_s_artifact_process_process3d_editor::Process3dCommand;use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};use semio_s_artifact_process_process3d_model::snapshot::{piece_id,process_working_scene_from_snapshot,MeasureRecipe,StockMaterial};use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
 let f:serde_json::Value=serde_json::from_str(context::workshop_fixtures::WOOD_SCREW_GUN).unwrap();let [min,max]:[[f64;3];2]=serde_json::from_value(f["stock"].clone()).unwrap();let datum:[f64;3]=serde_json::from_value(f["datum"].clone()).unwrap();let [table,clamp]:[[[f64;3];2];2]=["table","clamp"].map(|key|serde_json::from_value(f["driver"][key].clone()).unwrap());let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let center:[f64;3]=std::array::from_fn(|i|(min[i]+max[i])*0.5);
 let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=timber ",1);assert_ne!(dsl,boot.dsl);let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();context::install_contributions(&mut app,pack);
 for step in app.snapshot().unwrap().step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}let stock=app.snapshot().unwrap().stock_id;for(field,value)in["width","depth","height","posX","posY","posZ"].into_iter().zip([dims[0],dims[1],dims[2],center[0],center[1],center[2]]){settled_action(&mut app,"patchInspector",Some(&DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))])));}
 for(catalog,machine)in[("wood","screwGun"),("metal","pillarDrill")]{if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id==machine){let args=DslValue::object([("catalogId".into(),DslValue::String(catalog.into())),("machineId".into(),DslValue::String(machine.into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));}}
 let select=|app:&mut _,id:String|{let targets=serde_json::to_string(&[serde_json::json!({"granularity":"object","id":id})]).unwrap();let a=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(targets))]);settled_action(app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&a));};select(&mut app,stock);
 let radius=f["pilot"]["radius"].as_f64().unwrap();let depth=f["pilot"]["depth"].as_f64().unwrap();let tip=f["pilot"]["tipDepth"].as_f64().unwrap();for(field,value)in[("blindBore.bitRadius",radius),("blindBore.blindDepth",depth),("blindBore.pointAngle",2.0*(radius/(tip-depth)).atan())]{let a=DslValue::object([("target".into(),DslValue::String("machine:pillarDrill".into())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::String(value.to_string()))]);settled_action(&mut app,"patchInspector",Some(&a));}let vec=|v:[f64;3]|DslValue::Array(v.into_iter().map(DslValue::float).collect());let bore=DslValue::object([("machineId".into(),DslValue::String("pillarDrill".into())),("capabilityId".into(),DslValue::String("blindBore".into())),("position".into(),vec(datum))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addStep",Some(&bore)).1));let pilot=app.snapshot().unwrap().step_payloads.last().unwrap().id.clone();select(&mut app,piece_id(&pilot,0));
 let cap=app.snapshot().unwrap().workshop.machines.into_iter().find(|m|m.id=="screwGun").unwrap().capabilities.into_iter().find(|c|c.id=="screw").unwrap();assert!(matches!(cap.recipe,MeasureRecipe::ScrewGunDrive{..}));let count=app.snapshot().unwrap().step_payloads.len();let pointer=|position|Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown{position});context::settled_dispatch(&mut app,Process3dCommand::PlaceCapability(place_capability::PlaceCapability{machine_id:"screwGun".into(),capability_id:"screw".into(), piece_id: None }));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
 let arm=|table:[[f64;3];2]|DslValue::object([("machineId".into(),DslValue::String("screwGun".into())),("capabilityId".into(),DslValue::String("screw".into())),("tableMin".into(),vec(table[0])),("tableMax".into(),vec(table[1])),("clampMin".into(),vec(clamp[0])),("clampMax".into(),vec(clamp[1]))]);settled_action(&mut app,"armScrewGunDrive",Some(&arm(table)));settled_action(&mut app,"armScrewGunDrive",Some(&arm([table[1],table[0]])));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);settled_action(&mut app,"armScrewGunDrive",Some(&arm(table)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer([datum[0]+0.03,datum[1],datum[2]]),PLACE_CAPABILITY_UTILITY).1));assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));
 let after=app.snapshot().unwrap();assert!(matches!(after.step_payloads.last().unwrap().measure,ProcessMeasure::ScrewGunDrive{..}));let scene=process_working_scene_from_snapshot(&after);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let leaves:Vec<_>=tree.leaves().collect();assert_eq!(leaves.len(),2);assert_eq!(leaves.iter().filter(|p|p.declared_material()==Some(StockMaterial::Timber)).count(),1);let screw=leaves.iter().find(|p|p.declared_material().is_none()).unwrap();assert!((screw.volume-f["expected"]["screwVolume"].as_f64().unwrap()).abs()<1e-12);
}

/// 🧮️ Capabilities from distinct published extensions compose one saved workpiece.
#[test]
fn shipped_extensions_replay_mixed_capabilities_on_one_workpiece() {
    use pack::snapshot::ArtifactPack;
    use semio_s_artifact_process_process3d_inferences::processed_volume;
    use semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot;

    let fixture: serde_json::Value = serde_json::from_str(context::workshop_fixtures::MIXED_CAPABILITY_REPLAY).expect("mixed capability scenario");
    let (pack, _) = shipped_extension_inputs();
    let mut app = context::unseeded_app_with_registry();
    let receipt = context::install_contributions(&mut app, pack);
    assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Config));

    let mutate = |app: &mut context::Process3dApp, action, args| {
        assert!(published_a_document_mutation(&settled_action(app, action, Some(&args)).1), "{action} did not publish");
    };
    let patch = |app: &mut context::Process3dApp, target: &str, field: &str, value| {
        mutate(app, "patchInspector", DslValue::object([
            ("target".into(), DslValue::String(target.into())),
            ("field".into(), DslValue::String(field.into())),
            ("value".into(), DslValue::float(value)),
        ]));
    };
    let initial = app.snapshot().expect("initial document");
    for step in &initial.step_payloads {
        mutate(&mut app, "removeStep", DslValue::object([("id".into(), DslValue::String(step.id.clone()))]));
    }
    let dimensions: [f64; 3] = serde_json::from_value(fixture["stockMetres"].clone()).expect("box dimensions");
    for (field, value) in ["width", "depth", "height"].into_iter().zip(dimensions) {
        patch(&mut app, &initial.stock_id, field, value);
    }
    patch(&mut app, &initial.stock_id, "posZ", 0.0);

    let steps = fixture["steps"].as_array().expect("extension steps");
    for (index, step) in steps.iter().enumerate() {
        let catalog = step["catalog"].as_str().expect("catalog id");
        let machine = step["machine"].as_str().expect("machine id");
        let capability = step["capability"].as_str().expect("capability id");
        if app.snapshot().expect("workshop").workshop.machines.iter().any(|existing| existing.id == machine) {
            mutate(&mut app, "removeWorkshopMachine", DslValue::object([("id".into(), DslValue::String(machine.into()))]));
        }
        mutate(&mut app, "addWorkshopMachine", DslValue::object([
            ("catalogId".into(), DslValue::String(catalog.into())),
            ("machineId".into(), DslValue::String(machine.into())),
        ]));
        mutate(&mut app, "addStep", DslValue::object([
            ("machineId".into(), DslValue::String(machine.into())),
            ("capabilityId".into(), DslValue::String(capability.into())),
        ]));
        let snapshot = app.snapshot().expect("steps after catalogue action");
        assert_eq!(snapshot.step_payloads.len(), index + 1);
        let id = &snapshot.step_payloads[index].id;
        let position: [f64; 3] = serde_json::from_value(step["positionMetres"].clone()).expect("step position");
        for (field, value) in ["posX", "posY", "posZ"].into_iter().zip(position).filter(|(_, value)| *value != 0.0) {
            patch(&mut app, id, field, value);
        }
    }

    let tolerance = fixture["volumeToleranceCubicMetres"].as_f64().expect("volume tolerance");
    let assert_volume = |scene, prefix, expected: &serde_json::Value| {
        let volume = processed_volume(scene, prefix).unwrap_or_else(|error| panic!("workpiece replay of prefix {prefix:?} failed: {error:?}; steps {:?}", scene.steps.iter().map(|step| (&step.measure, step.enabled)).collect::<Vec<_>>()));
        assert!((volume - expected.as_f64().expect("expected volume")).abs() < tolerance, "prefix {prefix:?} volume {volume}, expected {expected}");
    };
    let snapshot = app.snapshot().expect("saved mixed capability document");
    let reopened = Process3dSnapshot::decode_pack(&snapshot.encode_pack()).expect("reopened mixed capability document");
    let scene = process_working_scene_from_snapshot(&reopened);
    assert_eq!(scene.steps.len(), steps.len());
    for (step, expected) in scene.steps.iter().zip(steps) {
        let machine = reopened.workshop.machines.iter().find(|machine| Some(machine.id.as_str()) == expected["machine"].as_str()).expect("saved workshop machine");
        assert_eq!(machine.catalog_id.as_deref(), expected["catalog"].as_str());
        let origin = step.origin.as_ref().expect("saved machine and capability");
        assert_eq!(Some(origin.machine_id.as_str()), expected["machine"].as_str());
        assert_eq!(Some(origin.capability_id.as_str()), expected["capability"].as_str());
        assert_eq!(Some(step.measure.kind_slug()), expected["measure"].as_str());
        let index = scene.steps.iter().position(|candidate| candidate.id == step.id).expect("step position");
        let input = match expected["input"].as_str() { Some("stock") => reopened.stock_id.clone(), Some("previous") => format!("{}#0", scene.steps[index - 1].id), other => panic!("fixture input kind {other:?}") };
        assert_eq!(step.input, input, "step {} consumes the previous piece", step.id);
        assert_eq!(step.measure.pose().expect("positioned catalogue measure").position, serde_json::from_value::<[f64; 3]>(expected["positionMetres"].clone()).expect("expected position"));
    }
    for (prefix, expected) in fixture["prefixesCubicMetres"].as_array().expect("prefix volumes").iter().enumerate() {
        assert_volume(&scene, Some(prefix), expected);
    }

    let edit = &fixture["drillEdit"];
    let radius = edit["radiusMetres"].as_f64().expect("edited radius");
    patch(&mut app, &scene.steps[1].id, "radius", radius);
    context::install_contributions(&mut app, "[]".into());
    let edited = app.snapshot().expect("document after removing extension contributions");
    let restored = Process3dSnapshot::decode_pack(&edited.encode_pack()).expect("reopened edited document");
    let scene = process_working_scene_from_snapshot(&restored);
    assert!(matches!(scene.steps[1].measure, ProcessMeasure::Drill { radius: stored, .. } if stored == radius));
    assert_volume(&scene, None, &edit["volumeCubicMetres"]);
}



/// 🔧️ The mounted workshop authors each installed capability on suitable stock and checks its replay volume.
#[test]
fn every_shipped_extension_capability_changes_the_workpiece_volume_as_declared() {
    use semio_s_artifact_process_process3d_commands::{engagement::engagement_abort, world::{place_capability, world_pointer_down}};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{processed_mesh, processed_volume};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot, ProcessWorkingScene};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;

    let plunge_fixture:serde_json::Value=serde_json::from_str(context::workshop_fixtures::PLUNGE_GROOVE).unwrap();
    let plunge_points:[[f64;3];2]=[serde_json::from_value(plunge_fixture["tests"][0]["start"].clone()).unwrap(),serde_json::from_value(plunge_fixture["tests"][0]["end"].clone()).unwrap()];
    let band_fixture: serde_json::Value = serde_json::from_str(context::workshop_fixtures::BAND_SAW_CURVE).unwrap();
    let band_stock: [f64; 3] = serde_json::from_value(band_fixture["stock"]["max"].clone()).unwrap();
    let band_points: [[f64; 2]; 3] = serde_json::from_value(band_fixture["points"].clone()).unwrap();
    let (pack, extensions) = shipped_extension_inputs();
    let mut app = context::unseeded_app_with_registry();
    let booted = ::semio_framework_async::poll::resolve_ready(app.0.document_text()).expect("booted document text");
    let dsl = booted.dsl.replacen("stock-payload=", "stock-payload=material=concrete ", 1);
    assert_ne!(dsl, booted.dsl, "stock payload in document text");
    let text = semio_os_kernel::os_store::text_format::ArtifactTextFiles { dsl, ops: booted.ops };
    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0, &text, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())).expect("load concrete stock");
    context::install_contributions(&mut app, pack);
    assert_eq!(app.snapshot().expect("concrete stock").stock_payload.material, Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Concrete));
    let stock_id = app.snapshot().expect("document").stock_id.clone();
    let patch = |app: &mut context::Process3dApp, target: &str, field: &str, value: f64| {
        let args = DslValue::object([("target".into(), DslValue::String(target.into())), ("field".into(), DslValue::String(field.into())), ("value".into(), DslValue::float(value))]);
        settled_action(app, "patchInspector", Some(&args));
    };
    for step in app.snapshot().expect("document").step_payloads {
        settled_action(&mut app, "removeStep", Some(&DslValue::object([("id".into(), DslValue::String(step.id))])));
    }
    let mut table = Vec::new();
    let mut failures = Vec::new();
    for (catalog_id, machines) in &extensions {
        for machine in machines {
            if app.snapshot().expect("document").workshop.machines.iter().any(|existing| existing.id == machine.id) {
                settled_action(&mut app, "removeWorkshopMachine", Some(&DslValue::object([("id".into(), DslValue::String(machine.id.clone()))])));
            }
            let args = DslValue::object([("catalogId".into(), DslValue::String((*catalog_id).into())), ("machineId".into(), DslValue::String(machine.id.clone()))]);
            settled_action(&mut app, "addWorkshopMachine", Some(&args));
            for capability in &machine.capabilities {
                let name = format!("{catalog_id} | {} | {}", machine.id, capability.id);
                if matches!(&capability.recipe,MeasureRecipe::SpotWeld {..}) {assert_eq!((*catalog_id,machine.id.as_str(),capability.id.as_str()),("metal","spotWelder","spotWeld"));spot_weld_installed_selected_pair();table.push(format!("| {catalog_id} | {} | {} | selected contact | ok dedicated mounted law | |",machine.id,capability.id));continue;}
                if matches!(&capability.recipe,MeasureRecipe::BlindRivet {..}) {assert_eq!((*catalog_id,machine.id.as_str(),capability.id.as_str()),("metal","rivetGun","blindRivet"));blind_rivet_installed_selected_pair();table.push(format!("| {catalog_id} | {} | {} | aligned bores | ok dedicated mounted law | |",machine.id,capability.id));continue;}
                if matches!(&capability.recipe,MeasureRecipe::NailGunContact {..}) {assert_eq!((*catalog_id,machine.id.as_str(),capability.id.as_str()),("wood","nailGun","nail"));nail_gun_requires_two_members_and_current_attestation();table.push(format!("| {catalog_id} | {} | {} | contact witness | ok dedicated mounted law | |",machine.id,capability.id));continue;}
                if matches!(&capability.recipe,MeasureRecipe::RotaryHammerAnchorBore {..}) {assert_eq!((*catalog_id,machine.id.as_str(),capability.id.as_str()),("concrete","rotaryHammer","anchorHole"));rotary_hammer_requires_current_fixture_and_extraction();table.push(format!("| {catalog_id} | {} | {} | guarded anchor bore | ok dedicated mounted law | |",machine.id,capability.id));continue;}
                let fitted: Option<(&str, &str, fn())> = match &capability.recipe {
                    MeasureRecipe::ScrewGunDrive { .. } => Some(("screwGun", "screw", screw_gun_requires_blind_pilot_and_virtual_fixtures)),
                    MeasureRecipe::SlidingMiter { .. } => Some((
                        "miterSaw", "miterCut", sliding_miter_installed_pointer_and_direct_command,
                    )),
                    MeasureRecipe::ThicknesserPass { .. } => Some((
                        "thicknesser", "plane",
                        || exercise_installed_drum_planer("thicknesser", "plane", "thicknesser-pass"),
                    )),
                    MeasureRecipe::PocketJigDrill { .. } => Some((
                        "pocketHoleJig", "pocketHole", pocket_jig_installed_world_and_direct_admission,
                    )),
                    MeasureRecipe::OrbitalSand { .. } => Some((
                        "orbitalSander", "sand", orbital_sand_requires_assumed_hold_and_preserves_member,
                    )),
                    MeasureRecipe::JointerPass { .. } => Some((
                        "jointer", "joint",
                        || exercise_installed_drum_planer("jointer", "joint", "jointer-pass"),
                    )),
                    _ => None,
                };
                if let Some((expected_machine, expected_capability, verify)) = fitted {
                    assert_eq!((*catalog_id, machine.id.as_str(), capability.id.as_str()),
                        ("wood", expected_machine, expected_capability));
                    verify();
                    table.push(format!("| {catalog_id} | {} | {} | certified setup | ok dedicated mounted law | |",
                        machine.id, capability.id));
                    continue;
                }
                let fresh = matches!(capability.recipe, MeasureRecipe::VibrateConcrete { .. });
                let bend = matches!(capability.recipe, MeasureRecipe::AirBend { .. });
                let band = matches!(capability.recipe, MeasureRecipe::BandSawCurve { .. });
                let plunge = matches!(capability.recipe, MeasureRecipe::PlungeGroove { .. });
                let shear = matches!(capability.recipe, MeasureRecipe::ShearSheet { .. }) || bend;
                let profile = matches!(&capability.recipe, MeasureRecipe::ThroughProfile { .. });
                let annular = matches!(&capability.recipe, MeasureRecipe::AnnularDrill { .. });
                let countersink = matches!(&capability.recipe, MeasureRecipe::CountersinkCut { .. });
                let twist = matches!(&capability.recipe, MeasureRecipe::TwistDrill { .. });
                let dado = matches!(&capability.recipe, MeasureRecipe::DadoCut { .. });
                let horizontal_band = matches!(&capability.recipe, MeasureRecipe::HorizontalBandCrosscut { .. });
                let chain = matches!(&capability.recipe, MeasureRecipe::ChainBarCrosscut { .. });
                let wire = matches!(&capability.recipe, MeasureRecipe::DiamondWireCrosscut { .. });
                let cold = matches!(&capability.recipe, MeasureRecipe::ColdSawCrosscut { .. });
                let rip = matches!(&capability.recipe, MeasureRecipe::TableRip { .. });
                let circular = matches!(&capability.recipe, MeasureRecipe::CircularCrosscut { .. });
                let desired = if let MeasureRecipe::AnnularDrill { required_material, .. } | MeasureRecipe::TwistDrill { required_material, .. } = &capability.recipe { required_material.key() } else if let MeasureRecipe::ChainBarCrosscut { family, .. } = &capability.recipe { match family { semio_s_artifact_process_process3d_model::snapshot::ChainBarFamily::Timber => "timber", semio_s_artifact_process_process3d_model::snapshot::ChainBarFamily::DiamondConcrete => "concrete" } } else if band || plunge || dado || rip || circular { "timber" } else if profile || shear || horizontal_band || cold || countersink { "mildSteel" } else if fresh { "freshConcrete" } else { "concrete" };
                let material = app.snapshot().expect("stock").stock_payload.material.expect("stock material").key();
                if material != desired {
                    let current = ::semio_framework_async::poll::resolve_ready(app.0.document_text()).expect("document text");
                    let dsl = current.dsl.replacen(&format!("material={}", dsl_material(material)), &format!("material={}", dsl_material(desired)), 1);
                    assert_ne!(dsl, current.dsl);
                    let text = semio_os_kernel::os_store::text_format::ArtifactTextFiles { dsl, ops: current.ops };
                    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0, &text, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())).expect("set stock material");
                }
                let stock = if circular { [0.32,0.26,0.044] } else if rip { [0.55,0.24,0.046] } else if horizontal_band { [0.4,0.08,0.05] } else if chain { [0.3,0.2,0.12] } else if wire { [1.0,0.6,0.4] } else if cold { [0.08,0.3,0.08] } else if dado { [0.4,0.15,0.025] } else if twist || countersink { [0.1,0.1,0.02] } else if plunge { [0.45,0.25,0.03] } else if profile { [0.4, 0.3, 0.01] } else if annular && desired == "mildSteel" { [0.4, 0.3, 0.02] } else if annular { [0.4, 0.35, 0.2] } else if band { band_stock } else if bend { [1.0, 0.6, 0.004] } else if shear { [1.0, 0.6, 0.005] } else { stock_satisfying_rules(capability) };
                let current = app.snapshot().expect("document").stock_payload;
                let WorkingSolid::Box { width, depth, height } = current.solid else { panic!("expected a box stock") };
                let wanted = [("width", stock[0], width), ("depth", stock[1], depth), ("height", stock[2], height), ("posX", 0.0, current.pose.position[0]), ("posY", 0.0, current.pose.position[1]), ("posZ", 0.0, current.pose.position[2])];
                for (field, value, _) in wanted.into_iter().filter(|(_, value, existing)| value != existing) {
                    patch(&mut app, &stock_id, field, value);
                }
                let pilot = if let MeasureRecipe::CountersinkCut { bore, .. } = &capability.recipe {
                    let radius = capability.parameters.iter().find(|parameter| parameter.id == *bore).expect("bore diameter").value / 2.0;
                    if !app.snapshot().expect("workshop").workshop.machines.iter().any(|entry| entry.id == "pillarDrill") {
                        let install = DslValue::object([("catalogId".into(),DslValue::String("metal".into())),("machineId".into(),DslValue::String("pillarDrill".into()))]);
                        assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&install)).1));
                    }
                    let setting = DslValue::object([("target".into(),DslValue::String("machine:pillarDrill".into())),("field".into(),DslValue::String("bore.bitRadius".into())),("value".into(),DslValue::String(radius.to_string()))]);
                    settled_action(&mut app,"patchInspector",Some(&setting));
                    let args = DslValue::object([("machineId".into(), DslValue::String("pillarDrill".into())), ("capabilityId".into(), DslValue::String("bore".into())), ("position".into(),DslValue::Array([0.0,0.0,stock[2]*0.5].into_iter().map(DslValue::float).collect()))]);
                    assert!(published_a_document_mutation(&settled_action(&mut app, "addStep", Some(&args)).1));
                    let pilot = app.snapshot().expect("pilot bore").step_payloads.last().expect("pilot step").id.clone();
                    Some(pilot)
                } else { None };
                let before_steps = app.snapshot().expect("document").step_payloads.len();
                let routed = matches!(&capability.recipe, MeasureRecipe::RoutedPass { .. });
                let mut args = vec![("machineId".into(), DslValue::String(machine.id.clone())), ("capabilityId".into(), DslValue::String(capability.id.clone()))];
                if routed {
                    let coordinates = |values: &[f64]| DslValue::Array(values.iter().copied().map(DslValue::float).collect());
                    args.extend([
                        ("position".into(), coordinates(&[0.0, 0.0, stock[2] / 2.0])),
                        ("start".into(), coordinates(&[-stock[0] / 8.0, 0.0])),
                        ("end".into(), coordinates(&[stock[0] / 8.0, 0.0])),
                    ]);
                }
                if machine.id == "toolChanger" || fresh || shear || annular || pilot.is_some() || twist || dado || horizontal_band || chain || wire || cold || rip || circular {
                    let position = if circular { [-0.01,0.0,stock[2]/2.0] } else if rip { [0.0,0.03,stock[2]/2.0] } else if horizontal_band { [0.05,0.0,stock[2]/2.0] } else if dado { [0.0,-0.005,stock[2]/2.0] } else { [0.0,0.0,stock[2]/2.0] };
                    args.push(("position".into(), DslValue::Array(position.into_iter().map(DslValue::float).collect())));
                }
                let added = if plunge {
                    let arm=||Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:machine.id.clone(),capability_id:capability.id.clone(), piece_id: None });
                    let points=plunge_points.map(|p|[p[0]-stock[0]/2.0,p[1]-stock[1]/2.0,p[2]-stock[2]/2.0]);
                    let click=|app:&mut context::Process3dApp,position| {
                        let command=Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position});
                        published_a_document_mutation(&context::settled_dispatch_with_utility(app,command,PLACE_CAPABILITY_UTILITY).1)
                    };
                    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,arm()).1));
                    assert!(!click(&mut app,points[0]),"{name}: first pick must not publish");
                    let abort=Process3dCommand::EngagementAbort(engagement_abort::EngagementAbort {});
                    assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,abort,PLACE_CAPABILITY_UTILITY).1));
                    assert!(!click(&mut app,points[1]),"{name}: aborted pass cannot commit");
                    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,arm()).1));
                    assert!(!click(&mut app,points[0]),"{name}: first pick");
                    let invalid=[stock[0],stock[1],points[1][2]];
                    assert!(!click(&mut app,invalid),"{name}: off-stock end cannot publish");
                    assert!(click(&mut app,points[1]),"{name}: valid second pick");
                    let after=app.snapshot().expect("groove document");
                    assert!(matches!(&after.step_payloads.last().expect("groove").measure,ProcessMeasure::PlungeGroove {start,end,..} if *start==points[0] && *end==points[1]));
                    true
                } else if circular {
                    let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:machine.id.clone(),capability_id:capability.id.clone(), piece_id: None });
                    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,arm).1));
                    let click=Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position:[-0.01,0.0,stock[2]*0.5]});
                    published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,click,PLACE_CAPABILITY_UTILITY).1)
                } else if profile {
                    let arm = Process3dCommand::PlaceCapability(place_capability::PlaceCapability { machine_id: machine.id.clone(), capability_id: capability.id.clone(), piece_id: None });
                    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app, arm).1));
                    for (index, position) in [[-stock[0] * 0.5, 0.0, stock[2] * 0.5], [stock[0] * 0.5, 0.0, stock[2] * 0.5]].into_iter().enumerate() {
                        let click = Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { position });
                        let (_, receipt) = context::settled_dispatch_with_utility(&mut app, click, PLACE_CAPABILITY_UTILITY);
                        assert_eq!(published_a_document_mutation(&receipt), index == 1, "{name}: nozzle pass pick {index}");
                    }
                    true
                } else if band {
                    let arm = || Process3dCommand::PlaceCapability(place_capability::PlaceCapability { machine_id: machine.id.clone(), capability_id: capability.id.clone(), piece_id: None });
                    let click = |app: &mut context::Process3dApp, [x, y]: [f64; 2]| {
                        let position = [x - stock[0] * 0.5, y - stock[1] * 0.5, stock[2] * 0.5];
                        let click = Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { position });
                        published_a_document_mutation(&context::settled_dispatch_with_utility(app, click, PLACE_CAPABILITY_UTILITY).1)
                    };
                    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app, arm()).1));
                    assert!(!click(&mut app, band_points[0]));
                    assert!(!click(&mut app, band_points[1]));
                    let abort = Process3dCommand::EngagementAbort(engagement_abort::EngagementAbort {});
                    assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app, abort, PLACE_CAPABILITY_UTILITY).1));
                    assert!(!click(&mut app, band_points[2]), "{name}: an aborted contour cannot commit");
                    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app, arm()).1));
                    for (index, point) in band_points.into_iter().enumerate() {
                        assert_eq!(click(&mut app, point), index == 2, "{name}: contour pick {index}");
                    }
                    true
                } else {
                    let action = if routed { "addRoutedPass" } else { "addStep" };
                    published_a_document_mutation(&settled_action(&mut app, action, Some(&DslValue::object(args))).1)
                };
                let snapshot = app.snapshot().expect("document after addStep");
                if !added || snapshot.step_payloads.len() != before_steps + 1 {
                    failures.push(format!("{name}: step not added (published {added}, steps {} -> {})", before_steps, snapshot.step_payloads.len()));
                    table.push(format!("| {catalog_id} | {} | {} | step added | FAIL no step | |", machine.id, capability.id));
                    if let Some(pilot) = pilot {
                        settled_action(&mut app, "removeStep", Some(&DslValue::object([("id".into(), DslValue::String(pilot))])));
                    }
                    continue;
                }
                if !routed && !band && !annular && !profile && !plunge && !twist && !dado && !horizontal_band && !chain && !wire && !cold && !rip && !circular && pilot.is_none() {
                    patch(&mut app, &snapshot.step_payloads[before_steps].id, "posZ", stock[2] / 2.0);
                }
                let full = process_working_scene_from_snapshot(&app.snapshot().expect("positioned document"));
                let prefix = usize::from(pilot.is_some());
                let scene = ProcessWorkingScene { stock: full.stock.clone(), steps: full.steps[before_steps - prefix..=before_steps].to_vec() };
                if band || plunge {
                    settled_action(&mut app, "undo", Some(&DslValue::object([])));
                    assert_eq!(app.snapshot().expect("undone contour").step_payloads.len(), before_steps);
                } else {
                    let removal = DslValue::object([("id".into(), DslValue::String(full.steps[before_steps].id.clone()))]);
                    settled_action(&mut app, "removeStep", Some(&removal));
                }
                if let Some(pilot) = pilot {
                    settled_action(&mut app, "removeStep", Some(&DslValue::object([("id".into(), DslValue::String(pilot))])));
                }
                let (expected, before, after) = match (processed_volume(&scene, Some(prefix)), processed_volume(&scene, Some(prefix + 1)), processed_mesh(&scene, None)) {
                    (Ok(before), Ok(after), Ok(Some(_))) => (if matches!(scene.steps[prefix].measure, ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::WetCure { .. } | ProcessMeasure::ToolChange { .. } | ProcessMeasure::VibrateConcrete { .. } | ProcessMeasure::ShearSheet { .. } | ProcessMeasure::AirBend { .. }) { "unchanged" } else if matches!(scene.steps[prefix].measure, ProcessMeasure::Attach { .. }) { "increase" } else { "decrease" }, before, after),
                    (before, after, mesh) => {
                        failures.push(format!("{name}: preview failed: before {before:?}, after {after:?}, mesh {:?}", mesh.map(|mesh| mesh.is_some())));
                        table.push(format!("| {catalog_id} | {} | {} | preview | FAIL preview {before:?} {after:?} | |", machine.id, capability.id));
                        continue;
                    }
                };
                let delta = after - before;
                let correct = if expected == "unchanged" { delta.abs() <= before * 1e-9 } else if expected == "increase" { delta > before * 1e-9 } else { delta < -before * 1e-9 };
                if !correct {
                    failures.push(format!("{name}: expected {expected}, volume {before} -> {after}"));
                }
                table.push(format!("| {catalog_id} | {} | {} | {expected} | {} {before:.6e} -> {after:.6e} | |", machine.id, capability.id, if correct { "ok" } else { "FAIL" }));
            }
        }
    }
    for row in &table {
        println!("CAPROW{row}");
    }
    assert!(failures.is_empty(), "{} capability failures:\n{}", failures.len(), failures.join("\n"));
}

/// 🤝️ Exercises one installed two-member capability through real multi-selection and a world pick.
fn exercise_mounted_sheet_pair(rivet:bool) {
    use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::processed_volume;
    use semio_s_artifact_process_process3d_model::snapshot::{piece_id,process_working_scene_from_snapshot};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
    let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();
    let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).expect("document");let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=mild-steel ",1);assert_ne!(dsl,boot.dsl);
    let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).expect("steel document");context::install_contributions(&mut app,pack);
    for step in app.snapshot().expect("document").step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
    let stock=app.snapshot().expect("stock").stock_id.clone();let lower=if rivet {[0.08,0.06,0.001]}else{[0.12,0.08,0.001]};
    for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip([lower[0],lower[1],lower[2],0.0,0.0,-0.0005]) {let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);settled_action(&mut app,"patchInspector",Some(&args));}
    let install=|app:&mut context::Process3dApp,machine:&str| {if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id==machine){let args=DslValue::object([("catalogId".into(),DslValue::String("metal".into())),("machineId".into(),DslValue::String(machine.into()))]);assert!(published_a_document_mutation(&settled_action(app,"addWorkshopMachine",Some(&args)).1));}};
    let machine=if rivet {"rivetGun"}else{"spotWelder"};let capability=if rivet {"blindRivet"}else{"spotWeld"};install(&mut app,machine);
    let mode=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("mode".into(),DslValue::String("multiple".into()))]);settled_action(&mut app,semio_framework::SET_SELECTION_MODE_ACTION_ID,Some(&mode));
    let select=|app:&mut context::Process3dApp,ids:&[String]| {let targets=serde_json::to_string(&ids.iter().map(|id|serde_json::json!({"granularity":"object","id":id})).collect::<Vec<_>>()).unwrap();let args=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(targets))]);settled_action(app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&args));let state=::semio_framework_async::poll::resolve_ready(app.0.interaction_state());assert_eq!(state.selection.get("geometry").map(|v|v.ids.as_slice()),Some(ids));};
    let vector=|v:[f64;3]|DslValue::Array(v.into_iter().map(DslValue::float).collect());
    let drill=|app:&mut context::Process3dApp,id:&str,position:[f64;3]| {select(app,&[id.to_owned()]);let args=DslValue::object([("machineId".into(),DslValue::String("pillarDrill".into())),("capabilityId".into(),DslValue::String("bore".into())),("position".into(),vector(position))]);assert!(published_a_document_mutation(&settled_action(app,"addStep",Some(&args)).1));let id=app.snapshot().unwrap().step_payloads.last().unwrap().id.clone();piece_id(&id,0)};
    let lower_id=if rivet {install(&mut app,"pillarDrill");let setting=DslValue::object([("target".into(),DslValue::String("machine:pillarDrill".into())),("field".into(),DslValue::String("bore.bitRadius".into())),("value".into(),DslValue::String("0.0025".into()))]);settled_action(&mut app,"patchInspector",Some(&setting));drill(&mut app,&stock,[0.0,0.0,0.0])} else {stock.clone()};
    select(&mut app,&[lower_id]);let (origin,dimensions)=if rivet {([0.2,-0.028,0.0],[0.07,0.056,0.0015])}else{([-0.04,-0.03,0.0],[0.08,0.06,0.0015])};let place=DslValue::object([("dimensions".into(),vector(dimensions)),("position".into(),vector(origin)),("material".into(),DslValue::String("mildSteel".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"placeMember",Some(&place)).1));let placement=app.snapshot().unwrap().step_payloads.last().unwrap().id.clone();let lower=piece_id(&placement,0);let mut upper=piece_id(&placement,1);
    if rivet {upper=drill(&mut app,&upper,[0.235,0.0,0.0015]);select(&mut app,&[upper]);let mv=DslValue::object([("offset".into(),vector([-0.235,0.0,0.0]))]);assert!(published_a_document_mutation(&settled_action(&mut app,"moveMember",Some(&mv)).1));let moved=app.snapshot().unwrap().step_payloads.last().unwrap().id.clone();upper=piece_id(&moved,0);}
    select(&mut app,&[lower.clone(),upper.clone()]);let before=process_working_scene_from_snapshot(&app.snapshot().unwrap());let before_volume=processed_volume(&before,None).unwrap();
    let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:machine.into(),capability_id:capability.into(), piece_id: None });assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,arm).1));let click=Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position:[0.0,0.0,0.0015]});assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,click,PLACE_CAPABILITY_UTILITY).1));let after=app.snapshot().unwrap();let measure=&after.step_payloads.last().unwrap().measure;assert!(if rivet {matches!(measure,ProcessMeasure::BlindRivet {..})}else{matches!(measure,ProcessMeasure::SpotWeld {..})});let after_volume=processed_volume(&process_working_scene_from_snapshot(&after),None).unwrap();if rivet {assert!(after_volume>before_volume)}else{assert!((after_volume-before_volume).abs()<before_volume*1e-9)}
}

/// 🔥️ Spot weld publishes a real two-member contact event.
#[test]
fn spot_weld_installed_selected_pair() {exercise_mounted_sheet_pair(false)}
/// 🔩️ Blind riveting publishes the installed sleeve through two aligned bores.
#[test]
fn blind_rivet_installed_selected_pair() {exercise_mounted_sheet_pair(true)}

/// 🧪️ An inspector patch that changes nothing leaves the next patch dispatchable.
#[test]
fn a_no_op_inspector_patch_leaves_later_patches_dispatchable() {
    let mut app = context::unseeded_app_with_registry();
    let stock = app.snapshot().expect("document").stock_id.clone();
    let patch = |app: &mut context::Process3dApp, value: f64| {
        let args = DslValue::object([("target".into(), DslValue::String(stock.clone())), ("field".into(), DslValue::String("width".into())), ("value".into(), DslValue::float(value))]);
        published_a_document_mutation(&settled_action(app, "patchInspector", Some(&args)).1)
    };
    assert!(patch(&mut app, 0.31));
    assert!(!patch(&mut app, 0.31));
    assert!(patch(&mut app, 0.32));
}




/// 🔨️ Requires both timber revisions and renewed fixture/trigger attestation for a contact nail.
#[test]
fn nail_gun_requires_two_members_and_current_attestation() {
 use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
 use semio_s_artifact_process_process3d_editor::Process3dCommand;
 use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
 use semio_s_artifact_process_process3d_model::snapshot::{piece_id,process_working_scene_from_snapshot,StockMaterial};
 use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
 let f:serde_json::Value=serde_json::from_str(include_str!("../../../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/wood-nail-gun-contact.json")).unwrap();
 let bounds=|section:&str,key:&str|serde_json::from_value::<[[f64;3];2]>(f[section][key].clone()).unwrap();
 let board=bounds("board","bounds");let back=bounds("backing","bounds");let table=bounds("fixture","table");let clamp=bounds("fixture","clamp");
 let datum:[f64;3]=serde_json::from_value(f["datum"].clone()).unwrap();
 let dims=|b:[[f64;3];2]|std::array::from_fn::<_,3,_>(|i|b[1][i]-b[0][i]);let d=dims(back);let bd=dims(board);let center:[f64;3]=std::array::from_fn(|i|(back[0][i]+back[1][i])*0.5);
 let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();
 let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=timber ",1);assert_ne!(dsl,boot.dsl);let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};
 ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();context::install_contributions(&mut app,pack);
 for step in app.snapshot().unwrap().step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
 let stock=app.snapshot().unwrap().stock_id;
 for(field,value)in["width","depth","height","posX","posY","posZ"].into_iter().zip([d[0],d[1],d[2],center[0],center[1],center[2]]){settled_action(&mut app,"patchInspector",Some(&DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))])));}
 let select=|app:&mut _,id:String|{let targets=serde_json::to_string(&[serde_json::json!({"granularity":"object","id":id})]).unwrap();let a=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(targets))]);settled_action(app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&a));};
 let vec=|v:[f64;3]|DslValue::Array(v.into_iter().map(DslValue::float).collect());select(&mut app,stock);
 let place=DslValue::object([("dimensions".into(),vec(bd)),("position".into(),vec(board[0])),("material".into(),DslValue::String("timber".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"placeMember",Some(&place)).1));
 let placement=app.snapshot().unwrap().step_payloads.last().unwrap().id.clone();let backing=piece_id(&placement,0);let board_id=piece_id(&placement,1);select(&mut app,board_id.clone());
 if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id=="nailGun"){let args=DslValue::object([("catalogId".into(),DslValue::String("wood".into())),("machineId".into(),DslValue::String("nailGun".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));}
 let count=app.snapshot().unwrap().step_payloads.len();let pointer=|position|Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown{position});
 context::settled_dispatch(&mut app,Process3dCommand::PlaceCapability(place_capability::PlaceCapability{machine_id:"nailGun".into(),capability_id:"nail".into(), piece_id: None }));
 assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));
 let arm=|contact:bool,trigger:bool,backing:&str|DslValue::object([("machineId".into(),DslValue::String("nailGun".into())),("capabilityId".into(),DslValue::String("nail".into())),("backingInput".into(),DslValue::String(backing.into())),("tableMin".into(),vec(table[0])),("tableMax".into(),vec(table[1])),("clampMin".into(),vec(clamp[0])),("clampMax".into(),vec(clamp[1])),("contactDepressed".into(),DslValue::Bool(contact)),("triggerIntent".into(),DslValue::Bool(trigger))]);
 settled_action(&mut app,"armNailGunContact",Some(&arm(true,true,&backing)));settled_action(&mut app,"armNailGunContact",Some(&arm(true,false,&backing)));
 assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
 settled_action(&mut app,"armNailGunContact",Some(&arm(true,true,&board_id)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));
 settled_action(&mut app,"armNailGunContact",Some(&arm(true,true,&backing)));assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));
 let snapshot=app.snapshot().unwrap();let scene=process_working_scene_from_snapshot(&snapshot);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let leaves:Vec<_>=tree.leaves().collect();assert_eq!(leaves.len(),3);assert_eq!(leaves.iter().filter(|p|p.declared_material()==Some(StockMaterial::Timber)).count(),2);
}



/// 🧱️ Requires an authored fixture and current extraction witness for a percussion bore.
#[test]
fn rotary_hammer_requires_current_fixture_and_extraction(){
 use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};use semio_s_artifact_process_process3d_editor::Process3dCommand;
 use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,ProcessMeasure};
 use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
 let f:serde_json::Value=serde_json::from_str(include_str!("../../../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/rotary-hammer-anchor-hole.json")).unwrap();
 let b:[[f64;3];2]=serde_json::from_value(f["stock"]["bounds"].clone()).unwrap();let datum:[f64;3]=serde_json::from_value(f["datum"].clone()).unwrap();let table:[[f64;3];2]=serde_json::from_value(f["fixture"]["table"].clone()).unwrap();let clamp:[[f64;3];2]=serde_json::from_value(f["fixture"]["clamp"].clone()).unwrap();
 let dims:[f64;3]=std::array::from_fn(|i|b[1][i]-b[0][i]);let center:[f64;3]=std::array::from_fn(|i|(b[0][i]+b[1][i])*0.5);
 let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).unwrap();let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=concrete ",1);assert_ne!(dsl,boot.dsl);let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).unwrap();context::install_contributions(&mut app,pack);
 for step in app.snapshot().unwrap().step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
 let stock=app.snapshot().unwrap().stock_id;
 for(field,value)in["width","depth","height","posX","posY","posZ"].into_iter().zip([dims[0],dims[1],dims[2],center[0],center[1],center[2]]){settled_action(&mut app,"patchInspector",Some(&DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))])));}
 if !app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id=="rotaryHammer"){let args=DslValue::object([("catalogId".into(),DslValue::String("concrete".into())),("machineId".into(),DslValue::String("rotaryHammer".into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&args)).1));}
 let targets=serde_json::to_string(&[serde_json::json!({"granularity":"object","id":stock})]).unwrap();let select=DslValue::object([("domainId".into(),DslValue::String("geometry".into())),("merge".into(),DslValue::String("replace".into())),("method".into(),DslValue::String("pick".into())),("targets".into(),DslValue::String(targets))]);settled_action(&mut app,semio_framework::INTERACTION_SELECT_ACTION_ID,Some(&select));
 let count=app.snapshot().unwrap().step_payloads.len();let pointer=|position|Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown{position});context::settled_dispatch(&mut app,Process3dCommand::PlaceCapability(place_capability::PlaceCapability{machine_id:"rotaryHammer".into(),capability_id:"anchorHole".into(), piece_id: None }));
 assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));
 let vec=|v:[f64;3]|DslValue::Array(v.into_iter().map(DslValue::float).collect());let arm=|confirmed:bool,t:[[f64;3];2]|DslValue::object([("machineId".into(),DslValue::String("rotaryHammer".into())),("capabilityId".into(),DslValue::String("anchorHole".into())),("tableMin".into(),vec(t[0])),("tableMax".into(),vec(t[1])),("clampMin".into(),vec(clamp[0])),("clampMax".into(),vec(clamp[1])),("dustExtractionConfirmed".into(),DslValue::Bool(confirmed))]);
 settled_action(&mut app,"armRotaryHammerAnchorBore",Some(&arm(true,table)));settled_action(&mut app,"armRotaryHammerAnchorBore",Some(&arm(false,table)));
 assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));
 settled_action(&mut app,"armRotaryHammerAnchorBore",Some(&arm(true,table)));settled_action(&mut app,"armRotaryHammerAnchorBore",Some(&arm(true,[table[1],table[0]])));
 assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
 settled_action(&mut app,"armRotaryHammerAnchorBore",Some(&arm(true,table)));assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));
 let snapshot=app.snapshot().unwrap();assert!(matches!(snapshot.step_payloads.last().unwrap().measure,ProcessMeasure::RotaryHammerAnchorBore{..}));let scene=process_working_scene_from_snapshot(&snapshot);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();assert_eq!(tree.leaves().count(),1);
}

