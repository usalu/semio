//! 📐️ Document records of the process3d snapshot: the axis and flag defaults, the pose and step origin, the working solid, the stock, the process measure and step with their patches and the working scene. See [`super`].

extern crate semio_os_kernel as protocol;

use protocol::{Identified, Patchable};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Document
/// 🪪️ The id of the `index`-th output piece of step `step_id`.
pub fn piece_id(step_id: &str, index: usize) -> String {
    format!("{step_id}#{index}")
}

/// 📎️ The id of the component an attach step `step_id` fuses on.
pub fn attachment_id(step_id: &str) -> String {
    format!("{step_id}@component")
}

/// 🔎️ The `(producer step id, output index)` a piece id names; `None` for the stock (or any id without an output suffix).
pub fn piece_producer(piece_id: &str) -> Option<(&str, usize)> {
    let (step, index) = piece_id.rsplit_once('#')?;
    Some((step, index.parse().ok()?))
}

fn default_axis_z() -> [f64; 3] {
    [0.0, 0.0, 1.0]
}

fn default_true() -> bool {
    true
}

/// 🧭️ Position + axis-angle rotation applied via the brep kernel's `rotate_sync`/`translate_sync`.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeJsonBorrow)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Pose {
    #[value(default)]
    #[dsl(coord)]
    pub position: [f64; 3],
    #[value(default = "default_axis_z")]
    #[dsl(dir)]
    pub axis: [f64; 3],
    #[value(default)]
    #[dsl(angle = "rad")]
    pub angle: f64,
}

impl Default for Pose {
    fn default() -> Self {
        Self { position: [0.0, 0.0, 0.0], axis: default_axis_z(), angle: 0.0 }
    }
}

/// 🏭️ Provenance: which workshop machine/capability produced a step (display + future re-validation).
/// Purely informational — kernel replay only ever reads `ProcessMeasure`, never resolves this back to a
/// workshop entry, so editing or removing the machine/capability can never retroactively change
/// already-authored geometry.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeJsonBorrow)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct StepOrigin {
    pub machine_id: String,
    pub capability_id: String,
}
//#endregion 🔖️Document

//#region 🔖️Document
//#region 🔖️WorkingScene
/// 🧱️ EPHEMERAL, per-invocation working representation of a process3d document's editable geometry
/// and step timeline — never persisted, never a `Process3dSnapshot` field (ticket
/// `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM` wave 4, following the `EngineRep` contract in
/// `⚙️engine/🦀️.rs`: wholly derived, dropped at the end of the call that built it).
///
/// `WorkingSolid` is the direct successor of the old, now-DELETED persisted `SolidSpec` DSL-enum —
/// same five variants, same role (a parametric/imported solid the kernel resolves into real
/// geometry), but demoted from "part of the document's own content model" (duplicating what stdio's
/// `brep` subset already expresses) to "the plugin's own ephemeral editing vocabulary", exactly
/// mirroring `📐️cad`'s `CadObject`/`CadGeometry` (ephemeral bridge types kept beside a composed
/// child, never re-persisted themselves). `Process3dSnapshot` composes `SemioBrepSnapshot` CHILD
/// HANDLES for `stock_solid`/`tool_solids`; this is what the app derives a `WorkingSolid` from (or
/// builds fresh input for) before it can call the kernel — see `brep_snapshot_for_working_solid`
/// (WRITE, real) below for the analytic converter that turns a `WorkingSolid` into real,
/// content-addressable `SemioBrepSnapshot` topology.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeJsonBorrow)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum WorkingSolid {
    Box {
        #[dsl(unit = "m")]
        width: f64,
        #[dsl(unit = "m")]
        depth: f64,
        #[dsl(unit = "m")]
        height: f64,
    },
    Cylinder {
        #[dsl(unit = "m")]
        radius: f64,
        #[dsl(unit = "m")]
        height: f64,
    },
    Frustum {
        #[dsl(unit = "m")]
        bottom_radius: f64,
        #[dsl(unit = "m")]
        top_radius: f64,
        #[dsl(unit = "m")]
        height: f64,
    },
    Sphere {
        #[dsl(unit = "m")]
        radius: f64,
    },
    /// 🖼️ Non-parametric GLB-imported reference mesh — tessellation-only, no real B-Rep topology.
    ImportedMesh {
        mesh_url: String,
    },
    /// 🧊️ Canonical Semio B-Rep pack for imported closed geometry.
    ImportedSolid {
        brep_pack: String,
    },
    /// 🏛️ A reference solid this artifact ships as exact STEP B-Rep (`reference_solid`), addressed by
    /// its stable id and rebuilt into real kernel topology at every replay — the durable, cross-session
    /// counterpart of `ImportedSolid` for the `♻️mit-bestand` reuse inventory (the hexagonal-cut
    /// concrete forest pieces).
    Reference {
        reference_id: String,
    },
}

impl WorkingSolid {
    /// 📐️ Mutable authored dimension of an editable solid primitive.
    pub fn dimension_mut(&mut self, field: &str) -> Option<&mut f64> {
        match (self, field) {
            (Self::Box { width, .. }, "width") => Some(width),
            (Self::Box { depth, .. }, "depth") => Some(depth),
            (Self::Box { height, .. } | Self::Cylinder { height, .. }, "height") => Some(height),
            (Self::Cylinder { radius, .. } | Self::Sphere { radius }, "radius") => Some(radius),
            _ => None,
        }
    }
}

