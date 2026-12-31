//! 📜️ The synchronous text and pack carriers print and receive the one-field intrinsic Record that the original pack borrows.
use super::EnergyModelSnapshot;
use crate::store::{PackDecodeOptions,PackEncodeOptions,PackError,pack_rt,semio_format::{Component,SemioEnvelope,split_text_preamble,unwrap_binary,wrap_binary,wrap_text}};
use semio_framework_diagnostic::{Limits,TextError,TextSpan};
use semio_framework_dsl_record::{producer::RecordSpecProducer,FieldSpec,FieldValue,JoinMode,ParseOptions,RecordLayout,RecordSpec,RecordValue,Shape,SourceMode};
use semio_framework_value::{DslValue,FromValue,ToValue,ValueError,ValueRefusalKind,shared_issuance::SealedShared};
use semio_s_artifact_energy_model_snapshot_bridge::retire_stepped;
use super::super::state::direct::{Desk,Direct};
use std::mem::ManuallyDrop;
use pack::snapshot::{ArtifactDsl,ArtifactPack};

/// 📄️ The owned image of the intrinsic Record: the canonical document value under its authored field id.
struct EnergyModelDocument;

impl EnergyModelDocument{
 const FIELD:u16=1;
 fn __dsl_spec()->RecordSpec{
  RecordSpec{keyword:Some("energy-model".into()),layout:RecordLayout::Inline,fields:vec![FieldSpec{id:Self::FIELD,key:"document".into(),position:None,shape:Shape::Value,optional:false,flatten:false,defines:None,is_call_name:false}]}
 }
 fn record(document:DslValue)->RecordValue{RecordValue{fields:[(Self::FIELD,FieldValue::Value(document))].into_iter().collect()}}
 fn encode_pack(document:DslValue,options:&PackEncodeOptions)->Result<Vec<u8>,PackError>{
  Ok(wrap_binary(&envelope(Component::Pack),&pack_rt::encode_document(&Self::__dsl_spec(),&Self::record(document),options)?))
 }
 fn receive(record:&RecordValue)->Result<EnergyModelSnapshot,ValueError>{
  match record.fields.get(&Self::FIELD){
   Some(FieldValue::Value(document))=>received(document.clone()),
   _=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"the energy-model record lacks its document value")),
  }
 }
}

fn envelope(component:Component)->SemioEnvelope{SemioEnvelope::from_envelope_id(EnergyModelSnapshot::envelope_id(),component,1).expect("valid envelope_id")}

impl EnergyModelSnapshot{
 /// 🧬️ The canonical document value of one engine model under the authored schema id and empty link slots.
 pub fn document_value(model:&crate::model::Model)->DslValue{
  DslValue::object([("schema".to_string(),DslValue::String(crate::ENERGY_MODEL_DOCUMENT_SCHEMA.to_string())),("model".to_string(),model.to_value()),("referencedModel".to_string(),DslValue::Null),("weatherLink".to_string(),DslValue::Null),("portableWeather".to_string(),DslValue::Null)])
 }
 /// 📦️ Encodes the model’s canonical document directly as the authored Energy Pack.
 pub fn encode_model_pack(model:&crate::model::Model,options:&PackEncodeOptions)->Result<Vec<u8>,PackError>{
  EnergyModelDocument::encode_pack(Self::document_value(model),options)
 }
 /// 🌦️ The document value of one engine model whose weather slot names `weather`.
 pub fn weathered_document_value(model:&crate::model::Model,weather:&crate::store::ArtifactLink)->DslValue{
  DslValue::object([("schema".to_string(),DslValue::String(crate::ENERGY_MODEL_DOCUMENT_SCHEMA.to_string())),("model".to_string(),model.to_value()),("referencedModel".to_string(),DslValue::Null),("weatherLink".to_string(),weather.to_value()),("portableWeather".to_string(),DslValue::Null)])
 }
 /// 📦️ Encodes [`Self::weathered_document_value`] as the authored Energy Pack.
 pub fn encode_weathered_model_pack(model:&crate::model::Model,weather:&crate::store::ArtifactLink,options:&PackEncodeOptions)->Result<Vec<u8>,PackError>{
  EnergyModelDocument::encode_pack(Self::weathered_document_value(model,weather),options)
 }
 /// 🛬️ Receives one canonical document value into the native persistent owner.
 pub fn from_document(document:DslValue)->Result<Self,ValueError>{received(document)}
 /// 🏗️ Receives one engine model into the native persistent owner through its canonical document value.
 pub fn from_model(model:&crate::model::Model)->Result<Self,ValueError>{Self::from_document(Self::document_value(model))}
}

