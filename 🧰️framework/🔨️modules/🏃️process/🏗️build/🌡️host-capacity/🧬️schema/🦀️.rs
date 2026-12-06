//! 🧾 Shared host-capacity schema and validators for its execution records.
#[cfg(any(test,feature="validation"))]
pub use semio_framework_schema_validator::OwnedJsonSchemaValidator;
pub use serde_json::Value;
use std::sync::LazyLock;

/// 📄 Exact authored bytes used to recognize an unchanged host-capacity schema.
pub const SOURCE:&str=include_str!("🔣️.json");

/// 📚 The authored host-capacity schema.
pub static DOCUMENT:LazyLock<Value>=LazyLock::new(||serde_json::from_str(SOURCE).expect("host capacity schema"));

/// 📐 Capacity shapes used on the public command path.
#[derive(Clone,Copy)]
pub enum Definition { Policy,Request,Plan,Host,EstimateStore }

macro_rules! validators {
    ($($name:ident => $document:expr),+ $(,)?) => {
        impl Definition {
            pub fn name(self)->&'static str { match self {$(Self::$name=>stringify!($name)),+} }
            #[cfg(any(test,feature="validation"))]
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
