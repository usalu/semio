//! 📏️ Literal Forms borrowed entity counts precede projection or typed ownership.
use semio_framework_value::{ValueError,ValueRefusalKind};
use crate::FormsSnapshot;
use crate::FormExpr;
use semio_framework_value::DslValue;
use store::sqlite_snapshot::{SqliteSnapshotControl,SqliteSnapshotPhase};
#[path="🪪️identities/🦀️.rs"]pub mod identities;

#[derive(Default)]
pub struct Counts{pub rows:usize,pub bytes:usize,pub steps:usize,pub questions:usize,pub options:usize,pub rules:usize,pub fields:usize,pub responses:usize,pub answers:usize,pub conditions:usize,pub condition_items:usize,pub values:usize,pub array_elements:usize,pub object_members:usize}
struct Forecast<'c,'p>{counts:Counts,control:&'c mut SqliteSnapshotControl<'p>,phase:SqliteSnapshotPhase,units:usize}
impl Forecast<'_,'_>{
 fn add(&mut self,rows:usize,bytes:usize)->Result<(),ValueError>{self.counts.rows=self.counts.rows.checked_add(rows).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms row count overflow"))?;self.counts.bytes=self.counts.bytes.checked_add(bytes).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"Forms value byte count overflow"))?;self.control.check_rows(self.counts.rows)?;self.control.check_value_bytes(self.counts.bytes)?;self.step()}
 fn text(&mut self,value:&str)->Result<(),ValueError>{self.add(0,value.len())}
 fn whitespace(&mut self,value:&str)->Result<bool,ValueError>{
  self.text(value)?;self.control.checkpoint(self.phase,0,value.len())?;let mut position=0;
  while position<value.len(){let mut end=position.saturating_add(65536).min(value.len());while !value.is_char_boundary(end){end-=1;}for scalar in value[position..end].chars(){if !scalar.is_whitespace(){return Ok(false);}}position=end;self.control.checkpoint(self.phase,position,value.len())?;}
  Ok(true)
 }
 fn optional(&mut self,value:&Option<String>)->Result<(),ValueError>{if let Some(value)=value{self.text(value)?;}Ok(())}
 fn step(&mut self)->Result<(),ValueError>{self.units=self.units.checked_add(1).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms forecast work overflow"))?;if self.units%256==0{self.control.checkpoint(self.phase,self.units,0)?;}Ok(())}
 fn repeated(&mut self,count:usize,bytes:usize)->Result<(),ValueError>{self.add(count,count.checked_mul(bytes).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"Forms repeated byte count overflow"))?)}
 fn count(&mut self,field:fn(&mut Counts)->&mut usize,count:usize)->Result<(),ValueError>{let value=field(&mut self.counts);*value=value.checked_add(count).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms component count overflow"))?;Ok(())}
 fn value(&mut self,root:&DslValue)->Result<(),ValueError>{
  let mut pending=Vec::new();self.frontier(&mut pending,1)?;pending.push(root);
  while let Some(value)=pending.pop(){self.add(2,16)?;self.count(|c|&mut c.values,1)?;
   match value{
    DslValue::Null=>self.text("null")?,DslValue::Bool(_)=>{self.text("boolean")?;self.add(0,8)?;}
    DslValue::Number(semio_framework_value::Number::UInt(_))=>{self.text("unsigned")?;self.add(0,16)?;}
    DslValue::Number(semio_framework_value::Number::Int(_))=>{self.text("signed")?;self.add(0,8)?;}
    DslValue::Number(semio_framework_value::Number::Float(value))=>{self.text("float")?;self.add(0,if value.is_nan(){11}else if value.is_infinite(){32}else{22})?;}
    DslValue::String(value)=>{self.text("text")?;self.text(value)?;}
    DslValue::Bytes(value)=>{self.text("bytes")?;self.add(0,value.len())?;}
    DslValue::Array(values)=>{self.text("array")?;self.repeated(values.len(),32)?;self.count(|c|&mut c.array_elements,values.len())?;self.control.check_rows(self.counts.rows.checked_add(values.len().checked_mul(2).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms child row count overflow"))?).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms child row count overflow"))?)?;self.frontier(&mut pending,values.len())?;for value in values.iter().rev(){pending.push(value);self.step()?;}}
    DslValue::Object(values)=>{self.text("object")?;self.repeated(values.len(),32)?;self.count(|c|&mut c.object_members,values.len())?;self.control.check_rows(self.counts.rows.checked_add(values.len().checked_mul(2).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms child row count overflow"))?).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms child row count overflow"))?)?;self.frontier(&mut pending,values.len())?;for(name,value)in values.iter().rev(){self.text(name)?;pending.push(value);self.step()?;}}
   }
  }Ok(())
 }
 fn frontier<T>(&mut self,values:&mut Vec<T>,count:usize)->Result<(),ValueError>{let required=values.len().checked_add(count).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms frontier count overflow"))?;let bytes=required.checked_mul(size_of::<T>()).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"Forms frontier byte count overflow"))?;self.control.check_value_bytes(self.counts.bytes.checked_add(bytes).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"Forms frontier byte count overflow"))?)?;if required>values.capacity(){let mut next=store::sqlite_snapshot::transfer::reserve(required,self.control)?;next.append(values);*values=next;}Ok(())}
 fn operand<'e>(&mut self,pending:&mut Vec<&'e FormExpr>,expr:&'e FormExpr)->Result<(),ValueError>{self.add(0,8)?;self.frontier(pending,1)?;pending.push(expr);Ok(())}
 fn operands<'e>(&mut self,pending:&mut Vec<&'e FormExpr>,left:&'e FormExpr,right:&'e FormExpr)->Result<(),ValueError>{self.add(0,16)?;self.frontier(pending,2)?;pending.push(right);pending.push(left);Ok(())}
 fn choices(&mut self,values:&Option<Vec<crate::FormQuestionOption>>)->Result<(),ValueError>{for option in values.iter().flatten(){if option.value.is_empty(){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms option identity differs"))}self.add(1,24)?;self.count(|c|&mut c.options,1)?;self.text(&option.value)?;self.text(&option.label)?;self.optional(&option.src)?;}Ok(())}
 fn definition(&mut self,definition:&crate::schema::definition::FormsDefinition)->Result<(),ValueError>{
  self.optional(&definition.description)?;
  if let Some(page)=&definition.welcome{self.add(1,8)?;for text in[&page.title,&page.text,&page.button]{self.optional(text)?;}}
  if let Some(page)=&definition.thanks{self.add(1,8)?;for text in[&page.title,&page.text,&page.link_label,&page.link_url]{self.optional(text)?;}}
  if let Some(settings)=&definition.settings{self.add(1,8+8*[settings.show_progress.is_some(),settings.review.is_some(),settings.closed.is_some(),settings.response_limit.is_some(),settings.show_answers.is_some(),settings.shuffle_questions.is_some(),settings.shuffle_options.is_some()].into_iter().map(usize::from).sum::<usize>())?;for text in[&settings.submit_label,&settings.opens_at,&settings.closes_at]{self.optional(text)?;}}
  if let Some(theme)=&definition.theme{self.add(1,8)?;for text in[&theme.accent,&theme.scheme,&theme.font,&theme.corners]{self.optional(text)?;}for picture in[&theme.cover,&theme.logo].into_iter().flatten(){self.text(&picture.src)?;self.text(&picture.alt)?;}}
  if let Some(ranges)=&definition.results{self.add(1,8)?;for range in ranges{self.add(1,40)?;self.text(&range.text)?;}}
  Ok(())
 }
 fn rules(&mut self,rules:&crate::playbook::PlaybookBlockRules)->Result<(),ValueError>{self.add(1,8+8*[rules.min_length,rules.max_length,rules.min_selected,rules.max_selected].into_iter().flatten().count())?;self.count(|c|&mut c.rules,1)?;for text in[&rules.pattern,&rules.earliest,&rules.latest,&rules.message]{self.optional(text)?;}Ok(())}
 fn condition(&mut self,root:&FormExpr)->Result<(),ValueError>{
  let mut pending=Vec::new();self.frontier(&mut pending,1)?;pending.push(root);
  while let Some(value)=pending.pop(){self.add(2,16)?;self.count(|c|&mut c.conditions,1)?;
   match value{FormExpr::Const{value}=>{self.text("const")?;self.add(0,8)?;self.value(&value)?;}FormExpr::Var{name}=>{self.text("var")?;self.text(name)?;}FormExpr::Eq{left,right}=>{self.text("eq")?;self.operands(&mut pending,left,right)?;}FormExpr::Greater{left,right}=>{self.text("greater")?;self.operands(&mut pending,left,right)?;}FormExpr::Less{left,right}=>{self.text("less")?;self.operands(&mut pending,left,right)?;}FormExpr::Contains{left,right}=>{self.text("contains")?;self.operands(&mut pending,left,right)?;}FormExpr::Truthy{expr}=>{self.text("truthy")?;self.operand(&mut pending,expr)?;}FormExpr::Not{expr}=>{self.text("not")?;self.operand(&mut pending,expr)?;}FormExpr::Add{left,right}=>{self.text("add")?;self.operands(&mut pending,left,right)?;}FormExpr::Subtract{left,right}=>{self.text("subtract")?;self.operands(&mut pending,left,right)?;}FormExpr::Multiply{left,right}=>{self.text("multiply")?;self.operands(&mut pending,left,right)?;}FormExpr::Divide{left,right}=>{self.text("divide")?;self.operands(&mut pending,left,right)?;}FormExpr::And{items}|FormExpr::Or{items}|FormExpr::Concat{items}=>{self.text(match value{FormExpr::And{..}=>"and",FormExpr::Concat{..}=>"concat",_=>"or"})?;self.repeated(items.len(),32)?;self.count(|c|&mut c.condition_items,items.len())?;self.control.check_rows(self.counts.rows.checked_add(items.len().checked_mul(2).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms condition row count overflow"))?).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms condition row count overflow"))?)?;self.frontier(&mut pending,items.len())?;for value in items.iter().rev(){pending.push(value);self.step()?;}}}
  }Ok(())
 }
}
pub fn forecast(snapshot:&FormsSnapshot,control:&mut SqliteSnapshotControl<'_>,phase:SqliteSnapshotPhase)->Result<Counts,ValueError>{
 control.checkpoint(phase,0,0)?;let mut f=Forecast{counts:Counts::default(),control,phase,units:0};f.add(3,24)?;f.text(&snapshot.schema)?;f.text(&snapshot.id)?;f.text(&snapshot.version)?;f.optional(&snapshot.title)?;
 for(child,subset)in[(&snapshot.structure.child_id,&snapshot.structure.target,"value"),(&snapshot.results.child_id,&snapshot.results.target,"table")].map(|(id,target,subset)|((id,target),subset)){
  if child.1.dialect.artifact_kind!="s.stdio.semio"||child.1.dialect.standard!="v1"||child.1.dialect.subset!=subset{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms child coordinate differs"))}f.text(child.0)?;f.text(&child.1.artifact_id)?;f.text(&child.1.dialect.artifact_kind)?;f.text(&child.1.dialect.standard)?;f.text(&child.1.dialect.subset)?;
 }
 if snapshot.schema!="forms.form"{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms marker differs"))}
 f.definition(&snapshot.definition)?;
 for step in&snapshot.definition.steps{if step.id.is_empty(){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms step identity differs"))}f.add(1,24)?;f.count(|c|&mut c.steps,1)?;f.text(&step.id)?;f.text(&step.title)?;f.optional(&step.description)?;
  for q in&step.blocks{
   let option_count=q.options.as_ref().map_or(0,Vec::len).saturating_add(q.rows.as_ref().map_or(0,Vec::len));let field_count=q.fields.as_ref().map_or(0,Vec::len);f.control.check_rows(f.counts.rows.checked_add(1).and_then(|n|n.checked_add(option_count)).and_then(|n|n.checked_add(field_count)).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Forms question row count overflow"))?)?;
   if q.id.is_empty()||f.whitespace(&q.kind)?{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms question identity differs"))}if[q.min,q.max,q.step].into_iter().flatten().any(|n|!n.is_finite())||q.min.zip(q.max).is_some_and(|(a,b)|a>b)||q.step.is_some_and(|n|n<=0.0){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms finite range invariant differs"))}
   f.add(1,48+usize::from(q.allow_other.is_some())*8+usize::from(q.required.is_some())*8+usize::from(q.default.is_some())*8+usize::from(q.params.is_some())*8+usize::from(q.condition.is_some())*8)?;f.count(|c|&mut c.questions,1)?;f.text(&q.id)?;f.text(&q.label)?;
   for text in[&q.description,&q.placeholder,&q.unit,&q.text,&q.schema,&q.src,&q.accept,&q.example_id,&q.appearance,&q.alt]{f.optional(text)?;}
   for _ in[q.min,q.max,q.step].into_iter().flatten(){f.add(0,22)?;}
   f.choices(&q.options)?;f.choices(&q.rows)?;if let Some(rules)=&q.rules{f.rules(rules)?;}
   for field in q.fields.iter().flatten(){if field.key.is_empty()||field.value.is_some_and(|n|!n.is_finite()){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms vector invariant differs"))}f.add(1,24+usize::from(field.value.is_some())*22)?;f.count(|c|&mut c.fields,1)?;f.text(&field.key)?;f.optional(&field.label)?;}
   if let Some(value)=&q.default{f.value(&value)?;}if let Some(value)=&q.params{if !matches!(value,DslValue::Object(_)){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms params must own an object"))}f.value(&value)?;}if let Some(value)=&q.condition{f.condition(value)?;}if let Some(value)=&q.expression{f.add(0,8)?;f.condition(value)?;}if let Some(score)=&q.score{f.add(0,16)?;f.value(&score.correct)?;}
  }
  if let Some(value)=&step.condition{f.add(0,8)?;f.condition(value)?;}
 }
 for response in&snapshot.responses{if response.id.is_empty()||response.definition_version.is_empty()||response.submitted_at>9_007_199_254_740_991{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms response invariant differs"))}f.add(1,40)?;f.count(|c|&mut c.responses,1)?;f.text(&response.id)?;f.text(&response.definition_version)?;
  for answer in&response.answers{if answer.question_id.is_empty(){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Forms answer identity differs"))}f.add(1,32)?;f.count(|c|&mut c.answers,1)?;f.text(&answer.question_id)?;f.text(&answer.label)?;f.text(&answer.kind)?;f.value(&answer.value)?;}
 }
 {let maximum=f.control.limits().max_value_bytes.checked_sub(f.counts.bytes).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"Forms identity admission byte limit exceeded"))?;f.control.allocation_stage(phase,|remaining,progress,allocation|{let mut callback=|p:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|progress(p.completed,p.total);let mut native=allocation.decode(remaining.min(maximum),&mut callback);let result=identities::snapshot(snapshot,&mut *native);(result,native.owned_bytes())})??;}
 f.control.checkpoint(phase,f.counts.rows,f.counts.rows)?;Ok(f.counts)
}