impl EnergyModelSnapshot{
 /// 🌱️ Constructs the canonical empty engine model as the real empty document; a refused construction is a typed failure, never a panic.
 pub fn empty()->Result<Self,ValueError>{Self::from_model(&crate::model::Model::default())}
}

/// 📥️ Receives one document value into the native persistent owner in bounded paid steps.
impl FromValue for EnergyModelSnapshot{fn from_value(value:DslValue)->Result<Self,ValueError>{received(value)}}

impl EnergyModelSnapshot{
 /// ♻️ Retires this native owner in bounded paid steps.
 pub fn retire(self)->Result<(),ValueError>{retire_stepped(self)}
 /// ❄️ Projects the persistent owner to the plain explicit reference rows through its canonical wire value.
 pub fn to_reference(&self)->Result<crate::reference::EnergyModelSnapshot,ValueError>{
  let model=<crate::model::Model as semio_framework_value::FromValue>::from_value(self.model.to_value())?;
  let mut reference=crate::reference::energy_snapshot_owning(self.schema.get().clone(),model,self.referenced_model.get().clone());
  reference.weather_link=self.weather_link.get().clone();
  reference.portable_weather=self.portable_weather.get().clone();
  Ok(reference)
 }
 /// 🔥️ Receives the plain explicit reference rows back into the persistent owner.
 pub fn from_reference(reference:&crate::reference::EnergyModelSnapshot)->Result<Self,ValueError>{
  Self::from_document(DslValue::object([("schema".to_string(),DslValue::String(reference.schema.clone())),("model".to_string(),reference.model.to_value()),("referencedModel".to_string(),reference.referenced_model.to_value()),("weatherLink".to_string(),reference.weather_link.to_value()),("portableWeather".to_string(),reference.portable_weather.to_value())]))
 }
 /// 🌿️ The persistent owner of `reference` that shares every branch this owner already holds with the same content, so one edit builds one branch.
 pub fn following(&self,reference:&crate::reference::EnergyModelSnapshot)->Result<Self,ValueError>{
  let mut next=self.clone();
  match next.follow(reference){
   Ok(())=>Ok(next),
   Err(error)=>{retire_stepped(next)?;Err(error)}
  }
 }
 fn follow(&mut self,reference:&crate::reference::EnergyModelSnapshot)->Result<(),ValueError>{
  let(value,desk)=(reference.model.to_value(),&mut Desk::default());
  let model=&mut self.model;
  follow_branch(&mut model.identity,&value,desk)?;
  follow_branch(&mut model.geometry,&value,desk)?;
  follow_branch(&mut model.materials,&value,desk)?;
  follow_branch(&mut model.loads,&value,desk)?;
  follow_branch(&mut model.controls,&value,desk)?;
  follow_branch(&mut model.systems,&value,desk)?;
  follow_branch(&mut model.generation,&value,desk)?;
  follow_branch(&mut model.outputs,&value,desk)?;
  follow_value(&mut self.schema,&reference.schema,desk)?;
  follow_value(&mut self.referenced_model,&reference.referenced_model,desk)?;
  follow_value(&mut self.weather_link,&reference.weather_link,desk)?;
  follow_value(&mut self.portable_weather,&reference.portable_weather,desk)
 }
}

