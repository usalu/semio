//! 📝️ Exact source-bound descriptions for ephemeral action arguments shared by native and web hosts.
use semio_framework_value::DslValue;
use serde::{Deserialize, Serialize};
#[path="limits.rs"]
mod limits;
pub use limits::*;
#[path="text-parts.rs"]
mod text_parts;
pub use text_parts::*;
#[path="request.rs"]
mod request;
pub use request::*;
#[path="page.rs"]
mod page;
pub use page::*;
#[path="page-request.rs"]
mod page_request;
pub const STAGED_FORM_BODY_KEY: &str = "framework.action.form";
pub use semio_ui_contract::STAGED_FORM_STATUS_EXTENSION;
pub const STAGED_FORM_EVENT_ACTION: &str = "framework.stageActionForm";
pub const STAGED_FORM_STATUS_DIAGNOSTICS: usize = 16;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(deny_unknown_fields)]
#[value(deny_unknown_fields)]
pub struct StagedFormToken {
    pub action: String,
    pub generation: String,
    pub revision: String,
    pub window: String,
}
impl StagedFormToken {
    /// 🎟️ An issued generation is canonical exact u64 text and all other authorities are explicit.
    pub fn admitted(&self)->bool{!self.action.is_empty()&&!self.revision.is_empty()&&!self.window.is_empty()&&self.generation.len()<=20&&StagedFormTextFormat::DecimalU64.admits(&self.generation)}
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(deny_unknown_fields)]
#[value(deny_unknown_fields)]
pub struct StagedFormLabel {
    pub en: String,
    pub de: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(deny_unknown_fields)]
#[value(deny_unknown_fields)]
pub struct StagedFormChoice {
    pub id: String,
    pub label: StagedFormLabel,
    pub value: DslValue,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "kebab-case")]
