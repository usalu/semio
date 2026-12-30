//! 📋️ Forty-five literal Forms tables retain the complete owned intrinsic and condition domains.
use semio_framework_value::{ValueError,ValueRefusalKind};
use crate::standards::v1::subsets::any::schema::snapshot::FormsSnapshot;
use crate::{FormExpr,FormQuestion};
use semio_framework_value::DslValue;
use store::sqlite_snapshot::{SqliteDatabase,SqliteSnapshotControl,SqliteSnapshotPhase,artifact::{Projection,Cell}};
#[path="📏️admission/🦀️.rs"]pub mod admission;
pub const SQL:&str=include_str!("🗄️.sql");
pub fn text(value:&Option<String>)->Cell<'_>{value.as_deref().map_or(Cell::Null,Cell::Text)}
fn flag(value:Option<bool>)->Cell<'static>{value.map_or(Cell::Null,|value|Cell::Integer(i64::from(value)))}
fn number(value:Option<u32>)->Cell<'static>{value.map_or(Cell::Null,|value|Cell::Integer(i64::from(value)))}
fn reference(value:Option<i64>)->Cell<'static>{value.map_or(Cell::Null,Cell::Integer)}
pub fn float(value:Option<f64>)->[Cell<'static>;3]{match value{None=>[Cell::Null;3],Some(value)=>[if value.is_nan(){Cell::Null}else{Cell::Real(value)},Cell::Integer(value.to_bits()as i64),Cell::Text(if value.is_nan(){"nan"}else if value==f64::INFINITY{"positiveInfinity"}else if value==f64::NEG_INFINITY{"negativeInfinity"}else{"finite"})]}}
fn words(value:u64)->[Cell<'static>;2]{[Cell::Integer((value>>32)as i64),Cell::Integer((value&0xffffffff)as i64)]}
fn ordinal(value:usize)->Result<Cell<'static>,ValueError>{Ok(Cell::Integer(i64::try_from(value).map_err(|_|ValueError::new(ValueRefusalKind::WorkLimit,"Forms ordinal exceeds signed SQLite domain"))?))}
fn next(value:&mut i64)->Result<i64,ValueError>{*value=value.checked_add(1).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms surrogate identity overflow"))?;Ok(*value)}
struct Projector<'s,'c,'p>{p:Projection<'c,'p>,values:Vec<(&'s DslValue,i64)>,conditions:Vec<(&'s FormExpr,i64)>,value_id:i64,condition_id:i64,total:usize}
impl<'s>Projector<'s,'_,'_>{
 fn value(&mut self,root:&'s DslValue)->Result<i64,ValueError>{
  let root_id=next(&mut self.value_id)?;self.values.push((root,root_id));while let Some((value,id))=self.values.pop(){
   let kind=match value{DslValue::Null=>"null",DslValue::Bool(_)=>"boolean",DslValue::Number(semio_framework_value::Number::UInt(_))=>"unsigned",DslValue::Number(semio_framework_value::Number::Int(_))=>"signed",DslValue::Number(semio_framework_value::Number::Float(_))=>"float",DslValue::String(_)=>"text",DslValue::Bytes(_)=>"bytes",DslValue::Array(_)=>"array",DslValue::Object(_)=>"object"};self.p.insert_key("forms_value",id,&[Cell::Text(kind)])?;
   match value{
    DslValue::Null=>self.p.insert_key("forms_null",id,&[])?,DslValue::Bool(value)=>self.p.insert_key("forms_boolean",id,&[Cell::Integer(i64::from(*value))])?,DslValue::Number(semio_framework_value::Number::UInt(value))=>self.p.insert_key("forms_unsigned",id,&words(*value))?,DslValue::Number(semio_framework_value::Number::Int(value))=>self.p.insert_key("forms_signed",id,&[Cell::Integer(*value)])?,DslValue::Number(semio_framework_value::Number::Float(value))=>self.p.insert_key("forms_float",id,&float(Some(*value)))?,DslValue::String(value)=>self.p.insert_key("forms_text",id,&[Cell::Text(value)])?,
    DslValue::Bytes(value)=>self.p.insert_key("forms_bytes",id,&[Cell::Blob(value)])?,
    DslValue::Array(values)=>{self.p.insert_key("forms_array",id,&[])?;for(i,value)in values.iter().enumerate(){let child=next(&mut self.value_id)?;self.p.insert("forms_array_element",&[Cell::Integer(id),ordinal(i)?,Cell::Integer(child)])?;self.values.push((value,child));}}
    DslValue::Object(values)=>{self.p.insert_key("forms_object",id,&[])?;for(i,(name,value))in values.iter().enumerate(){let child=next(&mut self.value_id)?;self.p.insert("forms_object_member",&[Cell::Integer(id),ordinal(i)?,Cell::Text(name),Cell::Integer(child)])?;self.values.push((value,child));}}
   }self.p.checkpoint_total(self.total)?;
  }Ok(root_id)
 }
 fn binary(&mut self,table:&'static str,id:i64,left:&'s FormExpr,right:&'s FormExpr)->Result<(),ValueError>{let left_id=next(&mut self.condition_id)?;let right_id=next(&mut self.condition_id)?;self.p.insert_key(table,id,&[Cell::Integer(left_id),Cell::Integer(right_id)])?;self.conditions.push((right,right_id));self.conditions.push((left,left_id));Ok(())}
 fn unary(&mut self,table:&'static str,id:i64,expr:&'s FormExpr)->Result<(),ValueError>{let child=next(&mut self.condition_id)?;self.p.insert_key(table,id,&[Cell::Integer(child)])?;self.conditions.push((expr,child));Ok(())}
 fn choices(&mut self,table:&'static str,question:i64,values:&'s Option<Vec<crate::FormQuestionOption>>)->Result<(),ValueError>{for(i,value)in values.iter().flatten().enumerate(){self.p.insert(table,&[Cell::Integer(question),ordinal(i)?,Cell::Text(&value.value),Cell::Text(&value.label),text(&value.src)])?;}Ok(())}
 fn condition(&mut self,root:&'s FormExpr)->Result<i64,ValueError>{
  let root_id=next(&mut self.condition_id)?;self.conditions.push((root,root_id));while let Some((value,id))=self.conditions.pop(){let kind=match value{FormExpr::Const{..}=>"const",FormExpr::Var{..}=>"var",FormExpr::Eq{..}=>"eq",FormExpr::And{..}=>"and",FormExpr::Or{..}=>"or",FormExpr::Truthy{..}=>"truthy",FormExpr::Not{..}=>"not",FormExpr::Greater{..}=>"greater",FormExpr::Less{..}=>"less",FormExpr::Contains{..}=>"contains",FormExpr::Add{..}=>"add",FormExpr::Subtract{..}=>"subtract",FormExpr::Multiply{..}=>"multiply",FormExpr::Divide{..}=>"divide",FormExpr::Concat{..}=>"concat"};self.p.insert_key("forms_condition",id,&[Cell::Text(kind)])?;
   match value{FormExpr::Const{value}=>{let value=self.value(value)?;self.p.insert_key("forms_condition_const",id,&[Cell::Integer(value)])?;}FormExpr::Var{name}=>self.p.insert_key("forms_condition_var",id,&[Cell::Text(name)])?,FormExpr::Eq{left,right}=>self.binary("forms_condition_eq",id,left,right)?,FormExpr::Greater{left,right}=>self.binary("forms_condition_greater",id,left,right)?,FormExpr::Less{left,right}=>self.binary("forms_condition_less",id,left,right)?,FormExpr::Contains{left,right}=>self.binary("forms_condition_contains",id,left,right)?,FormExpr::Truthy{expr}=>self.unary("forms_condition_truthy",id,expr)?,FormExpr::Not{expr}=>self.unary("forms_condition_not",id,expr)?,FormExpr::Add{left,right}=>self.binary("forms_condition_add",id,left,right)?,FormExpr::Subtract{left,right}=>self.binary("forms_condition_subtract",id,left,right)?,FormExpr::Multiply{left,right}=>self.binary("forms_condition_multiply",id,left,right)?,FormExpr::Divide{left,right}=>self.binary("forms_condition_divide",id,left,right)?,FormExpr::And{items}|FormExpr::Or{items}|FormExpr::Concat{items}=>{self.p.insert_key(match value{FormExpr::And{..}=>"forms_condition_and",FormExpr::Concat{..}=>"forms_condition_concat",_=>"forms_condition_or"},id,&[])?;for(i,item)in items.iter().enumerate(){let child=next(&mut self.condition_id)?;self.p.insert("forms_condition_item",&[Cell::Integer(id),ordinal(i)?,Cell::Integer(child)])?;self.conditions.push((item,child));}}}self.p.checkpoint_total(self.total)?;
  }Ok(root_id)
 }
 fn question(&mut self,q:&'s FormQuestion,step:i64,index:usize)->Result<(),ValueError>{
  let default=q.default.as_ref().map(|v|self.value(v)).transpose()?;let params=q.params.as_ref().map(|v|self.value(v)).transpose()?;let condition=q.condition.as_ref().map(|v|self.condition(v)).transpose()?;
  let min=float(q.min);let max=float(q.max);let increment=float(q.step);
  let expression=q.expression.as_ref().map(|v|self.condition(v)).transpose()?;let correct=q.score.as_ref().map(|v|self.value(&v.correct)).transpose()?;
  let id=self.p.insert("forms_question",&[Cell::Integer(step),ordinal(index)?,Cell::Text(&q.id),Cell::Text(&q.label),Cell::Text(&q.kind),text(&q.description),flag(q.required),text(&q.placeholder),reference(default),min[0],min[1],min[2],max[0],max[1],max[2],increment[0],increment[1],increment[2],text(&q.unit),text(&q.text),Cell::Integer(i64::from(q.options.is_some())),Cell::Integer(i64::from(q.fields.is_some())),text(&q.schema),text(&q.src),text(&q.accept),text(&q.example_id),reference(params),reference(condition),text(&q.appearance),flag(q.allow_other),Cell::Integer(i64::from(q.rows.is_some())),text(&q.alt),reference(expression),number(q.score.as_ref().map(|v|v.points)),reference(correct)])?;
  if let Some(rules)=&q.rules{self.p.insert_key("forms_rules",id,&[number(rules.min_length),number(rules.max_length),text(&rules.pattern),number(rules.min_selected),number(rules.max_selected),text(&rules.earliest),text(&rules.latest),text(&rules.message)])?;}
  self.choices("forms_option",id,&q.options)?;self.choices("forms_row",id,&q.rows)?;
  for(i,value)in q.fields.iter().flatten().enumerate(){let scalar=float(value.value);self.p.insert("forms_vector_field",&[Cell::Integer(id),ordinal(i)?,Cell::Text(&value.key),text(&value.label),scalar[0],scalar[1],scalar[2]])?;}Ok(())
 }
}
/** 📤️ Project literal borrowed fields after complete row and cell admission. */
pub fn project<'s>(snapshot:&'s FormsSnapshot,control:&mut SqliteSnapshotControl<'_>)->Result<SqliteDatabase,ValueError>{
 let counts=admission::forecast(snapshot,control,SqliteSnapshotPhase::ProjectSnapshot)?;let frontier=counts.values.checked_mul(size_of::<(&DslValue,i64)>()).and_then(|n|counts.conditions.checked_mul(size_of::<(&FormExpr,i64)>()).and_then(|m|n.checked_add(m))).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"Forms projection frontier byte overflow"))?;control.check_value_bytes(counts.bytes.checked_add(frontier).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"Forms projection frontier byte overflow"))?)?;control.checkpoint(SqliteSnapshotPhase::ProjectSnapshot,0,counts.rows)?;
 let values=store::sqlite_snapshot::transfer::reserve(counts.values,control)?;let conditions=store::sqlite_snapshot::transfer::reserve(counts.conditions,control)?;
 let mut owner=Projector{p:Projection::new(SQL,control)?,values,conditions,value_id:0,condition_id:0,total:counts.rows};
 let document=owner.p.insert("forms_document",&[Cell::Text(&snapshot.schema),Cell::Text(&snapshot.id),Cell::Text(&snapshot.version),text(&snapshot.title),text(&snapshot.definition.description)])?;
 if let Some(page)=&snapshot.definition.welcome{owner.p.insert_key("forms_welcome",document,&[text(&page.title),text(&page.text),text(&page.button)])?;}
 if let Some(page)=&snapshot.definition.thanks{owner.p.insert_key("forms_thanks",document,&[text(&page.title),text(&page.text),text(&page.link_label),text(&page.link_url)])?;}
 if let Some(settings)=&snapshot.definition.settings{owner.p.insert_key("forms_settings",document,&[text(&settings.submit_label),flag(settings.show_progress),flag(settings.review),flag(settings.closed),number(settings.response_limit),flag(settings.show_answers),text(&settings.opens_at),text(&settings.closes_at),flag(settings.shuffle_questions),flag(settings.shuffle_options)])?;}
 if let Some(theme)=&snapshot.definition.theme{let cover=theme.cover.as_ref();let logo=theme.logo.as_ref();owner.p.insert_key("forms_theme",document,&[text(&theme.accent),text(&theme.scheme),text(&theme.font),text(&theme.corners),text(&cover.map(|v|v.src.clone())),text(&cover.map(|v|v.alt.clone())),text(&logo.map(|v|v.src.clone())),text(&logo.map(|v|v.alt.clone()))])?;}
 if let Some(ranges)=&snapshot.definition.results{owner.p.insert_key("forms_results_present",document,&[])?;for(i,range)in ranges.iter().enumerate(){owner.p.insert("forms_result_range",&[Cell::Integer(document),ordinal(i)?,Cell::Integer(i64::from(range.min)),Cell::Integer(i64::from(range.max)),Cell::Text(&range.text)])?;}}
 owner.p.insert_key("forms_structure_child",document,&[Cell::Text(&snapshot.structure.child_id),Cell::Text(&snapshot.structure.target.artifact_id),Cell::Text(&snapshot.structure.target.dialect.artifact_kind),Cell::Text(&snapshot.structure.target.dialect.standard),Cell::Text(&snapshot.structure.target.dialect.subset)])?;
 owner.p.insert_key("forms_results_child",document,&[Cell::Text(&snapshot.results.child_id),Cell::Text(&snapshot.results.target.artifact_id),Cell::Text(&snapshot.results.target.dialect.artifact_kind),Cell::Text(&snapshot.results.target.dialect.standard),Cell::Text(&snapshot.results.target.dialect.subset)])?;
 for(i,step)in snapshot.definition.steps.iter().enumerate(){let condition=step.condition.as_ref().map(|value|owner.condition(value)).transpose()?;let id=owner.p.insert("forms_step",&[Cell::Integer(document),ordinal(i)?,Cell::Text(&step.id),Cell::Text(&step.title),text(&step.description),reference(condition)])?;for(i,question)in step.blocks.iter().enumerate(){owner.question(question,id,i)?;}}
 for(i,response)in snapshot.responses.iter().enumerate(){let timestamp=words(response.submitted_at);let id=owner.p.insert("forms_response",&[Cell::Integer(document),ordinal(i)?,Cell::Text(&response.id),timestamp[0],timestamp[1],Cell::Text(&response.definition_version)])?;for(i,answer)in response.answers.iter().enumerate(){let value=owner.value(&answer.value)?;owner.p.insert("forms_answer",&[Cell::Integer(id),ordinal(i)?,Cell::Text(&answer.question_id),Cell::Text(&answer.label),Cell::Text(&answer.kind),Cell::Integer(value)])?;}}
 owner.p.checkpoint_total(counts.rows)?;owner.p.finish()
}
#[path="📥️reconstruction/🦀️.rs"]pub mod reconstruction;
pub use reconstruction::reconstruct;