/// 🍃️ Seals `value` into `held` unless it already holds that content.
fn follow_value<T:PartialEq+semio_framework_value::RetireOwned+Send+Sync+'static>(held:&mut SealedShared<T>,value:&T,desk:&mut Desk)->Result<(),ValueError> where T:Clone{
 if held.get()==value{return Ok(())}
 let next=desk.seal(value.clone())?;
 retire_stepped(std::mem::replace(held,next))
}

/// 🌳️ Builds one flattened model branch from `model` unless it already holds that content.
fn follow_branch<T:ToValue+Direct+semio_framework_value::RetireOwned>(held:&mut T,model:&DslValue,desk:&mut Desk)->Result<(),ValueError>{
 let DslValue::Object(shown)=held.to_value() else{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"an energy model branch is not a record"))};
 if shown.iter().all(|(key,value)|model.get(key)==Some(value)){return Ok(())}
 let next=T::direct(model,desk)?;
 retire_stepped(std::mem::replace(held,next))
}

/// 🧾️ Names the first field of `given` that `stated` lacks, however deep, or nothing.
fn unknown(given:&DslValue,stated:&DslValue,at:&str)->Option<String>{
 match(given,stated){
  (DslValue::Object(fields),DslValue::Object(_))=>fields.iter().find_map(|(key,value)|{let at=format!("{at}.{key}");match stated.get(key){Some(other)=>unknown(value,other,&at),None=>Some(at)}}),
  (DslValue::Array(given),DslValue::Array(stated))=>given.iter().zip(stated).enumerate().find_map(|(index,(value,other))|unknown(value,other,&format!("{at}[{index}]"))),
  _=>None,
 }
}

/// 🛬️ Receives one document value into its persistent owner. The plain model reads it first, so an invalid or unknown field is refused by name before any sealed row exists.
fn received(document:DslValue)->Result<EnergyModelSnapshot,ValueError>{
 for field in ["schema", "model", "referencedModel", "weatherLink", "portableWeather"] {
  if document.get(field).is_none() {
   return Err(ValueError::new(ValueRefusalKind::InvalidValue, format!("the energy model lacks its {field} field")));
  }
 }
 let null=DslValue::Null;let given=|name:&str|document.get(name).unwrap_or(&null);
 let schema=String::from_value(given("schema").clone())?;
 if schema != crate::ENERGY_MODEL_DOCUMENT_SCHEMA {
  return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "the native JSON schema must identify an Energy model"));
 }
 let model=crate::model::Model::from_value(given("model").clone())?.to_value();
 let link=|name:&str|Option::<crate::store::ArtifactLink>::from_value(given(name).clone());
 let(referenced_model,weather_link)=(link("referencedModel")?,link("weatherLink")?);
 let portable_weather=Option::<crate::portable_weather::PortableWeather>::from_value(given("portableWeather").clone())?;
 if portable_weather.as_ref().is_some_and(|capture|!capture.is_capture_eligible()){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"portable weather requires a complete pinned EPW identity"));}
 let stated=DslValue::object([("schema".to_string(),DslValue::String(schema.clone())),("model".to_string(),model),("referencedModel".to_string(),referenced_model.to_value()),("weatherLink".to_string(),weather_link.to_value()),("portableWeather".to_string(),portable_weather.to_value())]);
 if let Some(field)=unknown(&document,&stated,"document"){return Err(ValueError::new(ValueRefusalKind::InvalidValue,format!("the energy model has no field {field}")))}
 let desk=&mut Desk::default();
 let schema=ManuallyDrop::new(desk.seal(schema)?);
 let model=ManuallyDrop::new(super::EnergyModelState::direct(stated.get("model").unwrap_or(&null),desk)?);
 let referenced_model=ManuallyDrop::new(desk.seal(referenced_model)?);let weather_link=ManuallyDrop::new(desk.seal(weather_link)?);let portable_weather=ManuallyDrop::new(desk.seal(portable_weather)?);
 Ok(EnergyModelSnapshot{schema:ManuallyDrop::into_inner(schema),model:ManuallyDrop::into_inner(model),referenced_model:ManuallyDrop::into_inner(referenced_model),weather_link:ManuallyDrop::into_inner(weather_link),portable_weather:ManuallyDrop::into_inner(portable_weather)})
}

