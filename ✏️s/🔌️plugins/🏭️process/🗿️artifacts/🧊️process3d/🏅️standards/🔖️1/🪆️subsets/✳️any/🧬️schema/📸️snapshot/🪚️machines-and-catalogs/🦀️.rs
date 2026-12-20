//! 🪚️ Machines and catalogs of the process3d snapshot: the localized catalog text, the stock quantity, parameter unit, rule operands, comparison and severity, the measure kind and recipe, the capability rules, parameters and duration, the workshop machine with its patch, the workshop, the machine catalog trait with its closed dispatch enum (closed in the module of the trait because of macro textual scoping), the contributed catalog and the machines topic payload. See [`super`].

use super::document_records::{ChainBarFamily, ProfileProcess, StockMaterial, Pose, ProcessMeasure, WorkingSolid};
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

/// 🪚️ Which kernel geometry effect a capability produces — `ProcessMeasure`'s three shapes are the
/// fixed, small vocabulary every machine capability ultimately maps onto via its `MeasureRecipe`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MeasureKind {
    Cut,
    Drill,
    Attach,
    WetCure,
    ToolChange,
    VibrateConcrete,
    ShearSheet,
    AirBend,
    AnnularDrill,
    ThroughProfile,
    SpotWeld,
    BlindRivet,
    TwistDrill,
    DadoCut,
    PlungeGroove,
    ChainBarCrosscut,
    TableRip,
    ColdSawCrosscut,
    CircularCrosscut,
    PocketJigDrill,
    PalletizeLayer,
    OrbitalSand,
    ThicknesserPass,
    JointerPass,
    DiamondPowerCrosscut,
    AngleGrinderParting,
    ForstnerBore,
    SlidingMiter,
    HollowChiselMortise,
    WallChaserTwinKerf,
    ScrewGunDrive,
    BiscuitJoinerSlot,
    CuringCompoundSpray,
    PillarCounterbore,
    WallSawPanel,
    DiamondWireCrosscut,
    HorizontalBandCrosscut,
    BandSawCurve,
    FloorSawCrosscut,
    CncRouterSlotRoute,
    NailGunContact,
    RotaryHammerAnchorBore,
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

/// 📐️ The physical kind of a capability parameter value, which decides its display unit: length in meters, angle in radians, count, plain ratio, duration in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum ParameterUnit {
    #[default]
    Length,
    Angle,
    Count,
    Ratio,
    Duration,
    Speed,
    Frequency,
    Pressure,
    Force,
    Mass,
    VolumeFlow,
}

/// 🌉️ Hand-written bare-string wire form, like [`StockQuantity`].
impl semio_framework_value::ToValue for ParameterUnit {
    fn to_value(&self) -> semio_framework_value::DslValue {
        let name = match self {
            ParameterUnit::Length => "length",
            ParameterUnit::Angle => "angle",
            ParameterUnit::Count => "count",
            ParameterUnit::Ratio => "ratio",
            ParameterUnit::Duration => "duration",
            ParameterUnit::Speed => "speed",
            ParameterUnit::Frequency => "frequency",
            ParameterUnit::Pressure => "pressure",
            ParameterUnit::Force => "force",
            ParameterUnit::Mass => "mass",
            ParameterUnit::VolumeFlow => "volumeFlow",
        };
        semio_framework_value::DslValue::String(name.to_string())
    }
}

impl semio_framework_value::FromValue for ParameterUnit {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        match value {
            semio_framework_value::DslValue::String(s) => match s.as_str() {
                "length" => Ok(ParameterUnit::Length),
                "angle" => Ok(ParameterUnit::Angle),
                "count" => Ok(ParameterUnit::Count),
                "ratio" => Ok(ParameterUnit::Ratio),
                "duration" => Ok(ParameterUnit::Duration),
                "speed" => Ok(ParameterUnit::Speed),
                "frequency" => Ok(ParameterUnit::Frequency),
                "pressure" => Ok(ParameterUnit::Pressure),
                "force" => Ok(ParameterUnit::Force),
                "mass" => Ok(ParameterUnit::Mass),
                "volumeFlow" => Ok(ParameterUnit::VolumeFlow),
                other => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("unknown ParameterUnit variant `{other}`"))),
            },
            other => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("expected a string, found {other:?}"))),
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

/// 🧭 Orientation of a disc and its optional named angular parameter in radians.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum DiscOrientation {
    Axial {},
    EdgeOn {},
    Bevel { angle: String },
    Miter { angle: String },
}

impl Default for DiscOrientation {
    fn default() -> Self { Self::EdgeOn {} }
}