impl Default for WorkingSolid {
    fn default() -> Self {
        WorkingSolid::Box { width: 1.0, depth: 1.0, height: 1.0 }
    }
}

/// 🔥 The installed physical process for an edge-to-edge through cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum ProfileProcess { Plasma, FiberLaser, OxyFuel, AbrasiveWaterjet }
impl ProfileProcess {
    /// 🏷️ Stable process token used by catalogs and archives.
    pub const fn key(self) -> &'static str { match self { Self::Plasma => "plasma", Self::FiberLaser => "fiberLaser", Self::OxyFuel => "oxyFuel", Self::AbrasiveWaterjet => "abrasiveWaterjet" } }
    /// 📖️ Reads a physical process token.
    pub fn from_key(key: &str) -> Option<Self> { match key { "plasma" => Some(Self::Plasma), "fiberLaser" => Some(Self::FiberLaser), "oxyFuel" => Some(Self::OxyFuel), "abrasiveWaterjet" => Some(Self::AbrasiveWaterjet), _ => None } }
}
impl semio_framework_pack_json::JsonNativeBorrow for ProfileProcess {
    fn json_node<'a>(&'a self, mode: u8, context: &'a dyn semio_framework_pack_json::JsonBorrowContext) -> Result<semio_framework_pack_json::JsonWriteNode<'a>, semio_framework_value::ValueError> { semio_framework_pack_json::JsonNativeBorrow::json_node(self.key(), mode, context) }
}
impl semio_framework_value::ToValue for ProfileProcess { fn to_value(&self) -> semio_framework_value::DslValue { semio_framework_value::DslValue::String(self.key().into()) } }
impl semio_framework_value::FromValue for ProfileProcess { fn from_value(value: semio_framework_value::DslValue) -> Result<Self,semio_framework_value::ValueError> { value.as_str().and_then(Self::from_key).ok_or_else(||semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,"unknown profile process")) } }

/// 🔥 The installed chain family for a square crosscut.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum ChainBarFamily { Timber, DiamondConcrete }
impl ChainBarFamily {
    /// 🏷️ Stable process token used by catalogs and archives.
    pub const fn key(self) -> &'static str { match self { Self::Timber => "timber", Self::DiamondConcrete => "diamondConcrete" } }
    /// 📖️ Reads a physical process token.
    pub fn from_key(key: &str) -> Option<Self> { match key { "timber" => Some(Self::Timber), "diamondConcrete" => Some(Self::DiamondConcrete), _ => None } }
}
impl semio_framework_pack_json::JsonNativeBorrow for ChainBarFamily {
    fn json_node<'a>(&'a self, mode: u8, context: &'a dyn semio_framework_pack_json::JsonBorrowContext) -> Result<semio_framework_pack_json::JsonWriteNode<'a>, semio_framework_value::ValueError> { semio_framework_pack_json::JsonNativeBorrow::json_node(self.key(), mode, context) }
}
impl semio_framework_value::ToValue for ChainBarFamily { fn to_value(&self) -> semio_framework_value::DslValue { semio_framework_value::DslValue::String(self.key().into()) } }
impl semio_framework_value::FromValue for ChainBarFamily { fn from_value(value: semio_framework_value::DslValue) -> Result<Self,semio_framework_value::ValueError> { value.as_str().and_then(Self::from_key).ok_or_else(||semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,"unknown chain family")) } }

/// 🧱️ The declared material of a workpiece; absence means it is unspecified.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum StockMaterial { Concrete, FreshConcrete, MildSteel, Timber }

impl StockMaterial {
    /// 🧱️ Indicates whether the material supports concrete-specific process state.
    pub const fn is_concrete(self) -> bool { matches!(self, Self::Concrete | Self::FreshConcrete) }

    /// 🏷️ Stock material token used by JSON, SQLite, and command arguments.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Concrete => "concrete",
            Self::FreshConcrete => "freshConcrete",
            Self::MildSteel => "mildSteel",
            Self::Timber => "timber",
        }
    }

    /// 🧾️ Reads a declared stock material token.
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "concrete" => Some(Self::Concrete),
            "freshConcrete" => Some(Self::FreshConcrete),
            "mildSteel" => Some(Self::MildSteel),
            "timber" => Some(Self::Timber),
            _ => None,
        }
    }
}

impl semio_framework_pack_json::JsonNativeBorrow for StockMaterial {
    fn json_node<'a>(&'a self, mode: u8, context: &'a dyn semio_framework_pack_json::JsonBorrowContext) -> Result<semio_framework_pack_json::JsonWriteNode<'a>, semio_framework_value::ValueError> {
        semio_framework_pack_json::JsonNativeBorrow::json_node(self.key(), mode, context)
    }
}

impl semio_framework_value::ToValue for StockMaterial {
    fn to_value(&self) -> semio_framework_value::DslValue { semio_framework_value::DslValue::String(self.key().into()) }
}

impl semio_framework_value::FromValue for StockMaterial {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        value.as_str().and_then(Self::from_key)
            .ok_or_else(|| semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "unknown stock material"))
    }
}

/// 🪵️ The raw workpiece the process starts from — ephemeral working-scene counterpart of the
/// persisted `stock_id`/`stock_label`/`stock_pose`/`stock_solid` fields on `Process3dSnapshot`.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Stock {
    pub id: String,
    pub label: String,
    pub solid: WorkingSolid,
    pub pose: Pose,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<StockMaterial>,
}

impl Default for Stock {
    fn default() -> Self {
        Self { id: "stock".into(), label: "Stock".into(), material: None, solid: WorkingSolid::default(), pose: Pose::default() }
    }
}

