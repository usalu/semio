//! 🏗️ Flow bim module: semantic building information modeling operators.
//!
//! @see ./🧪️tests/🧫️fixtures/🔣️.json

use neural_engine::{FieldSpec, Registry, Schema};
use semio_framework_value::ValueType;

#[path = "✅️check/🦀️.rs"]
mod check;
#[path = "🏷️data/🦀️.rs"]
mod data;
#[path = "🧱️elements/🦀️.rs"]
mod elements;
#[path = "🧰️model/🦀️.rs"]
mod model;
#[path = "🛠️operator/🦀️.rs"]
mod operator;
#[path = "📐️quantity/🦀️.rs"]
mod quantity;
#[path = "🔎️query/🦀️.rs"]
mod query;
#[path = "🏢️structure/🦀️.rs"]
mod structure;

// #region 🔖️Schemas
fn material_schema() -> Schema {
    Schema {
        id: "material".into(),
        module: "bim".into(),
        name: "Material".into(),
        icon: "emoji:🧱️".into(),
        summary: "Building material with thermal and structural properties".into(),
        fields: vec![FieldSpec::new("name", ValueType::Text), FieldSpec::decimal_default("density", 2400.0), FieldSpec::decimal_default("conductivity", 1.4), FieldSpec::decimal_default("strength", 30.0)],
    }
}

fn space_schema() -> Schema {
    Schema {
        id: "space".into(),
        module: "bim".into(),
        name: "Space".into(),
        icon: "emoji:🏠️".into(),
        summary: "Occupiable space with area and height".into(),
        fields: vec![FieldSpec::new("name", ValueType::Text), FieldSpec::decimal_default("area", 20.0), FieldSpec::decimal_default("height", 2.8)],
    }
}

fn wall_schema() -> Schema {
    Schema {
        id: "wall".into(),
        module: "bim".into(),
        name: "Wall".into(),
        icon: "emoji:🧱️".into(),
        summary: "Structural or partition wall".into(),
        fields: vec![FieldSpec::decimal_default("length", 4.0), FieldSpec::decimal_default("height", 2.8), FieldSpec::decimal_default("thickness", 0.2)],
    }
}

fn slab_schema() -> Schema {
    Schema {
        id: "slab".into(),
        module: "bim".into(),
        name: "Slab".into(),
        icon: "emoji:⬜️".into(),
        summary: "Horizontal slab element".into(),
        fields: vec![FieldSpec::decimal_default("width", 10.0), FieldSpec::decimal_default("depth", 8.0), FieldSpec::decimal_default("thickness", 0.25)],
    }
}

fn column_schema() -> Schema {
    Schema {
        id: "column".into(),
        module: "bim".into(),
        name: "Column".into(),
        icon: "emoji:🏛️".into(),
        summary: "Vertical structural column".into(),
        fields: vec![FieldSpec::decimal_default("width", 0.4), FieldSpec::decimal_default("depth", 0.4), FieldSpec::decimal_default("height", 3.0)],
    }
}

fn window_schema() -> Schema {
    Schema {
        id: "window".into(),
        module: "bim".into(),
        name: "Window".into(),
        icon: "emoji:🪟️".into(),
        summary: "Glazed opening".into(),
        fields: vec![FieldSpec::decimal_default("width", 1.2), FieldSpec::decimal_default("height", 1.4), FieldSpec::decimal_default("sill", 0.9)],
    }
}

fn story_schema() -> Schema {
    Schema {
        id: "story".into(),
        module: "bim".into(),
        name: "Story".into(),
        icon: "emoji:🏢️".into(),
        summary: "Building story with elements and spaces".into(),
        fields: vec![
            FieldSpec::decimal_default("elevation", 0.0),
            FieldSpec::decimal_default("height", 3.0),
            FieldSpec::new("elements", ValueType::List(Box::new(ValueType::Any))),
            FieldSpec::new("spaces", ValueType::List(Box::new(ValueType::Schema("space".into())))),
        ],
    }
}

fn building_schema() -> Schema {
    Schema {
        id: "building".into(),
        module: "bim".into(),
        name: "Building".into(),
        icon: "emoji:🏗️".into(),
        summary: "Assembled building model".into(),
        fields: vec![FieldSpec::new("name", ValueType::Text), FieldSpec::new("stories", ValueType::List(Box::new(ValueType::Schema("story".into()))))],
    }
}
// #endregion 🔖️Schemas

/// 📦️ Registers bim schemas and operators.
pub fn register(registry: &mut Registry) {
    for schema in [material_schema(), space_schema(), wall_schema(), slab_schema(), column_schema(), window_schema(), story_schema(), building_schema()] {
        registry.register_schema(schema);
    }
    for definitions in [elements::DEFINITIONS, structure::DEFINITIONS, data::DEFINITIONS, query::DEFINITIONS, quantity::DEFINITIONS, check::DEFINITIONS] {
        operator::register(registry, definitions);
    }
    registry.finalize();
}

// #region 🔖️Manifest
/// 📦️ Flow extension manifest JSON contributed to host catalogues.
pub fn extension_manifest_json() -> String {
    use flow_extension_sdk::build_manifest_json;
    build_manifest_json("bim", "Bim", env!("CARGO_PKG_VERSION"), &neural_engine::ColdOwner::new(module_registry()), vec!["onStartup".into()], vec![], vec![], vec![])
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
pub mod extension_guest {
    use super::module_registry;
    use flow_extension_sdk::{build_manifest_json, flow_extension_topic_contribution};
    use semio_framework::{Fault, FaultCode, FaultOrigin};
    use semio_plugin::{ExecutionMode, ExtensionBundle};

    const FLOW_APP_ID: &str = "flow-play";
    const PROCEDURAL3D_APP_ID: &str = "procedural3d-play";
    const EXTENSION_ID: &str = "bim";
    const EXTENSION_LABEL: &str = "Bim";

    // 🚫️async: E1 pure — `extension_exports!` calls `bundle` outside an async context (macro requires
    // a plain sync fn). `.mode`/`.contributes_topic`/`.handler` are still `async fn` in
    // `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` (out of this packet's
    // path_scope); bridged via `semio_os_kernel::io::resolve_ready` — see this packet's lease-request.
    // See R9.
    pub fn bundle() -> ExtensionBundle {
        let manifest_json = build_manifest_json("bim", "Bim", env!("CARGO_PKG_VERSION"), &neural_engine::ColdOwner::new(module_registry()), vec!["onStartup".into()], vec![], vec![], vec![]);
        let flow_topic = flow_extension_topic_contribution(FLOW_APP_ID, EXTENSION_ID, EXTENSION_LABEL, "bim", &manifest_json);
        let procedural3d_topic = flow_extension_topic_contribution(PROCEDURAL3D_APP_ID, EXTENSION_ID, EXTENSION_LABEL, "bim", &manifest_json);
        let bundle = ExtensionBundle::new("flow-extension-bim", semio_plugin::LocalizedLabel::native("Bim", "BIM"), env!("CARGO_PKG_VERSION")).extends("flow").depends_on("flow", semio_framework::tree_pin!());
        let bundle = bundle.mode(ExecutionMode::Linked);
        let bundle = bundle.contributes_topic(flow_topic.topic, flow_topic.payload);
        let bundle = bundle.contributes_topic(procedural3d_topic.topic, procedural3d_topic.payload);
        bundle.resource_owner(flow_extension_sdk::ExtensionEvaluationResources::new(module_registry())).owned_handler("evaluate")
    }

    #[cfg(test)]
    include!("🧪️tests/🔬️extension-guest-standalone/🦀️.rs");

}
// #endregion 🔖️ExtensionGuest