/// 🪚️ How a capability's parameters build a kernel `ProcessMeasure` — every field names a
/// `Capability::parameters` entry by id, resolved at measure-build time; `measure_kind()` derives the
/// fixed Cut/Drill/Attach effect so it never needs to be stored redundantly alongside the recipe.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "recipe", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum MeasureRecipe {
    /// ✂️ A disc-shaped cut tool sized from a blade `diameter` and `kerf` (tool thickness).
    DiscCut { diameter: String, kerf: String, orientation: DiscOrientation },
    /// ✂️ A blade-shaped cut tool sized from `kerf` (width), cut `length` (depth), and cut `depth` (height).
    BladeCut { kerf: String, length: String, depth: String },
    /// 🛠️ A circular plunge envelope sized by cutter `diameter` and axial `depth`.
    PocketCut { diameter: String, depth: String },
    /// 🔻 A countersink with named bore diameter, cutter diameter, axial depth and included angle.
    CountersinkCut { bore: String, cutter: String, depth: String, angle: String },
    /// ✂️ A rectangular slot cut tool sized from `width`, `length` and `depth` (height).
    SlotCut { width: String, length: String, depth: String },
    /// ✂️ A spherical cut tool sized from `radius`.
    SphereCut { radius: String },
    /// 🕳️ A cylindrical bore sized from `radius` and `depth`.
    BoreDrill { radius: String, depth: String },
    /// 🔩️ A cylindrical additive component sized from `radius` and `length` (height).
    CylinderAttach { radius: String, length: String },
    /// 🔩️ A box-shaped additive component sized from `width`, `depth`, and `height`.
    BoxAttach { width: String, depth: String, height: String },
    /// 🔩️ A spherical additive component sized from `radius`.
    SphereAttach { radius: String },
    /// 💧️ Wet-curing duration and blanket footprint parameter ids.
    WetCure { duration: String, width: String, depth: String },
    /// 🔧️ Rack selection and probe measurement parameter ids.
    ToolChange { tool_index: String, probe_radius: String, flange_offset: String, change_time: String, reach: String },
    /// 📳️ Needle dimensions, influence radius and duration parameter ids.
    VibrateConcrete { needle_radius: String, needle_length: String, immersion_depth: String, action_radius: String, duration: String },
    /// ✂️ Blade clearance, length, rating and rake parameter ids.
    ShearSheet { gap: String, length: String, max_thickness: String, rake: String },
    /// 📐️ Press tooling, capacity and measured finished bend parameter ids.
    AirBend { die_opening: String, bend_length: String, max_stroke: String, bend_radius: String, bend_angle: String, max_thickness: String, table_length: String },
    /// ⚡️ Electrodes, weld penetration and installed press-capacity parameter ids.
    SpotWeld { electrode_radius:String, nugget_radius:String, lower_penetration:String, upper_penetration:String, stroke:String, max_stack:String, throat_reach:String },
    /// 🔩️ Installed blind rivet and nose dimensions.
    BlindRivet { shank_radius:String, body_length:String, min_grip:String, max_grip:String, min_radial_clearance:String, max_radial_clearance:String, head_radius:String, head_height:String, upset_radius:String, upset_height:String, nose_radius:String, nose_length:String, mandrel_radius:String },
    /// 🌀️ Installed twist drill dimensions, stop settings and declared material.
    TwistDrill { radius:String, point_angle:String, fluted_depth:String, stroke:String, bore_depth:String, remaining_web:String, clearance:String, through:bool, required_material:StockMaterial },
    /// 🪚️ Stacked cutter and straight feed-capacity settings.
    DadoCut { radius:String, width:String, exposure:String, remaining_web:String, travel:String },
    /// 🪚️ Circular cutter and stopped-feed capacity settings.
    PlungeGroove { radius:String, kerf:String, depth:String, min_web:String, travel:String },
    /// ⛓️ Chain and occupied body dimension parameter bindings.
    ChainBarCrosscut { family:ChainBarFamily, kerf:String, bar_length:String, max_cut_depth:String, bar_width:String, nose_radius:String, upper_clearance:String, lower_clearance:String, housing:[String;3], handle:[String;3] },
    /// 🪚️ Installed upright blade, fence and guarding parameter bindings.
    TableRip { radius:String, kerf:String, exposure:String, maximum_cut_height:String, fence_capacity:String, max_travel:String, minimum_strip:String, knife_thickness:String, knife_gap:String, knife_length:String, guard_clearance:String, guard_thickness:String, fence_thickness:String, slot_length:String, slot_width:String, slot_clearance:String, knife_height:String, table_length:String, table_width:String },
    /// 💠️ Installed wire, pitch circles, guides, drive, and support bindings.
    DiamondWireCrosscut { wire_diameter: String, wire_span: String, max_section: String, guide_offset: String, return_offset: String, approach_clearance: String, exit_clearance: String, guide_pitch_radius: String, drive_pitch_radius: String, guide_width: String, drive_width: String, side_clearance: String, rail_half_width: String, drive_housing: [String; 3] },
    /// 🪚️ Installed pivoting saw, clamp and table-slot parameter bindings.
    ColdSawCrosscut { blade_radius:String, kerf:String, arm_length:String, spindle_radius:String, spindle_width:String, guard_width:String, guard_height:String, arm_width:String, max_width:String, max_height:String, min_clamp_length:String, min_offcut_length:String, vise_clearance:String, jaw_thickness:String, jaw_length:String, slot_width:String, slot_clearance:String, pivot_height:String, pivot_offset_x:String, start_angle:String, end_angle:String, pivot_size:[String;3], slot_x:[String;2] },
    /// ⚙️ Installed bevel, circular wheel, shoe, upper guard, and motor dimensions.
    CircularCrosscut { radius: String, kerf: String, exposure: String, tilt: String, travel: String, min_side: String, shoe_length: String, shoe_width: String, shoe_thickness: String, slot_length: String, slot_width: String, guard_thickness: String, guard_start_z: String, guard_half_width: String, min_shoe_bearing: String, motor_size: [String; 3], motor_offset: [String; 3] },
    /// 🪛 Identifies the installed drill guide, cutter and support settings.
    PocketJigDrill { angle: String, pocket_radius: String, pilot_radius: String, shoulder_depth: String, stop_depth: String, web: String, guide_inside: String, guide_outside: String, guide_near: String, guide_length: String, collar_radius: String, collar_length: String, pad_spacing: String, pad_half_width: String, pad_half_length: String, pad_offset: String, pad_height: String, minimum_stock: String },
    /// 🏗️ Installed overhead cell and gripper ratings.
    PalletizeLayer { workcell_width:String,workcell_depth:String,workcell_height:String,minimum_lift:String,maximum_opening:String,jaw_thickness:String,jaw_length:String,jaw_elevation:String,jaw_height:String,release_gap:String,head_half_width:String,head_half_depth:String,head_height:String,head_clearance:String,maximum_mass:String,maximum_stack:String,clearance:String },
    /// 🪵️ Installed orbital pad and feed settings.
    OrbitalSand { pad_radius: String, orbit_radius: String, abrasion_depth: String, min_remaining: String, row_pitch: String, head_radius: String, head_height: String, grit: String, grain_angle: String, orbit_hz: String, feed_speed: String, required_material: StockMaterial },
    /// 🛠️ Identifies the installed cutter block and ThicknesserPass supports.
    ThicknesserPass { radius: String, width: String, depth: String, travel: String, remaining_web: String, maximum_depth: String, bed_half_width: String, base_support: String, roller_offsets: [String; 2], roller_radius: String, roller_width: String, roller_travel: String, hood_clearance: String, hood_height: String, hood_width: String, hood_length: String },
    /// 🛠️ Identifies the installed cutter block and JointerPass supports.
    JointerPass { radius: String, width: String, depth: String, travel: String, remaining_web: String, maximum_depth: String, bed_half_width: String, table_clearance: String, table_lengths: [String; 2], minimum_support: String, fence_thickness: String, fence_height: String, guard_overhang: String, guard_height: String, guard_length: String },
    /// ⚙️ Installed diamond wheel and handheld cutter envelope.
    DiamondPowerCrosscut { radius: String, kerf: String, exposure: String, max_depth: String, max_travel: String, min_side: String, guard_half_width: String, guard_thickness: String, guard_start_z: String, support_clearance: String, min_support: String, head_size: [String; 3], head_offset: [String; 3], handle_size: [String; 3], handle_offset: [String; 3] },
    /// ⚙️ Installed abrasive wheel, handheld rig and virtual clamp.
    AngleGrinderParting { wheel_radius: String, kerf: String, max_cut_depth: String, exposure: String, max_travel: String, min_clamp: String, min_offcut: String, approach_clearance: String, guard_thickness: String, guard_half_width: String, spindle_radius: String, spindle_reach: String, body_size: [String; 3], body_offset: [String; 3], handle_size: [String; 3], handle_offset: [String; 3], clamp_length: String, clamp_height: String, clamp_overhang: String },
    /// 🪚️ Installed fixed-spindle Forstner tool and limits.
    ForstnerBore { radius: String, flat_depth: String, spur_radius: String, spur_depth: String, clearance: String, quill_travel: String, projection: String, chuck_radius: String, chuck_height: String, edge_web: String, bottom_web: String },
    /// ⚙️ Installed slide, pivot, fence, guard, clamp and bed bindings.
    SlidingMiter { radius:String,kerf:String,max_cut_depth:String,max_cut_width:String,max_miter_angle:String,slide_travel:String,arm_length:String,pivot_height:String,lower_angle:String,raise_angle:String,min_clamp:String,min_offcut:String,blade_clearance:String,guard_thickness:String,guard_clearance:String,fence_thickness:String,fence_height:String,arm_width:String,bed_length:String,bed_width:String,slot_length:String,slot_width:String,slot_clearance:String,fence_opening:String,clamp_size:[String;3] },
    /// ⚙️ Installed chisel, auger and plunge mechanism bindings.
    HollowChiselMortise { width:String,length:String,depth:String,chisel_side:String,chisel_inner:String,chisel_length:String,auger_diameter:String,auger_length:String,pilot_inset:String,tip_height:String,stroke:String,approach:String,index_travel:String,min_web:String,min_edge:String,head_size:[String;3],head_bottom_offset:String },
    /// ⚙️ Installed dual discs, shoes, guard and housing bindings.
    WallChaserTwinKerf { width:String,length:String,depth:String,radius:String,kerf:String,max_depth:String,feed_travel:String,edge_web:String,bottom_web:String,shoe_length:String,shoe_width:String,shoe_offset:String,guard_width:String,guard_height:String,motor_size:[String;3],motor_offset:[String;3],dust_size:[String;3],dust_offset:[String;3] },
    /// 🛠️ Installed screw and driver geometry bindings.
    ScrewGunDrive { shaft_radius:String,length:String,tip_length:String,head_radius:String,head_depth:String,socket_radius:String,socket_depth:String,bit_radius:String,bit_engagement:String,bit_length:String,nose_radius:String,nose_length:String,approach:String,body_size:[String;3],body_offset:[String;3],handle_size:[String;3],handle_offset:[String;3],min_web:String,min_edge:String },
    /// ⚙️ Installed blade, guard and fence bindings.
    BiscuitJoinerSlot { radius:String,thickness:String,depth:String,travel:String,approach:String,edge_web:String,bottom_web:String,guard_width:String,guard_depth:String,guard_height:String,fence_width:String,fence_depth:String,fence_height:String },
    /// 🧴️ Metered sprayer and membrane settings for one known fan pass.
    CuringCompoundSpray { width: String, length: String, film: String, delay: String, standoff: String, fan: String, flow: String, speed: String, efficiency: String, nozzle_radius: String, chassis_size: [String; 3], traverse: String },
    /// ⚙️ Installed piloted cutter and spindle bindings.
    PillarCounterbore { diameter:String,depth:String,pilot_radius:String,pilot_length:String,usable_flute:String,stroke:String,approach:String,head_radius:String,head_height:String,head_bottom_offset:String,min_web:String,min_edge:String },
    /// ⚙️ Installed blade, rail, carriage, guard and support bindings.
    WallSawPanel { blade_radius:String,kerf:String,max_cut_depth:String,exposure:String,rail_length:String,rail_offset:String,rail_width:String,rail_stand_off:String,carriage_width:String,carriage_depth:String,carriage_height:String,guard_width:String,guard_clearance:String,guard_thickness:String,spindle_radius:String,minimum_side:String,bracket_offset:String,bracket_width:String,bracket_height:String,minimum_support_width:String,minimum_support_height:String },
    /// 🪚️ Horizontal band, vise, and travel capability bindings.
    HorizontalBandCrosscut { kerf:String, blade_width:String, throat_depth:String, max_cut_height:String, minimum_clamp_length:String, minimum_offcut_length:String, approach_clearance:String },
    /// 🔥 Process, ignition mode, nozzle and pass-capacity parameter ids.
    ThroughProfile { process: ProfileProcess, edge_start: bool, kerf: String, nozzle_diameter: String, standoff: String, max_standoff: String, max_thickness: String, max_length: String },
    /// 🕳️ Cutter diameter, wall and stroke parameters for an exact declared material.
    AnnularDrill { diameter: String, wall_thickness: String, stroke_depth: String, required_material: StockMaterial },
    /// 🪚️ Blade and saw capacity parameter ids for a three-point contour.
    BandSawCurve { kerf: String, blade_width: String, minimum_radius: String, throat_depth: String, max_cut_height: String },
    /// 🛤️ A vertical end mill following an explicitly authored planar route.
    RoutedPass { diameter: String, depth: String },
    /// ⚙️ Installed wheel, axle, guard and chassis bindings.
    FloorSawCrosscut { radius:String,kerf:String,max_depth:String,exposure:String,exit_clearance:String,feed_travel:String,minimum_side:String,guard_width:String,guard_height:String,axle_radius:String,axle_reach:String,wheel_radius:String,wheel_width:String,wheel_track:String,wheelbase:String,motor_size:[String;3],motor_offset:[String;3] },
    /// ⚙️ Installed slot, flute, spindle, dust head and vacuum bed bindings.
    CncRouterSlotRoute { width:String,length:String,depth:String,bed_width:String,bed_depth:String,flute_length:String,stroke:String,approach:String,feed_travel:String,minimum_web:String,minimum_edge:String,spindle_radius:String,spindle_height:String,spindle_bottom_offset:String,head_size:[String;3],head_offset:[String;3],cup_radius:String },
    /// ⚙️ Installed nail, contact safety, housing, handle and magazine bindings.
    NailGunContact { radius:String,length:String,tip_length:String,head_radius:String,head_height:String,nose_radius:String,nose_opening_radius:String,nose_height:String,contact_travel:String,approach:String,minimum_edge:String,minimum_bottom_web:String,body_size:[String;3],body_offset:[String;3],handle_size:[String;3],handle_offset:[String;3],magazine_size:[String;3],magazine_offset:[String;3] },
    /// ⚙️ Installed percussion bit, collar, guard and depth-stop bindings.
    RotaryHammerAnchorBore { radius:String,depth:String,tip_length:String,max_drill_depth:String,usable_bit_length:String,stop_depth:String,approach:String,minimum_web:String,minimum_edge:String,collar_radius:String,collar_height:String,guard_radius:String,guard_height:String,body_size:[String;3],body_offset:[String;3] },
}

