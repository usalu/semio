import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const path=root+"📌️panels/🛠️workshop/🧪️tests/🔬️unit/🧩️contributions/🦀️.rs";
const before=await readFile(path,"utf8");
const anchor="/// 🧮️ Capabilities from distinct published extensions compose one saved workpiece.";
assert.equal(before.split(anchor).length,2);
const test=`/// 🪚️ One pointer station authors a validated horizontal steel-band cut.
#[test]
fn horizontal_band_installed_one_click_and_refusals() {
    use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::replay_tree;
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe,ProcessKernelReplay as _};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;

    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/horizontal-band.json")).unwrap();
    let [min,max]:[[f64;3];2]=[serde_json::from_value(fixture["stock"]["min"].clone()).unwrap(),serde_json::from_value(fixture["stock"]["max"].clone()).unwrap()];
    let dimensions:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);
    let (pack,_)=shipped_extension_inputs();
    let mut app=context::unseeded_app_with_registry();
    let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).expect("document");
    let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=mildSteel ",1);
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
    let arm=||Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:"metalBandSaw".into(),capability_id:"bandCut".into()});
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

`;
const after=before.replace(anchor,test+anchor).replace(",MeasureRecipe,ProcessKernelReplay as _",",MeasureRecipe");
const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(fmt.exitCode,0,fmt.stderr.toString());
export const plannedEdits=[[path,before,after]];
console.log("Horizontal band mounted workshop one-click law staged and Rust syntax parsed; no production writes.");