#[value(rename_all = "kebab-case")]
pub enum StagedFormTextFormat {
    Text,
    DecimalI64,
    DecimalU64,
    Binary64,
    Guid,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub enum StagedFormProvenance {
    Declaration,
    Source,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
#[value(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
pub enum StagedFormField {
    Text {
        path: Vec<String>,
        label: StagedFormLabel,
        required: bool,
        format: StagedFormTextFormat,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[value(skip_serializing_if = "Option::is_none")]
        pattern: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[value(skip_serializing_if = "Option::is_none")]
        description: Option<StagedFormLabel>,
    },
    Choice {
        path: Vec<String>,
        label: StagedFormLabel,
        required: bool,
        provenance: StagedFormProvenance,
        choices: Vec<StagedFormChoice>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[value(default, skip_serializing_if = "Vec::is_empty")]
        resets: Vec<Vec<String>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[value(skip_serializing_if = "Option::is_none")]
        description: Option<StagedFormLabel>,
    },
    Constant {
        path: Vec<String>,
        label: StagedFormLabel,
        value: DslValue,
    },
    Record {
        path: Vec<String>,
        label: StagedFormLabel,
        fields: Vec<StagedFormField>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[value(skip_serializing_if = "Option::is_none")]
        create: Option<DslValue>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        #[value(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
    },
    Array {
        path: Vec<String>,
        label: StagedFormLabel,
        rows: Vec<StagedFormField>,
        add: Vec<StagedFormChoice>,
    },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(deny_unknown_fields)]
#[value(deny_unknown_fields)]
pub struct StagedFormDiagnostic {
    pub path: Vec<String>,
    pub code: String,
    pub label: StagedFormLabel,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(deny_unknown_fields)]
#[value(deny_unknown_fields)]
pub struct StagedFormRequest {
    pub token: StagedFormToken,
    pub args: DslValue,
    pub locale: semio_ui_locale::Locale,
    #[serde(skip_serializing_if="Option::is_none")]
    #[value(skip_serializing_if="Option::is_none")]
    pub page:Option<StagedFormPage>,
}
impl StagedFormRequest{
    /// 📨️ Match one admitted donor to the actual real window without inspecting command values.
    pub fn context_matches(&self,window:Option<&str>,locale:semio_ui_locale::Locale)->bool{self.token.admitted()&&window.is_some_and(|window|!window.is_empty()&&self.token.window==window)&&self.locale==locale}
}
/// 🧭️ The admitted request projects its own command arguments as the original clone source.
impl semio_framework_value::retained_clone::OriginalSourceProjection<DslValue> for StagedFormRequest{
    fn projection_work_demand(&self)->Result<u64,semio_framework_value::ValueError>{Ok(1)}
    fn project_source<'reply,'source>(&'source self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalProjectionReply<'reply,'source,DslValue>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'reply,std::ptr::NonNull<DslValue>,semio_framework_value::ValueError>,semio_framework_value::ValueError>{
        if !effect.performed(1)?{return Ok(reply.complete(Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"staged request argument projection exceeded its original work"))));}
        Ok(reply.complete(Ok(&self.args)))
    }
    fn recover_source_projection<'reply,'source>(&'source self,_:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalProjectionReply<'reply,'source,DslValue>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'reply,std::ptr::NonNull<DslValue>,semio_framework_value::ValueError>,semio_framework_value::ValueError>{Ok(reply.pending())}
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(deny_unknown_fields)]
#[value(deny_unknown_fields)]
pub struct StagedFormResponse {
    pub token: StagedFormToken,
    pub fields: Vec<StagedFormField>,
    pub diagnostics: Vec<StagedFormDiagnostic>,
    pub ready: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub enum StagedRevisionPolicy { Fixed, Refresh }
impl StagedRevisionPolicy {
    pub fn admits(self, base: &str, current: &str) -> bool { self == Self::Refresh || base == current }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct StagedActionDefinition {
    pub body_key: String,
    #[serde(skip_serializing_if="Option::is_none")]
    #[value(skip_serializing_if="Option::is_none")]
    pub limits:Option<StagedFormLimits>,
    #[serde(skip_serializing_if="Option::is_none")]
    #[value(skip_serializing_if="Option::is_none")]
    pub revision_policy:Option<StagedRevisionPolicy>,
}
impl StagedActionDefinition {
    pub fn requires_fixed_revision(&self) -> bool { self.revision_policy == Some(StagedRevisionPolicy::Fixed) }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct StagedFormStatus {
    pub token: StagedFormToken,
    pub ready: bool,
    pub commit_args: Option<DslValue>,
    pub diagnostics: Vec<StagedFormDiagnostic>,
    pub diagnostic_offset: String,
    pub diagnostic_total: String,
}
impl StagedFormStatus {
    /// 🔒️ Borrows the ready arguments at the independently observed current document revision.
    pub fn ready_commit(&self, token: &StagedFormToken, current_revision: &str) -> Option<&DslValue> {
        if &self.token != token || token.revision != current_revision || !self.admitted() {
            return None;
        }
        self.commit_args.as_ref()
    }

    /// 🚦️ Execution readiness requires an exact source-owned argument object.
    pub fn admitted(&self)->bool {
        let counter=|value:&str|StagedFormTextFormat::DecimalU64.admits(value).then(||value.parse::<u64>().ok()).flatten();
        let (Some(offset),Some(total))=(counter(&self.diagnostic_offset),counter(&self.diagnostic_total))else{return false};
        self.token.admitted()&&self.diagnostics.len()<=STAGED_FORM_STATUS_DIAGNOSTICS&&offset.checked_add(self.diagnostics.len()as u64).is_some_and(|end|end<=total)&&match &self.commit_args{Some(DslValue::Object(_))=>self.ready,None=>!self.ready,_=>false}
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
#[value(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum StagedFormEdit {
    Set { path: Vec<String>, value: DslValue },
    Append { path: Vec<String>, value: DslValue },
    Remove { path: Vec<String> },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(deny_unknown_fields)]
#[value(deny_unknown_fields)]
pub struct StagedFormEvent {
    pub token: StagedFormToken,
    pub edits: Vec<StagedFormEdit>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub enum StagedFormLayout { Preserve, Replace }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub enum StagedFormChoiceEditKind { Set, Append }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(deny_unknown_fields)]
#[value(deny_unknown_fields)]
pub struct StagedFormBindingOption { pub key:String, pub value:DslValue }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(tag = "source", rename_all = "camelCase", deny_unknown_fields)]
#[value(tag = "source", rename_all = "camelCase", deny_unknown_fields)]
pub enum StagedFormBindingEdit {
    Fixed { edit:StagedFormEdit },
    Text { path:Vec<String> },
    Choice { kind:StagedFormChoiceEditKind, path:Vec<String>, options:Vec<StagedFormBindingOption> },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct StagedFormBinding {
    pub token:StagedFormToken,
    pub layout:StagedFormLayout,
    pub edits:Vec<StagedFormBindingEdit>,
    #[serde(skip_serializing_if="Option::is_none")]
    #[value(skip_serializing_if="Option::is_none")]
    pub text_prefill:Option<Vec<String>>,
}
pub enum StagedFormBorrowedEdit<'a> {
    Set { path:&'a[String], value:&'a DslValue },
    Append { path:&'a[String], value:&'a DslValue },
    Remove { path:&'a[String] },
}
pub struct StagedFormBindingPlan<'a> { binding:&'a StagedFormBinding, input:Option<&'a DslValue>, index:usize }
impl StagedFormBinding {
    /// 🧷️ Borrows edits only from an original resident UI binding already authorized by the host.
    pub fn plan<'a>(&'a self,status:&StagedFormStatus,input:Option<&'a DslValue>)->Result<StagedFormBindingPlan<'a>,semio_framework_value::ValueError>{
        use semio_framework_value::{ValueError,ValueRefusalKind};
        let invalid=||ValueError::literal(ValueRefusalKind::InvalidValue,"staged form binding or original input is invalid");
        if self.text_prefill.as_deref().is_some_and(|parts|self.layout!=StagedFormLayout::Preserve||StagedTextParts::from_parts(parts).is_none()){return Err(invalid());}
        if !self.token.admitted()||!status.token.admitted()||self.token!=status.token{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"staging.stale"));}
        if self.edits.is_empty()||self.edits.len()>8{return Err(invalid());}
        if self.layout==StagedFormLayout::Preserve&&(self.edits.len()!=1||!matches!(&self.edits[0],StagedFormBindingEdit::Text{..})){return Err(invalid());}
        let mut inputs=0;
        for edit in &self.edits{
            let path=match edit{
                StagedFormBindingEdit::Fixed{edit}=>match edit{StagedFormEdit::Set{path,..}|StagedFormEdit::Append{path,..}|StagedFormEdit::Remove{path}=>path},
                StagedFormBindingEdit::Text{path}=>{inputs+=1;if !matches!(input,Some(DslValue::String(_))){return Err(invalid());}path},
                StagedFormBindingEdit::Choice{path,options,..}=>{
                    inputs+=1;
                    let Some(DslValue::String(key))=input else{return Err(invalid())};
                    if options.is_empty()||options.len()>32||!options.iter().any(|option|option.key==*key){return Err(invalid());}
                    for(index,option)in options.iter().enumerate(){if option.key.is_empty()||options[..index].iter().any(|previous|previous.key==option.key){return Err(invalid());}}
                    path
                },
            };
            if path.is_empty()||path.len()>64||path.iter().any(|part|part.is_empty()||matches!(part.as_str(),"__proto__"|"prototype"|"constructor")){return Err(invalid());}
        }
        if inputs>1||inputs==0&&input.is_some(){return Err(invalid());}
        Ok(StagedFormBindingPlan{binding:self,input,index:0})
    }
}
impl<'a> Iterator for StagedFormBindingPlan<'a>{
    type Item=StagedFormBorrowedEdit<'a>;
    fn next(&mut self)->Option<Self::Item>{
        let edit=self.binding.edits.get(self.index)?;self.index+=1;
        Some(match edit{
            StagedFormBindingEdit::Fixed{edit}=>match edit{
                StagedFormEdit::Set{path,value}=>StagedFormBorrowedEdit::Set{path,value},
                StagedFormEdit::Append{path,value}=>StagedFormBorrowedEdit::Append{path,value},
                StagedFormEdit::Remove{path}=>StagedFormBorrowedEdit::Remove{path},
            },
            StagedFormBindingEdit::Text{path}=>StagedFormBorrowedEdit::Set{path,value:self.input.expect("validated original text input remains borrowed")},
            StagedFormBindingEdit::Choice{kind,path,options}=>{
                let Some(DslValue::String(key))=self.input else{unreachable!("validated original choice input remains borrowed")};
                let value=&options.iter().find(|option|option.key==*key).expect("validated resident choice remains borrowed").value;
                match kind{StagedFormChoiceEditKind::Set=>StagedFormBorrowedEdit::Set{path,value},StagedFormChoiceEditKind::Append=>StagedFormBorrowedEdit::Append{path,value}}
            },
        })
    }
}
impl StagedFormTextFormat {
    /// 🔢️ Validate exact text without routing decimal ids or binary64 words through floating point.
    pub fn admits(self, value: &str) -> bool {
        match self {
            Self::Text => true,
            Self::DecimalI64 => canonical_integer(value) && value.parse::<i64>().is_ok(),
            Self::DecimalU64 | Self::Binary64 => canonical_integer(value) && value.parse::<u64>().is_ok(),
            Self::Guid => value.len() == 22 && matches!(value.as_bytes()[0], b'0'..=b'3') && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$')),
        }
    }
}
fn canonical_integer(value: &str) -> bool {
    value == "0" || {
        let digits = value.strip_prefix('-').unwrap_or(value);
        !digits.is_empty() && digits.as_bytes()[0] != b'0' && digits.bytes().all(|byte| byte.is_ascii_digit())
    }
}
#[cfg(test)]
#[path = "tests.rs"]
mod tests;


/// 🪪️ Descriptive coordinates name an original native issuer without granting custody.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_value::RetireOwned)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
#[value(rename_all="camelCase",deny_unknown_fields)]
pub struct StagedValueOrigin{
 pub activation:String,
 pub instance:String,
 pub guest_lifetime:String,
 pub operation:String,
 pub source_generation:String,
 pub serial:String,
 pub controller:String,
 pub token:StagedFormToken,
}
impl StagedValueOrigin{
 pub fn admitted(&self)->bool{
  let exact=StagedFormTextFormat::DecimalU64;
  self.token.admitted()&&!self.controller.is_empty()&&
  [&self.activation,&self.instance,&self.guest_lifetime,&self.operation,&self.source_generation,&self.serial].into_iter().all(|value|exact.admits(value))&&
  [&self.activation,&self.guest_lifetime,&self.serial].into_iter().all(|value|value!="0")&&self.instance.parse::<u32>().is_ok()
 }
}
/// 🎯️ A source entry retains its distinct draft, seed, variant or executable role.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_value::RetireOwned)]
#[serde(rename_all="camelCase")]
#[value(rename_all="camelCase")]
pub enum StagedValuePurpose{Draft,Seed,Variant,Commit}
/// 🔖️ A live native registry must match these coordinates to its actual issued value owner.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_value::RetireOwned)]
#[serde(deny_unknown_fields)]
#[value(deny_unknown_fields)]
pub struct StagedValueReference{pub source:StagedValueOrigin,pub slot:String,pub purpose:StagedValuePurpose}
impl StagedValueReference{
 pub fn admitted(&self)->bool{self.source.admitted()&&StagedFormTextFormat::DecimalU64.admits(&self.slot)}
 pub fn matches(&self,other:&Self)->bool{self.admitted()&&other.admitted()&&self==other}
}

/// 🧮️ Signed integer tag in a published staged commit cell.
pub const STAGED_COMMIT_INT: &str = "int";
/// 🔢️ Unsigned integer tag in a published staged commit cell.
pub const STAGED_COMMIT_UINT: &str = "uint";
/// 🔬️ Finite binary64 tag in a published staged commit cell.
pub const STAGED_COMMIT_FLOAT: &str = "float";
/// 🧺️ Collection tag disambiguating lists from typed numbers.
pub const STAGED_COMMIT_LIST: &str = "list";

/// 🪪️ Names the numeric variant retained by a published commit cell.
pub fn staged_commit_number_tag(number: semio_framework_value::Number) -> Option<&'static str> {
    use semio_framework_value::Number;
    match number {
        Number::Int(_) => Some(STAGED_COMMIT_INT),
        Number::UInt(_) => Some(STAGED_COMMIT_UINT),
        Number::Float(value) if value.is_finite() => Some(STAGED_COMMIT_FLOAT),
        Number::Float(_) => None,
    }
}

/// 🔎️ Parses one canonical numeric cell without narrowing the original variant.
pub fn parse_staged_commit_number(tag: &str, text: &str) -> Option<semio_framework_value::Number> {
    use semio_framework_value::Number;
    match tag {
        STAGED_COMMIT_INT if text.len() <= 20 && canonical_integer(text) => text.parse().ok().map(Number::Int),
        STAGED_COMMIT_UINT if text.len() <= 20 && canonical_integer(text) => text.parse().ok().map(Number::UInt),
        STAGED_COMMIT_FLOAT if text.len() == 16 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) => {
            let value = f64::from_bits(u64::from_str_radix(text, 16).ok()?);
            value.is_finite().then_some(Number::Float(value))
        }
        _ => None,
    }
}