impl MeasureRecipe {
    pub fn parameter_requirements(&self) -> Vec<(&str, ParameterUnit)> {
        use ParameterUnit::{Angle, Count, Duration, Frequency, Length, Speed};
        match self {
            Self::DiscCut { diameter, kerf, orientation } => {
                let mut values = vec![(diameter.as_str(), Length), (kerf.as_str(), Length)];
                if let DiscOrientation::Bevel { angle } | DiscOrientation::Miter { angle } = orientation { values.push((angle.as_str(), Angle)); }
                values
            }
            Self::BladeCut { kerf, length, depth } => vec![(kerf, Length), (length, Length), (depth, Length)],
            Self::PocketCut { diameter, depth } | Self::RoutedPass { diameter, depth } => vec![(diameter, Length), (depth, Length)],
            Self::CountersinkCut { bore, cutter, depth, angle } => vec![(bore, Length), (cutter, Length), (depth, Length), (angle, Angle)],
            Self::SlotCut { width, length, depth } => vec![(width, Length), (length, Length), (depth, Length)],
            Self::SphereCut { radius } | Self::SphereAttach { radius } => vec![(radius, Length)],
            Self::BoreDrill { radius, depth } => vec![(radius, Length), (depth, Length)],
            Self::CylinderAttach { radius, length } => vec![(radius, Length), (length, Length)],
            Self::BoxAttach { width, depth, height } => vec![(width, Length), (depth, Length), (height, Length)],
            Self::WetCure { duration, width, depth } => vec![(duration, Duration), (width, Length), (depth, Length)],
            Self::ToolChange { tool_index, probe_radius, flange_offset, change_time, reach } => vec![(tool_index, ParameterUnit::Count), (probe_radius, Length), (flange_offset, Length), (change_time, Duration), (reach, Length)],
            Self::VibrateConcrete { needle_radius, needle_length, immersion_depth, action_radius, duration } => vec![(needle_radius, Length), (needle_length, Length), (immersion_depth, Length), (action_radius, Length), (duration, Duration)],
            Self::ShearSheet { gap, length, max_thickness, rake } => vec![(gap, Length), (length, Length), (max_thickness, Length), (rake, Angle)],
            Self::AirBend { die_opening, bend_length, max_stroke, bend_radius, bend_angle, max_thickness, table_length } => vec![(die_opening, Length), (bend_length, Length), (max_stroke, Length), (bend_radius, Length), (bend_angle, Angle), (max_thickness, Length), (table_length, Length)],
            Self::SpotWeld { electrode_radius,nugget_radius,lower_penetration,upper_penetration,stroke,max_stack,throat_reach } => vec![(electrode_radius,Length),(nugget_radius,Length),(lower_penetration,Length),(upper_penetration,Length),(stroke,Length),(max_stack,Length),(throat_reach,Length)],
            Self::BlindRivet { shank_radius,body_length,min_grip,max_grip,min_radial_clearance,max_radial_clearance,head_radius,head_height,upset_radius,upset_height,nose_radius,nose_length,mandrel_radius } => vec![(shank_radius,Length),(body_length,Length),(min_grip,Length),(max_grip,Length),(min_radial_clearance,Length),(max_radial_clearance,Length),(head_radius,Length),(head_height,Length),(upset_radius,Length),(upset_height,Length),(nose_radius,Length),(nose_length,Length),(mandrel_radius,Length)],
            Self::TwistDrill { radius,point_angle,fluted_depth,stroke,bore_depth,remaining_web,clearance, .. } => vec![(radius,Length),(point_angle,Angle),(fluted_depth,Length),(stroke,Length),(bore_depth,Length),(remaining_web,Length),(clearance,Length)],
            Self::DadoCut { radius,width,exposure,remaining_web,travel } => vec![(radius,Length),(width,Length),(exposure,Length),(remaining_web,Length),(travel,Length)],
            Self::PlungeGroove { radius,kerf,depth,min_web,travel } => vec![(radius,Length),(kerf,Length),(depth,Length),(min_web,Length),(travel,Length)],
            Self::ChainBarCrosscut { kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,lower_clearance,housing,handle,.. } => vec![(kerf,Length),(bar_length,Length),(max_cut_depth,Length),(bar_width,Length),(nose_radius,Length),(upper_clearance,Length),(lower_clearance,Length),(&housing[0],Length),(&housing[1],Length),(&housing[2],Length),(&handle[0],Length),(&handle[1],Length),(&handle[2],Length)],
            Self::TableRip { radius,kerf,exposure,maximum_cut_height,fence_capacity,max_travel,minimum_strip,knife_thickness,knife_gap,knife_length,guard_clearance,guard_thickness,fence_thickness,slot_length,slot_width,slot_clearance,knife_height,table_length,table_width } => vec![(radius,Length),(kerf,Length),(exposure,Length),(maximum_cut_height,Length),(fence_capacity,Length),(max_travel,Length),(minimum_strip,Length),(knife_thickness,Length),(knife_gap,Length),(knife_length,Length),(guard_clearance,Length),(guard_thickness,Length),(fence_thickness,Length),(slot_length,Length),(slot_width,Length),(slot_clearance,Length),(knife_height,Length),(table_length,Length),(table_width,Length)],
            Self::ColdSawCrosscut { blade_radius,kerf,arm_length,spindle_radius,spindle_width,guard_width,guard_height,arm_width,max_width,max_height,min_clamp_length,min_offcut_length,vise_clearance,jaw_thickness,jaw_length,slot_width,slot_clearance,pivot_height,pivot_offset_x,start_angle,end_angle,pivot_size,slot_x } => vec![(blade_radius,Length),(kerf,Length),(arm_length,Length),(spindle_radius,Length),(spindle_width,Length),(guard_width,Length),(guard_height,Length),(arm_width,Length),(max_width,Length),(max_height,Length),(min_clamp_length,Length),(min_offcut_length,Length),(vise_clearance,Length),(jaw_thickness,Length),(jaw_length,Length),(slot_width,Length),(slot_clearance,Length),(pivot_height,Length),(pivot_offset_x,Length),(start_angle,Angle),(end_angle,Angle),(&pivot_size[0],Length),(&pivot_size[1],Length),(&pivot_size[2],Length),(&slot_x[0],Length),(&slot_x[1],Length)],
            Self::CircularCrosscut { radius, kerf, exposure, tilt, travel, min_side, shoe_length, shoe_width, shoe_thickness, slot_length, slot_width, guard_thickness, guard_start_z, guard_half_width, min_shoe_bearing, motor_size, motor_offset } => vec![(radius, Length), (kerf, Length), (exposure, Length), (tilt, Angle), (travel, Length), (min_side, Length), (shoe_length, Length), (shoe_width, Length), (shoe_thickness, Length), (slot_length, Length), (slot_width, Length), (guard_thickness, Length), (guard_start_z, Length), (guard_half_width, Length), (min_shoe_bearing, Length), (&motor_size[0], Length), (&motor_size[1], Length), (&motor_size[2], Length), (&motor_offset[0], Length), (&motor_offset[1], Length), (&motor_offset[2], Length)],
            Self::PocketJigDrill { angle, pocket_radius, pilot_radius, shoulder_depth, stop_depth, web, guide_inside, guide_outside, guide_near, guide_length, collar_radius, collar_length, pad_spacing, pad_half_width, pad_half_length, pad_offset, pad_height, minimum_stock } => vec![(angle, Angle), (pocket_radius, Length), (pilot_radius, Length), (shoulder_depth, Length), (stop_depth, Length), (web, Length), (guide_inside, Length), (guide_outside, Length), (guide_near, Length), (guide_length, Length), (collar_radius, Length), (collar_length, Length), (pad_spacing, Length), (pad_half_width, Length), (pad_half_length, Length), (pad_offset, Length), (pad_height, Length), (minimum_stock, Length)],
            Self::PalletizeLayer { workcell_width,workcell_depth,workcell_height,minimum_lift,maximum_opening,jaw_thickness,jaw_length,jaw_elevation,jaw_height,release_gap,head_half_width,head_half_depth,head_height,head_clearance,maximum_mass,maximum_stack,clearance } => vec![(workcell_width,Length),(workcell_depth,Length),(workcell_height,Length),(minimum_lift,Length),(maximum_opening,Length),(jaw_thickness,Length),(jaw_length,Length),(jaw_elevation,Length),(jaw_height,Length),(release_gap,Length),(head_half_width,Length),(head_half_depth,Length),(head_height,Length),(head_clearance,Length),(maximum_mass,ParameterUnit::Mass),(maximum_stack,Length),(clearance,Length)],
            Self::OrbitalSand { pad_radius, orbit_radius, abrasion_depth, min_remaining, row_pitch, head_radius, head_height, grit, grain_angle, orbit_hz, feed_speed, .. } => vec![(pad_radius, Length), (orbit_radius, Length), (abrasion_depth, Length), (min_remaining, Length), (row_pitch, Length), (head_radius, Length), (head_height, Length), (grit, Count), (grain_angle, Angle), (orbit_hz, Frequency), (feed_speed, Speed)],
            Self::ThicknesserPass { radius, width, depth, travel, remaining_web, maximum_depth, bed_half_width, base_support, roller_offsets, roller_radius, roller_width, roller_travel, hood_clearance, hood_height, hood_width, hood_length } => vec![(radius, Length), (width, Length), (depth, Length), (travel, Length), (remaining_web, Length), (maximum_depth, Length), (bed_half_width, Length), (base_support, Length), (&roller_offsets[0], Length), (&roller_offsets[1], Length), (roller_radius, Length), (roller_width, Length), (roller_travel, Length), (hood_clearance, Length), (hood_height, Length), (hood_width, Length), (hood_length, Length)],
            Self::JointerPass { radius, width, depth, travel, remaining_web, maximum_depth, bed_half_width, table_clearance, table_lengths, minimum_support, fence_thickness, fence_height, guard_overhang, guard_height, guard_length } => vec![(radius, Length), (width, Length), (depth, Length), (travel, Length), (remaining_web, Length), (maximum_depth, Length), (bed_half_width, Length), (table_clearance, Length), (&table_lengths[0], Length), (&table_lengths[1], Length), (minimum_support, Length), (fence_thickness, Length), (fence_height, Length), (guard_overhang, Length), (guard_height, Length), (guard_length, Length)],
            Self::DiamondPowerCrosscut { radius, kerf, exposure, max_depth, max_travel, min_side, guard_half_width, guard_thickness, guard_start_z, support_clearance, min_support, head_size, head_offset, handle_size, handle_offset } => vec![(radius, Length), (kerf, Length), (exposure, Length), (max_depth, Length), (max_travel, Length), (min_side, Length), (guard_half_width, Length), (guard_thickness, Length), (guard_start_z, Length), (support_clearance, Length), (min_support, Length), (&head_size[0], Length), (&head_size[1], Length), (&head_size[2], Length), (&head_offset[0], Length), (&head_offset[1], Length), (&head_offset[2], Length), (&handle_size[0], Length), (&handle_size[1], Length), (&handle_size[2], Length), (&handle_offset[0], Length), (&handle_offset[1], Length), (&handle_offset[2], Length)],
            Self::AngleGrinderParting { wheel_radius, kerf, max_cut_depth, exposure, max_travel, min_clamp, min_offcut, approach_clearance, guard_thickness, guard_half_width, spindle_radius, spindle_reach, body_size, body_offset, handle_size, handle_offset, clamp_length, clamp_height, clamp_overhang } => vec![(wheel_radius, Length), (kerf, Length), (max_cut_depth, Length), (exposure, Length), (max_travel, Length), (min_clamp, Length), (min_offcut, Length), (approach_clearance, Length), (guard_thickness, Length), (guard_half_width, Length), (spindle_radius, Length), (spindle_reach, Length), (&body_size[0], Length), (&body_size[1], Length), (&body_size[2], Length), (&body_offset[0], Length), (&body_offset[1], Length), (&body_offset[2], Length), (&handle_size[0], Length), (&handle_size[1], Length), (&handle_size[2], Length), (&handle_offset[0], Length), (&handle_offset[1], Length), (&handle_offset[2], Length), (clamp_length, Length), (clamp_height, Length), (clamp_overhang, Length)],
            Self::ForstnerBore { radius, flat_depth, spur_radius, spur_depth, clearance, quill_travel, projection, chuck_radius, chuck_height, edge_web, bottom_web } => vec![(radius, Length), (flat_depth, Length), (spur_radius, Length), (spur_depth, Length), (clearance, Length), (quill_travel, Length), (projection, Length), (chuck_radius, Length), (chuck_height, Length), (edge_web, Length), (bottom_web, Length)],
            Self::SlidingMiter { radius,kerf,max_cut_depth,max_cut_width,max_miter_angle,slide_travel,arm_length,pivot_height,lower_angle,raise_angle,min_clamp,min_offcut,blade_clearance,guard_thickness,guard_clearance,fence_thickness,fence_height,arm_width,bed_length,bed_width,slot_length,slot_width,slot_clearance,fence_opening,clamp_size } => vec![(radius,Length),(kerf,Length),(max_cut_depth,Length),(max_cut_width,Length),(max_miter_angle,Angle),(slide_travel,Length),(arm_length,Length),(pivot_height,Length),(lower_angle,Angle),(raise_angle,Angle),(min_clamp,Length),(min_offcut,Length),(blade_clearance,Length),(guard_thickness,Length),(guard_clearance,Length),(fence_thickness,Length),(fence_height,Length),(arm_width,Length),(bed_length,Length),(bed_width,Length),(slot_length,Length),(slot_width,Length),(slot_clearance,Length),(fence_opening,Length),(&clamp_size[0],Length),(&clamp_size[1],Length),(&clamp_size[2],Length)],
            Self::RotaryHammerAnchorBore { radius,depth,tip_length,max_drill_depth,usable_bit_length,stop_depth,approach,minimum_web,minimum_edge,collar_radius,collar_height,guard_radius,guard_height,body_size,body_offset } => vec![(radius,Length),(depth,Length),(tip_length,Length),(max_drill_depth,Length),(usable_bit_length,Length),(stop_depth,Length),(approach,Length),(minimum_web,Length),(minimum_edge,Length),(collar_radius,Length),(collar_height,Length),(guard_radius,Length),(guard_height,Length),(&body_size[0],Length),(&body_size[1],Length),(&body_size[2],Length),(&body_offset[0],Length),(&body_offset[1],Length),(&body_offset[2],Length)],
            Self::NailGunContact { radius,length,tip_length,head_radius,head_height,nose_radius,nose_opening_radius,nose_height,contact_travel,approach,minimum_edge,minimum_bottom_web,body_size,body_offset,handle_size,handle_offset,magazine_size,magazine_offset } => vec![(radius,Length),(length,Length),(tip_length,Length),(head_radius,Length),(head_height,Length),(nose_radius,Length),(nose_opening_radius,Length),(nose_height,Length),(contact_travel,Length),(approach,Length),(minimum_edge,Length),(minimum_bottom_web,Length),(&body_size[0],Length),(&body_size[1],Length),(&body_size[2],Length),(&body_offset[0],Length),(&body_offset[1],Length),(&body_offset[2],Length),(&handle_size[0],Length),(&handle_size[1],Length),(&handle_size[2],Length),(&handle_offset[0],Length),(&handle_offset[1],Length),(&handle_offset[2],Length),(&magazine_size[0],Length),(&magazine_size[1],Length),(&magazine_size[2],Length),(&magazine_offset[0],Length),(&magazine_offset[1],Length),(&magazine_offset[2],Length)],
            Self::CncRouterSlotRoute { width,length,depth,bed_width,bed_depth,flute_length,stroke,approach,feed_travel,minimum_web,minimum_edge,spindle_radius,spindle_height,spindle_bottom_offset,head_size,head_offset,cup_radius } => vec![(width,Length),(length,Length),(depth,Length),(bed_width,Length),(bed_depth,Length),(flute_length,Length),(stroke,Length),(approach,Length),(feed_travel,Length),(minimum_web,Length),(minimum_edge,Length),(spindle_radius,Length),(spindle_height,Length),(spindle_bottom_offset,Length),(&head_size[0],Length),(&head_size[1],Length),(&head_size[2],Length),(&head_offset[0],Length),(&head_offset[1],Length),(&head_offset[2],Length),(cup_radius,Length)],
            Self::FloorSawCrosscut { radius,kerf,max_depth,exposure,exit_clearance,feed_travel,minimum_side,guard_width,guard_height,axle_radius,axle_reach,wheel_radius,wheel_width,wheel_track,wheelbase,motor_size,motor_offset } => vec![(radius,Length),(kerf,Length),(max_depth,Length),(exposure,Length),(exit_clearance,Length),(feed_travel,Length),(minimum_side,Length),(guard_width,Length),(guard_height,Length),(axle_radius,Length),(axle_reach,Length),(wheel_radius,Length),(wheel_width,Length),(wheel_track,Length),(wheelbase,Length),(&motor_size[0],Length),(&motor_size[1],Length),(&motor_size[2],Length),(&motor_offset[0],Length),(&motor_offset[1],Length),(&motor_offset[2],Length)],
            Self::HollowChiselMortise { width,length,depth,chisel_side,chisel_inner,chisel_length,auger_diameter,auger_length,pilot_inset,tip_height,stroke,approach,index_travel,min_web,min_edge,head_size,head_bottom_offset } => vec![(width,Length),(length,Length),(depth,Length),(chisel_side,Length),(chisel_inner,Length),(chisel_length,Length),(auger_diameter,Length),(auger_length,Length),(pilot_inset,Length),(tip_height,Length),(stroke,Length),(approach,Length),(index_travel,Length),(min_web,Length),(min_edge,Length),(&head_size[0],Length),(&head_size[1],Length),(&head_size[2],Length),(head_bottom_offset,Length)],
            Self::WallChaserTwinKerf { width,length,depth,radius,kerf,max_depth,feed_travel,edge_web,bottom_web,shoe_length,shoe_width,shoe_offset,guard_width,guard_height,motor_size,motor_offset,dust_size,dust_offset } => vec![(width,Length),(length,Length),(depth,Length),(radius,Length),(kerf,Length),(max_depth,Length),(feed_travel,Length),(edge_web,Length),(bottom_web,Length),(shoe_length,Length),(shoe_width,Length),(shoe_offset,Length),(guard_width,Length),(guard_height,Length),(&motor_size[0],Length),(&motor_size[1],Length),(&motor_size[2],Length),(&motor_offset[0],Length),(&motor_offset[1],Length),(&motor_offset[2],Length),(&dust_size[0],Length),(&dust_size[1],Length),(&dust_size[2],Length),(&dust_offset[0],Length),(&dust_offset[1],Length),(&dust_offset[2],Length)],
            Self::ScrewGunDrive { shaft_radius,length,tip_length,head_radius,head_depth,socket_radius,socket_depth,bit_radius,bit_engagement,bit_length,nose_radius,nose_length,approach,body_size,body_offset,handle_size,handle_offset,min_web,min_edge } => vec![(shaft_radius,Length),(length,Length),(tip_length,Length),(head_radius,Length),(head_depth,Length),(socket_radius,Length),(socket_depth,Length),(bit_radius,Length),(bit_engagement,Length),(bit_length,Length),(nose_radius,Length),(nose_length,Length),(approach,Length),(&body_size[0],Length),(&body_size[1],Length),(&body_size[2],Length),(&body_offset[0],Length),(&body_offset[1],Length),(&body_offset[2],Length),(&handle_size[0],Length),(&handle_size[1],Length),(&handle_size[2],Length),(&handle_offset[0],Length),(&handle_offset[1],Length),(&handle_offset[2],Length),(min_web,Length),(min_edge,Length)],
            Self::BiscuitJoinerSlot { radius,thickness,depth,travel,approach,edge_web,bottom_web,guard_width,guard_depth,guard_height,fence_width,fence_depth,fence_height } => vec![(radius,Length),(thickness,Length),(depth,Length),(travel,Length),(approach,Length),(edge_web,Length),(bottom_web,Length),(guard_width,Length),(guard_depth,Length),(guard_height,Length),(fence_width,Length),(fence_depth,Length),(fence_height,Length)],
            Self::CuringCompoundSpray { width, length, film, delay, standoff, fan, flow, speed, efficiency, nozzle_radius, chassis_size, traverse } => vec![(width, Length), (length, Length), (film, Length), (delay, Duration), (standoff, Length), (fan, Angle), (flow, ParameterUnit::VolumeFlow), (speed, Speed), (efficiency, ParameterUnit::Ratio), (nozzle_radius, Length), (&chassis_size[0], Length), (&chassis_size[1], Length), (&chassis_size[2], Length), (traverse, Length)],
            Self::PillarCounterbore { diameter,depth,pilot_radius,pilot_length,usable_flute,stroke,approach,head_radius,head_height,head_bottom_offset,min_web,min_edge } => vec![(diameter,Length),(depth,Length),(pilot_radius,Length),(pilot_length,Length),(usable_flute,Length),(stroke,Length),(approach,Length),(head_radius,Length),(head_height,Length),(head_bottom_offset,Length),(min_web,Length),(min_edge,Length)],
            Self::WallSawPanel { blade_radius,kerf,max_cut_depth,exposure,rail_length,rail_offset,rail_width,rail_stand_off,carriage_width,carriage_depth,carriage_height,guard_width,guard_clearance,guard_thickness,spindle_radius,minimum_side,bracket_offset,bracket_width,bracket_height,minimum_support_width,minimum_support_height } => vec![(blade_radius,Length),(kerf,Length),(max_cut_depth,Length),(exposure,Length),(rail_length,Length),(rail_offset,Length),(rail_width,Length),(rail_stand_off,Length),(carriage_width,Length),(carriage_depth,Length),(carriage_height,Length),(guard_width,Length),(guard_clearance,Length),(guard_thickness,Length),(spindle_radius,Length),(minimum_side,Length),(bracket_offset,Length),(bracket_width,Length),(bracket_height,Length),(minimum_support_width,Length),(minimum_support_height,Length)],
            Self::DiamondWireCrosscut { wire_diameter, wire_span, max_section, guide_offset, return_offset, approach_clearance, exit_clearance, guide_pitch_radius, drive_pitch_radius, guide_width, drive_width, side_clearance, rail_half_width, drive_housing } => vec![(wire_diameter, Length), (wire_span, Length), (max_section, Length), (guide_offset, Length), (return_offset, Length), (approach_clearance, Length), (exit_clearance, Length), (guide_pitch_radius, Length), (drive_pitch_radius, Length), (guide_width, Length), (drive_width, Length), (side_clearance, Length), (rail_half_width, Length), (&drive_housing[0], Length), (&drive_housing[1], Length), (&drive_housing[2], Length)],
            Self::HorizontalBandCrosscut { kerf,blade_width,throat_depth,max_cut_height,minimum_clamp_length,minimum_offcut_length,approach_clearance } => vec![(kerf,Length),(blade_width,Length),(throat_depth,Length),(max_cut_height,Length),(minimum_clamp_length,Length),(minimum_offcut_length,Length),(approach_clearance,Length)],
            Self::ThroughProfile { kerf, nozzle_diameter, standoff, max_standoff, max_thickness, max_length, .. } => vec![(kerf, Length), (nozzle_diameter, Length), (standoff, Length), (max_standoff, Length), (max_thickness, Length), (max_length, Length)],
            Self::AnnularDrill { diameter, wall_thickness, stroke_depth, .. } => vec![(diameter, Length), (wall_thickness, Length), (stroke_depth, Length)],
            Self::BandSawCurve { kerf, blade_width, minimum_radius, throat_depth, max_cut_height } => vec![(kerf, Length), (blade_width, Length), (minimum_radius, Length), (throat_depth, Length), (max_cut_height, Length)],
        }
    }

