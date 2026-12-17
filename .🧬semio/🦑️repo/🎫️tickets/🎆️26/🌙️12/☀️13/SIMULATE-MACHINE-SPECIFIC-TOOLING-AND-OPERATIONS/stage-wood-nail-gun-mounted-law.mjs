export const mountedLaw = `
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
 context::settled_dispatch(&mut app,Process3dCommand::PlaceCapability(place_capability::PlaceCapability{machine_id:"nailGun".into(),capability_id:"nail".into()}));
 assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));
 let arm=|contact:bool,trigger:bool,backing:&str|DslValue::object([("machineId".into(),DslValue::String("nailGun".into())),("capabilityId".into(),DslValue::String("nail".into())),("backingInput".into(),DslValue::String(backing.into())),("tableMin".into(),vec(table[0])),("tableMax".into(),vec(table[1])),("clampMin".into(),vec(clamp[0])),("clampMax".into(),vec(clamp[1])),("contactDepressed".into(),DslValue::Bool(contact)),("triggerIntent".into(),DslValue::Bool(trigger))]);
 settled_action(&mut app,"armNailGunContact",Some(&arm(true,true,&backing)));settled_action(&mut app,"armNailGunContact",Some(&arm(true,false,&backing)));
 assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));assert_eq!(app.snapshot().unwrap().step_payloads.len(),count);
 settled_action(&mut app,"armNailGunContact",Some(&arm(true,true,&board_id)));assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));
 settled_action(&mut app,"armNailGunContact",Some(&arm(true,true,&backing)));assert!(published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,pointer(datum),PLACE_CAPABILITY_UTILITY).1));
 let snapshot=app.snapshot().unwrap();let scene=process_working_scene_from_snapshot(&snapshot);let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let leaves:Vec<_>=tree.leaves().collect();assert_eq!(leaves.len(),3);assert_eq!(leaves.iter().filter(|p|p.declared_material()==Some(StockMaterial::Timber)).count(),2);
}
`;
