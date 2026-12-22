//! ➕️ Flow Math extension: arithmetic, functions, formulas, vectors, statistics, seeded randomness and domains.

use neural_engine::{FieldSpec, Registry, Schema};

#[path = "🗂️declaration/🦀️.rs"]
mod declaration;
#[path = "📤️output/🦀️.rs"]
mod output;
#[path = "⏱️retained/🦀️.rs"]
mod retained;
#[path = "➕️arithmetic/🦀️.rs"]
mod arithmetic;
#[path = "🌀️functions/🦀️.rs"]
mod functions;
#[path = "🧾️expression/🦀️.rs"]
mod expression;
#[path = "🧭️vector/🦀️.rs"]
mod vector;
#[path = "📊️statistics/🦀️.rs"]
mod statistics;
#[path = "🎲️random/🦀️.rs"]
mod random;
#[path = "↔️domain/🦀️.rs"]
mod domain;

fn schema(id: &str, name: &str) -> Schema {
    Schema {
        id: id.into(),
        module: "math".into(),
        name: name.into(),
        icon: "emoji:🧭️".into(),
        summary: format!("{name} with x, y, z decimal fields"),
        fields: vec![FieldSpec::decimal_default("x", 0.0), FieldSpec::decimal_default("y", 0.0), FieldSpec::decimal_default("z", 0.0)],
    }
}

/// 📦️ Registers all math schemas and operators.
pub fn register(registry: &mut Registry) {
    registry.register_schema(schema("point", "Point"));
    registry.register_schema(schema("vector", "Vector"));
    arithmetic::register(registry);
    functions::register(registry);
    expression::register(registry);
    vector::register(registry);
    statistics::register(registry);
    random::register(registry);
    domain::register(registry);
    registry.finalize();
}

// #region 🔖️Manifest
/// 📦️ Flow extension manifest JSON contributed to host catalogues.
pub fn extension_manifest_json() -> String {
    use flow_extension_sdk::{build_manifest_json, FlowExtensionSetting};
    build_manifest_json(
        "math",
        "Math",
        env!("CARGO_PKG_VERSION"),
        &neural_engine::ColdOwner::new(module_registry()),
        vec!["onStartup".into()],
        vec![],
        vec![],
        vec![FlowExtensionSetting { id: "math.defaultPrecision".into(), setting_type: "number".into(), default: flow_extension_sdk::integer_setting_default(1), description: "Decimal places for number preview".into() }],
    )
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
/// 🧩️ Runtime-installable flow extension bundle for `math`.
pub mod extension_guest {
    use super::{extension_manifest_json, module_registry};
    use flow_extension_sdk::flow_extension_topic_contribution;
    use semio_plugin::{ExecutionMode, ExtensionBundle};

    const FLOW_APP_ID: &str = "flow-play";
    const PROCEDURAL3D_APP_ID: &str = "procedural3d-play";
    const EXTENSION_ID: &str = "math";
    const EXTENSION_LABEL: &str = "Math";

    // 🚫️async: E1 pure — `extension_exports!` calls `bundle` outside an async context (macro requires
    // a plain sync fn). `.mode`/`.contributes_topic`/`.handler` are still `async fn` in
    // `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` (out of this packet's
    // path_scope); bridged via `semio_os_kernel::io::resolve_ready` — see this packet's lease-request.
    // See R9.
    pub fn bundle() -> ExtensionBundle {
        let manifest_json = extension_manifest_json();
        let flow_topic = flow_extension_topic_contribution(FLOW_APP_ID, EXTENSION_ID, EXTENSION_LABEL, "math", &manifest_json);
        let procedural3d_topic = flow_extension_topic_contribution(PROCEDURAL3D_APP_ID, EXTENSION_ID, EXTENSION_LABEL, "math", &manifest_json);
        let bundle = ExtensionBundle::new("flow-extension-math", semio_plugin::LocalizedLabel::native(EXTENSION_LABEL, "Mathematik"), env!("CARGO_PKG_VERSION")).extends("flow").depends_on("flow", semio_framework::tree_pin!());
        let bundle = bundle.mode(ExecutionMode::Linked);
        let bundle = bundle.contributes_topic(flow_topic.topic, flow_topic.payload);
        let bundle = bundle.contributes_topic(procedural3d_topic.topic, procedural3d_topic.payload);
        bundle.resource_owner(flow_extension_sdk::ExtensionEvaluationResources::new(module_registry())).owned_handler("evaluate").owned_handler("evaluateCancel")
    }

    #[cfg(test)]
    include!("🧪️tests/🔬️extension-guest-standalone/🦀️.rs");

}
// #endregion 🔖️ExtensionGuest