/// 🪚️ One processing measure: subtractive (cut/drill via `cut_sync`) or additive (attach via `fuse_sync`).
/// Ephemeral working-scene counterpart of a `flow` node's `kind`/`params` — see
/// `flow_node_from_process_step`/`process_step_from_flow_node` below for the real bidirectional
/// converter.
/// 🧲️ Authored workholding assumption for modeled preparation, not verified evidence.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeJsonBorrow)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct AssumedVacuumHold { pub centers: [[f64;2];2], pub cup_radius: f64, pub pressure_delta: f64, pub friction: f64, pub lateral_load: f64, pub upward_load: f64, pub safety_factor: f64 }

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeJsonBorrow)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "measure", rename_all = "camelCase")]
pub enum ProcessMeasure {
    /// ✂️ Subtractive: subtracts an arbitrary tool solid (e.g. a thin box as a saw blade).
    Cut { tool: WorkingSolid, pose: Pose },
    /// 🕳️ Subtractive: a cylinder of `radius`×`depth` subtracted at `pose` (axis = drill direction).
    Drill {
        #[dsl(unit = "m")]
        radius: f64,
        #[dsl(unit = "m")]
        depth: f64,
        pose: Pose,
    },
    /// 🔩️ Additive: fuses another component solid at `pose`.
    Attach { component: WorkingSolid, pose: Pose },
    /// 🔻 Removes the rim around an already certified through-bore, with pose at its top entry.
    Countersink { bore_radius: f64, top_radius: f64, depth: f64, pose: Pose },
    /// 💧️ Keeps concrete moist without adding material.
    WetCure { duration_seconds: f64, blanket_width: f64, blanket_depth: f64, pose: Pose },
    /// 🔧️ Changes a rack tool and probes the current workpiece face.
    ToolChange { tool_index: f64, probe_radius: f64, flange_offset: f64, change_seconds: f64, reach: f64, pose: Pose },
    /// 📳️ Immerses a needle to compact fresh concrete without removing material.
    VibrateConcrete { needle_radius: f64, needle_length: f64, immersion_depth: f64, action_radius: f64, duration_seconds: f64, pose: Pose },
    /// ✂️ Separates mild-steel sheet along a straight guillotine stroke.
    ShearSheet { gap: f64, length: f64, max_thickness: f64, rake: f64, pose: Pose },
    /// 📐️ Forms a constant-thickness mild-steel sheet in an idealized press brake.
    AirBend { die_opening: f64, bend_length: f64, max_stroke: f64, bend_radius: f64, bend_angle: f64, max_thickness: f64, table_length: f64, pose: Pose },
    /// ⚡️ Joins the selected upper member to a separately referenced lower member.
    SpotWeld { lower_input:String, electrode_radius:f64, nugget_radius:f64, lower_penetration:f64, upper_penetration:f64, stroke:f64, max_stack:f64, throat_reach:f64, pose:Pose },
    /// 🔩️ Installs a blind rivet through two certified members.
    BlindRivet { lower_input:String, shank_radius:f64, body_length:f64, min_grip:f64, max_grip:f64, min_radial_clearance:f64, max_radial_clearance:f64, head_radius:f64, head_height:f64, upset_radius:f64, upset_height:f64, nose_radius:f64, nose_length:f64, mandrel_radius:f64, pose:Pose },
    /// 🌀️ Drills a certified top-entry blind or through hole.
    TwistDrill { radius:f64, point_angle:f64, fluted_depth:f64, stroke:f64, bore_depth:f64, remaining_web:f64, clearance:f64, through:bool, required_material:StockMaterial, pose:Pose },
    /// 🪚️ Cuts a fence-guided dado through certified timber.
    DadoCut { radius:f64, width:f64, exposure:f64, remaining_web:f64, travel:f64, feed:[f64;2], fence:f64 },
    /// 🪚️ Cuts a stopped circular-saw groove through certified timber.
    PlungeGroove { radius:f64, kerf:f64, depth:f64, min_web:f64, travel:f64, start:[f64;3], end:[f64;3] },
    /// ⛓️ Fully feeds a vertical chain through a certified box.
    ChainBarCrosscut { family:ChainBarFamily, kerf:f64, bar_length:f64, max_cut_depth:f64, bar_width:f64, nose_radius:f64, upper_clearance:f64, lower_clearance:f64, housing:[f64;3], handle:[f64;3], station:f64, feed:[f64;2] },
    /// 🪚️ Rips certified timber against a calibrated fence.
    TableRip { radius:f64, kerf:f64, exposure:f64, maximum_cut_height:f64, fence_capacity:f64, max_travel:f64, minimum_strip:f64, knife_thickness:f64, knife_gap:f64, knife_length:f64, guard_clearance:f64, guard_thickness:f64, fence_thickness:f64, slot_length:f64, slot_width:f64, slot_clearance:f64, knife_height:f64, table_length:f64, table_width:f64, station:f64, fence:f64, feed:[f64;2] },
    /// 💎️ Separates certified concrete with a descending tangent-continuous wire.
    DiamondWireCrosscut { wire_diameter: f64, wire_span: f64, max_section: f64, guide_offset: f64, return_offset: f64, approach_clearance: f64, exit_clearance: f64, guide_pitch_radius: f64, drive_pitch_radius: f64, guide_width: f64, drive_width: f64, side_clearance: f64, rail_half_width: f64, drive_housing: [f64; 3], station: f64 },
    /// 🪚️ Crosscuts certified steel by a zero-miter pivoting cold saw.
    ColdSawCrosscut { blade_radius:f64, kerf:f64, arm_length:f64, spindle_radius:f64, spindle_width:f64, guard_width:f64, guard_height:f64, arm_width:f64, max_width:f64, max_height:f64, min_clamp_length:f64, min_offcut_length:f64, vise_clearance:f64, jaw_thickness:f64, jaw_length:f64, slot_width:f64, slot_clearance:f64, pivot_height:f64, pivot_offset_x:f64, start_angle:f64, end_angle:f64, pivot_size:[f64;3], slot_x:[f64;2], station:f64 },
    /// 🪚️ Crosscuts certified timber under a portable tilted circular blade and its shoe.
    CircularCrosscut { radius: f64, kerf: f64, exposure: f64, tilt: f64, travel: f64, min_side: f64, shoe_length: f64, shoe_width: f64, shoe_thickness: f64, slot_length: f64, slot_width: f64, guard_thickness: f64, guard_start_z: f64, guard_half_width: f64, min_shoe_bearing: f64, motor_size: [f64; 3], motor_offset: [f64; 3], station: f64, feed: [f64; 2] },
    /// 🪛 Stores the stepped bit, collar stop and top-face datum.
    PocketJigDrill { angle: f64, pocket_radius: f64, pilot_radius: f64, shoulder_depth: f64, stop_depth: f64, web: f64, guide_inside: f64, guide_outside: f64, guide_near: f64, guide_length: f64, collar_radius: f64, collar_length: f64, pad_spacing: f64, pad_half_width: f64, pad_half_length: f64, pad_offset: f64, pad_height: f64, minimum_stock: f64, entry: [f64; 3] },
    /// 📦️ Transports a certified layer with explicit pickup bed and pallet.
    PalletizeLayer { workcell_width:f64,workcell_depth:f64,workcell_height:f64,minimum_lift:f64,maximum_opening:f64,jaw_thickness:f64,jaw_length:f64,jaw_elevation:f64,jaw_height:f64,release_gap:f64,head_half_width:f64,head_half_depth:f64,head_height:f64,head_clearance:f64,maximum_mass:f64,maximum_stack:f64,clearance:f64,payload_mass:f64,lift_z:f64,station:[f64;2],workcell_origin:[f64;3],pickup_bed:String,destination_pallet:String },
    /// 🪵️ Modeled top-face coverage on an unchanged timber piece.
    OrbitalSand { pad_radius: f64, orbit_radius: f64, abrasion_depth: f64, min_remaining: f64, row_pitch: f64, head_radius: f64, head_height: f64, grit: f64, grain_angle: f64, orbit_hz: f64, feed_speed: f64, hold: AssumedVacuumHold, coverage: [[f64; 2]; 2] },
    /// 🪵️ Preserves the resolved ThicknesserPass tool, support fixture and complete feed.
    ThicknesserPass { radius: f64, width: f64, depth: f64, travel: f64, remaining_web: f64, maximum_depth: f64, axis_x: f64, bed_half_width: f64, base_support: f64, roller_offsets: [f64; 2], roller_radius: f64, roller_width: f64, roller_travel: f64, hood_clearance: f64, hood_height: f64, hood_width: f64, hood_length: f64, feed: [f64; 2] },
    /// 🪵️ Preserves the resolved JointerPass tool, support fixture and complete feed.
    JointerPass { radius: f64, width: f64, depth: f64, travel: f64, remaining_web: f64, maximum_depth: f64, axis_x: f64, bed_half_width: f64, table_clearance: f64, table_lengths: [f64; 2], minimum_support: f64, fence_x: f64, fence_thickness: f64, fence_height: f64, guard_overhang: f64, guard_height: f64, guard_length: f64, feed: [f64; 2] },
    /// 💎️ Full-depth cut through a supported certified concrete member.
    DiamondPowerCrosscut { radius: f64, kerf: f64, exposure: f64, max_depth: f64, max_travel: f64, min_side: f64, guard_half_width: f64, guard_thickness: f64, guard_start_z: f64, support_clearance: f64, min_support: f64, head_size: [f64; 3], head_offset: [f64; 3], handle_size: [f64; 3], handle_offset: [f64; 3], station: f64, feed: [f64; 2], supports: [[[f64; 3]; 2]; 2] },
    /// ⚙️ Abrasive parting of certified aligned mild steel with authored clamp.
    AngleGrinderParting { wheel_radius: f64, kerf: f64, max_cut_depth: f64, exposure: f64, max_travel: f64, min_clamp: f64, min_offcut: f64, approach_clearance: f64, guard_thickness: f64, guard_half_width: f64, spindle_radius: f64, spindle_reach: f64, body_size: [f64; 3], body_offset: [f64; 3], handle_size: [f64; 3], handle_offset: [f64; 3], clamp_length: f64, clamp_height: f64, clamp_overhang: f64, station: f64, feed: [f64; 2] },
    /// 🪚️ Flat blind bore and pointed spur on a fixed vertical spindle.
    ForstnerBore { radius: f64, flat_depth: f64, spur_radius: f64, spur_depth: f64, clearance: f64, quill_travel: f64, projection: f64, chuck_radius: f64, chuck_height: f64, edge_web: f64, bottom_web: f64, entry: [f64; 3] },
    /// 🪚️ Crosscuts certified timber with a sliding pivot miter saw.
    SlidingMiter { radius:f64,kerf:f64,max_cut_depth:f64,max_cut_width:f64,max_miter_angle:f64,slide_travel:f64,arm_length:f64,pivot_height:f64,lower_angle:f64,raise_angle:f64,min_clamp:f64,min_offcut:f64,blade_clearance:f64,guard_thickness:f64,guard_clearance:f64,fence_thickness:f64,fence_height:f64,arm_width:f64,bed_length:f64,bed_width:f64,slot_length:f64,slot_width:f64,slot_clearance:f64,fence_opening:f64,clamp_size:[f64;3],station:f64,fence:f64,angle:f64,feed:[f64;2] },
    /// 🪚️ Cuts a blind square or rectangular mortise in certified timber.
    HollowChiselMortise { width:f64,length:f64,depth:f64,chisel_side:f64,chisel_inner:f64,chisel_length:f64,auger_diameter:f64,auger_length:f64,pilot_inset:f64,tip_height:f64,stroke:f64,approach:f64,index_travel:f64,min_web:f64,min_edge:f64,head_size:[f64;3],head_bottom_offset:f64,datum:[f64;3],table_min:[f64;3],table_max:[f64;3],fence_min:[f64;3],fence_max:[f64;3],clamp_min:[f64;3],clamp_max:[f64;3] },
    /// 🪚️ Cuts two parallel stopped kerfs in certified concrete.
    WallChaserTwinKerf { width:f64,length:f64,depth:f64,radius:f64,kerf:f64,max_depth:f64,feed_travel:f64,edge_web:f64,bottom_web:f64,shoe_length:f64,shoe_width:f64,shoe_offset:f64,guard_width:f64,guard_height:f64,motor_size:[f64;3],motor_offset:[f64;3],dust_size:[f64;3],dust_offset:[f64;3],datum:[f64;3] },
    /// 🪛️ Drives an idealized flush screw into a certified piloted timber member.
    ScrewGunDrive { shaft_radius:f64,length:f64,tip_length:f64,head_radius:f64,head_depth:f64,socket_radius:f64,socket_depth:f64,bit_radius:f64,bit_engagement:f64,bit_length:f64,nose_radius:f64,nose_length:f64,approach:f64,body_size:[f64;3],body_offset:[f64;3],handle_size:[f64;3],handle_offset:[f64;3],min_web:f64,min_edge:f64,datum:[f64;3],table_min:[f64;3],table_max:[f64;3],clamp_min:[f64;3],clamp_max:[f64;3] },
    /// 🪚️ Cuts a near-edge crescent in certified timber.
    BiscuitJoinerSlot { radius:f64,thickness:f64,depth:f64,travel:f64,approach:f64,edge_web:f64,bottom_web:f64,guard_width:f64,guard_depth:f64,guard_height:f64,fence_width:f64,fence_depth:f64,fence_height:f64,datum:[f64;3] },
    /// 🌫️ Deposits wet membrane on a declared ready fresh-concrete top face.
    CuringCompoundSpray { width: f64, length: f64, film: f64, delay: f64, standoff: f64, fan: f64, flow: f64, speed: f64, efficiency: f64, nozzle_radius: f64, chassis_size: [f64; 3], traverse: f64, datum: [f64; 3], surface_ready: bool },
    /// 🔩️ Widens a certified through-pilot with a flat-bottom piloted counterbore.
    PillarCounterbore { diameter:f64,depth:f64,pilot_radius:f64,pilot_length:f64,usable_flute:f64,stroke:f64,approach:f64,head_radius:f64,head_height:f64,head_bottom_offset:f64,min_web:f64,min_edge:f64, station:[f64;3], table_min:[f64;3], table_max:[f64;3], clamp_min:[f64;3], clamp_max:[f64;3] },
    /// 🪚️ Sizes a separately supported concrete panel.
    WallSawPanel { blade_radius:f64,kerf:f64,max_cut_depth:f64,exposure:f64,rail_length:f64,rail_offset:f64,rail_width:f64,rail_stand_off:f64,carriage_width:f64,carriage_depth:f64,carriage_height:f64,guard_width:f64,guard_clearance:f64,guard_thickness:f64,spindle_radius:f64,minimum_side:f64,bracket_offset:f64,bracket_width:f64,bracket_height:f64,minimum_support_width:f64,minimum_support_height:f64,front:f64,station:f64,feed:[f64;2],rail:[f64;2],anchors:[f64;2],left_support_min:[f64;3],left_support_max:[f64;3],right_support_min:[f64;3],right_support_max:[f64;3] },
    /// 🪚️ Crosscuts an aligned steel member at a world X station.
    HorizontalBandCrosscut { kerf:f64, blade_width:f64, throat_depth:f64, max_cut_height:f64, minimum_clamp_length:f64, minimum_offcut_length:f64, approach_clearance:f64, station:f64 },
    /// ↔️ Translates one live member along world axes.
    MoveMember { offset:[f64;3] },
    /// 🧱️ Places a declared material box at its lower corner while retaining the existing piece.
    PlaceMember { width:f64, depth:f64, height:f64, material:StockMaterial, pose:Pose },
    /// 🔥 A directed straight through cut with its installed nozzle and process.
    ThroughProfile { process: ProfileProcess, edge_start: bool, kerf: f64, nozzle_diameter: f64, standoff: f64, max_standoff: f64, max_thickness: f64, max_length: f64, path: [[f64; 2]; 2], pose: Pose },
    /// 🕳️ An annular cutter extracts a cylindrical core through a declared material.
    AnnularDrill { outer_radius: f64, wall_thickness: f64, stroke_depth: f64, required_material: StockMaterial, pose: Pose },
    /// 🪚️ A band blade following three authored points on the stock top.
    BandSawCurve { kerf: f64, blade_width: f64, minimum_radius: f64, throat_depth: f64, max_cut_height: f64, path: [[f64; 2]; 3], pose: Pose },
    /// 🛤️ A vertical flat-end cutter following two authored planar endpoints on the stock top.
    RoutedPass {
        #[dsl(unit = "m")]
        diameter: f64,
        #[dsl(unit = "m")]
        depth: f64,
        path: [[f64; 2]; 2],
        pose: Pose,
    },
    /// 🪚️ Separates a supported concrete slab with a wheeled saw.
    FloorSawCrosscut { radius:f64,kerf:f64,max_depth:f64,exposure:f64,exit_clearance:f64,feed_travel:f64,minimum_side:f64,guard_width:f64,guard_height:f64,axle_radius:f64,axle_reach:f64,wheel_radius:f64,wheel_width:f64,wheel_track:f64,wheelbase:f64,motor_size:[f64;3],motor_offset:[f64;3],datum:[f64;3],support_left_min:[f64;2],support_left_max:[f64;2],support_right_min:[f64;2],support_right_max:[f64;2] },
    /// 🪚️ Cuts a blind capsule slot with a workholding-certified flat-end router.
    CncRouterSlotRoute { width:f64,length:f64,depth:f64,bed_width:f64,bed_depth:f64,flute_length:f64,stroke:f64,approach:f64,feed_travel:f64,minimum_web:f64,minimum_edge:f64,spindle_radius:f64,spindle_height:f64,spindle_bottom_offset:f64,head_size:[f64;3],head_offset:[f64;3],cup_radius:f64,datum:[f64;3],bed_min:[f64;3],bed_max:[f64;3],cup_one:[f64;2],cup_two:[f64;2],cup_three:[f64;2],vacuum_confirmed:bool },
    /// 🪚️ Seats a nail through selected timber into a verified second timber member.
    NailGunContact { radius:f64,length:f64,tip_length:f64,head_radius:f64,head_height:f64,nose_radius:f64,nose_opening_radius:f64,nose_height:f64,contact_travel:f64,approach:f64,minimum_edge:f64,minimum_bottom_web:f64,body_size:[f64;3],body_offset:[f64;3],handle_size:[f64;3],handle_offset:[f64;3],magazine_size:[f64;3],magazine_offset:[f64;3],backing_input:String,datum:[f64;3],table_min:[f64;3],table_max:[f64;3],clamp_min:[f64;3],clamp_max:[f64;3],contact_depressed:bool,trigger_intent:bool },
    /// 🪚️ Forms a stopped axial anchor bore in supported cured concrete.
    RotaryHammerAnchorBore { radius:f64,depth:f64,tip_length:f64,max_drill_depth:f64,usable_bit_length:f64,stop_depth:f64,approach:f64,minimum_web:f64,minimum_edge:f64,collar_radius:f64,collar_height:f64,guard_radius:f64,guard_height:f64,body_size:[f64;3],body_offset:[f64;3],datum:[f64;3],table_min:[f64;3],table_max:[f64;3],clamp_min:[f64;3],clamp_max:[f64;3],dust_extraction_confirmed:bool },
}

