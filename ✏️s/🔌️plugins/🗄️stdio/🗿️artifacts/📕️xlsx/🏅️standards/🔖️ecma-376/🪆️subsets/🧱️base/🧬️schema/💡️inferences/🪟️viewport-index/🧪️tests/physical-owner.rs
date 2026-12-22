//! 🧪️ Native source identity and sparse physical index law.
use super::*;
use super::window::PhysicalWindowCursor;
use semio_framework_value::{retained_clone::RetainedCloneGrant, retirement::controlled::ControlledRetirement};
use semio_framework_value_clone_source_testing::drive::drive_reply;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{WorksheetAddressCursor, WorksheetAddressStatus};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxSheet, XlsxWorkbook}};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};

fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:256,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn run(d:RetirementDemand,work:u64,mut call:impl for<'r> FnMut(&mut RetainedAllocationEffect<'_>,StepReply<'r>,bool)->Result<StepComplete<'r>,ValueError>)->RetainedCloneStep{drive_reply(grant(d),work,|answer:&Result<RetainedCloneStep,OriginalRetirementFailure>|answer.as_ref().map_or_else(|e|e.retained_progress(),|s|s.progress()),|effect,reply,recover|call(effect,reply,recover)).result.unwrap()}
fn authority(source:&Arc<XlsxSnapshot>)->XlsxWorksheetAuthority{authority_of(source,"Sheet1")}
fn authority_of(source:&Arc<XlsxSnapshot>,sheet:&str)->XlsxWorksheetAuthority{
 let mut cursor=WorksheetAddressCursor::for_snapshot(source);let mut work=1;
 loop{let(_,_,status)=cursor.advance(source,sheet,work,usize::MAX).unwrap();match status{WorksheetAddressStatus::Complete=>break,WorksheetAddressStatus::NeedBudget(next)=>work=next,WorksheetAddressStatus::Progress=>{},demand=>{cursor.reserve(demand).unwrap();}}}
 let authority=cursor.finish_authority(source).unwrap();loop { let bytes = cursor.next_release_bytes(); if bytes == 0 { break; } assert_eq!(cursor.release_storage(bytes), bytes); }cursor.retire_snapshot_binding(source).unwrap();authority
}
fn workbook()->Arc<XlsxSnapshot>{workbook_of(&["Sheet1"])}
fn workbook_of(names:&[&str])->Arc<XlsxSnapshot>{
 let law:serde_json::Value=serde_json::from_str(include_str!("physical.json")).unwrap();let mut snapshot=build_minimal_xlsx(XlsxWorkbook{ date_1904: false,sheets:names.iter().map(|name|XlsxSheet{name:(*name).into(),cells:Vec::new()}).collect(),shared_strings:Vec::new()});
 let sheet=snapshot.xml_parts.iter_mut().find(|part|part.path.ends_with("worksheets/sheet1.xml")).unwrap();let XmlNode::Element{children,..}=sheet.document.root.as_mut().unwrap()else{panic!("worksheet root")};let XmlNode::Element{children:rows,..}=children.iter_mut().find(|node|matches!(node,XmlNode::Element{name,..} if name=="sheetData")).unwrap()else{panic!("sheetData")};rows.clear();
 for row in law["rows"].as_array().unwrap(){let attrs=row["r"].as_u64().map(|n|vec![XmlAttr{name:"r".into(),value:n.to_string()}]).unwrap_or_default();let cells=row["cells"].as_array().unwrap().iter().map(|cell|XmlNode::Element{name:"c".into(),attrs:cell["r"].as_str().map(|r|vec![XmlAttr{name:"r".into(),value:r.into()}]).unwrap_or_default(),children:Vec::new()}).collect();rows.push(XmlNode::Element{name:"row".into(),attrs,children:cells});}Arc::new(snapshot)
}
fn retire(owner: PhysicalWorksheetIndex, body: usize) {
    let mut retirement = ControlledRetirement::retain(owner);
    for turn in 0..100_000 {
        if retirement.terminal_is_empty() { break; }
        let demand = retirement.next_demand(body).unwrap();
        let work = retirement.next_computational_work(body).unwrap();
        run(demand, work, |effect, reply, recover| if recover {
            retirement.recover_step_into(body, effect, reply)
        } else {
            retirement.step_into(body, effect, reply)
        });
        assert!(turn < 99_999);
    }
    assert!(retirement.terminal_is_empty());
}

