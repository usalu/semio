//! 🪚️ Machines and catalogs of the process3d snapshot: the localized catalog text, the stock quantity, parameter unit, rule operands, comparison and severity, the measure kind and recipe, the capability rules, parameters and duration, the workshop machine with its patch, the workshop, the machine catalog trait with its closed dispatch enum (closed in the module of the trait because of macro textual scoping), the contributed catalog and the machines topic payload. See [`super`].

use super::document_records::{Pose, ProcessMeasure, WorkingSolid};
pub use semio_s_artifact_process_process3d_machine_recipes::{DiscOrientation, MeasureKind, MeasureRecipe, ParameterUnit};
use protocol::{Identified, Patchable};
use semio_framework_dispatch_macros::dyn_enum;
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Workshop
/// 📏️ A stock dimension a capability rule checks against a capability's own parameter value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum StockQuantity {
    #[default]
    Width,
    Depth,
    Height,
    MaxDimension,
    MinDimension,
}

/// 🌉️ Hand-written, not derived: `#[derive(ToValue, FromValue)]`'s enum path only supports
/// internally-tagged (`#[value(tag = "…")]`) representations, but `StockQuantity` is a plain
/// unit-only "string enum" — serde's own default (untagged bare-string) representation for an
/// enum with no `#[serde(...)]` attribute at all — so the wire shape here is just the bare variant
/// name, matching what `Serialize`/`Deserialize` already produce for this type today.
impl semio_framework_value::ToValue for StockQuantity {
    fn to_value(&self) -> semio_framework_value::DslValue {
        let name = match self {
            StockQuantity::Width => "width",
            StockQuantity::Depth => "depth",
            StockQuantity::Height => "height",
            StockQuantity::MaxDimension => "maxDimension",
            StockQuantity::MinDimension => "minDimension",
        };
        semio_framework_value::DslValue::String(name.to_string())
    }
}

impl semio_framework_value::FromValue for StockQuantity {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        match value {
            semio_framework_value::DslValue::String(s) => match s.as_str() {
                "width" => Ok(StockQuantity::Width),
                "depth" => Ok(StockQuantity::Depth),
                "height" => Ok(StockQuantity::Height),
                "maxDimension" => Ok(StockQuantity::MaxDimension),
                "minDimension" => Ok(StockQuantity::MinDimension),
                other => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("unknown StockQuantity variant `{other}`"))),
            },
            other => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("expected a string, found {other:?}"))),
        }
    }
}

/// 🌐️ One catalog-sourced text in every supported language, with no default language: machine, capability and parameter labels, descriptions and rule messages.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CatalogText {
    pub en: String,
    pub de: String,
}

impl CatalogText {
    pub fn new(en: impl Into<String>, de: impl Into<String>) -> Self {
        Self { en: en.into(), de: de.into() }
    }

    /// 🌐️ The text in `locale`.
    pub fn resolve(&self, locale: semio_ui_locale::Locale) -> &str {
        match locale {
            semio_ui_locale::Locale::En => &self.en,
            semio_ui_locale::Locale::De => &self.de,
        }
    }
}

/// 📍️ A quantity derived from where a step is placed on the stock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum PlacementQuantity {
    #[default]
    EdgeDistance,
}

/// 🌉️ Hand-written bare-string wire form, like [`StockQuantity`].
impl semio_framework_value::ToValue for PlacementQuantity {
    fn to_value(&self) -> semio_framework_value::DslValue {
        let name = match self {
            PlacementQuantity::EdgeDistance => "edgeDistance",
        };
        semio_framework_value::DslValue::String(name.to_string())
    }
}

impl semio_framework_value::FromValue for PlacementQuantity {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        match value {
            semio_framework_value::DslValue::String(s) => match s.as_str() {
                "edgeDistance" => Ok(PlacementQuantity::EdgeDistance),
                other => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("unknown PlacementQuantity variant `{other}`"))),
            },
            other => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("expected a string, found {other:?}"))),
        }
    }
}

/// ⚖️ Which side of the bound a rule requires.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Comparison {
    #[default]
    AtLeast,
    AtMost,
}

/// 🌉️ Hand-written bare-string wire form, like [`StockQuantity`].
impl semio_framework_value::ToValue for Comparison {
    fn to_value(&self) -> semio_framework_value::DslValue {
        let name = match self {
            Comparison::AtLeast => "atLeast",
            Comparison::AtMost => "atMost",
        };
        semio_framework_value::DslValue::String(name.to_string())
    }
}

impl semio_framework_value::FromValue for Comparison {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        match value {
            semio_framework_value::DslValue::String(s) => match s.as_str() {
                "atLeast" => Ok(Comparison::AtLeast),
                "atMost" => Ok(Comparison::AtMost),
                other => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("unknown Comparison variant `{other}`"))),
            },
            other => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("expected a string, found {other:?}"))),
        }
    }
}

/// 🚦️ Whether a failed rule blocks (error) or only annotates (warning).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum RuleSeverity {
    #[default]
    Error,
    Warning,
}

/// 🌉️ Hand-written bare-string wire form, like [`StockQuantity`].
impl semio_framework_value::ToValue for RuleSeverity {
    fn to_value(&self) -> semio_framework_value::DslValue {
        let name = match self {
            RuleSeverity::Error => "error",
            RuleSeverity::Warning => "warning",
        };
        semio_framework_value::DslValue::String(name.to_string())
    }
}

impl semio_framework_value::FromValue for RuleSeverity {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        match value {
            semio_framework_value::DslValue::String(s) => match s.as_str() {
                "error" => Ok(RuleSeverity::Error),
                "warning" => Ok(RuleSeverity::Warning),
                other => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("unknown RuleSeverity variant `{other}`"))),
            },
            other => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("expected a string, found {other:?}"))),
        }
    }
}

/// 🧮️ One side of a capability rule: a stock dimension, a capability parameter, a placement-derived quantity or a literal constant.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "operand", rename_all = "camelCase")]
pub enum RuleOperand {
    Stock { quantity: StockQuantity },
    Parameter { id: String },
    Placement { quantity: PlacementQuantity },
    Constant { value: f64 },
}

/// ✅️ `left ⋚ factor * right ± margin`: holds when `left >= factor * right + margin` (at least) or `left <= factor * right - margin` (at most). A failed error blocks the step, a failed warning only annotates it; a capability's rules are ANDed.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CapabilityRule {
    pub id: String,
    #[dsl(block)]
    pub left: RuleOperand,
    pub comparison: Comparison,
    #[dsl(block)]
    pub right: RuleOperand,
    pub factor: f64,
    pub margin: f64,
    pub severity: RuleSeverity,
    pub message: CatalogText,
}