impl ProcessMeasure {
    /// 🔗️ Returns the second member reference for a two-member operation.
    pub fn lower_input(&self) -> Option<&str> { match self { Self::SpotWeld { lower_input, .. } | Self::BlindRivet { lower_input, .. } | Self::NailGunContact { backing_input: lower_input, .. } => Some(lower_input), _ => None } }
    /// 🔗️ Returns the mutable second member reference for a two-member operation.
    pub fn lower_input_mut(&mut self) -> Option<&mut String> { match self { Self::SpotWeld { lower_input, .. } | Self::BlindRivet { lower_input, .. } | Self::NailGunContact { backing_input: lower_input, .. } => Some(lower_input), _ => None } }
    pub fn kind_slug(&self) -> &'static str {
        match self {
            ProcessMeasure::RoutedPass { .. } => "routedPass",
            ProcessMeasure::Cut { .. } => "cut",
            ProcessMeasure::Drill { .. } => "drill",
            ProcessMeasure::Countersink { .. } => "countersink",
            ProcessMeasure::Attach { .. } => "attach",
            ProcessMeasure::WetCure { .. } => "wetCure",
            ProcessMeasure::ToolChange { .. } => "toolChange",
            ProcessMeasure::VibrateConcrete { .. } => "vibrateConcrete",
            ProcessMeasure::ShearSheet { .. } => "shearSheet",
            ProcessMeasure::AirBend { .. } => "airBend",
            ProcessMeasure::BandSawCurve { .. } => "bandSawCurve",
            ProcessMeasure::AnnularDrill { .. } => "annularDrill",
            ProcessMeasure::ThroughProfile { .. } => "throughProfile",
            ProcessMeasure::PlaceMember { .. } => "placeMember",
            ProcessMeasure::MoveMember { .. } => "moveMember",
            ProcessMeasure::DadoCut { .. } => "dadoCut",
            ProcessMeasure::PlungeGroove { .. } => "plungeGroove",
            ProcessMeasure::ChainBarCrosscut { .. } => "chainBarCrosscut",
            ProcessMeasure::TableRip { .. } => "tableRip",
            ProcessMeasure::ColdSawCrosscut { .. } => "coldSawCrosscut",
            ProcessMeasure::CircularCrosscut { .. } => "circularCrosscut",
            ProcessMeasure::PocketJigDrill { .. } => "pocketJigDrill",
            ProcessMeasure::PalletizeLayer { .. } => "palletizeLayer",
            ProcessMeasure::OrbitalSand { .. } => "orbitalSand",
            ProcessMeasure::ThicknesserPass { .. } => "thicknesserPass",
            ProcessMeasure::JointerPass { .. } => "jointerPass",
            ProcessMeasure::DiamondPowerCrosscut { .. } => "diamondPowerCrosscut",
            ProcessMeasure::AngleGrinderParting { .. } => "angleGrinderParting",
            ProcessMeasure::ForstnerBore { .. } => "forstnerBore",
            ProcessMeasure::SlidingMiter { .. } => "slidingMiter",
            ProcessMeasure::RotaryHammerAnchorBore { .. } => "rotaryHammerAnchorBore",
            ProcessMeasure::NailGunContact { .. } => "nailGunContact",
            ProcessMeasure::CncRouterSlotRoute { .. } => "cncRouterSlotRoute",
            ProcessMeasure::FloorSawCrosscut { .. } => "floorSawCrosscut",
            ProcessMeasure::HollowChiselMortise { .. } => "hollowChiselMortise",
            ProcessMeasure::WallChaserTwinKerf { .. } => "wallChaserTwinKerf",
            ProcessMeasure::ScrewGunDrive { .. } => "screwGunDrive",
            ProcessMeasure::BiscuitJoinerSlot { .. } => "biscuitJoinerSlot",
            ProcessMeasure::CuringCompoundSpray { .. } => "curingCompoundSpray",
            ProcessMeasure::PillarCounterbore { .. } => "pillarCounterbore",
            ProcessMeasure::WallSawPanel { .. } => "wallSawPanel",
            ProcessMeasure::DiamondWireCrosscut { .. } => "diamondWireCrosscut",
            ProcessMeasure::HorizontalBandCrosscut { .. } => "horizontalBandCrosscut",
            ProcessMeasure::TwistDrill { .. } => "twistDrill",
            ProcessMeasure::BlindRivet { .. } => "blindRivet",
            ProcessMeasure::SpotWeld { .. } => "spotWeld",
        }
    }

    pub fn pose(&self) -> Option<&Pose> {
        match self {
            ProcessMeasure::RoutedPass { pose, .. } | ProcessMeasure::Cut { pose, .. } | ProcessMeasure::Drill { pose, .. } | ProcessMeasure::Attach { pose, .. } | ProcessMeasure::WetCure { pose, .. } | ProcessMeasure::ToolChange { pose, .. } | ProcessMeasure::Countersink { pose, .. } | ProcessMeasure::VibrateConcrete { pose, .. } | ProcessMeasure::ShearSheet { pose, .. } | ProcessMeasure::AirBend { pose, .. } | ProcessMeasure::BandSawCurve { pose, .. } | ProcessMeasure::AnnularDrill { pose, .. } | ProcessMeasure::ThroughProfile { pose, .. } | ProcessMeasure::PlaceMember { pose, .. } | ProcessMeasure::SpotWeld { pose, .. } | ProcessMeasure::BlindRivet { pose, .. } | ProcessMeasure::TwistDrill { pose, .. } => Some(pose),
            ProcessMeasure::MoveMember { .. } | ProcessMeasure::DadoCut { .. } | ProcessMeasure::PlungeGroove { .. } | ProcessMeasure::HorizontalBandCrosscut { .. } | ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::DiamondWireCrosscut { .. } | ProcessMeasure::ColdSawCrosscut { .. } | ProcessMeasure::CircularCrosscut { .. } | ProcessMeasure::PocketJigDrill { .. } | ProcessMeasure::PalletizeLayer { .. } | ProcessMeasure::OrbitalSand { .. } | ProcessMeasure::ThicknesserPass { .. } | ProcessMeasure::JointerPass { .. } | ProcessMeasure::DiamondPowerCrosscut { .. } | ProcessMeasure::AngleGrinderParting { .. } | ProcessMeasure::ForstnerBore { .. } | ProcessMeasure::SlidingMiter { .. } | ProcessMeasure::RotaryHammerAnchorBore { .. } | ProcessMeasure::NailGunContact { .. } | ProcessMeasure::CncRouterSlotRoute { .. } | ProcessMeasure::FloorSawCrosscut { .. } | ProcessMeasure::HollowChiselMortise { .. } | ProcessMeasure::WallChaserTwinKerf { .. } | ProcessMeasure::ScrewGunDrive { .. } | ProcessMeasure::BiscuitJoinerSlot { .. } | ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::PillarCounterbore { .. } | ProcessMeasure::WallSawPanel { .. } | ProcessMeasure::TableRip { .. } => None,
        }
    }
}

