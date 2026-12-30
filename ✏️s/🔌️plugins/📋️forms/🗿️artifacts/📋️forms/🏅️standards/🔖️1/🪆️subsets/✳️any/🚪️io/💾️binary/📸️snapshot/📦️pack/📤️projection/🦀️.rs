//! 📤️ Borrowed Forms fields project into explicit flat native records with one admission control.
use semio_framework_value::{ValueError,ValueRefusalKind};
use super::{records::*,FormsSnapshot};
use crate::FormExpr;
use semio_framework_value::DslValue;
use semio_framework_value::NativeEncodeControl;
use crate::standards::v1::subsets::any::io::sqlite::snapshot::admission::Counts;
struct Builder<'s,'n,'p>{values:Vec<&'s DslValue>,conditions:Vec<&'s FormExpr>,control:&'n mut NativeEncodeControl<'p>}
impl<'s>Builder<'s,'_,'_>{
 fn text(&mut self,value:&str)->Result<String,ValueError>{self.control.copy_text(value)}
 fn optional(&mut self,value:&Option<String>)->Result<Option<String>,ValueError>{value.as_deref().map(|v|self.text(v)).transpose()}
 fn value(&mut self,value:&'s DslValue)->Result<u64,ValueError>{let id=u64::try_from(self.values.len()).map_err(|_|ValueError::new(ValueRefusalKind::WorkLimit,"Forms native value count overflow"))?;self.values.push(value);Ok(id)}
 fn condition(&mut self,value:&'s FormExpr)->Result<u64,ValueError>{let id=u64::try_from(self.conditions.len()).map_err(|_|ValueError::new(ValueRefusalKind::WorkLimit,"Forms native condition count overflow"))?;self.conditions.push(value);Ok(id)}
 fn options(&mut self,values:&Option<Vec<crate::FormQuestionOption>>)->Result<Option<Vec<OptionRecord>>,ValueError>{
  let Some(values)=values else{return Ok(None)};let mut out=self.control.allocate_vec(values.len())?;for value in values{out.push(OptionRecord{value:self.text(&value.value)?,label:self.text(&value.label)?,src:self.optional(&value.src)?});self.control.step()?;}Ok(Some(out))
 }
 fn rules(&mut self,value:&crate::playbook::PlaybookBlockRules)->Result<crate::playbook::PlaybookBlockRules,ValueError>{Ok(crate::playbook::PlaybookBlockRules{min_length:value.min_length,max_length:value.max_length,pattern:self.optional(&value.pattern)?,min_selected:value.min_selected,max_selected:value.max_selected,earliest:self.optional(&value.earliest)?,latest:self.optional(&value.latest)?,message:self.optional(&value.message)?})}
 fn question(&mut self,q:&'s crate::FormQuestion)->Result<Question,ValueError>{
  let default=q.default.as_ref().map(|v|self.value(v)).transpose()?;let params=q.params.as_ref().map(|v|self.value(v)).transpose()?;let condition=q.condition.as_ref().map(|v|self.condition(v)).transpose()?;
  let options=self.options(&q.options)?;let rows=self.options(&q.rows)?;let rules=q.rules.as_ref().map(|v|self.rules(v)).transpose()?;
  let fields=if let Some(values)=&q.fields{let mut out=self.control.allocate_vec(values.len())?;for value in values{out.push(VectorRecord{key:self.text(&value.key)?,label:self.optional(&value.label)?,value:value.value});self.control.step()?;}Some(out)}else{None};
  let expression=q.expression.as_ref().map(|v|self.condition(v)).transpose()?;let score_correct=q.score.as_ref().map(|v|self.value(&v.correct)).transpose()?;
  self.control.step()?;Ok(Question{id:self.text(&q.id)?,label:self.text(&q.label)?,kind:self.text(&q.kind)?,description:self.optional(&q.description)?,required:q.required,placeholder:self.optional(&q.placeholder)?,default,min:q.min,max:q.max,step:q.step,unit:self.optional(&q.unit)?,text:self.optional(&q.text)?,options,fields,schema:self.optional(&q.schema)?,src:self.optional(&q.src)?,accept:self.optional(&q.accept)?,example_id:self.optional(&q.example_id)?,params,condition,rules,appearance:self.optional(&q.appearance)?,allow_other:q.allow_other,rows,alt:self.optional(&q.alt)?,expression,score_points:q.score.as_ref().map(|v|v.points),score_correct})
 }
 fn child<S>(&mut self,child:&store::os_store::artifact_child::ArtifactChild<S>)->Result<store::os_store::artifact_child::ArtifactChild<S>,ValueError>{Ok(store::os_store::artifact_child::ArtifactChild::new(self.text(&child.child_id)?,semio_framework_artifact_reference::ArtifactRef{artifact_id:self.text(&child.target.artifact_id)?,dialect:semio_framework_artifact_reference::ArtifactDialect{artifact_kind:self.text(&child.target.dialect.artifact_kind)?,standard:self.text(&child.target.dialect.standard)?,subset:self.text(&child.target.dialect.subset)?}}))}
}
pub(super) fn project<'s>(s:&'s FormsSnapshot,counts:&Counts,c:&mut NativeEncodeControl<'_>)->Result<Document,ValueError>{
 let work=[counts.steps,counts.questions,counts.options,counts.fields,counts.responses,counts.answers,counts.values,counts.conditions,counts.array_elements,counts.object_members,counts.condition_items,s.definition.results.as_ref().map_or(0,Vec::len)].into_iter().try_fold(0usize,|n,m|n.checked_add(m).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms native projection work overflow")))?;c.begin_stage(work)?;let values=c.allocate_vec(counts.values)?;let conditions=c.allocate_vec(counts.conditions)?;let mut b=Builder{values,conditions,control:c};
 let mut document=Document{schema:b.text(&s.schema)?,id:b.text(&s.id)?,version:b.text(&s.version)?,title:b.optional(&s.title)?,structure:b.child(&s.structure)?,results:b.child(&s.results)?,steps:b.control.allocate_vec(s.definition.steps.len())?,responses:b.control.allocate_vec(s.responses.len())?,values:b.control.allocate_vec(counts.values)?,conditions:b.control.allocate_vec(counts.conditions)?,description:b.optional(&s.definition.description)?,welcome:None,thanks:None,settings:None,theme:None,result_ranges:None};
 if let Some(values)=&s.definition.results{let mut out=b.control.allocate_vec(values.len())?;for v in values{out.push(crate::schema::definition::FormsResultRange{min:v.min,max:v.max,text:b.text(&v.text)?});b.control.step()?;}document.result_ranges=Some(out);}
 if let Some(v)=&s.definition.theme{let mut picture=|p:&Option<crate::schema::definition::FormsPicture>|->Result<_,semio_framework_value::ValueError>{Ok(match p{Some(p)=>Some(crate::schema::definition::FormsPicture{src:b.text(&p.src)?,alt:b.text(&p.alt)?}),None=>None})};let cover=picture(&v.cover)?;let logo=picture(&v.logo)?;document.theme=Some(crate::schema::definition::FormsTheme{accent:b.optional(&v.accent)?,scheme:b.optional(&v.scheme)?,font:b.optional(&v.font)?,corners:b.optional(&v.corners)?,cover,logo});}
 if let Some(v)=&s.definition.welcome{document.welcome=Some(crate::schema::definition::FormsWelcome{title:b.optional(&v.title)?,text:b.optional(&v.text)?,button:b.optional(&v.button)?});}
 if let Some(v)=&s.definition.thanks{document.thanks=Some(crate::schema::definition::FormsThanks{title:b.optional(&v.title)?,text:b.optional(&v.text)?,link_label:b.optional(&v.link_label)?,link_url:b.optional(&v.link_url)?});}
 if let Some(v)=&s.definition.settings{document.settings=Some(crate::schema::definition::FormsSettings{submit_label:b.optional(&v.submit_label)?,show_progress:v.show_progress,review:v.review,closed:v.closed,response_limit:v.response_limit,show_answers:v.show_answers,opens_at:b.optional(&v.opens_at)?,closes_at:b.optional(&v.closes_at)?,shuffle_questions:v.shuffle_questions,shuffle_options:v.shuffle_options});}
 for step in &s.definition.steps{let mut out=Step{id:b.text(&step.id)?,title:b.text(&step.title)?,description:b.optional(&step.description)?,questions:b.control.allocate_vec(step.blocks.len())?,condition:step.condition.as_ref().map(|v|b.condition(v)).transpose()?};for q in &step.blocks{out.questions.push(b.question(q)?)}document.steps.push(out);b.control.step()?;}
 for response in &s.responses{let mut out=Response{id:b.text(&response.id)?,submitted_at:response.submitted_at,definition_version:b.text(&response.definition_version)?,answers:b.control.allocate_vec(response.answers.len())?};for answer in &response.answers{out.answers.push(Answer{question_id:b.text(&answer.question_id)?,label:b.text(&answer.label)?,kind:b.text(&answer.kind)?,value:b.value(&answer.value)?});b.control.step()?;}document.responses.push(out);b.control.step()?;}
 let mut index=0;while index<b.conditions.len(){let value=b.conditions[index];let mut node=Condition{kind:ConditionKind::Const,value:None,name:None,left:None,right:None,expression:None,items:Vec::new()};match value{
  FormExpr::Const{value}=>node.value=Some(b.value(value)?),FormExpr::Var{name}=>{node.kind=ConditionKind::Var;node.name=Some(b.text(name)?)},
  FormExpr::Eq{left,right}=>{node.kind=ConditionKind::Eq;node.left=Some(b.condition(left)?);node.right=Some(b.condition(right)?)},
  FormExpr::Truthy{expr}=>{node.kind=ConditionKind::Truthy;node.expression=Some(b.condition(expr)?)},
  FormExpr::Not{expr}=>{node.kind=ConditionKind::Not;node.expression=Some(b.condition(expr)?)},
  FormExpr::Greater{left,right}=>{node.kind=ConditionKind::Greater;node.left=Some(b.condition(left)?);node.right=Some(b.condition(right)?)},
  FormExpr::Less{left,right}=>{node.kind=ConditionKind::Less;node.left=Some(b.condition(left)?);node.right=Some(b.condition(right)?)},
  FormExpr::Contains{left,right}=>{node.kind=ConditionKind::Contains;node.left=Some(b.condition(left)?);node.right=Some(b.condition(right)?)},
  FormExpr::Add{left,right}=>{node.kind=ConditionKind::Add;node.left=Some(b.condition(left)?);node.right=Some(b.condition(right)?)},
  FormExpr::Subtract{left,right}=>{node.kind=ConditionKind::Subtract;node.left=Some(b.condition(left)?);node.right=Some(b.condition(right)?)},
  FormExpr::Multiply{left,right}=>{node.kind=ConditionKind::Multiply;node.left=Some(b.condition(left)?);node.right=Some(b.condition(right)?)},
  FormExpr::Divide{left,right}=>{node.kind=ConditionKind::Divide;node.left=Some(b.condition(left)?);node.right=Some(b.condition(right)?)},
  FormExpr::And{items}|FormExpr::Or{items}|FormExpr::Concat{items}=>{node.kind=match value{FormExpr::And{..}=>ConditionKind::And,FormExpr::Concat{..}=>ConditionKind::Concat,_=>ConditionKind::Or};node.items=b.control.allocate_vec(items.len())?;for item in items{node.items.push(b.condition(item)?);b.control.step()?;}}
 }document.conditions.push(node);index+=1;b.control.step()?;}
 index=0;while index<b.values.len(){let value=b.values[index];let mut node=Value{kind:Kind::Null,boolean:None,unsigned:None,signed:None,float_bits:None,text:None,bytes:None,items:Vec::new(),members:Vec::new()};match value{
  DslValue::Null=>{},DslValue::Bool(value)=>{node.kind=Kind::Boolean;node.boolean=Some(*value)},
  DslValue::Number(semio_framework_value::Number::UInt(value))=>{node.kind=Kind::Unsigned;node.unsigned=Some(*value)},DslValue::Number(semio_framework_value::Number::Int(value))=>{node.kind=Kind::Signed;node.signed=Some(*value)},DslValue::Number(semio_framework_value::Number::Float(value))=>{node.kind=Kind::Float;node.float_bits=Some(value.to_bits())},
  DslValue::String(value)=>{node.kind=Kind::Text;node.text=Some(b.text(value)?)},DslValue::Bytes(value)=>{node.kind=Kind::Bytes;node.bytes=Some(Octets(b.control.copy_bytes(value)?))},
  DslValue::Array(values)=>{node.kind=Kind::Array;node.items=b.control.allocate_vec(values.len())?;for value in values{node.items.push(b.value(value)?);b.control.step()?;}},
  DslValue::Object(values)=>{node.kind=Kind::Object;node.members=b.control.allocate_vec(values.len())?;for(name,value)in values{node.members.push(Member{name:b.text(name)?,value:b.value(value)?});b.control.step()?;}}
 }document.values.push(node);index+=1;b.control.step()?;}
 if document.values.len()!=counts.values||document.conditions.len()!=counts.conditions{return Err(ValueError::new(ValueRefusalKind::InvariantViolated,"Forms native forecast disagrees with literal projection"))}b.control.checkpoint()?;Ok(document)
}
