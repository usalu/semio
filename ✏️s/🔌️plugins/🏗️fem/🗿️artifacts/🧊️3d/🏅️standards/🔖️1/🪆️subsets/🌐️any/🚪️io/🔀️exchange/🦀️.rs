//! 🔀️ Files in and out of the 3D model: input and result tables (CSV, zipped CSV, XLSX), the solid and member mesh (glTF, OBJ, STL, PLY, PNG), the
//! analytical lines (DXF, DWG, IFC), JSON and the document text.

use crate::files::{csv_zip_bytes, dxf_segments, line_model, member_prism, merged_model, model_tables, notice, read_tables, result_tables, split_name, xlsx_bytes, ExportedFile, Notice, Segment, Table};
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::{Fem3dSnapshot, Fem3dSnapshotValue};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{element_id, FemElement};
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;

/// 📤️ The format ids [`export_file`] takes.
pub const EXPORT_FORMATS: [&str; 14] = ["csv", "xlsx", "results-csv", "results-xlsx", "gltf", "obj", "stl", "ply", "png", "dxf", "dwg", "ifc", "json", "txt"];
/// 📎️ The extensions a file picker or a drop may hand to [`import_file`].
pub const IMPORT_EXTENSIONS: [&str; 8] = [".csv", ".zip", ".xlsx", ".dxf", ".dwg", ".ifc", ".json", ".txt"];

/// 🗂️ The input tables of the model.
pub fn input_tables(snapshot: &Fem3dSnapshot) -> Vec<Table> {
    model_tables(&ToValue::to_value(snapshot))
}

/// 📈️ The linear-static results of every load case and combination as tables.
pub fn result_table_set(snapshot: &Fem3dSnapshot) -> Result<Vec<Table>, Notice> {
    let refusal = |error: String| notice("unsolved", format!("The model cannot be solved: {error}"), format!("Das Modell kann nicht berechnet werden: {error}"));
    let results = semio_s_artifact_fem_3d_engine::fem3d_engine::fem3d_solve_all(snapshot).map_err(|error| refusal(error.to_string()))?;
    let mut cases = Vec::new();
    for (kind, id) in snapshot.load_cases.iter().map(|case| ("loadCase", &case.id)).chain(snapshot.combinations.iter().map(|combination| ("combination", &combination.id))) {
        let key = semio_s_fem_analyses_model::encode_result_source_parts(kind, id).map_err(|error| refusal(error.to_string()))?;
        let result = results.get(&key).ok_or_else(|| refusal(format!("no result for {id}")))?;
        cases.push((id.clone(), result));
    }
    if cases.is_empty() {
        return Err(refusal("the model has no load case".into()));
    }
    Ok(result_tables(&cases))
}

/// 🧩️ A model record as a snapshot, refused with the field that does not fit.
pub fn snapshot_of(model: &DslValue) -> Result<Fem3dSnapshot, Notice> {
    let refusal = |error: String| notice("invalid-model", format!("The values do not form a valid model: {error}"), format!("Die Werte ergeben kein gültiges Modell: {error}"));
    let rows: Fem3dSnapshotValue = semio_framework_pack_json::from_json_str(&semio_framework_pack_json::to_json_string(model), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| refusal(error.to_string()))?;
    Fem3dSnapshot::from_reference(rows).map_err(|error| refusal(error.to_string()))
}

/// ➖️ Every member as its axis, on layer `bars` or `frames`, with the members naming a missing node counted in a notice.
fn member_axes(snapshot: &Fem3dSnapshot) -> (Vec<(String, Segment, String)>, Vec<Notice>) {
    let position = |id: &str| snapshot.nodes.iter().find(|node| node.id.as_str() == id).map(|node| [node.x, node.y, node.z]);
    let mut axes = Vec::new();
    let mut lost = 0usize;
    for element in &snapshot.elements {
        let (start, end, section, layer) = match element {
            FemElement::Bar { start, end, section_id, .. } => (start, end, section_id, "bars"),
            FemElement::Frame { start, end, section_id, .. } => (start, end, section_id, "frames"),
        };
        match position(start).zip(position(end)) {
            Some((from, to)) => axes.push((element_id(element).to_owned(), Segment { from, to, layer: layer.into() }, section.clone())),
            None => lost += 1,
        }
    }
    let notices = if lost > 0 { vec![notice("missing-nodes", format!("{lost} members name a missing node and were left out."), format!("{lost} Stäbe verweisen auf fehlende Knoten und fehlen."))] } else { Vec::new() };
    (axes, notices)
}