    pub fn measure_kind(&self) -> MeasureKind {
        match self {
            MeasureRecipe::DiscCut { .. } | MeasureRecipe::BladeCut { .. } | MeasureRecipe::PocketCut { .. } | MeasureRecipe::CountersinkCut { .. } | MeasureRecipe::RoutedPass { .. } | MeasureRecipe::SlotCut { .. } | MeasureRecipe::SphereCut { .. } => MeasureKind::Cut,
            MeasureRecipe::BoreDrill { .. } => MeasureKind::Drill,
            MeasureRecipe::WetCure { .. } => MeasureKind::WetCure,
            MeasureRecipe::ToolChange { .. } => MeasureKind::ToolChange,
            MeasureRecipe::VibrateConcrete { .. } => MeasureKind::VibrateConcrete,
            MeasureRecipe::ShearSheet { .. } => MeasureKind::ShearSheet,
            MeasureRecipe::AirBend { .. } => MeasureKind::AirBend,
            MeasureRecipe::AnnularDrill { .. } => MeasureKind::AnnularDrill,
            MeasureRecipe::ThroughProfile { .. } => MeasureKind::ThroughProfile,
            MeasureRecipe::SpotWeld { .. } => MeasureKind::SpotWeld,
            MeasureRecipe::BlindRivet { .. } => MeasureKind::BlindRivet,
            MeasureRecipe::TwistDrill { .. } => MeasureKind::TwistDrill,
            MeasureRecipe::DadoCut { .. } => MeasureKind::DadoCut,
            MeasureRecipe::PlungeGroove { .. } => MeasureKind::PlungeGroove,
            MeasureRecipe::ChainBarCrosscut { .. } => MeasureKind::ChainBarCrosscut,
            MeasureRecipe::TableRip { .. } => MeasureKind::TableRip,
            MeasureRecipe::ColdSawCrosscut { .. } => MeasureKind::ColdSawCrosscut,
            MeasureRecipe::CircularCrosscut { .. } => MeasureKind::CircularCrosscut,
            MeasureRecipe::PocketJigDrill { .. } => MeasureKind::PocketJigDrill,
            MeasureRecipe::PalletizeLayer { .. } => MeasureKind::PalletizeLayer,
            MeasureRecipe::OrbitalSand { .. } => MeasureKind::OrbitalSand,
            MeasureRecipe::ThicknesserPass { .. } => MeasureKind::ThicknesserPass,
            MeasureRecipe::JointerPass { .. } => MeasureKind::JointerPass,
            MeasureRecipe::DiamondPowerCrosscut { .. } => MeasureKind::DiamondPowerCrosscut,
            MeasureRecipe::AngleGrinderParting { .. } => MeasureKind::AngleGrinderParting,
            MeasureRecipe::ForstnerBore { .. } => MeasureKind::ForstnerBore,
            MeasureRecipe::SlidingMiter { .. } => MeasureKind::SlidingMiter,
            MeasureRecipe::RotaryHammerAnchorBore { .. } => MeasureKind::RotaryHammerAnchorBore,
            MeasureRecipe::NailGunContact { .. } => MeasureKind::NailGunContact,
            MeasureRecipe::CncRouterSlotRoute { .. } => MeasureKind::CncRouterSlotRoute,
            MeasureRecipe::FloorSawCrosscut { .. } => MeasureKind::FloorSawCrosscut,
            MeasureRecipe::HollowChiselMortise { .. } => MeasureKind::HollowChiselMortise,
            MeasureRecipe::WallChaserTwinKerf { .. } => MeasureKind::WallChaserTwinKerf,
            MeasureRecipe::ScrewGunDrive { .. } => MeasureKind::ScrewGunDrive,
            MeasureRecipe::BiscuitJoinerSlot { .. } => MeasureKind::BiscuitJoinerSlot,
            MeasureRecipe::CuringCompoundSpray { .. } => MeasureKind::CuringCompoundSpray,
            MeasureRecipe::PillarCounterbore { .. } => MeasureKind::PillarCounterbore,
            MeasureRecipe::WallSawPanel { .. } => MeasureKind::WallSawPanel,
            MeasureRecipe::DiamondWireCrosscut { .. } => MeasureKind::DiamondWireCrosscut,
            MeasureRecipe::HorizontalBandCrosscut { .. } => MeasureKind::HorizontalBandCrosscut,
            MeasureRecipe::BandSawCurve { .. } => MeasureKind::BandSawCurve,
            MeasureRecipe::CylinderAttach { .. } | MeasureRecipe::BoxAttach { .. } | MeasureRecipe::SphereAttach { .. } => MeasureKind::Attach,
        }
    }
}

/// 🌉️ Hand `dsl::DslField` impl — `MeasureRecipe` is a `DslEnum` (`DslVariants` only), and
/// `Capability::recipe` is a REQUIRED, never-optional field that must stay a bare `MeasureRecipe`.
/// 🏷️ A tagged enum stored in one field is a one-statement `Shape::Statements` keyed by its variant.
include!("../../../🚪️io/🪶️sqlite/📸️snapshot/🪆️native-fields/🦀️.rs");

controlled_tagged_variant_field!(DiscOrientation, MeasureRecipe, RuleOperand);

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
