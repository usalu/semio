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
    flow_extension_sdk::extension_manifest(flow_extension_sdk::FlowExtensionDefinition {
        id: "math",
        name: "Math",
        version: env!("CARGO_PKG_VERSION"),
        registry: &neural_engine::ColdOwner::new(module_registry()),
        translations_json: include_str!("🌐️translations/🔣️.json"),
        members: flow_extension_sdk::FlowExtensionMembers {
            controls: vec![flow_extension_sdk::FlowControl { operator: "math.expression".into(), channel: "formula".into(), kind: flow_extension_sdk::FlowControlKind::Text, min: None, max: None, step: None, choices: Vec::new(), accept: Vec::new() }],
            displays: displays(),
            ..Default::default()
        },
    })
    .expect("the extension's own translations file reads")
}

/// 📊️ What a node output of this extension shows: generated and counted number series as plots.
fn displays() -> Vec<flow_extension_sdk::FlowDisplay> {
    use flow_extension_sdk::{FlowDisplay, FlowDisplayKind};
    let plot = |operator: &str, channel: &str| FlowDisplay { kind: FlowDisplayKind::Chart, operator: Some(operator.into()), channel: Some(channel.into()), value_type: None };
    vec![plot("math.randomList", "numbers"), plot("math.cumulativeSum", "sums"), plot("math.histogram", "counts")]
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
    use semio_plugin::{ExecutionMode, ExtensionBundle};

    // 🚫️async: E1 pure — `extension_exports!` calls `bundle` outside an async context (macro requires
    // a plain sync fn). `.mode`/`.contributes_topic`/`.handler` are still `async fn` in
    // `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` (out of this packet's
    // path_scope); bridged via `semio_os_kernel::io::resolve_ready` — see this packet's lease-request.
    // See R9.
    pub fn bundle() -> ExtensionBundle {
        let manifest_json = extension_manifest_json();
        let topic = flow_extension_sdk::flow_extension_topic(&manifest_json);
        let bundle = ExtensionBundle::new("flow-extension-math", semio_plugin::LocalizedLabel::native("Math", "Mathematik"), env!("CARGO_PKG_VERSION")).extends("flow").depends_on("flow", semio_framework::tree_pin!());
        let bundle = bundle.mode(ExecutionMode::Linked);
        let bundle = bundle.contributes_topic(topic.topic, topic.payload);
        bundle.resource_owner(flow_extension_sdk::ExtensionEvaluationResources::new(module_registry())).owned_handler("evaluate").owned_handler("evaluateCancel")
    }

    #[cfg(test)]
    include!("🧪️tests/🔬️extension-guest-standalone/🦀️.rs");

}
// #endregion 🔖️ExtensionGuest
