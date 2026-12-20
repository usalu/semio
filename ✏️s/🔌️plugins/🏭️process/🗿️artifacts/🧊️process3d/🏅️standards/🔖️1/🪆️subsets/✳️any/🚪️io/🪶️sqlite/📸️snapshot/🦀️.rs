//! 🏭️ Explicit Process3d parent projection into its authored semantic entities.
pub use crate::snapshot::Process3dSnapshot;
use semio_framework_value::{ValueError,ValueRefusalKind};
use crate::{snapshot::CapabilityRule, snapshot::CatalogText, snapshot::Comparison, snapshot::MeasureRecipe, snapshot::ParameterUnit, snapshot::PlacementQuantity, snapshot::Pose, snapshot::ProcessMeasure, snapshot::RuleOperand, snapshot::RuleSeverity, snapshot::StockQuantity, snapshot::WorkingSolid};
#[path="🔍️rows/🦀️.rs"]
mod rows;
#[path="🏗️ownership/🦀️.rs"]
mod ownership;
#[path="🛂️capability/🦀️.rs"]
mod capability;
use rows::Rows;
use process3d_sqlite_recipes::{recipe, recipe_variant, read_recipe, RecipeRows};
use process3d_sqlite_recipes::measures::read::{read_measure, MeasureReader};
use process3d_sqlite_recipes::columns::*;