/// 🕸️ The mesh of the model: every solid's boundary and every member as a square prism of its section area.
pub fn model_mesh(snapshot: &Fem3dSnapshot) -> (SemioMeshSnapshot, Vec<Notice>) {
    let mut mesh = semio_s_artifact_fem_3d_engine::fem3d_engine::meshing::build_semio_mesh_snapshot(snapshot);
    let skipped_solids = snapshot.solids.len().saturating_sub(mesh.meshes.len());
    let (axes, mut notices) = member_axes(snapshot);
    let mut drawn = 0usize;
    let mut skipped_members = 0usize;
    for (id, axis, section) in axes {
        let area = snapshot.sections.iter().find(|row| row.id == section).map_or(0.0, |row| row.area);
        match member_prism(&id, axis.from, axis.to, area) {
            Some(prism) => {
                mesh.meshes.push(prism);
                drawn += 1;
            }
            None => skipped_members += 1,
        }
    }
    if drawn > 0 {
        notices.push(notice("prisms", "Members are drawn as square prisms of their section area, not with their real profile.", "Stäbe werden als quadratische Prismen mit ihrer Querschnittsfläche dargestellt, nicht mit ihrem wirklichen Profil."));
    }
    if skipped_members > 0 {
        notices.push(notice("members-skipped", format!("{skipped_members} members without length or section area were left out."), format!("{skipped_members} Stäbe ohne Länge oder Querschnittsfläche fehlen.")));
    }
    if skipped_solids > 0 {
        notices.push(notice("solids-skipped", format!("{skipped_solids} solids could not be meshed and were left out."), format!("{skipped_solids} Körper konnten nicht vernetzt werden und fehlen.")));
    }
    (mesh, notices)
}

fn lines_omit() -> Notice {
    notice("lines-only", "Only the member axes are written; solids, sections, materials, supports and loads are not in the drawing.", "Nur die Stabachsen werden geschrieben; Körper, Querschnitte, Materialien, Lager und Lasten fehlen in der Zeichnung.")
}

fn dxf_bytes(snapshot: &Fem3dSnapshot) -> (Vec<u8>, Vec<Notice>) {
    use semio_s_artifact_stdio_dxf::{DxfEntity, DxfLine, DxfSnapshot};
    let (axes, mut notices) = member_axes(snapshot);
    notices.push(lines_omit());
    let entities = axes.into_iter().map(|(_, axis, _)| DxfEntity::Line(DxfLine { start: axis.from, end: axis.to, layer: axis.layer, unknown_group_codes: Vec::new() })).collect();
    (semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::print_dxf_document(&DxfSnapshot { entities, ..DxfSnapshot::default() }).into_bytes(), notices)
}

fn dwg_bytes(snapshot: &Fem3dSnapshot) -> Result<(Vec<u8>, Vec<Notice>), Notice> {
    use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::{DwgColor, DwgDrawing, DwgEntity, DwgGeometry};
    let refusal = |error: String| notice("dwg", format!("The DWG could not be written: {error}"), format!("Die DWG-Datei konnte nicht geschrieben werden: {error}"));
    let (axes, mut notices) = member_axes(snapshot);
    notices.push(lines_omit());
    let mut drawing = DwgDrawing::default();
    for (_, axis, _) in axes {
        let layer = drawing.ensure_layer(&axis.layer);
        drawing.entities.push(DwgEntity { layer, color: DwgColor::ByLayer, geometry: DwgGeometry::Line { start: axis.from, end: axis.to } });
    }
    drawing.recompute_extents();
    Ok((semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::dwg_to_bytes(&drawing).map_err(refusal)?, notices))
}

