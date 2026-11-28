//! 🦴️ Entity table rows of the structural model: supports and loads stand under the member they act on, a load case is a library entry the loads refer to. The rows read and write the authored parameters only; whether a
//! location lies inside its member is decided by the mutations. See [`super`].
use crate::editor::bim::entities::*;
use semio_s_artifact_bim_model_authored::editor::bim::entities::field_codecs::{first, number, parse_number, parse_text};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::{create_load, create_load_case, create_support, delete_load, delete_load_case, delete_support, set_load, set_load_case, set_support};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Point3;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{member_exists, LoadCase, ModelSnapshot, Restraints, StructuralLoad, StructuralLocation, StructuralSupport};
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_viewer::editor::bim::entities::create_rows::Created;
use semio_s_artifact_bim_model_viewer::editor::bim::entities::row_types::{EntityKind, FieldRow};

//#region 🔖️Codecs
const AXES: [&str; 6] = ["x", "y", "z", "rx", "ry", "rz"];

fn location_text(location: &StructuralLocation) -> String {
    match location {
        StructuralLocation::Point { station } => format!("point {}", number(*station)),
        StructuralLocation::Line { start, end } => format!("line {} {}", number(*start), number(*end)),
        StructuralLocation::Area => "area".to_string(),
    }
}

fn parse_structural_location(text: &str) -> Option<StructuralLocation> {
    let mut words = text.split_whitespace();
    let kind = words.next()?.to_lowercase();
    let numbers = words.map(parse_number).collect::<Option<Vec<f64>>>()?;
    match (kind.as_str(), numbers.as_slice()) {
        ("point", [station]) => Some(StructuralLocation::Point { station: *station }),
        ("line", [start, end]) => Some(StructuralLocation::Line { start: *start, end: *end }),
        ("area", []) => Some(StructuralLocation::Area),
        _ => None,
    }
}

fn vector_text(vector: &Point3) -> String {
    format!("{}, {}, {}", number(vector.x), number(vector.y), number(vector.z))
}

fn parse_vector(text: &str) -> Option<Point3> {
    let parts = text.split(',').map(|part| parse_number(part.trim())).collect::<Option<Vec<f64>>>()?;
    match parts.as_slice() {
        [x, y, z] => Some(Point3 { x: *x, y: *y, z: *z }),
        _ => None,
    }
}

fn restraints_text(restraints: &Restraints) -> String {
    [restraints.x, restraints.y, restraints.z, restraints.rx, restraints.ry, restraints.rz].iter().zip(AXES).filter(|(held, _)| **held).map(|(_, axis)| axis).collect::<Vec<_>>().join(" ")
}

fn parse_restraints(text: &str) -> Option<Restraints> {
    let words: Vec<String> = text.split(|c: char| c.is_whitespace() || c == ',').filter(|word| !word.is_empty()).map(str::to_lowercase).collect();
    if words.is_empty() || words.iter().any(|word| !AXES.contains(&word.as_str())) {
        return None;
    }
    let held = |axis: &str| words.iter().any(|word| word == axis);
    Some(Restraints { x: held("x"), y: held("y"), z: held("z"), rx: held("rx"), ry: held("ry"), rz: held("rz") })
}

fn load_case_choices(snapshot: &ModelSnapshot, _: &BimLabels) -> Vec<(String, String)> {
    snapshot.load_cases.iter().map(|(id, case)| (id.clone(), case.name.clone())).collect()
}
//#endregion 🔖️Codecs

//#region 🔖️Fields
static SUPPORT_FIELDS: &[FieldRow] = &[
    field!("name", field_name, Text, |s, id| s.supports.get(id).map(|row| row.name.clone()), parse_text => set_support::SetSupport),
    field!("member", field_member, Text, |s, id| s.supports.get(id).map(|row| row.member.clone()), parse_text => set_support::SetSupport),
    field!("location", field_load_position, Text, |s, id| s.supports.get(id).map(|row| location_text(&row.location)), parse_structural_location => set_support::SetSupport),
    field!("offset", field_offset, Text, |s, id| s.supports.get(id).map(|row| vector_text(&row.offset)), parse_vector => set_support::SetSupport),
    field!("restraints", field_restraints, Text, |s, id| s.supports.get(id).map(|row| restraints_text(&row.restraints)), parse_restraints => set_support::SetSupport),
];

static LOAD_CASE_FIELDS: &[FieldRow] = &[
    field!("name", field_name, Text, |s, id| s.load_cases.get(id).map(|row| row.name.clone()), parse_text => set_load_case::SetLoadCase),
    field!("category", field_category, Text, |s, id| s.load_cases.get(id).map(|row| row.category.clone()), parse_text => set_load_case::SetLoadCase),
    field!("factor", field_factor, Number, |s, id| s.load_cases.get(id).map(|row| number(row.factor)), parse_number => set_load_case::SetLoadCase),
];

