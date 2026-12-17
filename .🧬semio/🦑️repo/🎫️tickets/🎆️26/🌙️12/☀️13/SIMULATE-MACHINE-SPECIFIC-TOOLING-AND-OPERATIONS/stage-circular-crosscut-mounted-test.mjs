import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const path=root+"📌️panels/🛠️workshop/🧪️tests/🔬️unit/🧩️contributions/🦀️.rs",before=await readFile(path,"utf8");
const anchor="/// 🧮️ Capabilities from distinct published extensions compose one saved workpiece.";assert.equal(before.split(anchor).length,2);
const test=`/// 💎️ One selected timber face station authors a complete square circular saw split.
#[test]
fn circular_installed_one_click_and_edge_refusal() {
    use semio_s_artifact_process_process3d_commands::world::{place_capability,world_pointer_down};
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    use semio_s_artifact_process_process3d_inferences::{replay_tree,ProcessKernelReplay};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot,MeasureRecipe};
    use semio_s_artifact_process_process3d_modes::windows::workpiece::placement::PLACE_CAPABILITY_UTILITY;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/handheld-circular-crosscut.json")).unwrap();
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
    let arm=Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:"circularSaw".into(),capability_id:"crosscut".into()});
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

`;
const after=before.replace(anchor,test+anchor);
const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(fmt.exitCode,0,fmt.stderr.toString());
export const plannedEdits=[[path,before,after]];
console.log("Circular saw mounted timber interaction law staged; no production writes.");