fn ifc_bytes(snapshot: &Fem3dSnapshot) -> Result<(Vec<u8>, Vec<Notice>), Notice> {
    let refusal = |error: String| notice("ifc", format!("The IFC could not be written: {error}"), format!("Die IFC-Datei konnte nicht geschrieben werden: {error}"));
    let mut rows = snapshot.to_reference();
    let mut notices = Vec::new();
    if !rows.load_cases.is_empty() || !rows.combinations.is_empty() || !rows.solids.is_empty() {
        notices.push(notice("ifc-unloaded", "The IFC holds nodes, members, materials, sections and supports; load cases, combinations and solids are left out.", "Die IFC-Datei enthält Knoten, Stäbe, Materialien, Querschnitte und Lager; Lastfälle, Kombinationen und Körper fehlen."));
        rows.load_cases.clear();
        rows.combinations.clear();
        rows.solids.clear();
    }
    let unloaded = Fem3dSnapshot::from_reference(rows).map_err(|error| refusal(error.to_string()))?;
    let composed = semio_s_artifact_stdio_ifc4x3_fem::fem::fem_to_ifc_controlled(&unloaded, &mut |_| true).map_err(|error| refusal(error.to_string()));
    <Fem3dSnapshot as FromValue>::retire_decoded(unloaded);
    let composed = composed?;
    Ok((semio_s_artifact_stdio_ifc4x3_step::write_ifc4x3_step(&composed.snapshot).map_err(|error| refusal(error.to_string()))?.into_bytes(), notices))
}

/// 📤️ One file of the model in `format`, with what the format could not hold.
pub fn export_file(snapshot: &Fem3dSnapshot, format: &str) -> Result<ExportedFile, Notice> {
    let file = |name: &str, mime: &'static str, bytes: Vec<u8>, notices: Vec<Notice>| Ok(ExportedFile { name: name.into(), mime, bytes, notices });
    const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
    match format {
        "csv" => file("fem-3d-tables.zip", "application/zip", csv_zip_bytes(&input_tables(snapshot))?, Vec::new()),
        "xlsx" => file("fem-3d.xlsx", XLSX, xlsx_bytes(&input_tables(snapshot))?, Vec::new()),
        "results-csv" => file("fem-3d-results.zip", "application/zip", csv_zip_bytes(&result_table_set(snapshot)?)?, Vec::new()),
        "results-xlsx" => file("fem-3d-results.xlsx", XLSX, xlsx_bytes(&result_table_set(snapshot)?)?, Vec::new()),
        "gltf" | "obj" | "stl" | "ply" | "png" => {
            let (mesh, mut notices) = model_mesh(snapshot);
            notices.push(notice("mesh-scope", "Materials, supports and loads are not in a mesh.", "Materialien, Lager und Lasten fehlen in einem Netz."));
            let (kind, mime) = match format {
                "gltf" => (SemioMeshFormat::Gltf, "model/gltf+json"),
                "obj" => (SemioMeshFormat::Obj, "model/obj"),
                "stl" => (SemioMeshFormat::Stl, "model/stl"),
                "ply" => (SemioMeshFormat::Ply, "model/ply"),
                _ => (SemioMeshFormat::Png, "image/png"),
            };
            let bytes = semio_s_artifact_stdio_semio_mesh_export::encode_mesh(&mesh, kind).map_err(|error| notice("mesh", format!("The mesh could not be written: {error}"), format!("Das Netz konnte nicht geschrieben werden: {error}")))?;
            file(&format!("fem-3d.{format}"), mime, bytes, notices)
        }
        "dxf" => {
            let (bytes, notices) = dxf_bytes(snapshot);
            file("fem-3d.dxf", "image/vnd.dxf", bytes, notices)
        }
        "dwg" => {
            let (bytes, notices) = dwg_bytes(snapshot)?;
            file("fem-3d.dwg", "application/acad", bytes, notices)
        }
        "ifc" => {
            let (bytes, notices) = ifc_bytes(snapshot)?;
            file("fem-3d.ifc", "application/x-step", bytes, notices)
        }
        "json" => file("fem-3d.json", "application/json", crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::json_text(snapshot).into_bytes(), Vec::new()),
        "txt" => file("fem-3d.txt", "text/plain", crate::standards::v1::subsets::any::io::export::serializers::artifacts::txt::v_utf_8::any::dsl_text(snapshot).into_bytes(), Vec::new()),
        other => Err(notice("format", format!("\"{other}\" is not an export format of the 3D model."), format!("\"{other}\" ist kein Exportformat des 3D-Modells."))),
    }
}