impl ArtifactDsl for EnergyModelSnapshot{
 const EXTENSION:&'static str="energy";
 fn envelope_id()->&'static str{"energy.model"}
 fn parse_dsl(text:&str)->Result<Self,TextError>{
  let body=split_text_preamble(text).map_or(text,|(_,rest)|rest);
  let record=semio_framework_dsl_record::parse(body,&EnergyModelDocument::__dsl_spec(),&ParseOptions{limits:Limits::default(),mode:SourceMode::Document})?;
  EnergyModelDocument::receive(&record).map_err(|error|TextError::new(ValueRefusalKind::InvalidValue,error.to_string(),TextSpan::at(1,1)))
 }
 fn print_dsl(&self)->String{
  wrap_text(&envelope(Component::Dsl),&semio_framework_dsl_record::print(&EnergyModelDocument::record(self.to_value()),&EnergyModelDocument::__dsl_spec(),JoinMode::Document))
 }
}

impl ArtifactPack for EnergyModelSnapshot{
 fn encode_pack_with(&self,options:&PackEncodeOptions)->Result<Vec<u8>,PackError>{
  EnergyModelDocument::encode_pack(self.to_value(),options)
 }
 fn decode_pack_with(bytes:&[u8],options:&PackDecodeOptions)->Result<Self,PackError>{
  let(envelope,inner)=unwrap_binary(bytes).map_err(|error|PackError::from(error.into_value_error()))?;
  if !envelope.matches_identity(Self::envelope_id(),Component::Pack,1){return Err(PackError::from(ValueError::new(ValueRefusalKind::InvalidValue,format!("pack envelope mismatch: expected {}.pack v1, got {}",Self::envelope_id(),envelope.binary_token()))));}
  EnergyModelDocument::receive(&pack_rt::decode_document(&inner,&EnergyModelDocument::__dsl_spec(),options)?.0).map_err(PackError::from)
 }
 fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &PackDecodeOptions) -> Result<Self, PackError> { Self::decode_pack_from_source_owned(source, options) }
 fn record_spec()->Option<RecordSpec>{Some(EnergyModelDocument::__dsl_spec())}
}

impl EnergyModelDocument{
 fn producer()->RecordSpecProducer{RecordSpecProducer{ordinary:Self::__dsl_spec,decoding:|control|Self::controlled_spec(control),encoding:|control|Self::controlled_spec(control)}}
 fn controlled_spec<C:semio_framework_dsl_record::NativeSchemaControl>(control:&mut C)->Result<RecordSpec,ValueError>{
  let mut fields=control.allocate_vec(1)?;
  fields.push(semio_framework_dsl_record::producer::field(Self::FIELD,"document",Shape::Value,control)?);
  semio_framework_dsl_record::producer::record(Some("energy-model"),RecordLayout::Inline,fields,control)
 }
}

/// 🫴️ Admits this owner under the caller's native decode and encode controls, as the io mechanism's serializer rows require.
impl pack::snapshot::ArtifactNativeSnapshot for EnergyModelSnapshot{
 fn decode_native_snapshot(payload:pack::snapshot::NativeSnapshotInput<'_>,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<Self,ValueError>{
  crate::store::decode_native_snapshot_record(payload,Self::envelope_id(),EnergyModelDocument::producer(),|record,_|EnergyModelDocument::receive(record),control)
 }
 fn encode_native_snapshot(&self,encoding:pack::snapshot::NativeSnapshotEncoding,control:&mut semio_framework_value::NativeEncodeControl<'_>)->Result<crate::store::io_schema::IoPayload,ValueError>{
  crate::store::encode_native_snapshot_record(encoding,Self::envelope_id(),EnergyModelDocument::producer(),|native|Ok(EnergyModelDocument::record(self.to_value_controlled(native)?)),control)
 }
}

#[cfg(test)]#[path="🧪️tests/🦀️.rs"]mod tests;