impl<'a> RecipeRows<'a> for Rows<'a> {
    fn one(&mut self, table: usize, parent: i64, control: &mut SqliteSnapshotControl<'_>) -> Result<&'a SqliteRow, ValueError> { Rows::one(self, table, parent, control) }
}
impl<'a> MeasureReader<'a> for Rows<'a> {
    fn children(&mut self, table: usize, parent: i64, ordered: bool, control: &mut SqliteSnapshotControl<'_>) -> Result<Vec<&'a SqliteRow>, ValueError> { Rows::children(self, table, parent, ordered, control) }
    fn pose_of(&mut self, parent: i64, control: &mut SqliteSnapshotControl<'_>) -> Result<Pose, ValueError> { read_pose(Rows::one(self, 28, parent, control)?, control) }
    fn solid(&mut self, id: i64, control: &mut SqliteSnapshotControl<'_>) -> Result<WorkingSolid, ValueError> { read_solid(id, self, control) }
    fn route(&mut self, points: &[&'a SqliteRow], c: &mut SqliteSnapshotControl<'_>) -> Result<Vec<[f64; 2]>, ValueError> {
        let mut path = ownership::guarded_collection::<[f64; 2]>(points.len(), c)?;
        for point in points { path.as_mut().push([scalar(point, 3, &ROUTE_POINT, c)?, scalar(point, 4, &ROUTE_POINT, c)?]); }
        Ok(path.take())
    }
}
#[path="🧮️semantic/🦀️.rs"]
mod semantic;
use store::sqlite_snapshot::{
    artifact::{insert_ieee754, read_binary64, Cell, FloatColumn, Projection, Reconstruction},
    SqliteDatabase, SqliteRow, SqliteSnapshotControl, SqliteSnapshotPhase,
};
const SQL: &str = semio_s_artifact_process_process3d_snapshot_sources::SQLITE;
const TABLES: &[(&str, usize)] = &[
    ("process3_document", 3),
    ("process3_stock_pose", 23),
    ("process3_stock_payload", 5),
    ("process3_stock_payload_pose", 23),
    ("process3_solid", 2),
    ("process3_solid_box", 11),
    ("process3_solid_cylinder", 8),
    ("process3_solid_sphere", 5),
    ("process3_solid_imported_mesh", 3),
    ("process3_solid_imported_solid", 3),
    ("process3_solid_reference", 3),
    ("process3_stock_payload_solid", 3),
    ("process3_machine", 10),
    ("process3_capability", 16),
    ("process3_recipe_disc_cut", 6),
    ("process3_recipe_blade_cut", 5),
    ("process3_recipe_pocket_cut", 4),
    ("process3_recipe_bore_drill", 4),
    ("process3_recipe_cylinder_attach", 4),
    ("process3_recipe_box_attach", 5),
    ("process3_parameter", 19),
    ("process3_rule", 14),
    ("process3_step", 7),
    ("process3_step_origin", 4),
    ("process3_measure", 3),
    ("process3_measure_cut", 3),
    ("process3_measure_drill", 8),
    ("process3_measure_attach", 3),
    ("process3_measure_pose", 23),
    ("process3_stock_solid_child", 7),
    ("process3_steps_child", 7),
    ("process3_tool_solid_child", 8),
    ("process3_recipe_slot_cut", 5),
    ("process3_recipe_sphere_cut", 3),
    ("process3_recipe_sphere_attach", 3),
    ("process3_rule_operand", 5),
    ("process3_rule_operand_constant", 5),
    ("process3_measure_wet_cure", 11),
    ("process3_recipe_wet_cure", 5),
    ("process3_recipe_routed_pass", 4),
    ("process3_measure_routed_pass", 8),
    ("process3_routed_point", 9),
    ("process3_solid_frustum", 11),
    ("process3_recipe_countersink_cut", 6),
    ("process3_recipe_tool_change", 7),
    ("process3_measure_tool_change", 17),
    ("process3_measure_countersink", 11),
    ("process3_recipe_vibrate_concrete", 7),
    ("process3_measure_vibrate_concrete", 17),
    ("process3_recipe_shear_sheet", 6),
    ("process3_measure_shear_sheet", 14),
    ("process3_recipe_air_bend", 9),
    ("process3_measure_air_bend", 23),
    ("process3_recipe_band_saw_curve", 7),
    ("process3_measure_band_saw_curve", 35),
    ("process3_recipe_annular_drill", 6),
    ("process3_measure_annular_drill", 12),
    ("process3_recipe_through_profile", 10),
    ("process3_measure_through_profile", 34),
    ("process3_measure_place_member", 12),
    ("process3_measure_spot_weld", 24),
    ("process3_recipe_spot_weld", 9),
    ("process3_measure_blind_rivet", 42),
    ("process3_recipe_blind_rivet", 15),
    ("process3_measure_twist_drill", 25),
    ("process3_recipe_twist_drill", 11),
    ("process3_measure_move_member", 11),
    ("process3_measure_dado_cut", 26),
    ("process3_recipe_dado_cut", 7),
    ("process3_measure_plunge_groove", 35),
    ("process3_recipe_plunge_groove", 7),
    ("process3_measure_horizontal_band_crosscut", 26),
    ("process3_recipe_horizontal_band_crosscut", 9),
    ("process3_measure_chain_bar_crosscut", 51),
    ("process3_recipe_chain_bar_crosscut", 16),
    ("process3_measure_diamond_wire_crosscut", 53),
    ("process3_recipe_diamond_wire_crosscut", 18),
    ("process3_measure_cold_saw_crosscut", 83),
    ("process3_recipe_cold_saw_crosscut", 28),
    ("process3_measure_table_rip", 71),
    ("process3_recipe_table_rip", 21),
    ("process3_measure_circular_crosscut", 74),
    ("process3_recipe_circular_crosscut", 23),
    ("process3_measure_sliding_miter", 98),
    ("process3_recipe_sliding_miter", 29),
    ("process3_measure_thicknesser_pass", 62),
    ("process3_recipe_thicknesser_pass", 19),
    ("process3_measure_jointer_pass", 62),
    ("process3_recipe_jointer_pass", 18),
    ("process3_measure_orbital_sand", 77),
    ("process3_recipe_orbital_sand", 14),
    ("process3_measure_pocket_jig_drill", 65),
    ("process3_recipe_pocket_jig_drill", 20),
    ("process3_measure_wall_saw_panel", 125),
    ("process3_recipe_wall_saw_panel", 23),
    ("process3_measure_diamond_power_crosscut", 116),
    ("process3_recipe_diamond_power_crosscut", 25),
    ("process3_measure_palletize_layer", 76),
    ("process3_recipe_palletize_layer", 19),
    ("process3_measure_forstner_bore", 44),
    ("process3_recipe_forstner_bore", 13),
    ("process3_measure_angle_grinder_parting", 92),
    ("process3_recipe_angle_grinder_parting", 29),
    ("process3_measure_biscuit_joiner_slot", 50),
    ("process3_recipe_biscuit_joiner_slot", 15),
    ("process3_measure_pillar_counterbore", 83),
    ("process3_recipe_pillar_counterbore", 14),
    ("process3_measure_wall_chaser_twin_kerf", 89),
    ("process3_recipe_wall_chaser_twin_kerf", 28),
    ("process3_measure_hollow_chisel_mortise", 122),
    ("process3_recipe_hollow_chisel_mortise", 21),
    ("process3_measure_curing_compound_spray", 54),
    ("process3_recipe_curing_compound_spray", 16),
    ("process3_measure_floor_saw_crosscut", 98),
    ("process3_recipe_floor_saw_crosscut", 23),
    ("process3_measure_screw_gun_drive", 128),
    ("process3_recipe_screw_gun_drive", 29),
    ("process3_measure_cnc_router_slot_route", 111),
    ("process3_recipe_cnc_router_slot_route", 23),
    ("process3_measure_nail_gun_contact", 140),
    ("process3_recipe_nail_gun_contact", 32),
    ("process3_measure_rotary_hammer_anchor_bore", 105),
    ("process3_recipe_rotary_hammer_anchor_bore", 21),
];
const ROUTED_RECIPE_TABLE: usize = 39;
use process3d_sqlite_recipes::measures::{ROUTED_MEASURE_TABLE, ROUTED_POINT_TABLE};
fn columns(table: usize) -> &'static [FloatColumn] {
    match table {
        1 | 3 | 28 | 52 => &POSE,
        5 | 37 | 42 | 46 | 56 | 59 => &THREE,
        6 | 26 | ROUTED_MEASURE_TABLE => &TWO,
        ROUTED_POINT_TABLE => &ROUTE_POINT,
        45 | 48 => &FIVE,
        50 => &FOUR,
        54 => &ELEVEN,
        58 => &PROFILE,
        60 => &SPOT,
        62 => &RIVET,
        64 => &TWIST,
        66 => &THREE,
        67 => &DADO,
        69 => &GROOVE,
        71 => &HORIZONTAL_BAND,
        73 => &CHAIN_BAR,
        95 => &DIAMOND_POWER_CROSSCUT,
        89 => &ORBITAL_SAND,
        81 => &CIRCULAR_CROSSCUT,
        91 => &POCKET_JIG_DRILL,
        93 => &WALL_SAW_PANEL,
        97 => &PALLETIZE_LAYER,
        101 => &ANGLE_GRINDER_PARTING,
        103 => &BISCUIT_JOINER_SLOT,
        105 => &PILLAR_COUNTERBORE,
        107 => &WALL_CHASER_TWIN_KERF,
        109 => &HOLLOW_CHISEL_MORTISE,
        111 => &CURING_COMPOUND_SPRAY,
        113 => &FLOOR_SAW_CROSSCUT,
        115 => &SCREW_GUN_DRIVE,
        117 => &CNC_ROUTER_SLOT_ROUTE,
        119 => &NAIL_GUN_CONTACT,
        121 => &ROTARY_HAMMER_ANCHOR_BORE,
        99 => &FORSTNER_BORE,
        83 => &SLIDING_MITER,
        85 => &THICKNESSER_PASS,
        87 => &JOINTER_PASS,
        75 => &DIAMOND_WIRE,
        79 => &TABLE_RIP,
        77 => &COLD_SAW,
        7 | 36 => &ONE,
        13 => &CAPABILITY,
        20 => &PARAMETER,
        21 => &RULE,
        _ => &[],
    }
}
fn ordinal(value: usize) -> Result<i64, ValueError> {
    i64::try_from(value).map_err(|_|ValueError::new(ValueRefusalKind::WorkLimit,"Process3d ordinal overflow"))
}
fn optional(value: &Option<String>) -> Cell<'_> {
    value.as_deref().map(Cell::Text).unwrap_or(Cell::Null)
}
fn operand_variant(value: &RuleOperand) -> &'static str {
    match value {
        RuleOperand::Stock { .. } => "stock",
        RuleOperand::Parameter { .. } => "parameter",
        RuleOperand::Placement { .. } => "placement",
        RuleOperand::Constant { .. } => "constant",
    }
}
fn placement_quantity(value: PlacementQuantity) -> &'static str {
    match value {
        PlacementQuantity::EdgeDistance => "edgeDistance",
    }
}
fn unit_name(value: ParameterUnit) -> &'static str {
    match value {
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
    }
}
fn comparison_name(value: Comparison) -> &'static str {
    match value {
        Comparison::AtLeast => "atLeast",
        Comparison::AtMost => "atMost",
    }
}
fn severity_name(value: RuleSeverity) -> &'static str {
    match value {
        RuleSeverity::Error => "error",
        RuleSeverity::Warning => "warning",
    }
}
fn quantity(value: StockQuantity) -> &'static str {
    match value {
        StockQuantity::Width => "width",
        StockQuantity::Depth => "depth",
        StockQuantity::Height => "height",
        StockQuantity::MaxDimension => "maxDimension",
        StockQuantity::MinDimension => "minDimension",
    }
}
pub(super) fn forecast(value: &Process3dSnapshot, c: &mut SqliteSnapshotControl<'_>, phase: SqliteSnapshotPhase) -> Result<usize, ValueError> {
    c.checkpoint(phase, 0, 0)?;
    let limits = c.limits();
    let columns = TABLES.iter().map(|&(_, width)| width).max().unwrap_or_default();
    if limits.max_tables < TABLES.len() || limits.max_columns < columns || SQL.len() + TABLES.iter().map(|(name, _)| name.len()).sum::<usize>() > limits.max_schema_bytes {
        return Err(ValueError::new(ValueRefusalKind::OwnershipLimit,"Process3d schema limit"));
    }
    let mut total = 9usize;
    let mut units = 0usize;
    let mut add = |count: usize| {
        total = total.checked_add(count).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Process3d row count overflow"))?;
        c.check_rows(total)?;
        units = units.checked_add(1).ok_or_else(||ValueError::new(ValueRefusalKind::WorkLimit,"Process3d forecast work overflow"))?;
        if units % 256 == 0 {
            c.checkpoint(phase, units, 0)?;
        }
        Ok::<(), ValueError>(())
    };
    add(value.tool_solids.len())?;
    for machine in &value.workshop.machines {
        add(1)?;
        for capability in &machine.capabilities {
            add(2)?;
            add(capability.parameters.len())?;
            for rule in &capability.rules {
                add(3)?;
                add(usize::from(matches!(rule.left, RuleOperand::Constant { .. })) + usize::from(matches!(rule.right, RuleOperand::Constant { .. })))?;
            }
        }
    }
    for step in &value.step_payloads {
        add(4)?;
        add(usize::from(step.origin.is_some()))?;
        if matches!(&step.measure, ProcessMeasure::Cut { .. } | ProcessMeasure::Attach { .. }) { add(2)?; }
        if let ProcessMeasure::RoutedPass { path, .. } = &step.measure { add(path.len())?; }
    }
    c.checkpoint(phase, units, units)?;
    Ok(total)
}
fn put(out: &mut Projection<'_, '_>, table: usize, cells: &[Cell<'_>]) -> Result<i64, ValueError> {
    if columns(table).is_empty() {
        out.insert(TABLES[table].0, cells)
    } else {
        insert_ieee754(out, TABLES[table].0, cells, columns(table))
    }
}
struct MeasureWriterImpl<'a,'b,'c>(&'a mut Projection<'b,'c>);
impl process3d_sqlite_recipes::measures::MeasureWriter for MeasureWriterImpl<'_,'_,'_> {
 fn put(&mut self,table:usize,cells:&[Cell<'_>])->Result<i64,ValueError>{put(self.0,table,cells)}
 fn solid(&mut self,value:&WorkingSolid)->Result<i64,ValueError>{solid(self.0,value)}
}
fn pose(out: &mut Projection<'_, '_>, table: usize, owner: i64, value: &Pose) -> Result<(), ValueError> {
    put(out, table, &[Cell::Integer(owner), Cell::Real(value.position[0]), Cell::Real(value.position[1]), Cell::Real(value.position[2]), Cell::Real(value.axis[0]), Cell::Real(value.axis[1]), Cell::Real(value.axis[2]), Cell::Real(value.angle)])?;
    Ok(())
}
fn child<S>(out: &mut Projection<'_, '_>, table: usize, owner: i64, value: &store::os_store::artifact_child::ArtifactChild<S>, order: Option<usize>) -> Result<(), ValueError> {
    let target = &value.target;
    let fields = [Cell::Text(&value.child_id), Cell::Text(&target.artifact_id), Cell::Text(&target.dialect.artifact_kind), Cell::Text(&target.dialect.standard), Cell::Text(&target.dialect.subset)];
    match order {
        None => {
            put(out, table, &[Cell::Integer(owner), fields[0], fields[1], fields[2], fields[3], fields[4]])?;
        }
        Some(order) => {
            put(out, table, &[Cell::Integer(owner), Cell::Integer(ordinal(order)?), fields[0], fields[1], fields[2], fields[3], fields[4]])?;
        }
    }
    Ok(())
}
fn solid(out: &mut Projection<'_, '_>, value: &WorkingSolid) -> Result<i64, ValueError> {
    let variant = match value {
        WorkingSolid::Box { .. } => "box",
        WorkingSolid::Cylinder { .. } => "cylinder",
        WorkingSolid::Frustum { .. } => "frustum",
        WorkingSolid::Sphere { .. } => "sphere",
        WorkingSolid::ImportedMesh { .. } => "importedMesh",
        WorkingSolid::ImportedSolid { .. } => "importedSolid",
        WorkingSolid::Reference { .. } => "reference",
    };
    let id = put(out, 4, &[Cell::Text(variant)])?;
    match value {
        WorkingSolid::Box { width, depth, height } => {
            put(out, 5, &[Cell::Integer(id), Cell::Real(*width), Cell::Real(*depth), Cell::Real(*height)])?;
        }
        WorkingSolid::Cylinder { radius, height } => {
            put(out, 6, &[Cell::Integer(id), Cell::Real(*radius), Cell::Real(*height)])?;
        }
        WorkingSolid::Frustum { bottom_radius, top_radius, height } => {
            put(out, 42, &[Cell::Integer(id), Cell::Real(*bottom_radius), Cell::Real(*top_radius), Cell::Real(*height)])?;
        }
        WorkingSolid::Sphere { radius } => {
            put(out, 7, &[Cell::Integer(id), Cell::Real(*radius)])?;
        }
        WorkingSolid::ImportedMesh { mesh_url } => {
            put(out, 8, &[Cell::Integer(id), Cell::Text(mesh_url)])?;
        }
        WorkingSolid::ImportedSolid { brep_pack } => {
            put(out, 9, &[Cell::Integer(id), Cell::Text(brep_pack)])?;
        }
        WorkingSolid::Reference { reference_id } => {
            put(out, 10, &[Cell::Integer(id), Cell::Text(reference_id)])?;
        }
    }
    Ok(id)
}
fn operand(out: &mut Projection<'_, '_>, rule: i64, order: usize, value: &RuleOperand) -> Result<(), ValueError> {
    let name = match value {
        RuleOperand::Stock { quantity: stock } => quantity(*stock),
        RuleOperand::Parameter { id } => id.as_str(),
        RuleOperand::Placement { quantity } => placement_quantity(*quantity),
        RuleOperand::Constant { .. } => "",
    };
    let id = put(out, 35, &[Cell::Integer(rule), Cell::Integer(ordinal(order)?), Cell::Text(operand_variant(value)), Cell::Text(name)])?;
    if let RuleOperand::Constant { value } = value {
        put(out, 36, &[Cell::Integer(id), Cell::Real(*value)])?;
    }
    Ok(())
}
pub(super) fn project(value: &Process3dSnapshot, c: &mut SqliteSnapshotControl<'_>) -> Result<SqliteDatabase, ValueError> {
    let total = forecast(value, c, SqliteSnapshotPhase::ProjectSnapshot)?;
    let mut out = Projection::new(SQL, c)?;
    let doc = put(&mut out, 0, &[Cell::Text(&value.stock_id), Cell::Text(&value.stock_label)])?;
    pose(&mut out, 1, doc, &value.stock_pose)?;
    let stock = put(&mut out, 2, &[Cell::Integer(doc), Cell::Text(&value.stock_payload.id), Cell::Text(&value.stock_payload.label), value.stock_payload.material.map_or(Cell::Null, |material| Cell::Text(material.key()))])?;
    pose(&mut out, 3, stock, &value.stock_payload.pose)?;
    let stock_solid = solid(&mut out, &value.stock_payload.solid)?;
    put(&mut out, 11, &[Cell::Integer(stock), Cell::Integer(stock_solid)])?;
    child(&mut out, 29, doc, &value.stock_solid, None)?;
    child(&mut out, 30, doc, &value.steps, None)?;
    for (order, machine) in value.workshop.machines.iter().enumerate() {
        let id = put(&mut out, 12, &[Cell::Integer(doc), Cell::Integer(ordinal(order)?), Cell::Text(&machine.id), Cell::Text(&machine.label.en), Cell::Text(&machine.label.de), Cell::Text(&machine.description.en), Cell::Text(&machine.description.de), Cell::Text(&machine.icon_id), optional(&machine.catalog_id)])?;
        for (order, capability) in machine.capabilities.iter().enumerate() {
            let cap = put(&mut out, 13, &[Cell::Integer(id), Cell::Integer(ordinal(order)?), Cell::Text(&capability.id), Cell::Text(&capability.label.en), Cell::Text(&capability.label.de), Cell::Text(&capability.description.en), Cell::Text(&capability.description.de), Cell::Text(&capability.icon_id), Cell::Text(recipe_variant(&capability.recipe)), Cell::Real(capability.duration.setup_seconds), Cell::Real(capability.duration.seconds_per_cubic_meter)])?;
            recipe(cap, &capability.recipe, |table, cells| put(&mut out, table, cells))?;
            for (order, parameter) in capability.parameters.iter().enumerate() {
                put(&mut out, 20, &[Cell::Integer(cap), Cell::Integer(ordinal(order)?), Cell::Text(&parameter.id), Cell::Text(&parameter.label.en), Cell::Text(&parameter.label.de), Cell::Real(parameter.value), Cell::Text(unit_name(parameter.unit)), Cell::Real(parameter.min), Cell::Real(parameter.max), Cell::Real(parameter.step)])?;
            }
            for (order, rule) in capability.rules.iter().enumerate() {
                let id = put(&mut out, 21, &[Cell::Integer(cap), Cell::Integer(ordinal(order)?), Cell::Text(&rule.id), Cell::Text(comparison_name(rule.comparison)), Cell::Text(severity_name(rule.severity)), Cell::Real(rule.factor), Cell::Real(rule.margin), Cell::Text(&rule.message.en), Cell::Text(&rule.message.de)])?;
                operand(&mut out, id, 0, &rule.left)?;
                operand(&mut out, id, 1, &rule.right)?;
            }
        }
        out.checkpoint_total(total)?;
    }
    for (order, step) in value.step_payloads.iter().enumerate() {
        let id = put(&mut out, 22, &[Cell::Integer(doc), Cell::Integer(ordinal(order)?), Cell::Text(&step.id), Cell::Text(&step.label), Cell::Text(&step.input), Cell::Integer(i64::from(step.enabled))])?;
        if let Some(origin) = &step.origin {
            put(&mut out, 23, &[Cell::Integer(id), Cell::Text(&origin.machine_id), Cell::Text(&origin.capability_id)])?;
        }
        let measure = put(&mut out, 24, &[Cell::Integer(id), Cell::Text(step.measure.kind_slug())])?;
        if let Some(pose_value)=step.measure.pose() {pose(&mut out, 28, measure, pose_value)?;}
        process3d_sqlite_recipes::measures::write_measure(&mut MeasureWriterImpl(&mut out),measure,&step.measure)?;
        out.checkpoint_total(total)?;
    }
    for (order, tool) in value.tool_solids.iter().enumerate() {
        child(&mut out, 31, doc, tool, Some(order))?;
    }
    out.checkpoint_total(total)?;
    out.finish()
}

fn text(row: &SqliteRow, index: usize, c: &mut SqliteSnapshotControl<'_>) -> Result<String, ValueError> {
    Reconstruction::new(c)?.text(row.text(index)?)
}
fn read_pose(row: &SqliteRow, c: &mut SqliteSnapshotControl<'_>) -> Result<Pose, ValueError> {
    let mut scalar = |index| {
        Reconstruction::new(c)?.scalar()?;
        read_binary64(row, index, &POSE)
    };
    Ok(Pose { position: [scalar(2)?, scalar(3)?, scalar(4)?], axis: [scalar(5)?, scalar(6)?, scalar(7)?], angle: scalar(8)? })
}
fn scalar(row: &SqliteRow, index: usize, fields: &[FloatColumn], c: &mut SqliteSnapshotControl<'_>) -> Result<f64, ValueError> {
    Reconstruction::new(c)?.scalar()?;
    read_binary64(row, index, fields)
}
fn read_solid(id: i64, rows: &mut Rows<'_>, c: &mut SqliteSnapshotControl<'_>) -> Result<WorkingSolid, ValueError> {
    let root = rows.row(4, id, c)?;
    Ok(match root.text(1)? {
        "box" => {
            let row = rows.one(5, id, c)?;
            WorkingSolid::Box { width: scalar(row, 2, &THREE, c)?, depth: scalar(row, 3, &THREE, c)?, height: scalar(row, 4, &THREE, c)? }
        }
        "cylinder" => {
            let row = rows.one(6, id, c)?;
            WorkingSolid::Cylinder { radius: scalar(row, 2, &TWO, c)?, height: scalar(row, 3, &TWO, c)? }
        }
        "frustum" => {
            let row = rows.one(42, id, c)?;
            WorkingSolid::Frustum { bottom_radius: scalar(row, 2, &THREE, c)?, top_radius: scalar(row, 3, &THREE, c)?, height: scalar(row, 4, &THREE, c)? }
        }
        "sphere" => {
            let row = rows.one(7, id, c)?;
            WorkingSolid::Sphere { radius: scalar(row, 2, &ONE, c)? }
        }
        "importedMesh" => WorkingSolid::ImportedMesh { mesh_url: text(rows.one(8, id, c)?, 2, c)? },
        "importedSolid" => WorkingSolid::ImportedSolid { brep_pack: text(rows.one(9, id, c)?, 2, c)? },
        "reference" => WorkingSolid::Reference { reference_id: text(rows.one(10, id, c)?, 2, c)? },
        _ => return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Process3d unknown working solid")),
    })
}
fn read_quantity(value: &str) -> Result<StockQuantity, ValueError> {
    match value {
        "width" => Ok(StockQuantity::Width),
        "depth" => Ok(StockQuantity::Depth),
        "height" => Ok(StockQuantity::Height),
        "maxDimension" => Ok(StockQuantity::MaxDimension),
        "minDimension" => Ok(StockQuantity::MinDimension),
        _ => Err(ValueError::new(ValueRefusalKind::InvalidValue,"Process3d unknown stock quantity")),
    }
}
fn read_operand(row: &SqliteRow, rows: &mut Rows<'_>, c: &mut SqliteSnapshotControl<'_>) -> Result<RuleOperand, ValueError> {
    Ok(match row.text(3)? {
        "stock" => RuleOperand::Stock { quantity: read_quantity(row.text(4)?)? },
        "parameter" => RuleOperand::Parameter { id: text(row, 4, c)? },
        "placement" => RuleOperand::Placement { quantity: read_placement_quantity(row.text(4)?)? },
        "constant" => RuleOperand::Constant { value: scalar(rows.one(36, row.rowid, c)?, 2, &ONE, c)? },
        _ => return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Process3d unknown rule operand")),
    })
}
fn read_placement_quantity(value: &str) -> Result<PlacementQuantity, ValueError> {
    match value {
        "edgeDistance" => Ok(PlacementQuantity::EdgeDistance),
        _ => Err(ValueError::new(ValueRefusalKind::InvalidValue,"Process3d unknown placement quantity")),
    }
}
fn read_unit(value: &str) -> Result<ParameterUnit, ValueError> {
    match value {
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
        _ => Err(ValueError::new(ValueRefusalKind::InvalidValue,"Process3d unknown parameter unit")),
    }
}
fn read_comparison(value: &str) -> Result<Comparison, ValueError> {
    match value {
        "atLeast" => Ok(Comparison::AtLeast),
        "atMost" => Ok(Comparison::AtMost),
        _ => Err(ValueError::new(ValueRefusalKind::InvalidValue,"Process3d unknown rule comparison")),
    }
}
fn read_severity(value: &str) -> Result<RuleSeverity, ValueError> {
    match value {
        "error" => Ok(RuleSeverity::Error),
        "warning" => Ok(RuleSeverity::Warning),
        _ => Err(ValueError::new(ValueRefusalKind::InvalidValue,"Process3d unknown rule severity")),
    }
}
fn read_text(row: &SqliteRow, english: usize, c: &mut SqliteSnapshotControl<'_>) -> Result<CatalogText, ValueError> {
    Ok(CatalogText { en: text(row, english, c)?, de: text(row, english + 1, c)? })
}
fn read_child<S>(row: &SqliteRow, ordered: bool, subset: &str, c: &mut SqliteSnapshotControl<'_>) -> Result<store::os_store::artifact_child::ArtifactChild<S>, ValueError> {
    let offset = usize::from(ordered);
    if row.text(4 + offset)? != "s.stdio.semio" || row.text(5 + offset)? != "v1" || row.text(6 + offset)? != subset {
        return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Process3d child dialect"));
    }
    Ok(store::os_store::artifact_child::ArtifactChild::new(
        text(row, 2 + offset, c)?,
        semio_framework_artifact_reference::ArtifactRef { artifact_id: text(row, 3 + offset, c)?, dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: text(row, 4 + offset, c)?, standard: text(row, 5 + offset, c)?, subset: text(row, 6 + offset, c)? } },
    ))
}
pub(super) fn reconstruct(database: &SqliteDatabase, c: &mut SqliteSnapshotControl<'_>) -> Result<Process3dSnapshot, ValueError> {
    let mut rows = Rows::new(database, c)?;
    let document = database.table(TABLES[0].0)?.single_row()?;
    rows.row(0, document.rowid, c)?;
    let stock_id = ownership::field(text(document, 1, c)?);
    let stock_label = ownership::field(text(document, 2, c)?);
    let stock_pose = read_pose(rows.one(1, document.rowid, c)?, c)?;
    let stock = rows.one(2, document.rowid, c)?;
    let id = ownership::field(text(stock, 2, c)?);
    let label = ownership::field(text(stock, 3, c)?);
    let pose = read_pose(rows.one(3, stock.rowid, c)?, c)?;
    let solid_id = rows.one(11, stock.rowid, c)?.integer(2)?;
    let material = stock.optional_text(4)?.map(|key| crate::snapshot::StockMaterial::from_key(key)
        .ok_or_else(|| ValueError::new(ValueRefusalKind::InvalidValue, "unknown stock material"))).transpose()?;
    let stock_payload = ownership::field(crate::snapshot::Stock { id: id.take(), label: label.take(), pose, material, solid: read_solid(solid_id, &mut rows, c)? });
    let machines_rows = rows.children(12, document.rowid, true, c)?;
    let mut machines = ownership::guarded_collection::<crate::snapshot::WorkshopMachine>(machines_rows.len(), c)?;
    for machine in machines_rows {
        let id = ownership::field(text(machine, 3, c)?);
        let label = ownership::field(read_text(machine, 4, c)?);
        let description = ownership::field(read_text(machine, 6, c)?);
        let icon_id = ownership::field(text(machine, 8, c)?);
        let catalog_id = ownership::optional(machine.optional_text(9)?.map(|value| Reconstruction::new(c)?.text(value)).transpose()?);
        let capabilities_rows = rows.children(13, machine.rowid, true, c)?;
        let mut capabilities = ownership::guarded_collection::<crate::snapshot::Capability>(capabilities_rows.len(), c)?;
        for capability in capabilities_rows {
            let id = ownership::field(text(capability, 3, c)?);
            let label = ownership::field(read_text(capability, 4, c)?);
            let description = ownership::field(read_text(capability, 6, c)?);
            let icon_id = ownership::field(text(capability, 8, c)?);
            let recipe = ownership::field(read_recipe(capability.text(9)?, capability.rowid, &mut rows, c)?);
            let duration = ownership::field(crate::snapshot::CapabilityDuration { setup_seconds: scalar(capability, 10, &CAPABILITY, c)?, seconds_per_cubic_meter: scalar(capability, 11, &CAPABILITY, c)? });
            let parameters_rows = rows.children(20, capability.rowid, true, c)?;
            let mut parameters = ownership::guarded_collection::<crate::snapshot::CapabilityParameter>(parameters_rows.len(), c)?;
            for row in parameters_rows {
                parameters.as_mut().push(crate::snapshot::CapabilityParameter { id: text(row, 3, c)?, label: read_text(row, 4, c)?, value: scalar(row, 6, &PARAMETER, c)?, unit: read_unit(row.text(7)?)?, min: scalar(row, 8, &PARAMETER, c)?, max: scalar(row, 9, &PARAMETER, c)?, step: scalar(row, 10, &PARAMETER, c)? });
            }
            let rule_rows = rows.children(21, capability.rowid, true, c)?;
            let mut rules = ownership::guarded_collection::<CapabilityRule>(rule_rows.len(), c)?;
            for row in rule_rows {
                let operands = rows.children(35, row.rowid, true, c)?;
                let [left, right] = operands[..] else {
                    return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Process3d rule needs exactly two operands"));
                };
                let left = ownership::field(read_operand(left, &mut rows, c)?);
                let right = ownership::field(read_operand(right, &mut rows, c)?);
                rules.as_mut().push(CapabilityRule {
                    id: text(row, 3, c)?,
                    left: left.take(),
                    comparison: read_comparison(row.text(4)?)?,
                    right: right.take(),
                    factor: scalar(row, 6, &RULE, c)?,
                    margin: scalar(row, 7, &RULE, c)?,
                    severity: read_severity(row.text(5)?)?,
                    message: read_text(row, 8, c)?,
                });
            }
            capabilities.as_mut().push(crate::snapshot::Capability { id: id.take(), label: label.take(), description: description.take(), icon_id: icon_id.take(), recipe: recipe.take(), parameters: parameters.take(), rules: rules.take(), duration: duration.take() });
        }
        machines.as_mut().push(crate::snapshot::WorkshopMachine { id: id.take(), label: label.take(), description: description.take(), icon_id: icon_id.take(), catalog_id: catalog_id.take(), capabilities: capabilities.take() });
    }
    let step_payloads_rows = rows.children(22, document.rowid, true, c)?;
    let mut step_payloads = ownership::guarded_collection::<crate::snapshot::ProcessStep>(step_payloads_rows.len(), c)?;
    for step in step_payloads_rows {
        let id = ownership::field(text(step, 3, c)?);
        let label = ownership::field(text(step, 4, c)?);
        let input = ownership::field(text(step, 5, c)?);
        Reconstruction::new(c)?.scalar()?;
        let enabled = match step.integer(6)? {
            0 => false,
            1 => true,
            _ => return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Process3d invalid enabled boolean")),
        };
        let origins = rows.children(23, step.rowid, false, c)?;
        let origin = ownership::optional(origins.first().map(|row| Ok::<_, ValueError>(crate::snapshot::StepOrigin { machine_id: text(row, 2, c)?, capability_id: text(row, 3, c)? })).transpose()?);
        let measure = read_measure(rows.one(24, step.rowid, c)?, &mut rows, c)?;
        step_payloads.as_mut().push(crate::snapshot::ProcessStep { id: id.take(), label: label.take(), input: input.take(), enabled, origin: origin.take(), measure });
    }
    let stock_solid = ownership::field(read_child(rows.one(29, document.rowid, c)?, false, "brep", c)?);
    let steps = ownership::field(read_child(rows.one(30, document.rowid, c)?, false, "flow", c)?);
    let tool_solids_rows = rows.children(31, document.rowid, true, c)?;
    let mut tool_solids = ownership::guarded_collection::<store::os_store::artifact_child::ArtifactChild<semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot>>(tool_solids_rows.len(), c)?;
    for row in tool_solids_rows {
        tool_solids.as_mut().push(read_child(row, true, "brep", c)?);
    }
    rows.finish()?;
    let owner = ownership::guarded(Process3dSnapshot { workshop: crate::snapshot::Workshop { machines: machines.take() }, stock_id: stock_id.take(), stock_label: stock_label.take(), stock_pose, stock_payload: stock_payload.take(), stock_solid: stock_solid.take(), steps: steps.take(), step_payloads: step_payloads.take(), tool_solids: tool_solids.take() });
    Reconstruction::new(c)?.checkpoint()?;
    Ok(owner.take())
}


