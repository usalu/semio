//! 🧾 Shared host-capacity schema and validators for its execution records.
#[cfg(any(test,feature="validation"))]
pub use semio_framework_schema_validator::OwnedJsonSchemaValidator;
pub use serde_json::Value;
use std::sync::LazyLock;

/// 🏷️ Keys that only annotate a schema and never change what it accepts or means to the ledger.
const ANNOTATIONS:[&str;3]=["description","title","$comment"];
/// 📛️ Keywords whose members are named by authors, so a member named like an annotation stays.
const NAMED:[&str;5]=["properties","patternProperties","definitions","$defs","dependencies"];
/// 🧾️ Keywords whose value is data, kept verbatim.
const DATA:[&str;4]=["const","enum","default","examples"];

fn strip(value:&Value,named:bool)->Value{
    match value {
        Value::Object(fields)=>Value::Object(fields.iter()
            .filter(|(key,_)|named||!ANNOTATIONS.contains(&key.as_str()))
            .map(|(key,child)|(key.clone(),if !named&&DATA.contains(&key.as_str()){child.clone()}else{strip(child,!named&&NAMED.contains(&key.as_str()))}))
            .collect()),
        Value::Array(items)=>Value::Array(items.iter().map(|item|strip(item,false)).collect()),
        other=>other.clone(),
    }
}

/// ✂️ The value without its annotations (`description`, `title`, `$comment`), so prose edits compare equal.
pub fn without_annotations(value:&Value)->Value{strip(value,false)}

/// 🔏 The cross-process ledger contract of a schema document: the parts its top-level `x-contract` pointer list declares, without annotations.
/// `None` when the declaration or a declared part is missing.
/// @see 🔣️.json `x-contract`, 🧪️tests/🔏️contract-vectors.json
pub fn contract(document:&Value)->Option<Value>{
    let declared=document.get("x-contract")?;
    let parts=declared.as_array()?.iter().map(|pointer|{
        let pointer=pointer.as_str()?;
        Some((pointer.to_owned(),without_annotations(document.pointer(pointer)?)))
    }).collect::<Option<serde_json::Map<String,Value>>>()?;
    Some(serde_json::json!({"x-contract":declared,"parts":parts}))
}

/// 📚 The authored host-capacity schema.
pub const SOURCE:&str=include_str!("🔣️.json");

/// 📚 The parsed authored host-capacity schema.
pub static DOCUMENT:LazyLock<Value>=LazyLock::new(||serde_json::from_str(SOURCE).expect("host capacity schema"));

/// 📐 Capacity shapes used on the public command path.
#[derive(Clone,Copy)]
pub enum Definition { Policy,Request,Plan,Host,EstimateStore }

impl Definition {
    pub fn name(self)->&'static str {
        match self {Self::Policy=>"Policy",Self::Request=>"Request",Self::Plan=>"Plan",Self::Host=>"Host",Self::EstimateStore=>"EstimateStore"}
    }
}

#[cfg(any(test,feature="validation"))]
macro_rules! validators {
    ($($name:ident => $document:expr),+ $(,)?) => {
        impl Definition {
            pub fn validator(self)->&'static OwnedJsonSchemaValidator {
                match self {$(Self::$name=>{
                    static VALIDATOR:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||
                        OwnedJsonSchemaValidator::compile($document).expect("generated capacity schema"));
                    &VALIDATOR
                }),+}
            }
        }
    }
}
#[cfg(any(test,feature="validation"))]
validators!(
    Policy => include_str!(concat!(env!("OUT_DIR"), "/Policy.json")),
    Request => include_str!(concat!(env!("OUT_DIR"), "/Request.json")),
    Plan => include_str!(concat!(env!("OUT_DIR"), "/Plan.json")),
    Host => include_str!(concat!(env!("OUT_DIR"), "/Host.json")),
    EstimateStore => include_str!(concat!(env!("OUT_DIR"), "/EstimateStore.json")),
);

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
