//! 🧫️ Forms exact owner capability precedes semantic and independently edited SQLite I/O.
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::{ValueError, ValueRefusalKind};
use crate::standards::v1::subsets::any::schema::snapshot::FormsSnapshot;
use crate::{FormExpr, FormQuestion};
use semio_framework_value::DslValue;
use store::{sqlite_snapshot::SqliteDatabase, sqlite_snapshot::SqliteSnapshotControl, sqlite_snapshot::SqliteSnapshotPhase};
#[allow(unused_imports)]
use store::{sqlite_snapshot::artifact::Projection, sqlite_snapshot::artifact::Cell};
use crate::standards::v1::subsets::any::io::sqlite::snapshot::{text, float};
use semio_framework_test_original_snapshot_owners as original_owners;
use ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot as _;
use crate::standards::v1::subsets::any::io::sqlite::snapshot::*;
use crate::standards::v1::subsets::any::io::sqlite::snapshot as sqlite;
type Received<T>=store::os_store::serialization::SnapshotReceivingOutput<T>;
type ReceivedTurn=store::os_store::serialization::SnapshotReceivingOutcome;
fn refused(failure:&store::io::control::NativeSnapshotFailure)->ValueError{match failure.cause(){Some(store::io::control::NativeSnapshotCause::Value(error))=>error.clone(),Some(store::io::control::NativeSnapshotCause::Receiving(error))=>error.primary.clone().expect("receiving failure carries its primary"),_=>panic!("native failure carries a value cause")}}
fn received<T>(call:impl FnOnce(&mut Option<Received<T>>)->ReceivedTurn)->Result<T,ValueError>{
 use store::sqlite_snapshot::SqliteStageFailure as Stage;
 fn primary<T>(stage:Stage<T,store::io::control::NativeSnapshotFailure>)->ValueError{match stage{Stage::NotStarted(error)=>error,Stage::Operation(failure)=>refused(&failure),Stage::Settlement{operation,refusal,..}=>match operation{Err(failure)=>refused(&failure),Ok(_)=>refusal},Stage::WorkSettlement{operation,..}=>match operation{Err(failure)=>refused(&failure),Ok(_)=>panic!("work settlement refused")}}}
 let mut output=None;let turn=call(&mut output);match(turn.result,output){(Err(stage),_)=>Err(primary(stage)),(Ok(()),Some(Ok(value)))=>Ok(value),(Ok(()),Some(Err(stage)))=>Err(primary(stage)),(Ok(()),None)=>panic!("original receiving published no output")}
}
fn published<T>(turn:Result<(),store::io::control::NativeSnapshotFailure>,output:Option<store::io_schema::IoResult<T>>)->Result<store::io_schema::IoOutcome<T>,store::io_schema::IoError>{match(turn,output){(_,Some(Err(error)))=>Err(error),(Err(failure),_)=>Err(store::io_schema::IoError::from(failure)),(Ok(()),Some(Ok(value)))=>Ok(value),(Ok(()),None)=>panic!("original codec published no output")}}
fn exported(codec:&store::os_store::serialization::ArtifactSqliteSnapshotCodec,dialect:&semio_framework_artifact_reference::ArtifactDialect,payload:&store::io_schema::IoPayload,control:&mut SqliteSnapshotControl<'_>,owner:&mut store::NativeSnapshotDecodeOwner<'_,'_>)->Result<store::io_schema::IoOutcome<SqliteDatabase>,store::io_schema::IoError>{let mut output=None;let turn=(codec.export)(crate::FORMS_DOCUMENT_SCHEMA,dialect,payload,&mut output,control,owner);published(turn.result,output)}
fn imported(codec:&store::os_store::serialization::ArtifactSqliteSnapshotCodec,dialect:&semio_framework_artifact_reference::ArtifactDialect,database:&mut Option<SqliteDatabase>,encoding:store::sqlite_snapshot::SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,owner:&mut store::NativeSnapshotEncodeOwner<'_,'_>)->Result<store::io_schema::IoOutcome<store::io_schema::IoPayload>,store::io_schema::IoError>{let mut output=None;let turn=(codec.import)(crate::FORMS_DOCUMENT_SCHEMA,dialect,database,encoding,&mut output,control,owner);published(turn.result,output)}
#[path="💰️backing/🦀️.rs"]
mod backing;

#[test]
fn sqlite_snapshot_forms_declared_native_owner_has_semantic_sqlite_capability(){
 let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 assert_eq!(fixture["schema"],crate::FORMS_DOCUMENT_SCHEMA);
 assert!(<FormsSnapshot as ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot>::sqlite_snapshot_codec().is_some(),"the actual owning Forms native declaration must expose its semantic SQLite snapshot codec");
}


fn fixture()->serde_json::Value{serde_json::from_str(fixture_text!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()}
fn string(value:&serde_json::Value,key:&str)->String{value[key].as_str().unwrap().into()}
fn primitive(value:&serde_json::Value)->semio_framework_value::DslValue{
 match value["kind"].as_str().unwrap(){
  "null"=>semio_framework_value::DslValue::Null,"boolean"=>semio_framework_value::DslValue::Bool(value["value"].as_bool().unwrap()),"unsigned"=>semio_framework_value::DslValue::uint(value["value"].as_str().unwrap().parse().unwrap()),"signed"=>semio_framework_value::DslValue::int(value["value"].as_str().unwrap().parse().unwrap()),"float"=>semio_framework_value::DslValue::float(f64::from_bits(u64::from_str_radix(value["bits"].as_str().unwrap(),16).unwrap())),"text"=>semio_framework_value::DslValue::String(string(value,"value")),"bytes"=>semio_framework_value::DslValue::Bytes(value["octets"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap()as u8).collect()),"array"=>semio_framework_value::DslValue::Array(value["items"].as_array().unwrap().iter().map(primitive).collect()),"object"=>semio_framework_value::DslValue::Object(value["members"].as_array().unwrap().iter().map(|v|(string(v,"name"),primitive(&v["value"]))).collect()),_=>panic!("neutral primitive")
 }
}
fn choices(value:&serde_json::Value)->Vec<crate::FormQuestionOption>{value.as_array().unwrap().iter().map(|v|crate::FormQuestionOption{value:string(v,"value"),label:string(v,"label"),src:v["src"].as_str().map(Into::into)}).collect()}
fn condition(node:&serde_json::Value)->FormExpr{
 let side=|key:&str|Box::new(condition(&node[key]));let items=||node["items"].as_array().unwrap().iter().map(condition).collect();
 match node["kind"].as_str().unwrap(){"const"=>FormExpr::Const{value:primitive(&node["value"])},"var"=>FormExpr::Var{name:string(node,"name")},"eq"=>FormExpr::Eq{left:side("left"),right:side("right")},"and"=>FormExpr::And{items:items()},"or"=>FormExpr::Or{items:items()},"truthy"=>FormExpr::Truthy{expr:side("expr")},"not"=>FormExpr::Not{expr:side("expr")},"greater"=>FormExpr::Greater{left:side("left"),right:side("right")},"less"=>FormExpr::Less{left:side("left"),right:side("right")},"contains"=>FormExpr::Contains{left:side("left"),right:side("right")},_=>panic!("neutral condition")}
}
fn definition(value:&serde_json::Value)->crate::schema::definition::FormsDefinition{
 use crate::schema::definition::*;
 let text=|v:&serde_json::Value|v.as_str().map(str::to_string);let w=&value["welcome"];let t=&value["thanks"];let s=&value["settings"];
 FormsDefinition{steps:Vec::new(),description:text(&value["description"]),welcome:Some(FormsWelcome{title:text(&w["title"]),text:text(&w["text"]),button:text(&w["button"])}),thanks:Some(FormsThanks{title:text(&t["title"]),text:text(&t["text"]),link_label:text(&t["linkLabel"]),link_url:text(&t["linkUrl"])}),settings:Some(FormsSettings{submit_label:text(&s["submitLabel"]),show_progress:s["showProgress"].as_bool(),review:s["review"].as_bool(),closed:s["closed"].as_bool(),response_limit:s["responseLimit"].as_u64().map(|v|v as u32),show_answers:s["showAnswers"].as_bool(),opens_at:text(&s["opensAt"]),closes_at:text(&s["closesAt"]),shuffle_questions:s["shuffleQuestions"].as_bool(),shuffle_options:s["shuffleOptions"].as_bool()}),results:None,theme:None}
}
fn choice_question(q:&serde_json::Value)->FormQuestion{
 let r=&q["rules"];let number=|key:&str|r[key].as_u64().map(|v|v as u32);let text=|key:&str|r[key].as_str().map(str::to_string);
 FormQuestion{id:string(q,"id"),label:string(q,"label"),kind:string(q,"kind"),description:None,required:None,placeholder:None,default:None,min:None,max:None,step:None,unit:None,text:None,options:Some(choices(&q["options"])),fields:None,schema:None,src:None,accept:None,example_id:None,params:None,condition:Some(condition(&q["condition"])),rules:Some(crate::playbook::PlaybookBlockRules{min_length:number("minLength"),max_length:number("maxLength"),pattern:text("pattern"),min_selected:number("minSelected"),max_selected:number("maxSelected"),earliest:text("earliest"),latest:text("latest"),message:text("message")}),appearance:Some(string(q,"appearance")),allow_other:q["allowOther"].as_bool(),rows:Some(choices(&q["rows"])),alt:Some(string(q,"alt")),expression:None,score:None}
}
fn specimen()->FormsSnapshot{
 use crate::{FormQuestion,FormQuestionOption,FormVectorField,FormStep,FormExpr};
 use crate::schema::{definition::FormsDefinition,response::{FormsResponse,FormsAnswer}};
 let f=fixture();let q=&f["question"];let values:Vec<_>=f["values"].as_array().unwrap().iter().map(primitive).collect();
 let number=|v:&serde_json::Value,key:&str|f64::from_bits(u64::from_str_radix(v[key].as_str().unwrap(),16).unwrap());
 let question=FormQuestion{id:string(q,"id"),label:string(q,"label"),kind:string(q,"kind"),description:Some(string(q,"description")),required:Some(q["required"].as_bool().unwrap()),placeholder:Some(string(q,"placeholder")),default:Some(semio_framework_value::DslValue::Array(values.clone())),min:Some(number(q,"minimumBits")),max:Some(number(q,"maximumBits")),step:Some(number(q,"incrementBits")),unit:Some(string(q,"unit")),text:Some(string(q,"text")),options:Some(choices(&q["options"])),fields:Some(q["fields"].as_array().unwrap().iter().map(|v|FormVectorField{key:string(v,"key"),label:v["label"].as_str().map(Into::into),value:Some(number(v,"valueBits"))}).collect()),schema:Some(string(q,"questionSchema")),src:Some(string(q,"src")),accept:Some(string(q,"accept")),example_id:Some(string(q,"exampleId")),params:Some(primitive(&f["values"][8])),condition:Some(FormExpr::Eq{left:Box::new(FormExpr::Const{value:primitive(&f["values"][2])}),right:Box::new(FormExpr::Or{items:vec![FormExpr::Var{name:"answer".into()},FormExpr::Truthy{expr:Box::new(FormExpr::And{items:Vec::new()})}]})}), rules: None, appearance: None, allow_other: None, rows: None, alt: None,expression:None,score:None};
 let mut snapshot=FormsSnapshot::default();snapshot.schema=string(&f,"schema");snapshot.id=string(&f,"id");snapshot.version=string(&f,"version");snapshot.title=Some(string(&f,"title"));snapshot.definition=FormsDefinition{steps:vec![FormStep{id:string(&f["step"],"id"),title:string(&f["step"],"title"),description:Some(string(&f["step"],"description")),blocks:vec![question],condition:Some(condition(&f["step"]["condition"]))},FormStep{id:"choices-step".into(),title:String::new(),description:None,blocks:vec![choice_question(&f["choiceQuestion"])],condition:None}],..definition(&f["definition"])};snapshot.responses=vec![FormsResponse{id:string(&f["response"],"id"),submitted_at:f["response"]["submittedAt"].as_str().unwrap().parse().unwrap(),definition_version:string(&f["response"],"definitionVersion"),answers:values.into_iter().enumerate().map(|(i,value)|FormsAnswer{question_id:format!("answer{i}"),label:format!("Label{i}"),kind:"free".into(),value}).collect()},FormsResponse{id:"added".into(),submitted_at:2,definition_version:"1".into(),answers:f["answers"].as_array().unwrap().iter().map(|a|FormsAnswer{question_id:string(a,"questionId"),label:string(a,"label"),kind:string(a,"kind"),value:primitive(&a["value"])}).collect()}];
 snapshot.structure.child_id=string(&f["structure"],"childId");snapshot.structure.target.artifact_id=string(&f["structure"],"artifactId");snapshot.results.child_id=string(&f["results"],"childId");snapshot.results.target.artifact_id=string(&f["results"],"artifactId");snapshot.validate().unwrap();snapshot
}
fn database(snapshot:&FormsSnapshot)->store::sqlite_snapshot::SqliteDatabase{
 let mut callback=|_|true;let mut control=store::sqlite_snapshot::SqliteSnapshotControl::new(&mut callback,Default::default());sqlite::project(snapshot,&mut control).expect("owned Forms native relational projection")
}
#[test]
fn sqlite_snapshot_forms_neutral_typed_state_and_independent_editable_sqlite(){
 use store::sqlite_snapshot::{export_sqlite_database,import_sqlite_database,SqliteSnapshotControl,SqliteDatabaseLimits};
 use std::io::Write;
 let snapshot=specimen();let projected=database(&snapshot);assert_eq!(projected.tables.len(),46);let limits=SqliteDatabaseLimits::default();let bytes=export_sqlite_database(&projected,limits,&mut |_|true).unwrap();
 let script=r#"import{Database}from'bun:sqlite';import assert from'node:assert/strict';const bytes=new Uint8Array(await new Response(Bun.stdin.stream()).arrayBuffer());const db=Database.deserialize(bytes);assert.deepEqual(db.query('PRAGMA integrity_check').get(),{integrity_check:'ok'});assert.deepEqual(db.query('PRAGMA foreign_key_check').all(),[]);assert.deepEqual(db.query('SELECT high,low FROM forms_unsigned ORDER BY id LIMIT 1').get(),{high:4294967295,low:4294967295});assert.deepEqual(db.query("SELECT printf('%016llx',value_ieee754_bits) AS bits,value_numeric_class,value FROM forms_float ORDER BY id LIMIT 1").get(),{bits:'fff0000000000123',value_numeric_class:'nan',value:null});db.run('UPDATE forms_document SET title=?',['Independent SQLite 世界']);process.stdout.write(db.serialize());db.close();"#;
 let mut child=std::process::Command::new("bun").args(["-e",script]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::inherit()).spawn().unwrap();child.stdin.take().unwrap().write_all(&bytes).unwrap();let output=child.wait_with_output().unwrap();assert!(output.status.success());let edited=import_sqlite_database(&output.stdout,limits,&mut |_|true).unwrap();let mut callback=|_|true;let restored=sqlite::reconstruct(&edited,&mut SqliteSnapshotControl::new(&mut callback,limits)).expect("native relational reconstruction");assert_eq!(restored.title.as_deref(),fixture()["editedTitle"].as_str());assert_eq!(database(&restored),{let mut expected=projected;expected.table_mut("forms_document").unwrap().rows[0].values[4]=store::sqlite_snapshot::SqliteValue::Text("Independent SQLite 世界".into());expected});
}
#[test]
fn sqlite_snapshot_forms_native_borrowed_row_frontier_refuses_before_projection(){
 let snapshot=specimen();let mut callback=|_|true;let mut control=store::sqlite_snapshot::SqliteSnapshotControl::new(&mut callback,store::sqlite_snapshot::SqliteDatabaseLimits{max_rows:5,..Default::default()});assert!(sqlite::project(&snapshot,&mut control).unwrap_err().kind==semio_framework_value::ValueRefusalKind::WorkLimit,"actual borrowed full descendant forecast must reject the complete state");
}

fn oracle_sql(database:&store::sqlite_snapshot::SqliteDatabase,sql:&str)->store::sqlite_snapshot::SqliteDatabase{
 use store::sqlite_snapshot::{export_sqlite_database,import_sqlite_database};use std::io::Write;
 let bytes=export_sqlite_database(database,Default::default(),&mut |_|true).unwrap();let sql=serde_json::to_string(sql).unwrap();let script=format!("import{{Database}}from'bun:sqlite';import assert from'node:assert/strict';const db=Database.deserialize(new Uint8Array(await new Response(Bun.stdin.stream()).arrayBuffer()));db.run({sql});assert.deepEqual(db.query('PRAGMA integrity_check').get(),{{integrity_check:'ok'}});assert.deepEqual(db.query('PRAGMA foreign_key_check').all(),[]);process.stdout.write(db.serialize());db.close();");
 let mut child=std::process::Command::new("bun").args(["-e",&script]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::inherit()).spawn().unwrap();child.stdin.take().unwrap().write_all(&bytes).unwrap();let output=child.wait_with_output().unwrap();assert!(output.status.success());import_sqlite_database(&output.stdout,Default::default(),&mut |_|true).unwrap()
}
fn restore(database:&store::sqlite_snapshot::SqliteDatabase)->Result<FormsSnapshot,semio_framework_value::ValueError>{let mut callback=|_|true;let mut control=store::sqlite_snapshot::SqliteSnapshotControl::new(&mut callback,Default::default());sqlite::reconstruct(database,&mut control)}
struct Owned(Option<FormsSnapshot>);
impl Drop for Owned{fn drop(&mut self){if let Some(value)=self.0.take(){sqlite::reconstruction::retire_snapshot(value)}}}
#[test]
fn sqlite_snapshot_forms_independent_surrogates_and_distinct_owned_handles(){
 let snapshot=specimen();let original=database(&snapshot);
 let sql="UPDATE forms_document SET id=1001;UPDATE forms_structure_child SET id=1001,child_id='independent-structure';UPDATE forms_results_child SET id=1001,child_id='independent-results';UPDATE forms_welcome SET id=1001;UPDATE forms_thanks SET id=1001;UPDATE forms_settings SET id=1001;UPDATE forms_step SET document_id=1001;UPDATE forms_response SET document_id=1001;";
 let input=oracle_sql(&original,sql);let restored=Owned(Some(restore(&input).unwrap()));let mut expected=original;expected.table_mut("forms_structure_child").unwrap().rows[0].values[1]=store::sqlite_snapshot::SqliteValue::Text("independent-structure".into());expected.table_mut("forms_results_child").unwrap().rows[0].values[1]=store::sqlite_snapshot::SqliteValue::Text("independent-results".into());assert_eq!(database(restored.0.as_ref().unwrap()),expected);
}
#[test]
fn sqlite_snapshot_forms_native_deep_owned_frontiers_and_retirement(){
 let levels=fixture()["deepLevels"].as_u64().unwrap()as usize;let mut snapshot=Owned(Some(specimen()));let mut value=semio_framework_value::DslValue::uint(u64::MAX);let mut condition=crate::FormExpr::Const{value:semio_framework_value::DslValue::int(i64::MIN)};for _ in 0..levels{value=semio_framework_value::DslValue::Array(vec![value]);condition=crate::FormExpr::Truthy{expr:Box::new(condition)};}
 let q=&mut snapshot.0.as_mut().unwrap().definition.steps[0].blocks[0];if let Some(v)=q.default.replace(value){sqlite::reconstruction::retire_value(v)}if let Some(v)=q.condition.replace(condition){sqlite::reconstruction::retire_condition(v)}
 let projected=database(snapshot.0.as_ref().unwrap());let restored=Owned(Some(restore(&oracle_sql(&projected,"UPDATE forms_document SET title=title;")).unwrap()));assert_eq!(database(restored.0.as_ref().unwrap()),projected);
 let mut observed=false;let mut callback=|p:store::sqlite_snapshot::SqliteSnapshotProgress|{if p.phase==store::sqlite_snapshot::SqliteSnapshotPhase::ReconstructSnapshot&&p.total>levels&&p.completed>=256{observed=true;false}else{true}};let mut control=store::sqlite_snapshot::SqliteSnapshotControl::new(&mut callback,Default::default());assert!(sqlite::reconstruct(&projected,&mut control).unwrap_err().kind==semio_framework_value::ValueRefusalKind::Canceled);assert!(observed);
 let mut callback=|_|true;let mut control=store::sqlite_snapshot::SqliteSnapshotControl::new(&mut callback,store::sqlite_snapshot::SqliteDatabaseLimits{max_value_bytes:1024,..Default::default()});assert!(sqlite::reconstruct(&projected,&mut control).is_err());
}
#[test]
fn sqlite_snapshot_forms_independent_relational_cycles_and_duplicate_metadata_refuse(){
 let original=database(&specimen());let input=oracle_sql(&original,"UPDATE forms_condition_truthy SET expression_id=id;");assert!(restore(&input).is_err(),"SQLite-valid retained condition cycles must refuse");
 let mut snapshot=specimen();snapshot.definition.steps[0].blocks[0].options.as_mut().unwrap().push(crate::FormQuestionOption{value:"duplicate-original".into(),label:"label".into(), src: None});let original=database(&snapshot);let input=oracle_sql(&original,"UPDATE forms_option SET value=(SELECT value FROM forms_option ORDER BY id LIMIT 1);");assert!(restore(&input).is_err(),"SQLite-valid duplicate owned option identity must refuse");
}
#[test]
fn sqlite_snapshot_forms_actual_erased_native_import_requires_owned_output(){
 use store::sqlite_snapshot::{SnapshotEncoding,SqliteSnapshotControl};let value=specimen();let expected=database(&value);let codec=<FormsSnapshot as ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot>::sqlite_snapshot_codec().unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.forms.forms".into(),standard:"1".into(),subset:"*".into()};
 for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let mut callback=|_|true;let mut control=SqliteSnapshotControl::new(&mut callback,Default::default());let payload=original_owners::with_encoding(|native_owner|imported(&codec,&dialect,&mut Some(expected.clone()),encoding,&mut control,native_owner)).expect("actual owned native output");let mut control=SqliteSnapshotControl::new(&mut callback,Default::default());let restored=original_owners::with_decoding(|native_owner|exported(&codec,&dialect,&payload.value,&mut control,native_owner)).expect("actual owned native input");assert_eq!(restored.value,expected);}
}

#[test]
fn sqlite_snapshot_forms_flat_native_deep_both_real_erased_directions(){
 use store::sqlite_snapshot::{SnapshotEncoding,SqliteSnapshotControl};
 let levels=fixture()["deepLevels"].as_u64().unwrap()as usize;let mut owner=Owned(Some(specimen()));let mut value=semio_framework_value::DslValue::float(f64::from_bits(0xfff0000000000123));let mut condition=crate::FormExpr::Const{value:semio_framework_value::DslValue::uint(u64::MAX)};for _ in 0..levels{value=semio_framework_value::DslValue::Object(vec![("ordered".into(),value)]);condition=crate::FormExpr::Truthy{expr:Box::new(condition)}}
 let q=&mut owner.0.as_mut().unwrap().definition.steps[0].blocks[0];if let Some(v)=q.default.replace(value){sqlite::reconstruction::retire_value(v)}if let Some(v)=q.condition.replace(condition){sqlite::reconstruction::retire_condition(v)}
 let expected=database(owner.0.as_ref().unwrap());let codec=crate::standards::v1::subsets::any::io::io().native.codec.snapshot_sqlite.expect("actual declaration-owned provider");let dialect=semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.forms.forms".into(),standard:"1".into(),subset:"*".into()};
 for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let mut callback=|_|true;let mut control=SqliteSnapshotControl::new(&mut callback,Default::default());let payload=original_owners::with_encoding(|native_owner|imported(&codec,&dialect,&mut Some(expected.clone()),encoding,&mut control,native_owner)).unwrap().value;let mut control=SqliteSnapshotControl::new(&mut callback,Default::default());let actual=original_owners::with_decoding(|native_owner|exported(&codec,&dialect,&payload,&mut control,native_owner)).unwrap().value;assert_eq!(actual,expected);}
}
#[test]
fn sqlite_snapshot_forms_controlled_flat_row_admission_and_unicode_output(){
 use store::os_store::serialization::ArtifactSqliteSnapshotHost;use store::sqlite_snapshot::{SnapshotEncoding,SqliteSnapshotControl,SqliteSnapshotPhase};
 let value=specimen();let record=crate::standards::v1::subsets::any::io::binary::snapshot::pack::record(&value).unwrap();let mut callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;let mut c=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(0,&mut callback);assert!(crate::standards::v1::subsets::any::io::binary::snapshot::pack::reconstruct_record_controlled(&record,&mut c,5).unwrap_err().kind==semio_framework_value::ValueRefusalKind::WorkLimit);assert_eq!(c.owned_bytes(),0,"the complete borrowed semantic forecast precedes typed field copies");
 let mut callback=|_|true;assert!(original_owners::with_encoding(|native_owner|received(|out|value.encode_sqlite_snapshot_native(SnapshotEncoding::Text,&mut SqliteSnapshotControl::new(&mut callback,store::sqlite_snapshot::SqliteDatabaseLimits{max_rows:5,..Default::default()}),native_owner,out))).unwrap_err().kind==semio_framework_value::ValueRefusalKind::WorkLimit);
 let f=fixture();let mut value=specimen();value.title=Some(f["unicodeText"].as_str().unwrap().repeat(f["unicodeRepeat"].as_u64().unwrap()as usize));let total=value.title.as_ref().unwrap().len();let mut observed=false;let mut callback=|p:store::sqlite_snapshot::SqliteSnapshotProgress|{if p.phase==SqliteSnapshotPhase::EncodeNative&&p.total==total&&p.completed>=65536{observed=true;false}else{true}};let mut control=SqliteSnapshotControl::new(&mut callback,Default::default());assert!(original_owners::with_encoding(|native_owner|received(|out|value.encode_sqlite_snapshot_native(SnapshotEncoding::Text,&mut control,native_owner,out))).unwrap_err().kind==semio_framework_value::ValueRefusalKind::Canceled);assert!(observed);
}
#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_forms_actual_declared_registry_and_public_typed_file(){
 use semio_os_kernel::io::io_mechanism::{NativeSnapshotRegistration,register_native_snapshots_in_assembly,native_snapshot_sqlite_schema,io_export_sqlite_snapshot,io_import_sqlite_snapshot};
 use store::sqlite_snapshot::{SnapshotEncoding,SqliteDatabaseLimits,export_sqlite_database};
 let declaration=crate::standards::v1::subsets::any::io::io();let dialect=semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.forms.forms".into(),standard:"1".into(),subset:"*".into()};let registration=NativeSnapshotRegistration::from_capability(dialect.clone(),declaration.native.codec).expect("actual declared native codec capability");let assembly=semio_framework_schema_registry::assembly::begin().unwrap();register_native_snapshots_in_assembly(&assembly,&[registration]).unwrap();drop(assembly);assert_eq!(native_snapshot_sqlite_schema(&dialect).unwrap(),sqlite::SQL);
 let value=specimen();let limits=SqliteDatabaseLimits::default();let bytes=async{let original_file_dialect=&dialect;let original_file_input=&value;let original_file_encoding=SnapshotEncoding::Text;let original_file_limits=limits;let original_file_progress:&mut dyn FnMut(semio_os_kernel::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;semio_os_kernel::io::testing::with_snapshot_file_decoding(semio_os_kernel::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|io_export_sqlite_snapshot(original_file_dialect,original_file_input,original_file_encoding,sqlite_control,native_owner).await).await}.await.unwrap().value;let parsed=store::sqlite_snapshot::import_sqlite_database(&bytes,limits,&mut |_|true).unwrap();let edited=oracle_sql(&parsed,"UPDATE forms_document SET title='Independent SQLite 世界';");let bytes=export_sqlite_database(&edited,limits,&mut |_|true).unwrap();let restored=Owned(Some(async{let original_file_dialect=&dialect;let original_file_input=&bytes;let original_file_limits=limits;let original_file_progress:&mut dyn FnMut(semio_os_kernel::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;semio_os_kernel::io::testing::with_snapshot_file_encoding(semio_os_kernel::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|io_import_sqlite_snapshot::<FormsSnapshot>(original_file_dialect,original_file_input,sqlite_control,native_owner).await).await}.await.unwrap().value));assert_eq!(restored.0.as_ref().unwrap().title.as_deref(),Some("Independent SQLite 世界"));let mut expected=database(&value);expected.table_mut("forms_document").unwrap().rows[0].values[4]=store::sqlite_snapshot::SqliteValue::Text("Independent SQLite 世界".into());assert_eq!(database(restored.0.as_ref().unwrap()),expected);
}

#[test]
fn sqlite_snapshot_forms_shared_bytes_are_identical_in_both_implementations(){
 use store::sqlite_snapshot::{export_sqlite_database,import_sqlite_database};
 let shared=include_bytes!("🧫️fixtures/🪶️bytes/🗄️.sqlite");let limits=Default::default();let parsed=import_sqlite_database(shared,limits,&mut |_|true).expect("TypeScript bytes");
 let restored=Owned(Some(restore(&parsed).expect("TypeScript relations")));assert_eq!(restored.0.as_ref(),Some(&specimen()));
 assert_eq!(export_sqlite_database(&database(&specimen()),Default::default(),&mut |_|true).unwrap().as_slice(),shared.as_slice());
}
#[test]
fn sqlite_snapshot_forms_truncated_or_corrupt_bytes_are_refused_without_a_panic(){
 use store::sqlite_snapshot::import_sqlite_database;
 let shared=include_bytes!("🧫️fixtures/🪶️bytes/🗄️.sqlite");let read=|bytes:&[u8]|import_sqlite_database(bytes,Default::default(),&mut |_|true).and_then(|database|restore(&database)).map(|value|Owned(Some(value)));
 for length in(0..shared.len()).step_by(997).chain([shared.len()-1]){assert!(read(&shared[..length]).is_err(),"length {length}");}
 for at in(0..shared.len()).step_by(211){let mut corrupt=shared.to_vec();corrupt[at]^=0xff;let _=read(&corrupt);}
}
#[test]
fn sqlite_snapshot_forms_added_relations_refuse_cycles_duplicates_and_gaps(){
 let original=database(&specimen());
 for edit in["UPDATE forms_condition_not SET expression_id=id;","UPDATE forms_row SET value='r1';","UPDATE forms_row SET ordinal=ordinal+1;"]{assert!(restore(&oracle_sql(&original,edit)).is_err(),"{edit}");}
}
#[test]
fn sqlite_snapshot_forms_admission_counts_exactly_every_stored_row(){
 let value=specimen();let rows=database(&value).tables.iter().map(|table|table.rows.len()).sum::<usize>();
 let mut callback=|_|true;let counts=sqlite::admission::forecast(&value,&mut SqliteSnapshotControl::new(&mut callback,Default::default()),SqliteSnapshotPhase::ProjectSnapshot).expect("admitted");assert_eq!(counts.rows,rows);
 let mut callback=|_|true;assert!(sqlite::project(&value,&mut SqliteSnapshotControl::new(&mut callback,store::sqlite_snapshot::SqliteDatabaseLimits{max_rows:rows,..Default::default()})).is_ok());
 let mut callback=|_|true;assert!(sqlite::project(&value,&mut SqliteSnapshotControl::new(&mut callback,store::sqlite_snapshot::SqliteDatabaseLimits{max_rows:rows-1,..Default::default()})).is_err());
}
