//! 🧱️ Flow core module: the value schemas all extensions share, and their operators.

use neural_engine::{Atom, FieldSpec, Registry, Schema, Value};
use semio_framework_value::ValueType;

#[path = "🎨️color/🦀️.rs"]
mod color;
#[path = "🔄️convert/🦀️.rs"]
mod convert;
#[path = "🧱️declaration/🦀️.rs"]
mod declaration;
#[path = "📅️time/🦀️.rs"]
mod time;
#[path = "📏️units/🦀️.rs"]
mod units;
#[path = "🧱️values/🦀️.rs"]
mod values;

fn schema(id: &str, name: &str, summary: &str, fields: Vec<FieldSpec>) -> Schema {
    Schema { id: id.into(), module: "core".into(), name: name.into(), icon: "emoji:🧱️".into(), summary: summary.into(), fields }
}

fn text_field(key: &str, default: &str) -> FieldSpec {
    FieldSpec::new(key, ValueType::Text).with_default(Value::Atom(Atom::String(default.into())))
}

/// 📦️ Registers core schemas and operators.
pub fn register(registry: &mut Registry) {
    registry.register_schema(schema("number", "Number", "Decimal number", vec![FieldSpec::decimal_default("value", 0.0)]));
    registry.register_schema(schema("text", "Text", "Text value", vec![text_field("value", "")]));
    registry.register_schema(schema("boolean", "Boolean", "Boolean value", vec![FieldSpec::new("value", ValueType::Boolean).with_default(Value::Atom(Atom::Boolean(false)))]));
    registry.register_schema(schema("list", "List", "Index-keyed dictionary list", vec![]));
    registry.register_schema(schema("dictionary", "Dictionary", "Arbitrary dictionary", vec![]));
    registry.register_schema(schema("image", "Image", "Image data URL", vec![text_field("dataUrl", "")]));
    registry.register_schema(schema("empty", "Empty", "Explicit empty value", vec![]));
    registry.register_schema(schema("color", "Color", "sRGB color with components from 0 to 1", vec![FieldSpec::decimal_default("red", 0.0), FieldSpec::decimal_default("green", 0.0), FieldSpec::decimal_default("blue", 0.0), FieldSpec::decimal_default("alpha", 1.0)]));
    registry.register_schema(schema("date", "Date", "ISO 8601 calendar date", vec![text_field("value", "1970-01-01")]));
    registry.register_schema(schema("dateTime", "Date-Time", "ISO 8601 date and time", vec![text_field("value", "1970-01-01T00:00:00Z")]));
    registry.register_schema(schema("duration", "Duration", "ISO 8601 duration", vec![text_field("value", "PT0S")]));
    registry.register_schema(schema("quantity", "Quantity", "Number with a unit", vec![FieldSpec::decimal_default("value", 0.0), text_field("unit", "m")]));
    values::register(registry);
    color::register(registry);
    time::register(registry);
    convert::register(registry);
    units::register(registry);
    registry.finalize();
}

// #region 🔖️Manifest
/// 📦️ Flow extension manifest JSON contributed to host catalogues.
pub fn extension_manifest_json() -> String {
    use flow_extension_sdk::build_manifest_json;
    build_manifest_json("core", "Core", env!("CARGO_PKG_VERSION"), &neural_engine::ColdOwner::new(module_registry()), vec!["onStartup".into()], vec![], vec![], vec![])
}

/// 🌊️ Builds an in-process operator registry for this extension.
pub fn module_registry() -> Registry {
    let mut registry = Registry::new();
    register(&mut registry);
    registry
}
// #endregion 🔖️Manifest

// #region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
// #endregion 🔖️Tests

// #region 🔖️ExtensionGuest
/// 🧩️ Runtime-installable flow extension bundle for `core`.
pub mod extension_guest {
    use super::{extension_manifest_json, module_registry};
    use flow_extension_sdk::{flow_extension_topic_contribution};
    use semio_framework::{Fault, FaultCode, FaultOrigin};
    use semio_plugin::{ExecutionMode, ExtensionBundle};

    const FLOW_APP_ID: &str = "flow-play";
    const PROCEDURAL3D_APP_ID: &str = "procedural3d-play";
    const EXTENSION_ID: &str = "core";
    const EXTENSION_LABEL: &str = "Core";

    // 🚫️async: E1 pure — `extension_exports!` calls `bundle` outside an async context (macro requires
    // a plain sync fn). `.mode`/`.contributes_topic`/`.handler` are still `async fn` in
    // `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` (out of this packet's
    // path_scope); bridged via `semio_os_kernel::io::resolve_ready` — see this packet's lease-request.
    // See R9.
    pub fn bundle() -> ExtensionBundle {
        let manifest_json = extension_manifest_json();
        let flow_topic = flow_extension_topic_contribution(FLOW_APP_ID, EXTENSION_ID, EXTENSION_LABEL, "core", &manifest_json);
        let procedural3d_topic = flow_extension_topic_contribution(PROCEDURAL3D_APP_ID, EXTENSION_ID, EXTENSION_LABEL, "core", &manifest_json);
        let bundle = ExtensionBundle::new("flow-extension-primitive", semio_plugin::LocalizedLabel::native(EXTENSION_LABEL, "Kern"), env!("CARGO_PKG_VERSION")).extends("flow").depends_on("flow", semio_framework::tree_pin!());
        let bundle = bundle.mode(ExecutionMode::Linked);
        let bundle = bundle.contributes_topic(flow_topic.topic, flow_topic.payload);
        let bundle = bundle.contributes_topic(procedural3d_topic.topic, procedural3d_topic.payload);
        bundle.resource_owner(flow_extension_sdk::ExtensionEvaluationResources::new(module_registry())).owned_handler("evaluate")
    }

    #[cfg(test)]
    include!("🧪️tests/🔬️extension-guest-standalone/🦀️.rs");

}
// #endregion 🔖️ExtensionGuest
