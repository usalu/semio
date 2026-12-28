//! 📊️ Neutral energy and structure definitions shared with the authored CAD stat catalog.

use std::sync::OnceLock;

use semio_framework_pack_json::{JsonMemberPolicy, from_json_str};
use semio_framework_value_derive::FromValue;

#[derive(FromValue)]
pub struct AecStatLabels {
    pub en: String,
    pub de: String,
}

#[derive(FromValue)]
pub struct AecStatLabel {
    pub native: AecStatLabels,
    pub reuse: AecStatLabels,
}

#[derive(FromValue)]
pub struct AecStatOutput {
    pub key: String,
    pub label: AecStatLabel,
    #[value(default)]
    pub unit: Option<String>,
    pub format: String,
}

#[derive(FromValue)]
pub struct AecStatSources {
    pub typologies: Vec<String>,
}

#[derive(FromValue)]
pub struct AecStatDefinition {
    pub schema: String,
    pub version: String,
    pub id: String,
    pub label: AecStatLabel,
    pub description: AecStatLabel,
    pub scopes: Vec<String>,
    pub sources: AecStatSources,
    pub outputs: Vec<AecStatOutput>,
}

fn authored_definition(asset: &str, expected_id: &str) -> Option<AecStatDefinition> {
    let definition: AecStatDefinition = from_json_str(asset, JsonMemberPolicy::Reject).ok()?;
    (definition.schema == "spatial.stat" && definition.version == "1.0.0" && definition.id == expected_id).then_some(definition)
}

/// 🔥️ Authored energy demand definition, including model and selection sources.
pub fn energy_demand_definition() -> Option<&'static AecStatDefinition> {
    static DEFINITION: OnceLock<Option<AecStatDefinition>> = OnceLock::new();
    DEFINITION.get_or_init(|| authored_definition(include_str!("../../../📚️examples/🖼️assets/🏗️modelDefinitions/🔥️aec.building.energy/📊️statDefinitions/🔣️energydemand.json"), "energy.demand")).as_ref()
}

/// 🏛️ Authored stability definition, including model and selection sources.
pub fn structure_stability_definition() -> Option<&'static AecStatDefinition> {
    static DEFINITION: OnceLock<Option<AecStatDefinition>> = OnceLock::new();
    DEFINITION.get_or_init(|| authored_definition(include_str!("../../../📚️examples/🖼️assets/🏗️modelDefinitions/🏛️aec.building.structure/📊️statDefinitions/🔣️stability.json"), "structure.stability")).as_ref()
}