/// 🔧️ One named numeric parameter of a capability (e.g. blade diameter) — workshop-editable within `[min, max]` in `step` increments, and referenced by id from the capability's own `MeasureRecipe`/`CapabilityRule`s.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CapabilityParameter {
    pub id: String,
    pub label: CatalogText,
    pub value: f64,
    pub unit: ParameterUnit,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

/// ⏱️ The time model of a capability: a fixed setup plus a rate per cubic meter of tool volume.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CapabilityDuration {
    pub setup_seconds: f64,
    pub seconds_per_cubic_meter: f64,
}

/// 🌉️ Hand `dsl::DslField` impl — `MeasureRecipe` is a `DslEnum` (`DslVariants` only), and
/// `Capability::recipe` is a REQUIRED, never-optional field that must stay a bare `MeasureRecipe`.
/// 🏷️ A tagged enum stored in one field is a one-statement `Shape::Statements` keyed by its variant.
include!("../../../🚪️io/🪶️sqlite/📸️snapshot/🪆️native-fields/🦀️.rs");

controlled_tagged_variant_field!(RuleOperand);

/// 🪚️ One thing a machine can do; every capability turns into a step: `recipe` fixes the geometric
/// effect and how it's sized, `parameters` size the tool, `rules` gate legality against the stock.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Capability {
    pub id: String,
    pub label: CatalogText,
    pub description: CatalogText,
    pub icon_id: String,
    pub recipe: MeasureRecipe,
    #[value(default)]
    pub parameters: Vec<CapabilityParameter>,
    #[value(default)]
    pub rules: Vec<CapabilityRule>,
    pub duration: CapabilityDuration,
}

/// 🛠️ A machine in the document's workshop — an embedded snapshot, never a reference; consistent with
/// `StepOrigin`'s never-resolve invariant (see its doc comment), and robust to catalog drift: editing
/// or removing an installed catalog can never retroactively change an already-configured workshop.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct WorkshopMachine {
    pub id: String,
    pub label: CatalogText,
    pub description: CatalogText,
    pub icon_id: String,
    /// 🏷️ Which installed catalog this snapshot was seeded from — informational only, never resolved
    /// (a machine stays fully usable after its source catalog is uninstalled).
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub catalog_id: Option<String>,
    #[value(default)]
    pub capabilities: Vec<Capability>,
}

impl Identified<String> for WorkshopMachine {
    fn id(&self) -> &String {
        &self.id
    }
}

/// 🩹️ Sparse edit for a `WorkshopMachine` — `None` fields are left untouched.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[value(rename_all = "camelCase")]
pub struct WorkshopMachinePatch {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<CatalogText>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub icon_id: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<Vec<Capability>>,
}

impl Patchable<WorkshopMachinePatch> for WorkshopMachine {
    fn apply_patch(&mut self, patch: &WorkshopMachinePatch) {
        if let Some(label) = &patch.label {
            self.label = label.clone();
        }
        if let Some(icon_id) = &patch.icon_id {
            self.icon_id = icon_id.clone();
        }
        if let Some(capabilities) = &patch.capabilities {
            self.capabilities = capabilities.clone();
        }
    }
}

/// 🏭️ The document's configured workshop: the machines available to build steps from.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Workshop {
    #[value(default)]
    pub machines: Vec<WorkshopMachine>,
}

impl Default for Workshop {
    fn default() -> Self {
        Self { machines: Vec::new() }
    }
}

/// 🧩️ A machine catalog: contributes machines (with capabilities) the workshop configurator can
/// install into a document’s workshop. Implemented by the runtime-contributed `ContributedMachineCatalog`
/// and closed into `MachineCatalogs` below
/// (O1: dyn dispatch is banned from trait-method return position; R11: closed implementor set ⇒
/// `dyn_enum_close!`, never a box).
// 🚫️async: E1 pure — every implementor (`editor`'s `ContributedMachineCatalog`, plus
// each `process-extension-*` crate's local catalog) is a zero-suspension struct-literal/field
// accessor; every caller (`editor::installed_catalogs`/`catalog_machine`, each extension's `bundle()`)
// already consumes these unawaited — see R9.
#[dyn_enum]
pub trait MachineCatalog {
    fn catalog_id(&self) -> &str;
    fn label(&self) -> &CatalogText;
    fn icon_id(&self) -> &str;
    fn machines(&self) -> Vec<WorkshopMachine>;
}

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The closed set of `MachineCatalog` implementors. Closed HERE, in the same module as `#[dyn_enum]`
    /// (not at the `editor::installed_catalogs` call site that gathers them): the generated
    /// `__semio_dispatch_MachineCatalog!` is `#[macro_export]`ed, and rustc rejects any reference to a
    /// `macro_export`ed macro produced by expansion IN THE SAME CRATE via an absolute/`crate::`-qualified
    /// path (rust-lang/rust#52234) — verified directly against real rustc: even the documented
    /// `use crate::__semio_dispatch_MachineCatalog;` cross-module recipe (`📓️terra-dyn-enum-macro-report.md`
    /// finding 1) still hits this error when the closing site is a genuine sibling module tree (`editor` is
    /// a top-level sibling of `artifacts`, not a descendant of `process3d`), because that `use` is itself an
    /// absolute path. Only a BARE invocation in the trait's OWN literal module resolves it, via ordinary
    /// `macro_rules!` textual scoping — so the enum lives here, and `editor::installed_catalogs` imports
    /// `MachineCatalogs` like any other type.
    pub enum MachineCatalogs: MachineCatalog {
        Contributed(crate::snapshot::ContributedMachineCatalog),
    }
}
//#endregion 🔖️Workshop

//#region 🔧️Behavior
/// 🧩️ One hot-installed machine catalog deserialized from the `"process.machines"` topic contribution.
/// 🔓️ `pub` (not private): a variant payload of `crate::MachineCatalogs`
/// (closed in the trait's own module, not here — see that enum's doc comment for why), which is
/// itself `pub` — a variant field can never be less visible than the enum wrapping it.
#[derive(Clone)]
pub struct ContributedMachineCatalog {
    pub catalog_id: String,
    pub(super) label: CatalogText,
    icon_id: String,
    machines: Vec<WorkshopMachine>,
}