#[test]
fn physical_first_coordinates_are_bounded_and_source_bound(){
 let source=workbook();let other=Arc::new((*source).clone());let mut input=Some(Arc::clone(&source));let mut proof=Some(authority(&source));let mut output=None;let birth=PhysicalWorksheetIndex::birth_demand();
 run(birth,1,|effect,reply,_|{let p=PhysicalWorksheetIndex::birth(&mut input,&mut proof,4,&mut output,effect)?.unwrap_or_default();Ok(reply.complete(Ok(RetainedCloneStep::Progress(p))))});let mut owner=output.take().unwrap();assert!(!owner.matches_source(&other,4));assert!(!owner.matches_source(&source,5));
 let body=4096;for turn in 0..100_000{if owner.physical_complete(){break}let(d,work)=owner.next_demand(body).unwrap();let denied=run(d,0,|effect,reply,recover|owner.advance_into(&source,4,body,effect,reply,recover));assert_eq!(denied.progress(),Default::default());let result=run(d,work,|effect,reply,recover|owner.advance_into(&source,4,body,effect,reply,recover));assert!(result.progress().fits(grant(d)));assert!(turn<99_999)}assert!(owner.physical_complete());
 let law:serde_json::Value=serde_json::from_str(include_str!("physical.json")).unwrap();let mut observed=Vec::new();let mut last=None;for(key,path)in owner.state.map.as_ref().unwrap().iter(){let pair=((*key >> 96) as u32, (*key >> 64) as u32 + 1);if last==Some(pair){continue}last=Some(pair);observed.push(serde_json::json!({"row":pair.0,"col":pair.1,"path":path}));}assert_eq!(serde_json::Value::Array(observed),law["firstPhysical"]);
 for window in law["windows"].as_array().unwrap() {
  use super::window::{PhysicalWindowBounds, PhysicalWindowCursor};
  let rows = window["rows"].as_array().unwrap();
  let cols = window["cols"].as_array().unwrap();
  let bounds = PhysicalWindowBounds {
   first_row: rows[0].as_u64().unwrap() as u32,
   last_row: rows[1].as_u64().unwrap() as u32,
   first_col: cols[0].as_u64().unwrap() as u32 - 1,
   last_col: cols[1].as_u64().unwrap() as u32 - 1,
  };
  let mut cursor = None;
  let demand = PhysicalWindowCursor::birth_demand();
  run(demand, 1, |effect, reply, _| Ok(reply.complete(Ok(owner.begin_window(&source, 4, bounds, &mut cursor, effect)?))));
  let mut cursor = cursor.unwrap();
  let mut slot = None;
  let mut found = Vec::new();
  for turn in 0..128 {
   let demand = cursor.demand();
   assert!(run(demand, 0, |effect, reply, _| Ok(reply.complete(Ok(cursor.advance(&owner, &source, 4, &mut slot, effect)?)))).progress() == Default::default());
   assert!(slot.is_none());
   let step = run(demand, 1, |effect, reply, _| Ok(reply.complete(Ok(cursor.advance(&owner, &source, 4, &mut slot, effect)?))));
   assert!(step.progress().fits(grant(demand)));
   if let Some(cell) = slot.take() {
    assert!(law["firstPhysical"].as_array().unwrap().contains(&serde_json::json!({"row": cell.row, "col": cell.col + 1, "path": cell.path})));
    found.push(serde_json::json!([cell.row, cell.col + 1]));
   }
   if matches!(step, RetainedCloneStep::Complete(_)) { break; }
   assert!(turn < 127);
  }
  assert_eq!(serde_json::Value::Array(found), window["expected"]);
 }
 retire(owner, body);
}