/// 📏️ Bounds of the centered flat-end cutter swept between the two surveyed endpoints.
pub fn routed_pass_bounds(diameter: f64, depth: f64, path: &[[f64; 2]; 2], pose: &Pose) -> Option<([f64; 3], [f64; 3])> {
    if !diameter.is_finite() || diameter <= 0.0 || !depth.is_finite() || depth <= 0.0 || pose.angle != 0.0
        || !pose.position.iter().chain(&pose.axis).chain(path.iter().flatten()).all(|value| value.is_finite()) {
        return None;
    }
    let distance = (path[1][0] - path[0][0]).hypot(path[1][1] - path[0][1]);
    if !distance.is_finite() || distance <= 0.0 {
        return None;
    }
    let radius = diameter / 2.0;
    let min = [
        pose.position[0] + path[0][0].min(path[1][0]) - radius,
        pose.position[1] + path[0][1].min(path[1][1]) - radius,
        pose.position[2] - depth,
    ];
    let max = [
        pose.position[0] + path[0][0].max(path[1][0]) + radius,
        pose.position[1] + path[0][1].max(path[1][1]) + radius,
        pose.position[2],
    ];
    (0..3).all(|axis| min[axis].is_finite() && max[axis].is_finite() && min[axis] < max[axis]).then_some((min, max))
}

