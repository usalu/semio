//! 🪚️ Machine capability recipe vocabulary.

use semio_s_artifact_process_process3d_document_records::{ChainBarFamily, ProfileProcess, StockMaterial};
use semio_framework_value_derive::{FromValue, ToValue};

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

/// 🌉️ Hand-written bare-string wire form for the parameter unit.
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

include!("../../../🚪️io/🪶️sqlite/📸️snapshot/🪆️native-fields/🦀️.rs");
controlled_tagged_variant_field!(DiscOrientation, MeasureRecipe);