#[test]
fn rejected_insertion_cannot_publish_an_incomplete_index() {
    let source = workbook();
    let mut input = Some(Arc::clone(&source));
    let mut proof = Some(authority(&source));
    let mut output = None;
    run(PhysicalWorksheetIndex::birth_demand(), 1, |effect, reply, _| {
        let progress = PhysicalWorksheetIndex::birth(&mut input, &mut proof, 4, &mut output, effect)?.unwrap();
        Ok(reply.complete(Ok(RetainedCloneStep::Progress(progress))))
    });
    let mut owner = output.unwrap();
    let body = 4096;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("physical.json")).unwrap();
    let case = &fixture["duplicatePhysicalKey"];
    let key = case["repeatedKey"].as_array().unwrap();
    let repeated = (u128::from(key[0].as_u64().unwrap()) << 96)
        | (u128::from(key[1].as_u64().unwrap() - 1) << 64)
        | u128::from(key[2].as_u64().unwrap());
    let candidate = case["candidate"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize).collect::<Vec<_>>();
    let mut fault_injected = false;
    let mut refused = false;
    for _ in 0..100_000 {
        assert!(!owner.physical_complete());
        if let Some((key, path)) = owner.state.pending.as_mut() {
            if path.as_slice() == candidate {
                *key = repeated;
                fault_injected = true;
            }
        }
        let (demand, work) = match owner.next_demand(body) {
            Ok(quote) => quote,
            Err(error) => {
                assert!(error.to_string().contains("insertion refused its unique path"));
                refused = true;
                break;
            }
        };
        run(demand, work, |effect, reply, recover| owner.advance_into(&source, 4, body, effect, reply, recover));
    }
    assert!(fault_injected && refused);
    assert_eq!(owner.physical_complete(), case["publishes"].as_bool().unwrap());
    retire(owner, body);
}

fn try_run(d: RetirementDemand, work: u64, mut call: impl for<'r> FnMut(&mut RetainedAllocationEffect<'_>, StepReply<'r>, bool) -> Result<StepComplete<'r>, ValueError>) -> Result<RetainedCloneStep, OriginalRetirementFailure> {
    drive_reply(grant(d), work, |answer: &Result<RetainedCloneStep, OriginalRetirementFailure>| answer.as_ref().map_or_else(|e| e.retained_progress(), |s| s.progress()), |effect, reply, recover| call(effect, reply, recover)).result
}

fn birth(source: &Arc<XlsxSnapshot>, sheet: &str, generation: u64) -> PhysicalWorksheetIndex {
    let mut input = Some(Arc::clone(source));
    let mut proof = Some(authority_of(source, sheet));
    let mut output = None;
    run(PhysicalWorksheetIndex::birth_demand(), 1, |effect, reply, _| {
        let progress = PhysicalWorksheetIndex::birth(&mut input, &mut proof, generation, &mut output, effect)?.unwrap_or_default();
        Ok(reply.complete(Ok(RetainedCloneStep::Progress(progress))))
    });
    output.unwrap()
}

fn drive(owner: &mut PhysicalWorksheetIndex, source: &Arc<XlsxSnapshot>, generation: u64, body: usize, turns: Option<usize>) {
    for turn in 0..100_000 {
        if owner.physical_complete() || turns == Some(turn) { return; }
        let (demand, work) = owner.next_demand(body).unwrap();
        run(demand, work, |effect, reply, recover| owner.advance_into(source, generation, body, effect, reply, recover));
    }
    panic!("physical index did not complete");
}

fn revised(source: &Arc<XlsxSnapshot>) -> Arc<XlsxSnapshot> {
    let mut snapshot = (**source).clone();
    let sheet = snapshot.xml_parts.iter_mut().find(|part| part.path.ends_with("worksheets/sheet1.xml")).unwrap();
    let XmlNode::Element { children, .. } = sheet.document.root.as_mut().unwrap() else { panic!("worksheet root") };
    let XmlNode::Element { children: rows, .. } = children.iter_mut().find(|node| matches!(node, XmlNode::Element { name, .. } if name == "sheetData")).unwrap() else { panic!("sheetData") };
    rows.push(XmlNode::Element { name: "row".into(), attrs: vec![XmlAttr { name: "r".into(), value: "9".into() }], children: Vec::new() });
    Arc::new(snapshot)
}