impl store::os_store::serialization::ArtifactSqliteSnapshotHost for FormsSnapshot{
 
 
 
 fn retire_sqlite_snapshot(self){reconstruction::retire_snapshot(self)}
 fn preflight_sqlite_snapshot_encoding(&self,encoding:store::sqlite_snapshot::SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>)->Result<(),ValueError>{crate::standards::v1::subsets::any::io::binary::snapshot::pack::preflight(self,encoding,control)}
 fn decode_sqlite_snapshot_native(payload:&store::io_schema::IoPayload,control:&mut SqliteSnapshotControl<'_>,native_control: &mut semio_os_kernel::NativeSnapshotDecodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<Self>>)->store::os_store::serialization::SnapshotReceivingOutcome {let maximum=control.limits().max_rows;store::decode_sqlite_snapshot_record_native(payload,<Self as pack::snapshot::ArtifactDsl>::envelope_id(),crate::standards::v1::subsets::any::io::binary::snapshot::pack::record_spec_producer(), &mut |record,snapshot_output,native| { let constructed: Result<_, ValueError> = (|| {crate::standards::v1::subsets::any::io::binary::snapshot::pack::reconstruct_record_controlled(record,native,maximum)})(); *snapshot_output = Some(constructed?); Ok(()) },control,native_control,output)}
 fn encode_sqlite_snapshot_native(&self,encoding:store::sqlite_snapshot::SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,native_owner:&mut semio_os_kernel::NativeSnapshotEncodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<store::io_schema::IoPayload>>)->store::os_store::serialization::SnapshotReceivingOutcome {let counts=match admission::forecast(self,control,SqliteSnapshotPhase::EncodeNative){Ok(counts)=>counts,Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(store::sqlite_snapshot::SqliteStageFailure::NotStarted(error)),work:0}};store::encode_sqlite_snapshot_record_native(encoding,<Self as pack::snapshot::ArtifactDsl>::envelope_id(),crate::standards::v1::subsets::any::io::binary::snapshot::pack::record_spec_producer(), &mut |native|crate::standards::v1::subsets::any::io::binary::snapshot::pack::record_controlled(self,&counts,native),control,native_owner,output)}
 fn validate_sqlite_snapshot_subset(&self,dialect:&semio_framework_artifact_reference::ArtifactDialect,database:&SqliteDatabase,control:&mut SqliteSnapshotControl<'_>)->store::io_schema::IoResult<()>{
  if dialect.artifact_kind!="s.forms.forms"||dialect.standard!="1"||dialect.subset!="*"{return Err(store::io_schema::IoError::from_value_error(ValueError::new(ValueRefusalKind::UnsupportedOwner,"Forms exact coordinate differs")))}
  let candidate=reconstruct(database,control).map_err(store::io_schema::IoError::from_value_error)?;let actual=project(&candidate,control);reconstruction::retire_snapshot(candidate);
  if project(self,control).map_err(store::io_schema::IoError::from_value_error)?!=actual.map_err(store::io_schema::IoError::from_value_error)?{return Err(store::io_schema::IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue,"Forms relational fields disagree with typed snapshot")))}
  Ok(store::io_schema::IoOutcome::clean(()))
 }
}
impl pack::snapshot::ArtifactSqliteSnapshot for FormsSnapshot {
const SQLITE_SCHEMA:&'static str=SQL;
fn to_sqlite_database(&self,control:&mut SqliteSnapshotControl<'_>)->Result<SqliteDatabase,ValueError>{project(self,control)}
fn from_sqlite_database(database:&SqliteDatabase,control:&mut SqliteSnapshotControl<'_>)->Result<Self,ValueError>{reconstruct(database,control)}
}