/// 🛤️ Validates the durable route against the original stock before mutation or replay.
pub fn validate_routed_step(stock_id: &str, solid: &WorkingSolid, stock_pose: &Pose, input: &str, measure: &ProcessMeasure) -> Result<(), &'static str> {
    let ProcessMeasure::RoutedPass { diameter, depth, path, pose } = measure else { return Ok(()); };
    if input != stock_id {
        return Err("A routed pass must target the original stock.");
    }
    let WorkingSolid::Box { width, depth: stock_depth, height } = solid else {
        return Err("A routed pass requires rectangular stock.");
    };
    if stock_pose.angle != 0.0 || !stock_pose.position.iter().all(|coordinate| coordinate.is_finite()) {
        return Err("Routed stock must be aligned with the machine bed.");
    }
    let size = [*width, *stock_depth, *height];
    if !size.into_iter().all(|value| value.is_finite() && value > 0.0) {
        return Err("Routed stock must have positive finite dimensions.");
    }
    let (min, max) = routed_pass_bounds(*diameter, *depth, path, pose).ok_or("The routed pass has an invalid cutter, depth, or path.")?;
    let stock_min: [f64; 3] = std::array::from_fn(|axis| stock_pose.position[axis] - size[axis] / 2.0);
    let stock_max: [f64; 3] = std::array::from_fn(|axis| stock_pose.position[axis] + size[axis] / 2.0);
    if (0..3).any(|axis| !stock_min[axis].is_finite() || !stock_max[axis].is_finite() || stock_min[axis] >= stock_max[axis]) {
        return Err("Routed stock bounds are invalid.");
    }
    let level_tolerance = 16.0 * f64::EPSILON * stock_max[2].abs().max(size[2]);
    if (max[2] - stock_max[2]).abs() > level_tolerance || min[2] < stock_min[2] - level_tolerance {
        return Err("The routed pass must start on the stock top and stay within its depth.");
    }
    if (0..2).any(|axis| min[axis] < stock_min[axis] || max[axis] > stock_max[axis]) {
        return Err("The routed cutter footprint extends outside the stock.");
    }
    Ok(())
}