/// ➖️ A model holding only straight lines: nodes, frames (bars for lines on layer `bars`), one default steel and one default section.
fn model_from_segments(segments: &[Segment], mut notices: Vec<Notice>) -> Result<(Fem3dSnapshot, Vec<Notice>), Notice> {
    let lines = line_model(segments)?;
    notices.push(notice("defaults", "Coordinates were read as metres. Every member has the default material and section; supports and loads are empty.", "Koordinaten wurden als Meter gelesen. Jeder Stab hat das Standardmaterial und den Standardquerschnitt; Lager und Lasten sind leer."));
    let text = |value: String| DslValue::String(value);
    let record = |fields: Vec<(&str, DslValue)>| DslValue::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect());
    let nodes = lines.nodes.iter().enumerate().map(|(index, node)| record(vec![("id", text(format!("n{}", index + 1))), ("x", DslValue::float(node[0])), ("y", DslValue::float(node[1])), ("z", DslValue::float(node[2]))])).collect();
    let elements = lines
        .members
        .iter()
        .enumerate()
        .map(|(index, (start, end, bar))| {
            let (id, start, end, material_id, section_id) = (format!("e{}", index + 1), format!("n{}", start + 1), format!("n{}", end + 1), "m1".to_owned(), "s1".to_owned());
            ToValue::to_value(&if *bar { FemElement::Bar { id, start, end, material_id, section_id } } else { FemElement::Frame { id, start, end, material_id, section_id, roll: 0.0 } })
        })
        .collect();
    let materials = vec![record(vec![("id", text("m1".into())), ("name", text("Steel S235".into())), ("e", DslValue::float(2.1e11)), ("g", DslValue::float(8.1e10)), ("nu", DslValue::float(0.3)), ("rho", DslValue::float(7850.0))])];
    let sections = vec![record(vec![("id", text("s1".into())), ("name", text("Default".into())), ("area", DslValue::float(1e-2)), ("iy", DslValue::float(1e-4)), ("iz", DslValue::float(1e-4)), ("j", DslValue::float(2e-4))])];
    let empty = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::empty_fem3d_snapshot();
    let mut model = ToValue::to_value(&empty);
    <Fem3dSnapshot as FromValue>::retire_decoded(empty);
    if let DslValue::Object(fields) = &mut model {
        for (key, list) in [("nodes", nodes), ("elements", elements), ("materials", materials), ("sections", sections)] {
            if let Some((_, value)) = fields.iter_mut().find(|(name, _)| name == key) {
                *value = DslValue::Array(list);
            }
        }
    }
    Ok((snapshot_of(&model)?, notices))
}

