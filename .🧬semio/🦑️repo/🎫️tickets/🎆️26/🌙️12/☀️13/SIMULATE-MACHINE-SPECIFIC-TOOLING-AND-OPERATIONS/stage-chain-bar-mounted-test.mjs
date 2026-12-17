import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const path=root+"📌️panels/🛠️workshop/🧪️tests/🔬️unit/🧩️contributions/🦀️.rs",before=await readFile(path,"utf8");
const anchor="/// 🧮️ Capabilities from distinct published extensions compose one saved workpiece.";
assert.equal(before.split(anchor).length,2);
const test=`/// ⛓️ The installed chain family authors one complete bar crosscut by a world pick.
#[test]
fn chain_bar_installed_one_click_and_refusals() {
    use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe,ChainBarFamily};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;

    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/chain-saw-square-cut.json")).unwrap();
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
        let dsl=boot.dsl.replacen("stock-payload=",&format!("stock-payload=material={material} "),1);assert_ne!(dsl,boot.dsl);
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
        let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:machine.into(),capability_id:capability.into()});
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

`;
const after=before.replace(anchor,test+anchor);
const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(fmt.exitCode,0,fmt.stderr.toString());
export const plannedEdits=[[path,before,after]];
console.log("Chain crosscut mounted timber and concrete interaction law staged; no production writes.");
