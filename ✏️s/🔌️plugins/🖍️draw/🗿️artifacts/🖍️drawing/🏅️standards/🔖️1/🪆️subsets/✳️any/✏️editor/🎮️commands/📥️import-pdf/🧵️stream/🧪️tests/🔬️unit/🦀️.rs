//! 🧪️ The PDF cases of the batch: files that fail, all failing, cancel, shared limits and a target that is gone.
use super::*;
use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller,OriginalTurnFailure};
use semio_framework_value::RetainedCloneGrant;

const SHAPES:&[u8]=include_bytes!("../../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/📄️document/🧪️tests/🧫️fixtures/📄️shapes.pdf");
const LAYERS:&[u8]=include_bytes!("../../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/📄️document/🧪️tests/🧫️fixtures/📄️layers.pdf");
const BROKEN:&[u8]=b"%PDF-1.7\n";

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<26,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:64}}
fn number(value:u64)->DslValue{semio_framework_value::ToValue::to_value(&value)}
fn text(value:&str)->DslValue{DslValue::String(value.to_string())}
fn row(at:usize,length:usize)->DslValue{DslValue::object([("name".to_string(),text(&format!("{at}.pdf"))),("mediaType".to_string(),text("application/pdf")),("byteLength".to_string(),number(length as u64))])}
fn full()->BatchLimits{BatchLimits{count:PDF_BATCH_FILES,file_bytes:MAXIMUM_FILE_BYTES,total_bytes:PDF_BATCH_BYTES as u64}}

#[test]
fn every_case_of_the_fixture(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).unwrap();
 for case in law["cases"].as_array().unwrap(){
  let id=case["id"].as_str().unwrap();
  let files=case["files"].as_array().unwrap().iter().map(|name|match name.as_str(){Some("shapes")=>SHAPES,Some("layers")=>LAYERS,_=>BROKEN}).collect::<Vec<_>>();
  let source=files.concat();
  let mut fields=vec![("files".to_string(),DslValue::Array(files.iter().enumerate().map(|(at,bytes)|row(at,bytes.len())).collect()))];
  if let Some(parent)=case["parentId"].as_str(){fields.push(("parentId".to_string(),text(parent)));}
  if let Some(pages)=case["pages"].as_str(){fields.push(("pages".to_string(),text(pages)));}
  let args=DslValue::object(fields);
  let snapshot=DrawingSnapshot::default();
  let selection=Default::default();
  let request=FileActionSource{byte_length:source.len() as u64,selection:&selection,seed:id,shared:case["shared"]==true};
  let mut limits=full();
  if let Some(files)=case["totalBytesInFiles"].as_u64(){limits.total_bytes=SHAPES.len() as u64*files;}
  let mut total=PdfImportLimits::default();
  if let Some(files)=case["layerLimitInFiles"].as_u64(){total.layers=layers_of_one(&request)*files as usize+WRAPPER_LAYERS;}
  let expect=&case["expect"];
  let budget=Budget{lengths:case["spentBytes"].as_u64().map_or(Vec::new(),|spent|vec![spent as usize/10;10]),..Default::default()};
  let mut stream=match batch(Some(&args),&snapshot,&request,limits,total,budget){
   Ok(stream)=>stream,
   Err(error)=>{assert!(error.to_string().contains(expect["refusal"].as_str().unwrap()),"{id}");continue;}
  };
  let cancel=case["cancelInFile"].as_u64().map(|at|at as usize);
  let output=run(&mut stream,&source,cancel);
  if cancel.is_some(){assert!(output.is_none(),"{id}");continue;}
  let mutations=output.unwrap();
  let groups=stream.take_selection().into_iter().flat_map(|write|write.targets).count();
  assert_eq!(groups as u64,expect["groups"].as_u64().unwrap(),"{id}");
  assert_eq!(mutations.is_empty(),groups==0,"{id}");
  let failed=stream.report().failed.iter().map(|(name,code)|serde_json::json!([name.trim_end_matches(".pdf").parse::<u64>().unwrap(),code])).collect::<Vec<_>>();
  assert_eq!(serde_json::json!(failed),expect["failed"],"{id}");
  let notice=stream.take_notice();
  let also=(1..10).map_while(|at|notice.as_ref()?.params.iter().find(|(name,_)|*name==format!("also{at}")).map(|(_,code)|code.clone())).collect::<Vec<_>>();
  assert_eq!(serde_json::json!(also),expect.get("also").cloned().unwrap_or(serde_json::json!([])),"{id}");
  let notice=notice.map(|notice|notice.code);
  if expect.get("notice").is_some(){assert_eq!(notice,expect["notice"].as_str().map(str::to_string),"{id}");}
 }
}

#[test]
fn one_notice_names_failed_pages_pages_left_out_and_what_was_approximated(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).unwrap();
 for case in law["remarks"].as_array().unwrap(){
  let number=|key:&str|case[key].as_u64().unwrap();
  let budget=Budget{failed_pages:case["failedPages"].as_array().unwrap().iter().map(|page|page.as_u64().unwrap()).collect(),left_out:number("leftOut"),approximated:number("approximated"),..Default::default()};
  let report=BatchReport{files:number("files") as usize,accepted:number("accepted") as usize,..Default::default()};
  let said=remarks(&budget,&report).into_iter().map(|notice|serde_json::json!([notice.code,notice.params.into_iter().map(|(name,value)|(name,serde_json::json!(value))).collect::<serde_json::Map<_,_>>()])).collect::<Vec<_>>();
  assert_eq!(serde_json::json!(said),case["said"],"{}",case["id"]);
 }
}

/// 📏️ The layers one page of the shapes file charges, so that a limit can sit between one and two files.
fn layers_of_one(request:&FileActionSource<'_>)->usize{
 let args=DslValue::object([("files".to_string(),DslValue::Array(vec![row(0,SHAPES.len())]))]);
 let single=FileActionSource{byte_length:SHAPES.len() as u64,selection:request.selection,seed:request.seed,shared:false};
 let mut stream=batch(Some(&args),&DrawingSnapshot::default(),&single,full(),PdfImportLimits::default(),Budget::default()).unwrap();
 run(&mut stream,SHAPES,None).unwrap();
 stream.budget().used.layers
}

/// 🚰️ Drives the stream as the streamed decoder does; `None` when it was cancelled inside the file `cancel`.
fn run(stream:&mut BatchNaturalFileStream<DrawingMutation,Budget>,source:&[u8],cancel:Option<usize>)->Option<Vec<DrawingMutation>>{
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(914),Generation(1),grant(),semio_framework_job::default_now_us,u64::MAX,1<<30);
 caller.retain_dispatch().unwrap();
 let (mut at,mut steps)=(0,0);
 let output=loop{
  steps+=1;
  assert!(steps<100_000);
  let room=stream.input_room();
  if cancel==Some(stream.report().done)&&room==0{break None;}
  if at<source.len()&&room>0{
   let end=source.len().min(at+room.min(4_096));
   stream.push(&source[at..end]).unwrap();
   at=end;
   continue;
  }
  let mut output=None;
  caller.turn(grant(),|cx|cx.with_original_work_loan(1_024,u64::MAX,|cx|{
   if at<source.len(){stream.work(cx).unwrap();}else{output=stream.finish(cx).unwrap();}
   Ok::<(),OriginalTurnFailure>(())
  })).unwrap();
  if output.is_some(){break output;}
 };
 caller.retire(grant());
 output
}