#[test]
fn candidate_visibility_follows_the_logical_identity_law() {
    let law: serde_json::Value = serde_json::from_str(include_str!("identity.json")).unwrap();
    let base = &law["base"];
    let (base_generation, body) = (base["generation"].as_u64().unwrap(), 4096);
    let source = workbook_of(&["Sheet1", "Sheet2"]);
    let other_part = { let other = birth(&source, "Sheet2", base_generation); let part = other.worksheet_part(); retire(other, body); part };
    for case in law["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let identity = &case["identity"];
        let mut owner = birth(&source, "Sheet1", base_generation);
        drive(&mut owner, &source, base_generation, body, if case["complete"].as_bool().unwrap() { None } else { Some(3) });
        assert_eq!(owner.physical_complete(), case["complete"].as_bool().unwrap(), "{name}");
        let query_source = if identity.get("snapshotOwner").is_some() { Arc::new((*source).clone()) } else if identity.get("revision").is_some() { revised(&source) } else { Arc::clone(&source) };
        let query_generation = identity.get("generation").map_or(base_generation, |value| value.as_u64().unwrap());
        let query_part = if identity.get("worksheetPart").is_some() { other_part } else { owner.worksheet_part() };
        let visible = !case["cancelled"].as_bool().unwrap() && owner.serves(&query_source, query_generation, query_part);
        assert_eq!(visible, case["visible"].as_bool().unwrap(), "{name}");
        retire(owner, body);
    }
}

#[test]
fn stale_source_or_generation_is_refused_without_advancing_the_candidate() {
    let source = workbook();
    let body = 4096;
    let mut owner = birth(&source, "Sheet1", 4);
    drive(&mut owner, &source, 4, body, Some(3));
    assert!(!owner.physical_complete());
    let (demand, work) = owner.next_demand(body).unwrap();
    let (phase, ordinal) = (owner.state.phase, owner.state.ordinal);
    for (stale_source, stale_generation) in [(Arc::new((*source).clone()), 4), (revised(&source), 4), (Arc::clone(&source), 5)] {
        let refused = try_run(demand, work, |effect, reply, recover| owner.advance_into(&stale_source, stale_generation, body, effect, reply, recover));
        assert!(refused.is_err());
        assert_eq!((owner.state.phase, owner.state.ordinal), (phase, ordinal));
        assert!(!owner.serves(&stale_source, stale_generation, owner.worksheet_part()));
    }
    drive(&mut owner, &source, 4, body, None);
    assert!(owner.serves(&source, 4, owner.worksheet_part()));
    retire(owner, body);
}

#[test]
fn window_queries_refuse_partial_stale_or_regenerated_indexes() {
    use super::window::PhysicalWindowBounds;
    let source = workbook();
    let body = 4096;
    let bounds = PhysicalWindowBounds { first_row: 1, last_row: 9, first_col: 0, last_col: 9 };
    let mut owner = birth(&source, "Sheet1", 4);
    drive(&mut owner, &source, 4, body, Some(3));
    let mut cursor = None;
    let partial = try_run(PhysicalWindowCursor::birth_demand(), 1, |effect, reply, _| Ok(reply.complete(Ok(owner.begin_window(&source, 4, bounds, &mut cursor, effect)?))));
    assert!(partial.is_err() && cursor.is_none());
    drive(&mut owner, &source, 4, body, None);
    for (stale_source, stale_generation) in [(Arc::new((*source).clone()), 4), (revised(&source), 4), (Arc::clone(&source), 5)] {
        let stale = try_run(PhysicalWindowCursor::birth_demand(), 1, |effect, reply, _| Ok(reply.complete(Ok(owner.begin_window(&stale_source, stale_generation, bounds, &mut cursor, effect)?))));
        assert!(stale.is_err() && cursor.is_none());
    }
    run(PhysicalWindowCursor::birth_demand(), 1, |effect, reply, _| Ok(reply.complete(Ok(owner.begin_window(&source, 4, bounds, &mut cursor, effect)?))));
    let mut cursor = cursor.unwrap();
    let mut slot = None;
    let demand = cursor.demand();
    let regenerated = try_run(demand, 1, |effect, reply, _| Ok(reply.complete(Ok(cursor.advance(&owner, &source, 5, &mut slot, effect)?))));
    let foreign = try_run(demand, 1, |effect, reply, _| Ok(reply.complete(Ok(cursor.advance(&owner, &revised(&source), 4, &mut slot, effect)?))));
    assert!(regenerated.is_err() && foreign.is_err() && slot.is_none());
    retire(owner, body);
}
