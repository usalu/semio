import assert from "node:assert/strict";import {readFile} from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",path=root+"📌️panels/🛠️workshop/🧪️tests/🔬️unit/🧩️contributions/🦀️.rs",before=await readFile(path,"utf8");
const anchor="/// 🧮️ Capabilities from distinct published extensions compose one saved workpiece.";assert.equal(before.split(anchor).length,2);
const test=`/// 🪚️ Installed table rip routes the ordinary pointer and explicit command through the same admission.
#[test]
fn table_rip_installed_pointer_and_direct_command() {
    use semio_s_artifact_process_process3d_commands::{world::{place_capability,world_pointer_down},step::add_table_rip};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/table-rip-cut.json")).unwrap();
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
    let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:"tableSaw".into(),capability_id:"rip".into()});assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,arm).1));
    let click=|app:&mut context::Process3dApp,position|published_a_document_mutation(&context::settled_dispatch_with_utility(app,Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position}),PLACE_CAPABILITY_UTILITY).1);
    assert!(!click(&mut app,[0.0,dimensions[1]*0.5,position[2]]));assert_eq!(app.snapshot().expect("unchanged").step_payloads.len(),before);
    assert!(click(&mut app,position),"ordinary pointer publishes a valid rip");
    let after=app.snapshot().expect("rip");let step=after.step_payloads.last().unwrap();let ProcessMeasure::TableRip {kerf,station:placed,..}=&step.measure else {panic!("rip measure")};assert!((*placed-station).abs()<1e-12);
    let expected=dimensions[0]*dimensions[1]*dimensions[2]-dimensions[0]**kerf*dimensions[2];let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&process_working_scene_from_snapshot(&after),None).unwrap();tree.require_no_failure().unwrap();let pieces:Vec<_>=tree.leaves().collect();assert_eq!(pieces.len(),2);assert!((pieces.iter().map(|p|p.volume).sum::<f64>()-expected).abs()<1e-10);
    settled_action(&mut app,"removeStep",Some(&DslValue::object([("id".into(),DslValue::String(step.id.clone()))])));
    assert!(published_a_document_mutation(&context::settled_dispatch(&mut app,direct(position)).1),"direct command publishes the same valid rip");
}

`;
const after=before.replace(anchor,test+anchor),r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,r.stderr.toString());assert(!Bun.argv.includes("--apply"));export const plannedEdits=[[path,before,after]];console.log("Table rip mounted pointer and direct command law staged.");