impl ContributedMachineCatalog {
    /// 🧩️ Seals one contributed catalog from the identity and machine list the topic contribution decoded.
    pub fn new(catalog_id: String, label: CatalogText, icon_id: String, machines: Vec<WorkshopMachine>) -> Self {
        Self { catalog_id, label, icon_id, machines }
    }
}

impl MachineCatalog for ContributedMachineCatalog {
    fn catalog_id(&self) -> &str {
        &self.catalog_id
    }

    fn label(&self) -> &CatalogText {
        &self.label
    }

    fn icon_id(&self) -> &str {
        &self.icon_id
    }

    fn machines(&self) -> Vec<WorkshopMachine> {
        self.machines.clone()
    }
}
//#endregion 🔧️Behavior

//#region 🔧️Behavior
//#region 🔖️ProcessMachinesTopicPayload
/// 🗂️ `topic_contribution.payload` shape for the `"process.machines"` topic — the sole shape
/// `contributed_machine_catalogs` decodes. See `TopicContribution` in
/// `🧰️framework/🔨️modules/🛂️manifest/🦀️.rs`.
#[derive(semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct ProcessMachinesTopicPayload {
    pub app_id: String,
    pub module_id: String,
    pub label: CatalogText,
    pub icon_id: String,
    pub machines_json: String,
}
//#endregion 🔖️ProcessMachinesTopicPayload
//#endregion 🔧️Behavior

/// 🔎️ Finds a named installed capability parameter.
pub fn parameter_of<'a>(capability: &'a Capability, id: &str) -> Option<&'a CapabilityParameter> {
    capability.parameters.iter().find(|parameter| parameter.id == id)
}

/// 🔢️ Resolves a named installed capability parameter value.
pub fn parameter_value(capability: &Capability, id: &str) -> Option<f64> {
    parameter_of(capability, id).map(|parameter| parameter.value)
}

