//! 📥️ Literal Forms relationships reconstruct typed ownership with bounded frontiers.
use semio_framework_value::{ValueError,ValueRefusalKind};
use super::{SQL,FormsSnapshot};
use crate::{FormExpr,FormQuestion,FormStep,FormQuestionOption,FormVectorField};
use crate::schema::definition::{FormsDefinition,FormsSettings,FormsThanks,FormsWelcome,FormsTheme,FormsPicture};
use crate::playbook::PlaybookBlockRules;
use crate::schema::response::{FormsAnswer, FormsResponse};
use semio_framework_value::DslValue;
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use store::sqlite_snapshot::{SqliteDatabase,SqliteTable,SqliteRow,SqliteValue,SqliteSnapshotControl,SqliteSnapshotPhase,validate_sqlite_database_schema_controlled};
use std::ops::Range;
const TABLES:usize=46;
const NAMES:[&str;TABLES]=["forms_document","forms_structure_child","forms_results_child","forms_welcome","forms_thanks","forms_settings","forms_step","forms_question","forms_rules","forms_option","forms_row","forms_vector_field","forms_response","forms_answer","forms_condition","forms_condition_const","forms_condition_var","forms_condition_eq","forms_condition_and","forms_condition_or","forms_condition_truthy","forms_condition_not","forms_condition_greater","forms_condition_less","forms_condition_contains","forms_condition_item","forms_value","forms_null","forms_boolean","forms_unsigned","forms_signed","forms_float","forms_text","forms_bytes","forms_array","forms_array_element","forms_object","forms_object_member","forms_condition_add","forms_condition_subtract","forms_condition_multiply","forms_condition_divide","forms_condition_concat","forms_result_range","forms_results_present","forms_theme"];
const WIDTHS:[usize;TABLES]=[6,6,6,4,5,11,7,36,9,6,6,8,7,7,2,2,2,3,1,1,2,2,3,3,3,4,2,1,2,3,2,4,2,2,1,4,1,5,3,3,3,3,1,6,1,9];
const fn table(name:&str)->usize{let mut index=0;loop{let a=NAMES[index].as_bytes();let b=name.as_bytes();let mut at=0;while at<a.len()&&at<b.len()&&a[at]==b[at]{at+=1;}if at==a.len()&&at==b.len(){return index}index+=1;}}
const DOCUMENT:usize=table("forms_document");
const STRUCTURE:usize=table("forms_structure_child");
const RESULTS:usize=table("forms_results_child");
const WELCOME:usize=table("forms_welcome");
const THANKS:usize=table("forms_thanks");
const SETTINGS:usize=table("forms_settings");
const STEP:usize=table("forms_step");
const QUESTION:usize=table("forms_question");
const RULES:usize=table("forms_rules");
const OPTION:usize=table("forms_option");
const ROW:usize=table("forms_row");
const FIELD:usize=table("forms_vector_field");
const RESPONSE:usize=table("forms_response");
const ANSWER:usize=table("forms_answer");
const CONDITION:usize=table("forms_condition");
const ITEM:usize=table("forms_condition_item");
const VALUE:usize=table("forms_value");
const BYTES:usize=table("forms_bytes");
const ELEMENT:usize=table("forms_array_element");
const MEMBER:usize=table("forms_object_member");
const RANGE:usize=table("forms_result_range");
const RANGES:usize=table("forms_results_present");
const THEME:usize=table("forms_theme");
const ORDERED:[usize;10]=[STEP,QUESTION,OPTION,ROW,FIELD,RESPONSE,ANSWER,ITEM,ELEMENT,RANGE];
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Relation{table:usize,parent:i64,ordinal:i64,index:usize}
pub fn retire_value(value:DslValue){<DslValue as semio_framework_value::FromValue>::retire_decoded(value)}
pub fn retire_condition(root:FormExpr){let mut pending=vec![root];while let Some(value)=pending.pop(){match value{FormExpr::Const{value}=>retire_value(value),FormExpr::Var{..}=>{},FormExpr::Eq{left,right}|FormExpr::Greater{left,right}|FormExpr::Less{left,right}|FormExpr::Contains{left,right}|FormExpr::Add{left,right}|FormExpr::Subtract{left,right}|FormExpr::Multiply{left,right}|FormExpr::Divide{left,right}=>{pending.push(*left);pending.push(*right);},FormExpr::And{mut items}|FormExpr::Or{mut items}|FormExpr::Concat{mut items}=>pending.append(&mut items),FormExpr::Truthy{expr}|FormExpr::Not{expr}=>pending.push(*expr)}}}
pub fn retire_snapshot(mut snapshot:FormsSnapshot){for step in &mut snapshot.definition.steps{if let Some(v)=step.condition.take(){retire_condition(v)}for q in &mut step.blocks{if let Some(v)=q.default.take(){retire_value(v)}if let Some(v)=q.params.take(){retire_value(v)}if let Some(v)=q.condition.take(){retire_condition(v)}if let Some(v)=q.expression.take(){retire_condition(v)}if let Some(v)=q.score.take(){retire_value(v.correct)}}}for r in &mut snapshot.responses{for a in &mut r.answers{retire_value(std::mem::replace(&mut a.value,DslValue::Null))}}}
struct SnapshotOwner(Option<FormsSnapshot>);
impl Drop for SnapshotOwner{fn drop(&mut self){if let Some(value)=self.0.take(){retire_snapshot(value)}}}
struct Pool{values:Vec<Option<DslValue>>,conditions:Vec<Option<FormExpr>>}
impl Drop for Pool{fn drop(&mut self){for v in &mut self.values{if let Some(v)=v.take(){retire_value(v)}}for v in &mut self.conditions{if let Some(v)=v.take(){retire_condition(v)}}}}
struct ValuesOwner(Vec<DslValue>);
impl Drop for ValuesOwner{fn drop(&mut self){for v in self.0.drain(..){retire_value(v)}}}
struct MembersOwner(Vec<(String,DslValue)>);
impl Drop for MembersOwner{fn drop(&mut self){for(_,v)in self.0.drain(..){retire_value(v)}}}
struct ConditionsOwner(Vec<FormExpr>);
impl Drop for ConditionsOwner{fn drop(&mut self){for v in self.0.drain(..){retire_condition(v)}}}
struct ValueOwner(Option<DslValue>);
impl Drop for ValueOwner{fn drop(&mut self){if let Some(v)=self.0.take(){retire_value(v)}}}
struct ConditionOwner(Option<FormExpr>);
impl Drop for ConditionOwner{fn drop(&mut self){if let Some(v)=self.0.take(){retire_condition(v)}}}
fn integer(row:&SqliteRow,index:usize)->Result<i64,ValueError>{row.integer(index)}
fn optional_id(row:&SqliteRow,index:usize)->Result<Option<i64>,ValueError>{if row.values[index]==SqliteValue::Null{Ok(None)}else{Ok(Some(integer(row,index)?))}}
fn boolean(row:&SqliteRow,index:usize)->Result<bool,ValueError>{match integer(row,index)?{0=>Ok(false),1=>Ok(true),_=>Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms boolean differs"))}}
fn optional_boolean(row:&SqliteRow,index:usize)->Result<Option<bool>,ValueError>{if row.values[index]==SqliteValue::Null{Ok(None)}else{Ok(Some(boolean(row,index)?))}}
fn optional_u32(row:&SqliteRow,index:usize)->Result<Option<u32>,ValueError>{optional_id(row,index)?.map(|value|u32::try_from(value).map_err(|_|ValueError::new(ValueRefusalKind::InvalidValue,"Forms unsigned bound differs"))).transpose()}
fn unsigned(row:&SqliteRow,index:usize)->Result<u64,ValueError>{let high=u32::try_from(integer(row,index)?).map_err(|_|ValueError::new(ValueRefusalKind::InvalidValue,"Forms unsigned high word differs"))?;let low=u32::try_from(integer(row,index+1)?).map_err(|_|ValueError::new(ValueRefusalKind::InvalidValue,"Forms unsigned low word differs"))?;Ok((u64::from(high)<<32)|u64::from(low))}
fn float(row:&SqliteRow,index:usize)->Result<Option<f64>,ValueError>{
 if row.values[index]==SqliteValue::Null&&row.values[index+1]==SqliteValue::Null&&row.values[index+2]==SqliteValue::Null{return Ok(None)}
 let value=f64::from_bits(integer(row,index+1)? as u64);let class=if value.is_nan(){"nan"}else if value==f64::INFINITY{"positiveInfinity"}else if value==f64::NEG_INFINITY{"negativeInfinity"}else{"finite"};
 if row.text(index+2)?!=class{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms IEEE class disagrees with bits"))}if value.is_nan(){if row.values[index]!=SqliteValue::Null{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms NaN query scalar must be NULL"))}}else if row.real(index)?!=value{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms query REAL disagrees with bits"))}Ok(Some(value))
}
struct Reader<'d,'n,'p>{tables:[&'d SqliteTable;TABLES],used:[Vec<bool>;TABLES],relations:Vec<Relation>,value_pending:Vec<(i64,bool)>,condition_pending:Vec<(i64,bool)>,pool:Pool,native:&'n mut NativeDecodeControl<'p>}
impl<'d,'n,'p>Reader<'d,'n,'p>{
 fn new(database:&'d SqliteDatabase,native:&'n mut NativeDecodeControl<'p>)->Result<Self,ValueError>{
  let mut tables=[database.table(NAMES[0])?;TABLES];let mut used:[Vec<bool>;TABLES]=std::array::from_fn(|_|Vec::new());let total=database.tables.iter().try_fold(0usize,|n,t|n.checked_add(t.rows.len()).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms row count overflow")))?;
  native.begin_stage(total)?;let mut relations=native.allocate_vec(total)?;
  for i in 0..TABLES{tables[i]=database.table(NAMES[i])?;used[i]=native.allocate_vec(tables[i].rows.len())?;used[i].resize(tables[i].rows.len(),false);
   let mut previous=None;for(index,row)in tables[i].rows.iter().enumerate(){native.step()?;if row.values.len()!=WIDTHS[i]||row.integer(0)?!=row.rowid||previous.is_some_and(|id|id>=row.rowid){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms row identity or column layout differs"))}previous=Some(row.rowid);if ORDERED.contains(&i)||i==MEMBER{let ordinal=row.integer(2)?;if ordinal<0{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms negative ordinal"))}relations.push(Relation{table:i,parent:row.integer(1)?,ordinal,index});}}
  }
  for(table,column,parent)in[(STEP,3,false),(QUESTION,3,false),(OPTION,3,true),(ROW,3,true),(FIELD,3,true),(RESPONSE,3,false),(ANSWER,3,true)]{let rows=&tables[table].rows;super::admission::identities::unique(rows.len(),rows.iter().map(|row|Ok((if parent{row.integer(1)?}else{0},row.text(column)?))),native)?;}
  native.begin_stage(total)?;for(index,rows)in tables.iter().enumerate(){for row in &rows.rows{native.step()?;
   if index==DOCUMENT{if row.text(1)?!="forms.form"{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms marker differs"))}}
   else if index==STRUCTURE||index==RESULTS{if row.text(3)?!="s.stdio.semio"||row.text(4)?!="v1"||row.text(5)?!=if index==STRUCTURE{"value"}else{"table"}{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms child coordinate differs"))}}
   else if index==QUESTION{let min=float(row,10)?;let max=float(row,13)?;let increment=float(row,16)?;if row.text(5)?.trim().is_empty()||[min,max,increment].into_iter().flatten().any(|v|!v.is_finite())||min.zip(max).is_some_and(|(a,b)|a>b)||increment.is_some_and(|v|v<=0.0){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms question range differs"))}}
   else if index==FIELD{if float(row,5)?.is_some_and(|v|!v.is_finite()){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms vector field is not finite"))}}
   else if index==RESPONSE{if row.text(6)?.is_empty()||unsigned(row,4)?>9_007_199_254_740_991{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms response metadata differs"))}}
  }}
  native.begin_stage(0)?;sort(&mut relations,native)?;
  let mut previous=None;for r in &relations{native.step()?;let expected=if let Some(p)=previous{let p:Relation=p;if p.table==r.table&&p.parent==r.parent{p.ordinal.checked_add(1).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms ordinal overflow"))?}else{0}}else{0};if r.ordinal!=expected{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms relationship ordinals are not contiguous"))}previous=Some(*r)}
  let value_pending=native.allocate_vec(tables[VALUE].rows.len().checked_mul(2).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms construction frontier overflow"))?)?;let condition_pending=native.allocate_vec(tables[CONDITION].rows.len().checked_mul(2).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms construction frontier overflow"))?)?;
  let mut values=native.allocate_vec(tables[VALUE].rows.len())?;values.resize_with(tables[VALUE].rows.len(),||None);let mut conditions=native.allocate_vec(tables[CONDITION].rows.len())?;conditions.resize_with(tables[CONDITION].rows.len(),||None);
  let work=total.checked_mul(2).and_then(|n|n.checked_add(tables[ITEM].rows.len())).and_then(|n|n.checked_add(tables[ELEMENT].rows.len())).and_then(|n|n.checked_add(tables[MEMBER].rows.len())).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms reconstruction work overflow"))?;native.begin_stage(work)?;
  Ok(Self{tables,used,relations,value_pending,condition_pending,pool:Pool{values,conditions},native})
 }
 fn index(&self,table:usize,id:i64)->Result<usize,ValueError>{self.tables[table].rows.binary_search_by_key(&id,|r|r.rowid).map_err(|_|ValueError::new(ValueRefusalKind::InvalidValue,format!("missing Forms {} identity {id}",NAMES[table])))}
 fn get(&self,table:usize,id:i64)->Result<&'d SqliteRow,ValueError>{Ok(&self.tables[table].rows[self.index(table,id)?])}
 fn take(&mut self,table:usize,id:i64)->Result<&'d SqliteRow,ValueError>{let index=self.index(table,id)?;if self.used[table][index]{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms repeated or cyclic entity ownership"))}self.used[table][index]=true;self.native.step()?;Ok(&self.tables[table].rows[index])}
 fn range(&self,table:usize,parent:i64)->Range<usize>{let start=self.relations.partition_point(|r|(r.table,r.parent)<(table,parent));let end=self.relations.partition_point(|r|(r.table,r.parent)<=(table,parent));start..end}
 fn relation(&self,index:usize)->&'d SqliteRow{let r=self.relations[index];&self.tables[r.table].rows[r.index]}
 fn text(&mut self,row:&SqliteRow,index:usize)->Result<String,ValueError>{self.native.copy_text(row.text(index)?)}
 fn optional_text(&mut self,row:&SqliteRow,index:usize)->Result<Option<String>,ValueError>{row.optional_text(index)?.map(|s|self.native.copy_text(s)).transpose()}
 fn pop_value(&mut self,id:i64)->Result<DslValue,ValueError>{let i=self.index(VALUE,id)?;self.pool.values[i].take().ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"Forms value owner is absent"))}
 fn pop_condition(&mut self,id:i64)->Result<FormExpr,ValueError>{let i=self.index(CONDITION,id)?;self.pool.conditions[i].take().ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"Forms condition owner is absent"))}
 fn value(&mut self,root:i64)->Result<DslValue,ValueError>{
  self.value_pending.push((root,false));
  while let Some((id,ready))=self.value_pending.pop(){let row=self.get(VALUE,id)?;let kind=row.text(1)?;
   if !ready{self.take(VALUE,id)?;let payload=match kind{"null"=>"forms_null","boolean"=>"forms_boolean","unsigned"=>"forms_unsigned","signed"=>"forms_signed","float"=>"forms_float","text"=>"forms_text","bytes"=>"forms_bytes","array"=>"forms_array","object"=>"forms_object",_=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms intrinsic kind differs"))};self.take(table(payload),id)?;self.value_pending.push((id,true));
    if kind=="array"||kind=="object"{let(edges,column)=if kind=="array"{(ELEMENT,3)}else{(MEMBER,4)};for index in self.range(edges,id).rev(){let child=self.relation(index);self.take(edges,child.rowid)?;self.value_pending.push((child.integer(column)?,false));}}
    continue
   }
   let value=match kind{
    "null"=>DslValue::Null,"boolean"=>DslValue::Bool(boolean(self.get(table("forms_boolean"),id)?,1)?),"unsigned"=>DslValue::Number(semio_framework_value::Number::UInt(unsigned(self.get(table("forms_unsigned"),id)?,1)?)),"signed"=>DslValue::Number(semio_framework_value::Number::Int(integer(self.get(table("forms_signed"),id)?,1)?)),
    "float"=>DslValue::Number(semio_framework_value::Number::Float(float(self.get(table("forms_float"),id)?,1)?.ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"Forms float is absent"))?)),"text"=>{let row=self.get(table("forms_text"),id)?;DslValue::String(self.text(row,1)?)},
    "bytes"=>{let row=self.get(BYTES,id)?;DslValue::Bytes(self.native.copy_bytes(row.blob(1)?)?)},
    "array"=>{let range=self.range(ELEMENT,id);let mut owner=ValuesOwner(self.native.allocate_vec(range.len())?);for index in range{let row=self.relation(index);owner.0.push(self.pop_value(row.integer(3)?)?);self.native.step()?;}DslValue::Array(std::mem::take(&mut owner.0))},
    "object"=>{let range=self.range(MEMBER,id);let mut owner=MembersOwner(self.native.allocate_vec(range.len())?);for index in range{let row=self.relation(index);let name=self.text(row,3)?;let value=self.pop_value(row.integer(4)?)?;owner.0.push((name,value));self.native.step()?;}DslValue::Object(std::mem::take(&mut owner.0))},
    _=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms intrinsic kind differs"))};
   let index=self.index(VALUE,id)?;self.pool.values[index]=Some(value);
  }self.pop_value(root)
 }
 fn condition(&mut self,root:i64)->Result<FormExpr,ValueError>{
  self.condition_pending.push((root,false));
  while let Some((id,ready))=self.condition_pending.pop(){let row=self.get(CONDITION,id)?;let kind=row.text(1)?;
   let payload=match kind{"const"=>"forms_condition_const","var"=>"forms_condition_var","eq"=>"forms_condition_eq","and"=>"forms_condition_and","or"=>"forms_condition_or","truthy"=>"forms_condition_truthy","not"=>"forms_condition_not","greater"=>"forms_condition_greater","less"=>"forms_condition_less","contains"=>"forms_condition_contains","add"=>"forms_condition_add","subtract"=>"forms_condition_subtract","multiply"=>"forms_condition_multiply","divide"=>"forms_condition_divide","concat"=>"forms_condition_concat",_=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms condition kind differs"))};let payload=table(payload);
   if !ready{self.take(CONDITION,id)?;let p=self.take(payload,id)?;self.condition_pending.push((id,true));match kind{"eq"|"greater"|"less"|"contains"|"add"|"subtract"|"multiply"|"divide"=>{self.condition_pending.push((p.integer(2)?,false));self.condition_pending.push((p.integer(1)?,false));},"truthy"|"not"=>self.condition_pending.push((p.integer(1)?,false)),"and"|"or"|"concat"=>{for index in self.range(ITEM,id).rev(){let r=self.relation(index);self.take(ITEM,r.rowid)?;self.condition_pending.push((r.integer(3)?,false));}},_=>{}}continue}
   let value=match kind{
    "const"=>{let value_id=self.get(payload,id)?.integer(1)?;FormExpr::Const{value:self.value(value_id)?}},
    "var"=>{let row=self.get(payload,id)?;FormExpr::Var{name:self.text(row,1)?}},
    "eq"|"greater"|"less"|"contains"|"add"|"subtract"|"multiply"|"divide"=>{let row=self.get(payload,id)?;self.native.charge(2*size_of::<FormExpr>())?;let mut left=ConditionOwner(Some(self.pop_condition(row.integer(1)?)?));let right=Box::new(self.pop_condition(row.integer(2)?)?);let left=Box::new(left.0.take().unwrap());match kind{"eq"=>FormExpr::Eq{left,right},"greater"=>FormExpr::Greater{left,right},"less"=>FormExpr::Less{left,right},"add"=>FormExpr::Add{left,right},"subtract"=>FormExpr::Subtract{left,right},"multiply"=>FormExpr::Multiply{left,right},"divide"=>FormExpr::Divide{left,right},_=>FormExpr::Contains{left,right}}},
    "truthy"|"not"=>{let row=self.get(payload,id)?;self.native.charge(size_of::<FormExpr>())?;let expr=Box::new(self.pop_condition(row.integer(1)?)?);if kind=="not"{FormExpr::Not{expr}}else{FormExpr::Truthy{expr}}},
    _=>{let range=self.range(ITEM,id);let mut owner=ConditionsOwner(self.native.allocate_vec(range.len())?);for index in range{let row=self.relation(index);owner.0.push(self.pop_condition(row.integer(3)?)?);self.native.step()?;}let items=std::mem::take(&mut owner.0);match kind{"and"=>FormExpr::And{items},"concat"=>FormExpr::Concat{items},_=>FormExpr::Or{items}}}};
   let index=self.index(CONDITION,id)?;self.pool.conditions[index]=Some(value);
  }self.pop_condition(root)
 }
 fn choices(&mut self,source:usize,question:i64)->Result<Vec<FormQuestionOption>,ValueError>{
  let range=self.range(source,question);let mut values=self.native.allocate_vec(range.len())?;for index in range{let row=self.relation(index);self.take(source,row.rowid)?;values.push(FormQuestionOption{value:self.text(row,3)?,label:self.text(row,4)?,src:self.optional_text(row,5)?});}Ok(values)
 }
 fn present(&self,source:usize,id:i64)->bool{self.tables[source].rows.binary_search_by_key(&id,|r|r.rowid).is_ok()}
 fn rules(&mut self,id:i64)->Result<Option<PlaybookBlockRules>,ValueError>{
  if !self.present(RULES,id){return Ok(None)}let row=self.take(RULES,id)?;
  Ok(Some(PlaybookBlockRules{min_length:optional_u32(row,1)?,max_length:optional_u32(row,2)?,pattern:self.optional_text(row,3)?,min_selected:optional_u32(row,4)?,max_selected:optional_u32(row,5)?,earliest:self.optional_text(row,6)?,latest:self.optional_text(row,7)?,message:self.optional_text(row,8)?}))
 }
 fn question(&mut self,row:&'d SqliteRow)->Result<FormQuestion,ValueError>{
  let mut q=FormQuestion{id:self.text(row,3)?,label:self.text(row,4)?,kind:self.text(row,5)?,description:self.optional_text(row,6)?,required:optional_boolean(row,7)?,placeholder:self.optional_text(row,8)?,default:None,min:float(row,10)?,max:float(row,13)?,step:float(row,16)?,unit:self.optional_text(row,19)?,text:self.optional_text(row,20)?,options:None,fields:None,schema:self.optional_text(row,23)?,src:self.optional_text(row,24)?,accept:self.optional_text(row,25)?,example_id:self.optional_text(row,26)?,params:None,condition:None,expression:None,score:None,rules:self.rules(row.rowid)?,appearance:self.optional_text(row,29)?,allow_other:optional_boolean(row,30)?,rows:None,alt:self.optional_text(row,32)?};
  if boolean(row,21)?{q.options=Some(self.choices(OPTION,row.rowid)?)}else if !self.range(OPTION,row.rowid).is_empty(){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms absent options own rows"))}
  if boolean(row,31)?{q.rows=Some(self.choices(ROW,row.rowid)?)}else if !self.range(ROW,row.rowid).is_empty(){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms absent matrix rows own rows"))}
  let fields=self.range(FIELD,row.rowid);if boolean(row,22)?{let mut values=self.native.allocate_vec(fields.len())?;for index in fields{let field=self.relation(index);self.take(FIELD,field.rowid)?;values.push(FormVectorField{key:self.text(field,3)?,label:self.optional_text(field,4)?,value:float(field,5)?});}q.fields=Some(values)}else if !fields.is_empty(){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms absent vector fields own rows"))}
  let mut default=ValueOwner(optional_id(row,9)?.map(|id|self.value(id)).transpose()?);let mut params=ValueOwner(optional_id(row,27)?.map(|id|self.value(id)).transpose()?);let mut condition=ConditionOwner(optional_id(row,28)?.map(|id|self.condition(id)).transpose()?);
  let mut expression=ConditionOwner(optional_id(row,33)?.map(|id|self.condition(id)).transpose()?);
  q.score=match(optional_u32(row,34)?,optional_id(row,35)?){(Some(points),Some(value))=>Some(crate::playbook::PlaybookBlockScore{points,correct:self.value(value)?}),(None,None)=>None,_=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms score is incomplete"))};
  q.default=default.0.take();q.params=params.0.take();q.condition=condition.0.take();q.expression=expression.0.take();Ok(q)
 }
 fn child<S>(&mut self,table:usize,id:i64)->Result<store::os_store::artifact_child::ArtifactChild<S>,ValueError>{let row=self.take(table,id)?;Ok(store::os_store::artifact_child::ArtifactChild::new(self.text(row,1)?,semio_framework_artifact_reference::ArtifactRef{artifact_id:self.text(row,2)?,dialect:semio_framework_artifact_reference::ArtifactDialect{artifact_kind:self.text(row,3)?,standard:self.text(row,4)?,subset:self.text(row,5)?}}))}
 fn definition(&mut self,id:i64,definition:&mut FormsDefinition)->Result<(),ValueError>{
  if self.present(WELCOME,id){let row=self.take(WELCOME,id)?;definition.welcome=Some(FormsWelcome{title:self.optional_text(row,1)?,text:self.optional_text(row,2)?,button:self.optional_text(row,3)?});}
  if self.present(THANKS,id){let row=self.take(THANKS,id)?;definition.thanks=Some(FormsThanks{title:self.optional_text(row,1)?,text:self.optional_text(row,2)?,link_label:self.optional_text(row,3)?,link_url:self.optional_text(row,4)?});}
  if self.present(SETTINGS,id){let row=self.take(SETTINGS,id)?;definition.settings=Some(FormsSettings{submit_label:self.optional_text(row,1)?,show_progress:optional_boolean(row,2)?,review:optional_boolean(row,3)?,closed:optional_boolean(row,4)?,response_limit:optional_u32(row,5)?,show_answers:optional_boolean(row,6)?,opens_at:self.optional_text(row,7)?,closes_at:self.optional_text(row,8)?,shuffle_questions:optional_boolean(row,9)?,shuffle_options:optional_boolean(row,10)?});}
  if self.present(THEME,id){let row=self.take(THEME,id)?;let mut theme=FormsTheme{accent:self.optional_text(row,1)?,scheme:self.optional_text(row,2)?,font:self.optional_text(row,3)?,corners:self.optional_text(row,4)?,cover:None,logo:None};if let Some(src)=self.optional_text(row,5)?{theme.cover=Some(FormsPicture{src,alt:self.text(row,6)?});}if let Some(src)=self.optional_text(row,7)?{theme.logo=Some(FormsPicture{src,alt:self.text(row,8)?});}definition.theme=Some(theme);}
  let ranges=self.range(RANGE,id);
  if self.present(RANGES,id){self.take(RANGES,id)?;let mut values=self.native.allocate_vec(ranges.len())?;for index in ranges{let row=self.relation(index);self.take(RANGE,row.rowid)?;let bound=|index:usize|u32::try_from(integer(row,index)?).map_err(|_|ValueError::new(ValueRefusalKind::InvalidValue,"Forms result bound differs"));values.push(crate::schema::definition::FormsResultRange{min:bound(3)?,max:bound(4)?,text:self.text(row,5)?});}definition.results=Some(values);}
  Ok(())
 }
 fn snapshot(&mut self)->Result<FormsSnapshot,ValueError>{
  if self.tables[DOCUMENT].rows.len()!=1{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms must own one document"))}let id=self.tables[DOCUMENT].rows[0].rowid;let row=self.take(DOCUMENT,id)?;let mut owner=SnapshotOwner(Some(FormsSnapshot{schema:self.text(row,1)?,id:self.text(row,2)?,version:self.text(row,3)?,title:self.optional_text(row,4)?,definition:FormsDefinition{steps:self.native.allocate_vec(self.range(STEP,id).len())?,description:self.optional_text(row,5)?,welcome:None,thanks:None,settings:None,results:None,theme:None},responses:self.native.allocate_vec(self.range(RESPONSE,id).len())?,structure:self.child(STRUCTURE,id)?,results:self.child(RESULTS,id)?}));
  self.definition(id,&mut owner.0.as_mut().unwrap().definition)?;
  for index in self.range(STEP,id){let row=self.relation(index);self.take(STEP,row.rowid)?;let mut condition=ConditionOwner(optional_id(row,6)?.map(|id|self.condition(id)).transpose()?);let step=FormStep{id:self.text(row,3)?,title:self.text(row,4)?,description:self.optional_text(row,5)?,blocks:self.native.allocate_vec(self.range(QUESTION,row.rowid).len())?,condition:condition.0.take()};owner.0.as_mut().unwrap().definition.steps.push(step);
   for index in self.range(QUESTION,row.rowid){let row=self.relation(index);self.take(QUESTION,row.rowid)?;let question=self.question(row)?;owner.0.as_mut().unwrap().definition.steps.last_mut().unwrap().blocks.push(question);}
  }
  for index in self.range(RESPONSE,id){let row=self.relation(index);self.take(RESPONSE,row.rowid)?;let response=FormsResponse{id:self.text(row,3)?,submitted_at:unsigned(row,4)?,definition_version:self.text(row,6)?,answers:self.native.allocate_vec(self.range(ANSWER,row.rowid).len())?};owner.0.as_mut().unwrap().responses.push(response);
   for index in self.range(ANSWER,row.rowid){let row=self.relation(index);self.take(ANSWER,row.rowid)?;let question_id=self.text(row,3)?;let label=self.text(row,4)?;let kind=self.text(row,5)?;let value=self.value(row.integer(6)?)?;owner.0.as_mut().unwrap().responses.last_mut().unwrap().answers.push(FormsAnswer{question_id,label,kind,value});}
  }
  for table in &self.used{for used in table{self.native.step()?;if !used{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms has unreachable or unused relational rows"))}}}self.native.checkpoint()?;Ok(owner.0.take().unwrap())
 }
}
fn sort(rows:&mut[Relation],control:&mut NativeDecodeControl<'_>)->Result<(),ValueError>{
 fn sift(rows:&mut[Relation],mut root:usize,end:usize,control:&mut NativeDecodeControl<'_>)->Result<(),ValueError>{loop{let Some(child)=root.checked_mul(2).and_then(|n|n.checked_add(1)).filter(|n|*n<end)else{break};control.step()?;let next=if child+1<end&&rows[child]<rows[child+1]{child+1}else{child};if rows[root]>=rows[next]{break}rows.swap(root,next);root=next;}Ok(())}
 for root in(0..rows.len()/2).rev(){sift(rows,root,rows.len(),control)?}for end in(1..rows.len()).rev(){control.step()?;rows.swap(0,end);sift(rows,0,end,control)?}Ok(())
}
pub fn reconstruct(database:&SqliteDatabase,control:&mut SqliteSnapshotControl<'_>)->Result<FormsSnapshot,ValueError>{
 control.check_database(database,SqliteSnapshotPhase::ReconstructSnapshot)?;validate_sqlite_database_schema_controlled(database,SQL,SqliteSnapshotPhase::ReconstructSnapshot,control)?;let maximum=control.limits().max_value_bytes;
 let result=control.allocation_stage(SqliteSnapshotPhase::ReconstructSnapshot,|remaining,progress,allocation|{let mut callback=|p:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|progress(p.completed,p.total);let mut native=allocation.decode(remaining.min(maximum),&mut callback);let result=(||{let mut reader=Reader::new(database,&mut native)?;reader.snapshot()})();(result,native.owned_bytes())})??;
 let mut owner=SnapshotOwner(Some(result));super::admission::forecast(owner.0.as_ref().unwrap(),control,SqliteSnapshotPhase::ReconstructSnapshot)?;Ok(owner.0.take().unwrap())
}