/// 📐️ A model from the lines, 3D polylines and flat polylines of a DWG drawing; other entities are counted in a notice.
fn model_from_dwg(bytes: &[u8]) -> Result<(Fem3dSnapshot, Vec<Notice>), Notice> {
    use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::{DwgDrawing, DwgGeometry};
    let refusal = |error: String| notice("dwg", format!("The DWG cannot be read: {error}"), format!("Die DWG-Datei kann nicht gelesen werden: {error}"));
    let document = semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::decode_dwg(bytes).map_err(refusal)?;
    let drawing: DwgDrawing = document.drawing.to_native().map_err(|error| refusal(error.to_string()))?;
    let mut segments = Vec::new();
    let mut skipped = 0usize;
    for entity in &drawing.entities {
        let layer = drawing.layers.get(entity.layer).map_or_else(String::new, |layer| layer.name.clone());
        let (points, closed) = match &entity.geometry {
            DwgGeometry::Line { start, end } => (vec![*start, *end], false),
            DwgGeometry::Polyline3d { closed, vertices } => (vertices.clone(), *closed),
            DwgGeometry::LwPolyline { closed, elevation, vertices, .. } => (vertices.iter().map(|[x, y]| [*x, *y, *elevation]).collect(), *closed),
            _ => {
                skipped += 1;
                continue;
            }
        };
        let edges = points.len().saturating_sub(1) + usize::from(closed && points.len() > 2);
        segments.extend((0..edges).map(|at| Segment { from: points[at], to: points[(at + 1) % points.len()], layer: layer.clone() }));
    }
    let notices = if skipped > 0 { vec![notice("skipped-entities", format!("{skipped} entities that are not straight lines were not read."), format!("{skipped} Elemente, die keine geraden Linien sind, wurden nicht gelesen."))] } else { Vec::new() };
    model_from_segments(&segments, notices)
}

fn model_from_ifc(text: &str) -> Result<(Fem3dSnapshot, Vec<Notice>), Notice> {
    let refusal = |error: String| notice("ifc", format!("The IFC cannot be read as an analytical model: {error}"), format!("Die IFC-Datei kann nicht als statisches Modell gelesen werden: {error}"));
    let graph = semio_s_artifact_stdio_ifc4x3_step::parse_ifc4x3_step(text).map_err(|error| refusal(error.to_string()))?;
    let composed = semio_s_artifact_stdio_ifc4x3_fem::fem::ifc_to_fem_reference_controlled(&graph, &mut |_| true).map_err(|error| refusal(error.to_string()))?;
    let notices = composed.diagnostics.iter().map(|diagnostic| notice("ifc-loss", diagnostic.message.clone(), format!("Beim Lesen der IFC-Datei ging Information verloren: {}", diagnostic.message))).collect();
    Ok((Fem3dSnapshot::from_reference(composed.snapshot).map_err(|error| refusal(error.to_string()))?, notices))
}

/// 📥️ The model a picked or dropped file makes of `current`: tables replace the lists they name, every other format replaces the whole model.
pub fn import_file(current: &Fem3dSnapshot, name: &str, bytes: &[u8]) -> Result<(Fem3dSnapshot, Vec<Notice>), Notice> {
    let (_, extension) = split_name(name);
    let utf8 = || std::str::from_utf8(bytes).map_err(|_| notice("utf-8", "The file is not UTF-8 text.", "Die Datei ist kein UTF-8-Text."));
    let unreadable = |error: String| notice("unreadable", format!("The file cannot be read: {error}"), format!("Die Datei kann nicht gelesen werden: {error}"));
    match extension.as_str() {
        "csv" | "zip" | "xlsx" => {
            let (model, notices) = merged_model(&ToValue::to_value(current), &read_tables(name, bytes)?)?;
            Ok((snapshot_of(&model)?, notices))
        }
        "dxf" => {
            let (segments, notices) = dxf_segments(bytes)?;
            model_from_segments(&segments, notices)
        }
        "dwg" => model_from_dwg(bytes),
        "ifc" => model_from_ifc(utf8()?),
        "json" => Ok((crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::from_json_text(utf8()?).map_err(|error| unreadable(error.to_string()))?, Vec::new())),
        "txt" => Ok((crate::standards::v1::subsets::any::io::import::deserializers::artifacts::txt::v_utf_8::any::from_dsl_text(utf8()?).map_err(|error| unreadable(error.to_string()))?, Vec::new())),
        other => Err(notice("format", format!("A .{other} file cannot be imported into the 3D model."), format!("Eine .{other}-Datei kann nicht in das 3D-Modell importiert werden."))),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