/// 🪚️ Builds a machine measure from its installed capability and authored position.
pub fn measure_for_capability(capability: &Capability, position: Option<[f64; 3]>) -> ProcessMeasure {
    let value = |id: &str| parameter_value(capability, id).unwrap_or(0.0);
    let mut measure = match &capability.recipe {
        MeasureRecipe::DiscCut { diameter, kerf, orientation } => {
            let pose = match orientation {
                DiscOrientation::Axial {} => Pose::default(),
                DiscOrientation::EdgeOn {} => Pose { axis: [0.0, 1.0, 0.0], angle: std::f64::consts::FRAC_PI_2, ..Pose::default() },
                DiscOrientation::Bevel { angle } => Pose { axis: [0.0, 1.0, 0.0], angle: std::f64::consts::FRAC_PI_2 + value(angle), ..Pose::default() },
                DiscOrientation::Miter { angle } => {
                    let angle = value(angle);
                    Pose { axis: [-angle.sin(), angle.cos(), 0.0], angle: std::f64::consts::FRAC_PI_2, ..Pose::default() }
                }
            };
            ProcessMeasure::Cut { tool: WorkingSolid::Cylinder { radius: value(diameter) / 2.0, height: value(kerf) }, pose }
        },
        MeasureRecipe::BladeCut { kerf, length, depth } => ProcessMeasure::Cut { tool: WorkingSolid::Box { width: value(kerf), depth: value(length), height: value(depth) }, pose: Pose::default() },
        MeasureRecipe::PocketCut { diameter, depth } => ProcessMeasure::Cut { tool: WorkingSolid::Cylinder { radius: value(diameter) / 2.0, height: value(depth) }, pose: Pose::default() },
        MeasureRecipe::RoutedPass { diameter, depth } => ProcessMeasure::RoutedPass { diameter: value(diameter), depth: value(depth), path: [[0.0, 0.0]; 2], pose: Pose::default() },
        MeasureRecipe::CountersinkCut { bore, depth, angle, .. } => {
            let bottom_radius = value(bore) / 2.0;
            let height = value(depth);
            let top_radius = bottom_radius + height * (value(angle) / 2.0).tan();
            ProcessMeasure::Countersink { bore_radius: bottom_radius, top_radius, depth: height, pose: Pose::default() }
        },
        MeasureRecipe::SlotCut { width, length, depth } => ProcessMeasure::Cut { tool: WorkingSolid::Box { width: value(width), depth: value(length), height: value(depth) }, pose: Pose::default() },
        MeasureRecipe::SphereCut { radius } => ProcessMeasure::Cut { tool: WorkingSolid::Sphere { radius: value(radius) }, pose: Pose::default() },
        MeasureRecipe::BoreDrill { radius, depth } => ProcessMeasure::Drill { radius: value(radius), depth: value(depth), pose: Pose::default() },
        MeasureRecipe::CylinderAttach { radius, length } => ProcessMeasure::Attach { component: WorkingSolid::Cylinder { radius: value(radius), height: value(length) }, pose: Pose::default() },
        MeasureRecipe::BoxAttach { width, depth, height } => ProcessMeasure::Attach { component: WorkingSolid::Box { width: value(width), depth: value(depth), height: value(height) }, pose: Pose::default() },
        MeasureRecipe::SphereAttach { radius } => ProcessMeasure::Attach { component: WorkingSolid::Sphere { radius: value(radius) }, pose: Pose::default() },
        MeasureRecipe::WetCure { duration, width, depth } => ProcessMeasure::WetCure { duration_seconds: value(duration), blanket_width: value(width), blanket_depth: value(depth), pose: Pose::default() },
        MeasureRecipe::ToolChange { tool_index, probe_radius, flange_offset, change_time, reach } => ProcessMeasure::ToolChange { tool_index: value(tool_index), probe_radius: value(probe_radius), flange_offset: value(flange_offset), change_seconds: value(change_time), reach: value(reach), pose: Pose::default() },
        MeasureRecipe::VibrateConcrete { needle_radius, needle_length, immersion_depth, action_radius, duration } => ProcessMeasure::VibrateConcrete { needle_radius: value(needle_radius), needle_length: value(needle_length), immersion_depth: value(immersion_depth), action_radius: value(action_radius), duration_seconds: value(duration), pose: Pose::default() },
        MeasureRecipe::ShearSheet { gap, length, max_thickness, rake } => ProcessMeasure::ShearSheet { gap: value(gap), length: value(length), max_thickness: value(max_thickness), rake: value(rake), pose: Pose::default() },
        MeasureRecipe::AirBend { die_opening, bend_length, max_stroke, bend_radius, bend_angle, max_thickness, table_length } => ProcessMeasure::AirBend { die_opening: value(die_opening), bend_length: value(bend_length), max_stroke: value(max_stroke), bend_radius: value(bend_radius), bend_angle: value(bend_angle), max_thickness: value(max_thickness), table_length: value(table_length), pose: Pose::default() },
        MeasureRecipe::SpotWeld { electrode_radius,nugget_radius,lower_penetration,upper_penetration,stroke,max_stack,throat_reach } => ProcessMeasure::SpotWeld { lower_input:String::new(),electrode_radius:value(electrode_radius),nugget_radius:value(nugget_radius),lower_penetration:value(lower_penetration),upper_penetration:value(upper_penetration),stroke:value(stroke),max_stack:value(max_stack),throat_reach:value(throat_reach),pose:Pose::default() },
        MeasureRecipe::BlindRivet { shank_radius,body_length,min_grip,max_grip,min_radial_clearance,max_radial_clearance,head_radius,head_height,upset_radius,upset_height,nose_radius,nose_length,mandrel_radius } => ProcessMeasure::BlindRivet { lower_input:String::new(),shank_radius:value(shank_radius),body_length:value(body_length),min_grip:value(min_grip),max_grip:value(max_grip),min_radial_clearance:value(min_radial_clearance),max_radial_clearance:value(max_radial_clearance),head_radius:value(head_radius),head_height:value(head_height),upset_radius:value(upset_radius),upset_height:value(upset_height),nose_radius:value(nose_radius),nose_length:value(nose_length),mandrel_radius:value(mandrel_radius),pose:Pose::default() },
        MeasureRecipe::TwistDrill { radius,point_angle,fluted_depth,stroke,bore_depth,remaining_web,clearance,through,required_material } => ProcessMeasure::TwistDrill { radius:value(radius),point_angle:value(point_angle),fluted_depth:value(fluted_depth),stroke:value(stroke),bore_depth:value(bore_depth),remaining_web:value(remaining_web),clearance:value(clearance),through:*through,required_material:*required_material,pose:Pose::default() },
        MeasureRecipe::DadoCut { radius,width,exposure,remaining_web,travel } => ProcessMeasure::DadoCut { radius:value(radius),width:value(width),exposure:value(exposure),remaining_web:value(remaining_web),travel:value(travel),feed:[0.0,0.0],fence:0.0 },
        MeasureRecipe::PlungeGroove { radius,kerf,depth,min_web,travel } => ProcessMeasure::PlungeGroove { radius:value(radius),kerf:value(kerf),depth:value(depth),min_web:value(min_web),travel:value(travel),start:[0.0;3],end:[0.0;3] },
        MeasureRecipe::ChainBarCrosscut { family,kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,lower_clearance,housing,handle } => ProcessMeasure::ChainBarCrosscut { family:*family,kerf:value(kerf),bar_length:value(bar_length),max_cut_depth:value(max_cut_depth),bar_width:value(bar_width),nose_radius:value(nose_radius),upper_clearance:value(upper_clearance),lower_clearance:value(lower_clearance),housing:housing.each_ref().map(|id|value(id)),handle:handle.each_ref().map(|id|value(id)),station:0.0,feed:[0.0;2] },
        MeasureRecipe::TableRip { radius,kerf,exposure,maximum_cut_height,fence_capacity,max_travel,minimum_strip,knife_thickness,knife_gap,knife_length,guard_clearance,guard_thickness,fence_thickness,slot_length,slot_width,slot_clearance,knife_height,table_length,table_width } => ProcessMeasure::TableRip { radius:value(radius),kerf:value(kerf),exposure:value(exposure),maximum_cut_height:value(maximum_cut_height),fence_capacity:value(fence_capacity),max_travel:value(max_travel),minimum_strip:value(minimum_strip),knife_thickness:value(knife_thickness),knife_gap:value(knife_gap),knife_length:value(knife_length),guard_clearance:value(guard_clearance),guard_thickness:value(guard_thickness),fence_thickness:value(fence_thickness),slot_length:value(slot_length),slot_width:value(slot_width),slot_clearance:value(slot_clearance),knife_height:value(knife_height),table_length:value(table_length),table_width:value(table_width),station:0.0,fence:0.0,feed:[0.0;2] },
        MeasureRecipe::ColdSawCrosscut { blade_radius,kerf,arm_length,spindle_radius,spindle_width,guard_width,guard_height,arm_width,max_width,max_height,min_clamp_length,min_offcut_length,vise_clearance,jaw_thickness,jaw_length,slot_width,slot_clearance,pivot_height,pivot_offset_x,start_angle,end_angle,pivot_size,slot_x } => ProcessMeasure::ColdSawCrosscut { blade_radius:value(blade_radius),kerf:value(kerf),arm_length:value(arm_length),spindle_radius:value(spindle_radius),spindle_width:value(spindle_width),guard_width:value(guard_width),guard_height:value(guard_height),arm_width:value(arm_width),max_width:value(max_width),max_height:value(max_height),min_clamp_length:value(min_clamp_length),min_offcut_length:value(min_offcut_length),vise_clearance:value(vise_clearance),jaw_thickness:value(jaw_thickness),jaw_length:value(jaw_length),slot_width:value(slot_width),slot_clearance:value(slot_clearance),pivot_height:value(pivot_height),pivot_offset_x:value(pivot_offset_x),start_angle:value(start_angle),end_angle:value(end_angle),pivot_size:pivot_size.each_ref().map(|id|value(id)),slot_x:slot_x.each_ref().map(|id|value(id)),station:0.0 },
        MeasureRecipe::CircularCrosscut { radius, kerf, exposure, tilt, travel, min_side, shoe_length, shoe_width, shoe_thickness, slot_length, slot_width, guard_thickness, guard_start_z, guard_half_width, min_shoe_bearing, motor_size, motor_offset } => ProcessMeasure::CircularCrosscut { radius: value(radius), kerf: value(kerf), exposure: value(exposure), tilt: value(tilt), travel: value(travel), min_side: value(min_side), shoe_length: value(shoe_length), shoe_width: value(shoe_width), shoe_thickness: value(shoe_thickness), slot_length: value(slot_length), slot_width: value(slot_width), guard_thickness: value(guard_thickness), guard_start_z: value(guard_start_z), guard_half_width: value(guard_half_width), min_shoe_bearing: value(min_shoe_bearing), motor_size: motor_size.each_ref().map(|id| value(id)), motor_offset: motor_offset.each_ref().map(|id| value(id)), station: 0.0, feed: [0.0; 2] },
        MeasureRecipe::PocketJigDrill { angle, pocket_radius, pilot_radius, shoulder_depth, stop_depth, web, guide_inside, guide_outside, guide_near, guide_length, collar_radius, collar_length, pad_spacing, pad_half_width, pad_half_length, pad_offset, pad_height, minimum_stock } => ProcessMeasure::PocketJigDrill { angle: value(angle), pocket_radius: value(pocket_radius), pilot_radius: value(pilot_radius), shoulder_depth: value(shoulder_depth), stop_depth: value(stop_depth), web: value(web), guide_inside: value(guide_inside), guide_outside: value(guide_outside), guide_near: value(guide_near), guide_length: value(guide_length), collar_radius: value(collar_radius), collar_length: value(collar_length), pad_spacing: value(pad_spacing), pad_half_width: value(pad_half_width), pad_half_length: value(pad_half_length), pad_offset: value(pad_offset), pad_height: value(pad_height), minimum_stock: value(minimum_stock), entry: [0.0; 3] },
        MeasureRecipe::PalletizeLayer { workcell_width,workcell_depth,workcell_height,minimum_lift,maximum_opening,jaw_thickness,jaw_length,jaw_elevation,jaw_height,release_gap,head_half_width,head_half_depth,head_height,head_clearance,maximum_mass,maximum_stack,clearance } => ProcessMeasure::PalletizeLayer { workcell_width:value(workcell_width),workcell_depth:value(workcell_depth),workcell_height:value(workcell_height),minimum_lift:value(minimum_lift),maximum_opening:value(maximum_opening),jaw_thickness:value(jaw_thickness),jaw_length:value(jaw_length),jaw_elevation:value(jaw_elevation),jaw_height:value(jaw_height),release_gap:value(release_gap),head_half_width:value(head_half_width),head_half_depth:value(head_half_depth),head_height:value(head_height),head_clearance:value(head_clearance),maximum_mass:value(maximum_mass),maximum_stack:value(maximum_stack),clearance:value(clearance),payload_mass:0.0,lift_z:0.0,station:[0.0;2],workcell_origin:[0.0;3],pickup_bed:String::new(),destination_pallet:String::new() },
        MeasureRecipe::OrbitalSand { pad_radius, orbit_radius, abrasion_depth, min_remaining, row_pitch, head_radius, head_height, grit, grain_angle, orbit_hz, feed_speed, .. } => ProcessMeasure::OrbitalSand { pad_radius: value(pad_radius), orbit_radius: value(orbit_radius), abrasion_depth: value(abrasion_depth), min_remaining: value(min_remaining), row_pitch: value(row_pitch), head_radius: value(head_radius), head_height: value(head_height), grit: value(grit), grain_angle: value(grain_angle), orbit_hz: value(orbit_hz), feed_speed: value(feed_speed), hold: Default::default(), coverage: [[0.0; 2]; 2] },
        MeasureRecipe::ThicknesserPass { radius, width, depth, travel, remaining_web, maximum_depth, bed_half_width, base_support, roller_offsets, roller_radius, roller_width, roller_travel, hood_clearance, hood_height, hood_width, hood_length } => ProcessMeasure::ThicknesserPass { radius: value(radius), width: value(width), depth: value(depth), travel: value(travel), remaining_web: value(remaining_web), maximum_depth: value(maximum_depth), axis_x: 0.0, bed_half_width: value(bed_half_width), base_support: value(base_support), roller_offsets: [-value(&roller_offsets[0]), value(&roller_offsets[1])], roller_radius: value(roller_radius), roller_width: value(roller_width), roller_travel: value(roller_travel), hood_clearance: value(hood_clearance), hood_height: value(hood_height), hood_width: value(hood_width), hood_length: value(hood_length), feed: [0.0; 2] },
        MeasureRecipe::JointerPass { radius, width, depth, travel, remaining_web, maximum_depth, bed_half_width, table_clearance, table_lengths, minimum_support, fence_thickness, fence_height, guard_overhang, guard_height, guard_length } => ProcessMeasure::JointerPass { radius: value(radius), width: value(width), depth: value(depth), travel: value(travel), remaining_web: value(remaining_web), maximum_depth: value(maximum_depth), axis_x: 0.0, bed_half_width: value(bed_half_width), table_clearance: value(table_clearance), table_lengths: table_lengths.each_ref().map(|id| value(id)), minimum_support: value(minimum_support), fence_x: 0.0, fence_thickness: value(fence_thickness), fence_height: value(fence_height), guard_overhang: value(guard_overhang), guard_height: value(guard_height), guard_length: value(guard_length), feed: [0.0; 2] },
        MeasureRecipe::DiamondPowerCrosscut { radius, kerf, exposure, max_depth, max_travel, min_side, guard_half_width, guard_thickness, guard_start_z, support_clearance, min_support, head_size, head_offset, handle_size, handle_offset } => ProcessMeasure::DiamondPowerCrosscut { radius: value(radius), kerf: value(kerf), exposure: value(exposure), max_depth: value(max_depth), max_travel: value(max_travel), min_side: value(min_side), guard_half_width: value(guard_half_width), guard_thickness: value(guard_thickness), guard_start_z: value(guard_start_z), support_clearance: value(support_clearance), min_support: value(min_support), head_size: head_size.each_ref().map(|id| value(id)), head_offset: head_offset.each_ref().map(|id| value(id)), handle_size: handle_size.each_ref().map(|id| value(id)), handle_offset: handle_offset.each_ref().map(|id| value(id)), station: 0.0, feed: [0.0; 2], supports: [[[0.0; 3]; 2]; 2] },
        MeasureRecipe::AngleGrinderParting { wheel_radius, kerf, max_cut_depth, exposure, max_travel, min_clamp, min_offcut, approach_clearance, guard_thickness, guard_half_width, spindle_radius, spindle_reach, body_size, body_offset, handle_size, handle_offset, clamp_length, clamp_height, clamp_overhang } => ProcessMeasure::AngleGrinderParting { wheel_radius: value(wheel_radius), kerf: value(kerf), max_cut_depth: value(max_cut_depth), exposure: value(exposure), max_travel: value(max_travel), min_clamp: value(min_clamp), min_offcut: value(min_offcut), approach_clearance: value(approach_clearance), guard_thickness: value(guard_thickness), guard_half_width: value(guard_half_width), spindle_radius: value(spindle_radius), spindle_reach: value(spindle_reach), body_size: std::array::from_fn(|i| value(&body_size[i])), body_offset: std::array::from_fn(|i| value(&body_offset[i])), handle_size: std::array::from_fn(|i| value(&handle_size[i])), handle_offset: std::array::from_fn(|i| value(&handle_offset[i])), clamp_length: value(clamp_length), clamp_height: value(clamp_height), clamp_overhang: value(clamp_overhang), station: 0.0, feed: [0.0; 2] },
        MeasureRecipe::ForstnerBore { radius, flat_depth, spur_radius, spur_depth, clearance, quill_travel, projection, chuck_radius, chuck_height, edge_web, bottom_web } => ProcessMeasure::ForstnerBore { radius: value(radius), flat_depth: value(flat_depth), spur_radius: value(spur_radius), spur_depth: value(spur_depth), clearance: value(clearance), quill_travel: value(quill_travel), projection: value(projection), chuck_radius: value(chuck_radius), chuck_height: value(chuck_height), edge_web: value(edge_web), bottom_web: value(bottom_web), entry: [0.0; 3] },
        MeasureRecipe::SlidingMiter { radius,kerf,max_cut_depth,max_cut_width,max_miter_angle,slide_travel,arm_length,pivot_height,lower_angle,raise_angle,min_clamp,min_offcut,blade_clearance,guard_thickness,guard_clearance,fence_thickness,fence_height,arm_width,bed_length,bed_width,slot_length,slot_width,slot_clearance,fence_opening,clamp_size } => ProcessMeasure::SlidingMiter { radius:value(radius),kerf:value(kerf),max_cut_depth:value(max_cut_depth),max_cut_width:value(max_cut_width),max_miter_angle:value(max_miter_angle),slide_travel:value(slide_travel),arm_length:value(arm_length),pivot_height:value(pivot_height),lower_angle:value(lower_angle),raise_angle:value(raise_angle),min_clamp:value(min_clamp),min_offcut:value(min_offcut),blade_clearance:value(blade_clearance),guard_thickness:value(guard_thickness),guard_clearance:value(guard_clearance),fence_thickness:value(fence_thickness),fence_height:value(fence_height),arm_width:value(arm_width),bed_length:value(bed_length),bed_width:value(bed_width),slot_length:value(slot_length),slot_width:value(slot_width),slot_clearance:value(slot_clearance),fence_opening:value(fence_opening),clamp_size:clamp_size.each_ref().map(|id|value(id)),station:0.0,fence:0.0,angle:0.0,feed:[0.0;2] },
        MeasureRecipe::RotaryHammerAnchorBore { radius,depth,tip_length,max_drill_depth,usable_bit_length,stop_depth,approach,minimum_web,minimum_edge,collar_radius,collar_height,guard_radius,guard_height,body_size,body_offset } => ProcessMeasure::RotaryHammerAnchorBore { radius:value(radius),depth:value(depth),tip_length:value(tip_length),max_drill_depth:value(max_drill_depth),usable_bit_length:value(usable_bit_length),stop_depth:value(stop_depth),approach:value(approach),minimum_web:value(minimum_web),minimum_edge:value(minimum_edge),collar_radius:value(collar_radius),collar_height:value(collar_height),guard_radius:value(guard_radius),guard_height:value(guard_height),body_size:body_size.each_ref().map(|id|value(id)),body_offset:body_offset.each_ref().map(|id|value(id)),datum:position.unwrap_or([0.0;3]),table_min:[0.0;3],table_max:[0.0;3],clamp_min:[0.0;3],clamp_max:[0.0;3],dust_extraction_confirmed:false },
        MeasureRecipe::NailGunContact { radius,length,tip_length,head_radius,head_height,nose_radius,nose_opening_radius,nose_height,contact_travel,approach,minimum_edge,minimum_bottom_web,body_size,body_offset,handle_size,handle_offset,magazine_size,magazine_offset } => ProcessMeasure::NailGunContact { radius:value(radius),length:value(length),tip_length:value(tip_length),head_radius:value(head_radius),head_height:value(head_height),nose_radius:value(nose_radius),nose_opening_radius:value(nose_opening_radius),nose_height:value(nose_height),contact_travel:value(contact_travel),approach:value(approach),minimum_edge:value(minimum_edge),minimum_bottom_web:value(minimum_bottom_web),body_size:body_size.each_ref().map(|id|value(id)),body_offset:body_offset.each_ref().map(|id|value(id)),handle_size:handle_size.each_ref().map(|id|value(id)),handle_offset:handle_offset.each_ref().map(|id|value(id)),magazine_size:magazine_size.each_ref().map(|id|value(id)),magazine_offset:magazine_offset.each_ref().map(|id|value(id)),backing_input:String::new(),datum:position.unwrap_or([0.0;3]),table_min:[0.0;3],table_max:[0.0;3],clamp_min:[0.0;3],clamp_max:[0.0;3],contact_depressed:false,trigger_intent:false },
        MeasureRecipe::CncRouterSlotRoute { width,length,depth,bed_width,bed_depth,flute_length,stroke,approach,feed_travel,minimum_web,minimum_edge,spindle_radius,spindle_height,spindle_bottom_offset,head_size,head_offset,cup_radius } => ProcessMeasure::CncRouterSlotRoute { width:value(width),length:value(length),depth:value(depth),bed_width:value(bed_width),bed_depth:value(bed_depth),flute_length:value(flute_length),stroke:value(stroke),approach:value(approach),feed_travel:value(feed_travel),minimum_web:value(minimum_web),minimum_edge:value(minimum_edge),spindle_radius:value(spindle_radius),spindle_height:value(spindle_height),spindle_bottom_offset:value(spindle_bottom_offset),head_size:head_size.each_ref().map(|id|value(id)),head_offset:head_offset.each_ref().map(|id|value(id)),cup_radius:value(cup_radius),datum:position.unwrap_or([0.0;3]),bed_min:[0.0;3],bed_max:[0.0;3],cup_one:[0.0;2],cup_two:[0.0;2],cup_three:[0.0;2],vacuum_confirmed:false },
        MeasureRecipe::FloorSawCrosscut { radius,kerf,max_depth,exposure,exit_clearance,feed_travel,minimum_side,guard_width,guard_height,axle_radius,axle_reach,wheel_radius,wheel_width,wheel_track,wheelbase,motor_size,motor_offset } => ProcessMeasure::FloorSawCrosscut { radius:value(radius),kerf:value(kerf),max_depth:value(max_depth),exposure:value(exposure),exit_clearance:value(exit_clearance),feed_travel:value(feed_travel),minimum_side:value(minimum_side),guard_width:value(guard_width),guard_height:value(guard_height),axle_radius:value(axle_radius),axle_reach:value(axle_reach),wheel_radius:value(wheel_radius),wheel_width:value(wheel_width),wheel_track:value(wheel_track),wheelbase:value(wheelbase),motor_size:motor_size.each_ref().map(|id|value(id)),motor_offset:motor_offset.each_ref().map(|id|value(id)),datum:position.unwrap_or([0.0;3]),support_left_min:[0.0;2],support_left_max:[0.0;2],support_right_min:[0.0;2],support_right_max:[0.0;2] },
        MeasureRecipe::HollowChiselMortise { width,length,depth,chisel_side,chisel_inner,chisel_length,auger_diameter,auger_length,pilot_inset,tip_height,stroke,approach,index_travel,min_web,min_edge,head_size,head_bottom_offset } => ProcessMeasure::HollowChiselMortise { width:value(width),length:value(length),depth:value(depth),chisel_side:value(chisel_side),chisel_inner:value(chisel_inner),chisel_length:value(chisel_length),auger_diameter:value(auger_diameter),auger_length:value(auger_length),pilot_inset:value(pilot_inset),tip_height:value(tip_height),stroke:value(stroke),approach:value(approach),index_travel:value(index_travel),min_web:value(min_web),min_edge:value(min_edge),head_size:head_size.each_ref().map(|id|value(id)),head_bottom_offset:value(head_bottom_offset),datum:position.unwrap_or([0.0;3]),table_min:[0.0;3],table_max:[0.0;3],fence_min:[0.0;3],fence_max:[0.0;3],clamp_min:[0.0;3],clamp_max:[0.0;3] },
        MeasureRecipe::CuringCompoundSpray { width, length, film, delay, standoff, fan, flow, speed, efficiency, nozzle_radius, chassis_size, traverse } => ProcessMeasure::CuringCompoundSpray { width: value(width), length: value(length), film: value(film), delay: value(delay), standoff: value(standoff), fan: value(fan), flow: value(flow), speed: value(speed), efficiency: value(efficiency), nozzle_radius: value(nozzle_radius), chassis_size: chassis_size.each_ref().map(|id| value(id)), traverse: value(traverse), datum: position.unwrap_or([0.0; 3]), surface_ready: false },
        MeasureRecipe::WallChaserTwinKerf { width,length,depth,radius,kerf,max_depth,feed_travel,edge_web,bottom_web,shoe_length,shoe_width,shoe_offset,guard_width,guard_height,motor_size,motor_offset,dust_size,dust_offset } => ProcessMeasure::WallChaserTwinKerf { width:value(width),length:value(length),depth:value(depth),radius:value(radius),kerf:value(kerf),max_depth:value(max_depth),feed_travel:value(feed_travel),edge_web:value(edge_web),bottom_web:value(bottom_web),shoe_length:value(shoe_length),shoe_width:value(shoe_width),shoe_offset:value(shoe_offset),guard_width:value(guard_width),guard_height:value(guard_height),motor_size:motor_size.each_ref().map(|id|value(id)),motor_offset:motor_offset.each_ref().map(|id|value(id)),dust_size:dust_size.each_ref().map(|id|value(id)),dust_offset:dust_offset.each_ref().map(|id|value(id)),datum:position.unwrap_or([0.0;3]) },
        MeasureRecipe::ScrewGunDrive { shaft_radius,length,tip_length,head_radius,head_depth,socket_radius,socket_depth,bit_radius,bit_engagement,bit_length,nose_radius,nose_length,approach,body_size,body_offset,handle_size,handle_offset,min_web,min_edge } => ProcessMeasure::ScrewGunDrive { shaft_radius:value(shaft_radius),length:value(length),tip_length:value(tip_length),head_radius:value(head_radius),head_depth:value(head_depth),socket_radius:value(socket_radius),socket_depth:value(socket_depth),bit_radius:value(bit_radius),bit_engagement:value(bit_engagement),bit_length:value(bit_length),nose_radius:value(nose_radius),nose_length:value(nose_length),approach:value(approach),body_size:body_size.each_ref().map(|id|value(id)),body_offset:body_offset.each_ref().map(|id|value(id)),handle_size:handle_size.each_ref().map(|id|value(id)),handle_offset:handle_offset.each_ref().map(|id|value(id)),min_web:value(min_web),min_edge:value(min_edge),datum:position.unwrap_or([0.0;3]),table_min:[0.0;3],table_max:[0.0;3],clamp_min:[0.0;3],clamp_max:[0.0;3] },
        MeasureRecipe::BiscuitJoinerSlot { radius,thickness,depth,travel,approach,edge_web,bottom_web,guard_width,guard_depth,guard_height,fence_width,fence_depth,fence_height } => ProcessMeasure::BiscuitJoinerSlot { radius:value(radius),thickness:value(thickness),depth:value(depth),travel:value(travel),approach:value(approach),edge_web:value(edge_web),bottom_web:value(bottom_web),guard_width:value(guard_width),guard_depth:value(guard_depth),guard_height:value(guard_height),fence_width:value(fence_width),fence_depth:value(fence_depth),fence_height:value(fence_height),datum:position.unwrap_or([0.0;3]) },
        MeasureRecipe::PillarCounterbore { diameter,depth,pilot_radius,pilot_length,usable_flute,stroke,approach,head_radius,head_height,head_bottom_offset,min_web,min_edge } => ProcessMeasure::PillarCounterbore { diameter:value(diameter),depth:value(depth),pilot_radius:value(pilot_radius),pilot_length:value(pilot_length),usable_flute:value(usable_flute),stroke:value(stroke),approach:value(approach),head_radius:value(head_radius),head_height:value(head_height),head_bottom_offset:value(head_bottom_offset),min_web:value(min_web),min_edge:value(min_edge),station:position.unwrap_or([0.0;3]),table_min:[0.0;3],table_max:[0.0;3],clamp_min:[0.0;3],clamp_max:[0.0;3] },
        MeasureRecipe::WallSawPanel { blade_radius,kerf,max_cut_depth,exposure,rail_length,rail_offset,rail_width,rail_stand_off,carriage_width,carriage_depth,carriage_height,guard_width,guard_clearance,guard_thickness,spindle_radius,minimum_side,bracket_offset,bracket_width,bracket_height,minimum_support_width,minimum_support_height } => ProcessMeasure::WallSawPanel { blade_radius:value(blade_radius),kerf:value(kerf),max_cut_depth:value(max_cut_depth),exposure:value(exposure),rail_length:value(rail_length),rail_offset:value(rail_offset),rail_width:value(rail_width),rail_stand_off:value(rail_stand_off),carriage_width:value(carriage_width),carriage_depth:value(carriage_depth),carriage_height:value(carriage_height),guard_width:value(guard_width),guard_clearance:value(guard_clearance),guard_thickness:value(guard_thickness),spindle_radius:value(spindle_radius),minimum_side:value(minimum_side),bracket_offset:value(bracket_offset),bracket_width:value(bracket_width),bracket_height:value(bracket_height),minimum_support_width:value(minimum_support_width),minimum_support_height:value(minimum_support_height),front:0.0,station:0.0,feed:[0.0;2],rail:[0.0;2],anchors:[0.0;2],left_support_min:[0.0;3],left_support_max:[0.0;3],right_support_min:[0.0;3],right_support_max:[0.0;3] },
        MeasureRecipe::DiamondWireCrosscut { wire_diameter, wire_span, max_section, guide_offset, return_offset, approach_clearance, exit_clearance, guide_pitch_radius, drive_pitch_radius, guide_width, drive_width, side_clearance, rail_half_width, drive_housing } => ProcessMeasure::DiamondWireCrosscut { wire_diameter: value(wire_diameter), wire_span: value(wire_span), max_section: value(max_section), guide_offset: value(guide_offset), return_offset: value(return_offset), approach_clearance: value(approach_clearance), exit_clearance: value(exit_clearance), guide_pitch_radius: value(guide_pitch_radius), drive_pitch_radius: value(drive_pitch_radius), guide_width: value(guide_width), drive_width: value(drive_width), side_clearance: value(side_clearance), rail_half_width: value(rail_half_width), drive_housing: drive_housing.each_ref().map(|id| value(id)), station: 0.0 },
        MeasureRecipe::HorizontalBandCrosscut { kerf,blade_width,throat_depth,max_cut_height,minimum_clamp_length,minimum_offcut_length,approach_clearance } => ProcessMeasure::HorizontalBandCrosscut { kerf:value(kerf),blade_width:value(blade_width),throat_depth:value(throat_depth),max_cut_height:value(max_cut_height),minimum_clamp_length:value(minimum_clamp_length),minimum_offcut_length:value(minimum_offcut_length),approach_clearance:value(approach_clearance),station:0.0 },
        MeasureRecipe::ThroughProfile { process, edge_start, kerf, nozzle_diameter, standoff, max_standoff, max_thickness, max_length } => ProcessMeasure::ThroughProfile { process: *process, edge_start: *edge_start, kerf: value(kerf), nozzle_diameter: value(nozzle_diameter), standoff: value(standoff), max_standoff: value(max_standoff), max_thickness: value(max_thickness), max_length: value(max_length), path: [[0.0; 2]; 2], pose: Pose::default() },
        MeasureRecipe::AnnularDrill { diameter, wall_thickness, stroke_depth, required_material } => ProcessMeasure::AnnularDrill { outer_radius: value(diameter) / 2.0, wall_thickness: value(wall_thickness), stroke_depth: value(stroke_depth), required_material: *required_material, pose: Pose::default() },
        MeasureRecipe::BandSawCurve { kerf, blade_width, minimum_radius, throat_depth, max_cut_height } => ProcessMeasure::BandSawCurve { kerf: value(kerf), blade_width: value(blade_width), minimum_radius: value(minimum_radius), throat_depth: value(throat_depth), max_cut_height: value(max_cut_height), path: [[0.0; 2]; 3], pose: Pose::default() },
    };
    if let Some(position) = position {
        let pose = match &mut measure {
            ProcessMeasure::RoutedPass { pose, .. } | ProcessMeasure::Cut { pose, .. } | ProcessMeasure::Drill { pose, .. } | ProcessMeasure::Attach { pose, .. } | ProcessMeasure::WetCure { pose, .. } | ProcessMeasure::ToolChange { pose, .. } | ProcessMeasure::Countersink { pose, .. } | ProcessMeasure::VibrateConcrete { pose, .. } | ProcessMeasure::ShearSheet { pose, .. } | ProcessMeasure::AirBend { pose, .. } | ProcessMeasure::BandSawCurve { pose, .. } | ProcessMeasure::AnnularDrill { pose, .. } | ProcessMeasure::ThroughProfile { pose, .. } | ProcessMeasure::PlaceMember { pose, .. } | ProcessMeasure::SpotWeld { pose, .. } | ProcessMeasure::BlindRivet { pose, .. } | ProcessMeasure::TwistDrill { pose, .. } => Some(pose),
            ProcessMeasure::MoveMember { .. } | ProcessMeasure::DadoCut { .. } | ProcessMeasure::PlungeGroove { .. } | ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::TableRip { .. } | ProcessMeasure::DiamondWireCrosscut { .. } | ProcessMeasure::ColdSawCrosscut { .. } | ProcessMeasure::CircularCrosscut { .. } | ProcessMeasure::PocketJigDrill { .. } | ProcessMeasure::PalletizeLayer { .. } | ProcessMeasure::OrbitalSand { .. } | ProcessMeasure::ThicknesserPass { .. } | ProcessMeasure::JointerPass { .. } | ProcessMeasure::DiamondPowerCrosscut { .. } | ProcessMeasure::AngleGrinderParting { .. } | ProcessMeasure::ForstnerBore { .. } | ProcessMeasure::SlidingMiter { .. } | ProcessMeasure::WallChaserTwinKerf { .. } | ProcessMeasure::ScrewGunDrive { .. } | ProcessMeasure::BiscuitJoinerSlot { .. } | ProcessMeasure::PillarCounterbore { .. } | ProcessMeasure::WallSawPanel { .. } | ProcessMeasure::HorizontalBandCrosscut { .. } | ProcessMeasure::HollowChiselMortise { .. } | ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::RotaryHammerAnchorBore { .. } | ProcessMeasure::NailGunContact { .. } | ProcessMeasure::CncRouterSlotRoute { .. } | ProcessMeasure::FloorSawCrosscut { .. } => None,
        };
        if let Some(pose)=pose {pose.position = position;}
    }
    measure
}