static LOAD_FIELDS: &[FieldRow] = &[
    field!("name", field_name, Text, |s, id| s.loads.get(id).map(|row| row.name.clone()), parse_text => set_load::SetLoad),
    field!("load_case", field_load_case, Text, |s, id| s.loads.get(id).map(|row| row.load_case.clone()), choices: load_case_choices, parse_text => set_load::SetLoad),
    field!("member", field_member, Text, |s, id| s.loads.get(id).map(|row| row.member.clone()), parse_text => set_load::SetLoad),
    field!("location", field_load_position, Text, |s, id| s.loads.get(id).map(|row| location_text(&row.location)), parse_structural_location => set_load::SetLoad),
    field!("force", field_force, Text, |s, id| s.loads.get(id).map(|row| vector_text(&row.force)), parse_vector => set_load::SetLoad),
    field!("moment", field_moment, Text, |s, id| s.loads.get(id).map(|row| vector_text(&row.moment)), parse_vector => set_load::SetLoad),
];
//#endregion 🔖️Fields

//#region 🔖️Create
fn member_for(snapshot: &ModelSnapshot, parent: &str) -> Result<String, &'static str> {
    if member_exists(snapshot, parent) {
        return Ok(parent.to_string());
    }
    first(&snapshot.beams).or_else(|| first(&snapshot.columns)).or_else(|| first(&snapshot.walls)).or_else(|| first(&snapshot.slabs)).ok_or("bim.create.member-missing")
}

fn zero() -> Point3 {
    Point3 { x: 0.0, y: 0.0, z: 0.0 }
}

/// 🔩️ A new fixed support at the start of the member `parent`, or of the first member of the model.
pub fn create_structural_support(snapshot: &ModelSnapshot, id: &str, parent: &str, name: &str) -> Created {
    let member = member_for(snapshot, parent)?;
    let restraints = Restraints { x: true, y: true, z: true, rx: true, ry: true, rz: true };
    Ok(ModelMutation::CreateSupport(create_support::CreateSupport { id: id.into(), support: StructuralSupport { name: name.into(), member, location: StructuralLocation::Point { station: 0.0 }, offset: zero(), restraints } }))
}

/// 🏋️ A new gravity load case with the factor one.
pub fn create_structural_load_case(_: &ModelSnapshot, id: &str, _: &str, name: &str) -> Created {
    Ok(ModelMutation::CreateLoadCase(create_load_case::CreateLoadCase { id: id.into(), load_case: LoadCase { name: name.into(), category: "gravity".into(), factor: 1.0 } }))
}

/// 📉️ A new point load of one kilonewton downwards at the middle of the member `parent`, or of the first member of the model, in the first load case.
pub fn create_structural_load(snapshot: &ModelSnapshot, id: &str, parent: &str, name: &str) -> Created {
    let member = member_for(snapshot, parent)?;
    let load_case = first(&snapshot.load_cases).ok_or("bim.create.load-case-missing")?;
    Ok(ModelMutation::CreateLoad(create_load::CreateLoad { id: id.into(), load: StructuralLoad { name: name.into(), load_case, member, location: StructuralLocation::Point { station: 0.5 }, force: Point3 { x: 0.0, y: 0.0, z: -1000.0 }, moment: zero() } }))
}
//#endregion 🔖️Create

//#region 🔖️Kinds
/// ⚓️ The entity row of supports: named by themselves, standing under their member.
pub const SUPPORT: EntityKind = kind!("support", "anchor", false, kind_support, group_supports, supports . name, parent: |s, id| s.supports.get(id).map(|row| row.member.clone()),
    delete: delete!(delete_support::DeleteSupport), rename: renaming!(set_support::SetSupport), create: Some(create_structural_support), fields: SUPPORT_FIELDS, inferred: &[]);

/// ⚖️ The entity row of load cases: a library entry the loads refer to.
pub const LOAD_CASE: EntityKind = kind!("load-case", "scale", true, kind_load_case, group_load_cases, load_cases . name, parent: |_, _| None,
    delete: delete!(delete_load_case::DeleteLoadCase), rename: renaming!(set_load_case::SetLoadCase), create: Some(create_structural_load_case), fields: LOAD_CASE_FIELDS, inferred: &[]);

/// ⬇️ The entity row of loads: named by themselves, standing under their member.
pub const LOAD: EntityKind = kind!("load", "arrow-down", false, kind_load, group_loads, loads . name, parent: |s, id| s.loads.get(id).map(|row| row.member.clone()),
    delete: delete!(delete_load::DeleteLoad), rename: renaming!(set_load::SetLoad), create: Some(create_structural_load), fields: LOAD_FIELDS, inferred: &[]);
//#endregion 🔖️Kinds
