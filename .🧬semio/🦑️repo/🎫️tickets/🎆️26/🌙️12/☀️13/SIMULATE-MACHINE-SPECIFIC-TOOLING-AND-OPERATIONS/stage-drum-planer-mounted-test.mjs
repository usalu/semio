import assert from "node:assert/strict";import {plannedEdits as prefix} from "./stage-sliding-miter-mounted-test.mjs";
const [path,,before]=prefix[0],anchor="/// 🧮️ Capabilities from distinct published extensions compose one saved workpiece.";assert.equal(before.split(anchor).length,2);
const test=`/// 🪵️ Installed thicknesser and jointer admit the same timber through pointer and direct command.
#[test]
fn drum_planers_installed_world_and_direct_admission() {
    use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/drum-planer-pass.json")).unwrap();
    for (machine,capability,case_id) in [("thicknesser","plane","thicknesser-pass"),("jointer","joint","jointer-pass")] {
        let case=fixture["cases"].as_array().unwrap().iter().find(|row|row["id"]==case_id).unwrap();
        let [min,max]:[[f64;3];2]=serde_json::from_value(case["stock"].clone()).unwrap();let dimensions:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);
        let (pack,_)=shipped_extension_inputs();let mut app=context::unseeded_app_with_registry();let boot=::semio_framework_async::poll::resolve_ready(app.0.document_text()).expect("document");let dsl=boot.dsl.replacen("stock-payload=","stock-payload=material=timber ",1);assert_ne!(dsl,boot.dsl);
        let text=semio_os_kernel::os_store::text_format::ArtifactTextFiles {dsl,ops:boot.ops};::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&text,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx())).expect("timber document");context::install_contributions(&mut app,pack);
        for step in app.snapshot().expect("document").step_payloads {settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id))])));}
        let stock=app.snapshot().expect("document").stock_id.clone();for (field,value) in ["width","depth","height","posX","posY","posZ"].into_iter().zip([dimensions[0],dimensions[1],dimensions[2],0.0,0.0,0.0]) {let args=DslValue::object([("target".into(),DslValue::String(stock.clone())),("field".into(),DslValue::String(field.into())),("value".into(),DslValue::float(value))]);settled_action(&mut app,"patchInspector",Some(&args));}
        if app.snapshot().unwrap().workshop.machines.iter().any(|m|m.id==machine){settled_action(&mut app,"removeWorkshopMachine",Some(&DslValue::object([("id".into(),DslValue::String(machine.into()))])));}
        let install=DslValue::object([("catalogId".into(),DslValue::String("wood".into())),("machineId".into(),DslValue::String(machine.into()))]);assert!(published_a_document_mutation(&settled_action(&mut app,"addWorkshopMachine",Some(&install)).1));
        let snapshot=app.snapshot().unwrap();let cap=snapshot.workshop.machines.iter().find(|m|m.id==machine).unwrap().capabilities.iter().find(|c|c.id==capability).unwrap();assert!(match (&cap.recipe,machine) {(MeasureRecipe::ThicknesserPass {..},"thicknesser")|(MeasureRecipe::JointerPass {..},"jointer")=>true,_=>false});let before=snapshot.step_payloads.len();
        let position=[0.0,0.0,dimensions[2]*0.5];let direct=|p:Option<[f64;3]>| {let mut args=vec![("machineId".into(),DslValue::String(machine.into())),("capabilityId".into(),DslValue::String(capability.into()))];if let Some(p)=p {args.push(("position".into(),DslValue::Array(p.into_iter().map(DslValue::float).collect())));}DslValue::object(args)};
        assert!(!published_a_document_mutation(&settled_action(&mut app,"addStep",Some(&direct(None))).1));assert!(!published_a_document_mutation(&settled_action(&mut app,"addStep",Some(&direct(Some([dimensions[0],0.0,position[2]])))).1));
        let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:machine.into(),capability_id:capability.into()});assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,arm).1));let click=|app:&mut context::Process3dApp,p|published_a_document_mutation(&context::settled_dispatch_with_utility(app,Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position:p}),PLACE_CAPABILITY_UTILITY).1);
        assert!(!click(&mut app,[dimensions[0],0.0,position[2]]));assert_eq!(app.snapshot().unwrap().step_payloads.len(),before);assert!(click(&mut app,position));let after=app.snapshot().unwrap();let step=after.step_payloads.last().unwrap();let (axis,feed,depth)=match &step.measure {ProcessMeasure::ThicknesserPass {axis_x,feed,depth,..}|ProcessMeasure::JointerPass {axis_x,feed,depth,..}=>(*axis_x,*feed,*depth),_=>panic!("planer pass")};assert!(axis.abs()<1e-12&&feed[0]< -dimensions[1]/2.0&&feed[1]>dimensions[1]/2.0);
        let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&process_working_scene_from_snapshot(&after),None).unwrap();tree.require_no_failure().unwrap();let pieces:Vec<_>=tree.leaves().collect();assert_eq!(pieces.len(),1);assert!((pieces[0].volume-dimensions[0]*dimensions[1]*(dimensions[2]-depth)).abs()<1e-10);
        settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id.clone()))])));assert!(published_a_document_mutation(&settled_action(&mut app,"addStep",Some(&direct(Some(position)))).1));
    }
}

`;const after=before.replace(anchor,test+anchor),r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,r.stderr.toString());assert(!Bun.argv.includes('--apply'));export const plannedEdits=[[path,before,after]];console.log('Drum mounted pointer and direct admission staged.');