/// 🎞️ One ordered step of the process timeline — ephemeral working-scene counterpart of one
/// `SemioFlowSnapshot` `FlowNode` (see `flow_node_from_process_step`/`process_step_from_flow_node`).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeJsonBorrow)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct ProcessStep {
    pub id: String,
    pub label: String,
    pub input: String,
    #[value(default = "default_true")]
    pub enabled: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<StepOrigin>,
    pub measure: ProcessMeasure,
}

impl Identified<String> for ProcessStep {
    fn id(&self) -> &String {
        &self.id
    }
}

/// 🩹️ Sparse edit for a `ProcessStep` — `None` fields are left untouched.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct ProcessStepPatch {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub measure: Option<ProcessMeasure>,
    /// 🏭️ Outer `Option` = "this patch touches origin"; inner `Option` = the new value (`None` clears it).
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<Option<StepOrigin>>,
}

impl Patchable<ProcessStepPatch> for ProcessStep {
    fn apply_patch(&mut self, patch: &ProcessStepPatch) {
        if let Some(label) = &patch.label {
            self.label = label.clone();
        }
        if let Some(enabled) = patch.enabled {
            self.enabled = enabled;
        }
        if let Some(input) = &patch.input {
            self.input = input.clone();
        }
        if let Some(measure) = &patch.measure {
            self.measure = measure.clone();
        }
        if let Some(origin) = &patch.origin {
            self.origin = origin.clone();
        }
    }
}

/// 🧱️ The full ephemeral working scene: current stock + ordered step timeline, exactly the shape
/// `Process3dSnapshot` used to carry inline before this migration. Lives beside the persisted
/// document — populated at mutation-diff-build time (`process_working_scene_to_snapshot`, the WRITE
/// direction — the only place literal content is in hand) or at fixture-construction time; the READ
/// direction (`process_working_scene_from_snapshot`, resolving a persisted document's composed
/// children back into a working scene) is a documented gap until a real `LinkResolver`/
/// `ChildStoreFactory` seam reaches `ArtifactApp::handle` (checked directly against
/// `🔌️plugin/🦀️.rs`, W1-owned, confirmed still absent as of this wave — see
/// `process_working_scene_from_snapshot`'s own doc comment).
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct ProcessWorkingScene {
    pub stock: Stock,
    pub steps: Vec<ProcessStep>,
}
//#endregion 🔖️WorkingScene
//#endregion 🔖️Document

include!("../../../🚪️io/🪶️sqlite/📸️snapshot/🪆️native-fields/🦀️.rs");
controlled_tagged_variant_field!(WorkingSolid, ProcessMeasure);
