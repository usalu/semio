//! 🔀️ Files in and out of the 2D model: input and result tables (CSV, zipped CSV, XLSX), the structure drawing (SVG, DXF, DWG, PDF, PNG),
//! the region and member mesh (STL, OBJ), the lines of a DXF drawing as members, JSON and the document text.

use crate::files::{csv_zip_bytes, dxf_segments, line_model, merged_model, model_tables, notice, read_tables, result_tables, split_name, xlsx_bytes, ExportedFile, Notice, Segment, Table};
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::{Fem2dSnapshot, Fem2dSnapshotValue};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{element_id, FemDof, FemElement, FemLoad};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioPoint3, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};

/// 📤️ The format ids [`export_file`] takes.
pub const EXPORT_FORMATS: [&str; 13] = ["csv", "xlsx", "results-csv", "results-xlsx", "svg", "pdf", "png", "dxf", "dwg", "stl", "obj", "json", "txt"];
/// 📎️ The extensions a file picker or a drop may hand to [`import_file`].
pub const IMPORT_EXTENSIONS: [&str; 6] = [".csv", ".zip", ".xlsx", ".dxf", ".json", ".txt"];

const DXF_TEXT_SIZE: f64 = 16.0;

fn drawing_refusal(error: String) -> Notice {
    notice("drawing", format!("The drawing could not be written: {error}"), format!("Die Zeichnung konnte nicht geschrieben werden: {error}"))
}

/// 🗂️ The input tables of the model.
pub fn input_tables(snapshot: &Fem2dSnapshot) -> Vec<Table> {
    model_tables(&ToValue::to_value(snapshot))
}

/// 📈️ The linear-static results of every load case and combination as tables.
pub fn result_table_set(snapshot: &Fem2dSnapshot) -> Result<Vec<Table>, Notice> {
    let refusal = |error: String| notice("unsolved", format!("The model cannot be solved: {error}"), format!("Das Modell kann nicht berechnet werden: {error}"));
    let results = semio_s_artifact_fem_2d_engine::fem2d_engine::fem2d_solve_all(snapshot).map_err(|error| refusal(error.to_string()))?;
    let mut cases = Vec::new();
    for (kind, id) in snapshot.load_cases.iter().map(|case| ("loadCase", &case.id)).chain(snapshot.combinations.iter().map(|combination| ("combination", &combination.id))) {
        let key = semio_s_artifact_fem_2d_engine::fem2d_engine::encode_result_source_parts(kind, id).map_err(|error| refusal(error.to_string()))?;
        let result = results.get(&key).ok_or_else(|| refusal(format!("no result for {id}")))?;
        cases.push((id.clone(), result));
    }
    if cases.is_empty() {
        return Err(refusal("the model has no load case".into()));
    }
    Ok(result_tables(&cases))
}

/// 🧩️ A model record as a snapshot, refused with the field that does not fit.
pub fn snapshot_of(model: &DslValue) -> Result<Fem2dSnapshot, Notice> {
    let refusal = |error: String| notice("invalid-model", format!("The values do not form a valid model: {error}"), format!("Die Werte ergeben kein gültiges Modell: {error}"));
    let rows: Fem2dSnapshotValue = semio_framework_pack_json::from_json_str(&semio_framework_pack_json::to_json_string(model), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| refusal(error.to_string()))?;
    Fem2dSnapshot::from_reference(rows).map_err(|error| refusal(error.to_string()))
}

fn rgba(r: f32, g: f32, b: f32) -> Option<SemioRgba> {
    Some(SemioRgba { r, g, b, a: 1.0 })
}

struct Sheet {
    origin: [f64; 2],
    scale: f64,
    unit: f64,
    top: f64,
    page: bool,
}

impl Sheet {
    fn at(&self, point: [f64; 2]) -> SemioPoint2 {
        if self.page {
            SemioPoint2 { x: (point[0] - self.origin[0]) * self.scale + 4.0 * self.unit, y: (self.top - point[1]) * self.scale + 4.0 * self.unit }
        } else {
            SemioPoint2 { x: point[0], y: point[1] }
        }
    }

    fn line(&self, points: &[[f64; 2]], closed: bool, style: &str) -> DrawNode {
        let mut segments: Vec<PathSegment> = points.iter().enumerate().map(|(index, point)| if index == 0 { PathSegment::MoveTo { to: self.at(*point) } } else { PathSegment::LineTo { to: self.at(*point) } }).collect();
        if closed {
            segments.push(PathSegment::Close);
        }
        DrawNode::Path { segments, style: Some(style.into()) }
    }

    fn label(&self, text: String, point: [f64; 2]) -> DrawNode {
        let size = if self.page { DXF_TEXT_SIZE } else { 1.5 * self.unit };
        let scale = size / DXF_TEXT_SIZE;
        let at = self.at(point);
        DrawNode::Group {
            transform: SemioTransform { scale: SemioPoint3 { x: scale, y: scale, z: 1.0 }, ..SemioTransform::identity() },
            children: vec![DrawNode::Text { metadata: None, value: text, at: SemioPoint2 { x: at.x / scale, y: at.y / scale }, style: Some("labels".into()) }],
        }
    }

    fn arrow(&self, tip: [f64; 2], direction: [f64; 2], out: &mut Vec<DrawNode>) {
        let length = (direction[0] * direction[0] + direction[1] * direction[1]).sqrt();
        if length <= 0.0 {
            return;
        }
        let u = self.unit / self.scale;
        let d = [direction[0] / length, direction[1] / length];
        let tail = [tip[0] - d[0] * 4.0 * u, tip[1] - d[1] * 4.0 * u];
        let barb = |side: f64| [tip[0] - d[0] * u - d[1] * side * 0.6 * u, tip[1] - d[1] * u + d[0] * side * 0.6 * u];
        out.push(self.line(&[tail, tip], false, "loads"));
        out.push(self.line(&[barb(1.0), tip, barb(-1.0)], false, "loads"));
    }
}

/// 🖼️ The structure as a drawing: regions, bars and beams on their own layers, nodes, supports and loads with ids and values. `page` flips `y` down and
/// scales to a sheet of about 1000 units; otherwise the coordinates are the model's metres with `y` up.
pub fn structure_drawing(snapshot: &Fem2dSnapshot, page: bool) -> SemioDrawingSnapshot {
    let points: Vec<[f64; 2]> = snapshot.nodes.iter().map(|node| [node.x, node.y]).chain(snapshot.regions.iter().flat_map(|region| region.outline.iter().copied())).collect();
    let (low, high) = points.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(low, high), p| ([low[0].min(p[0]), low[1].min(p[1])], [high[0].max(p[0]), high[1].max(p[1])]));
    let (low, high) = if points.is_empty() { ([0.0; 2], [1.0; 2]) } else { (low, high) };
    let size = (high[0] - low[0]).max(high[1] - low[1]).max(1e-9);
    let scale = 1000.0 / size;
    let sheet = Sheet { origin: low, scale: if page { scale } else { 1.0 }, unit: if page { 14.0 } else { size / 70.0 }, top: high[1], page };
    let u = if page { sheet.unit / scale } else { sheet.unit };
    let position = |id: &str| snapshot.nodes.iter().find(|node| node.id.as_str() == id).map(|node| [node.x, node.y]);
    let mut regions = Vec::new();
    for region in &snapshot.regions {
        regions.push(sheet.line(&region.outline, true, "regions"));
        regions.extend(region.holes.iter().map(|hole| sheet.line(hole, true, "regions")));
    }
    let (mut bars, mut beams, mut labels) = (Vec::new(), Vec::new(), Vec::new());
    for element in &snapshot.elements {
        let (start, end, layer, style) = match element {
            FemElement::Bar { start, end, .. } => (start, end, &mut bars, "bars"),
            FemElement::Beam { start, end, .. } => (start, end, &mut beams, "beams"),
        };
        if let (Some(a), Some(b)) = (position(start), position(end)) {
            layer.push(sheet.line(&[a, b], false, style));
            labels.push(sheet.label(element_id(element).to_owned(), [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0 + u]));
        }
    }
    let mut nodes = Vec::new();
    for node in snapshot.nodes.iter() {
        let c = [node.x, node.y];
        nodes.push(sheet.line(&[[c[0] - 0.4 * u, c[1]], [c[0], c[1] + 0.4 * u], [c[0] + 0.4 * u, c[1]], [c[0], c[1] - 0.4 * u]], true, "nodes"));
        labels.push(sheet.label(node.id.as_str().to_owned(), [c[0] + 0.7 * u, c[1] + 0.7 * u]));
    }
    let mut supports = Vec::new();
    for support in &snapshot.supports {
        let Some(c) = position(&support.node_id) else { continue };
        if support.fixed.contains(&FemDof::Rz) {
            supports.push(sheet.line(&[[c[0] - 1.5 * u, c[1]], [c[0] + 1.5 * u, c[1]], [c[0] + 1.5 * u, c[1] - 1.5 * u], [c[0] - 1.5 * u, c[1] - 1.5 * u]], true, "supports"));
        } else {
            supports.push(sheet.line(&[c, [c[0] - 1.3 * u, c[1] - 2.0 * u], [c[0] + 1.3 * u, c[1] - 2.0 * u]], true, "supports"));
            if !(support.fixed.contains(&FemDof::Tx) && support.fixed.contains(&FemDof::Ty)) {
                supports.push(sheet.line(&[[c[0] - 1.3 * u, c[1] - 2.6 * u], [c[0] + 1.3 * u, c[1] - 2.6 * u]], false, "supports"));
            }
        }
    }
    let mut loads = Vec::new();
    for case in &snapshot.load_cases {
        for load in &case.loads {
            match load {
                FemLoad::Nodal { node_id, dof, value, .. } => {
                    let Some(c) = position(node_id) else { continue };
                    let direction = match dof {
                        FemDof::Tx => [value.signum(), 0.0],
                        FemDof::Ty => [0.0, value.signum()],
                        _ => [0.0, 0.0],
                    };
                    sheet.arrow(c, direction, &mut loads);
                    let unit = if matches!(dof, FemDof::Rz) { "Nm" } else { "N" };
                    loads.push(sheet.label(format!("{}: {value} {unit}", case.id), [c[0] - direction[0] * 4.5 * u, c[1] - direction[1] * 4.5 * u + 0.5 * u]));
                }
                FemLoad::MemberUdl { element_id: member, wx, wy, .. } => {
                    let ends = snapshot.elements.iter().find(|element| element_id(element) == member).and_then(|element| match element {
                        FemElement::Bar { start, end, .. } | FemElement::Beam { start, end, .. } => position(start).zip(position(end)),
                    });
                    let Some((a, b)) = ends else { continue };
                    for step in 0..=4 {
                        let t = f64::from(step) / 4.0;
                        sheet.arrow([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], [*wx, *wy], &mut loads);
                    }
                    loads.push(sheet.label(format!("{}: {wx} / {wy} N/m", case.id), [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0 + 5.0 * u]));
                }
                FemLoad::Area { region_id, pressure, .. } => {
                    let Some(region) = snapshot.regions.iter().find(|region| &region.id == region_id) else { continue };
                    let count = region.outline.len().max(1) as f64;
                    let centre = region.outline.iter().fold([0.0; 2], |sum, p| [sum[0] + p[0] / count, sum[1] + p[1] / count]);
                    sheet.arrow(centre, [0.0, -pressure.signum()], &mut loads);
                    loads.push(sheet.label(format!("{}: {pressure} Pa", case.id), [centre[0], centre[1] + 4.5 * u]));
                }
            }
        }
    }
    let style = |name: &str, fill: Option<SemioRgba>, stroke: Option<SemioRgba>, width: f64| DrawStyle { name: name.into(), fill, stroke, stroke_width: stroke.map(|_| if page { width } else { width * sheet.unit / 14.0 }), opacity: None, paint: None };
    let styles = vec![
        style("regions", rgba(0.88, 0.9, 0.93), rgba(0.45, 0.49, 0.55), 1.0),
        style("bars", None, rgba(0.15, 0.35, 0.65), 2.0),
        style("beams", None, rgba(0.1, 0.1, 0.14), 3.0),
        style("supports", None, rgba(0.1, 0.45, 0.25), 1.5),
        style("loads", None, rgba(0.75, 0.15, 0.1), 1.5),
        style("nodes", rgba(1.0, 1.0, 1.0), rgba(0.1, 0.1, 0.14), 1.0),
        style("labels", rgba(0.1, 0.1, 0.12), None, 0.0),
    ];
    let layers = [("regions", regions), ("bars", bars), ("beams", beams), ("supports", supports), ("loads", loads), ("nodes", nodes), ("labels", labels)]
        .into_iter()
        .filter(|(_, children)| !children.is_empty())
        .map(|(name, children)| DrawLayer { id: name.into(), name: name.into(), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children } })
        .collect();
    let canvas = if page { DrawCanvas { width: (high[0] - low[0]) * scale + 8.0 * sheet.unit, height: (high[1] - low[1]) * scale + 8.0 * sheet.unit, background: rgba(1.0, 1.0, 1.0) } } else { DrawCanvas::default() };
    SemioDrawingSnapshot { canvas, styles, layers, ..SemioDrawingSnapshot::default() }
}

fn omitted_from_drawing() -> Notice {
    notice("drawing-scope", "The drawing shows geometry, supports and loads; materials, sections, combinations and analysis settings are not in it.", "Die Zeichnung zeigt Geometrie, Lager und Lasten; Materialien, Querschnitte, Kombinationen und Analyseeinstellungen fehlen darin.")
}

fn drawing_file(snapshot: &Fem2dSnapshot, format: &str) -> Result<(Vec<u8>, Vec<Notice>), Notice> {
    use semio_s_artifact_stdio_semio_drawing_export::{encode_drawing_reporting, encode_world_drawing};
    let mut notices = vec![omitted_from_drawing()];
    let bytes = match format {
        "dxf" => encode_world_drawing(&structure_drawing(snapshot, false), SemioDrawingFormat::Dxf).map_err(drawing_refusal)?,
        "dwg" => encode_world_drawing(&structure_drawing(snapshot, false), SemioDrawingFormat::Dwg).map_err(drawing_refusal)?,
        "pdf" => {
            let written = semio_s_artifact_stdio_semio_drawing_pdf_export::encode_drawing_pdf_reporting(&structure_drawing(snapshot, true), "1.7").map_err(drawing_refusal)?;
            notices.extend(written.notices);
            written.value
        }
        other => {
            let written = encode_drawing_reporting(&structure_drawing(snapshot, true), if other == "svg" { SemioDrawingFormat::Svg } else { SemioDrawingFormat::Png }).map_err(drawing_refusal)?;
            notices.extend(written.notices);
            written.value
        }
    };
    Ok((bytes, notices))
}

/// 📤️ One file of the model in `format`, with what the format could not hold.
pub fn export_file(snapshot: &Fem2dSnapshot, format: &str) -> Result<ExportedFile, Notice> {
    let file = |name: &str, mime: &'static str, bytes: Vec<u8>, notices: Vec<Notice>| Ok(ExportedFile { name: name.into(), mime, bytes, notices });
    const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
    match format {
        "csv" => file("fem-2d-tables.zip", "application/zip", csv_zip_bytes(&input_tables(snapshot))?, Vec::new()),
        "xlsx" => file("fem-2d.xlsx", XLSX, xlsx_bytes(&input_tables(snapshot))?, Vec::new()),
        "results-csv" => file("fem-2d-results.zip", "application/zip", csv_zip_bytes(&result_table_set(snapshot)?)?, Vec::new()),
        "results-xlsx" => file("fem-2d-results.xlsx", XLSX, xlsx_bytes(&result_table_set(snapshot)?)?, Vec::new()),
        "svg" | "pdf" | "png" | "dxf" | "dwg" => {
            let (bytes, notices) = drawing_file(snapshot, format)?;
            let mime = match format {
                "svg" => "image/svg+xml",
                "pdf" => "application/pdf",
                "png" => "image/png",
                "dxf" => "image/vnd.dxf",
                _ => "application/acad",
            };
            file(&format!("fem-2d.{format}"), mime, bytes, notices)
        }
        "stl" | "obj" => {
            let mesh_notice = notice("mesh-scope", "Members are drawn as square prisms of their section area; materials, supports and loads are not in a mesh.", "Stäbe werden als quadratische Prismen mit ihrer Querschnittsfläche dargestellt; Materialien, Lager und Lasten fehlen in einem Netz.");
            let text = if format == "stl" { crate::standards::v1::subsets::any::io::export::serializers::artifacts::stl::v_ascii::any::stl_text(snapshot) } else { crate::standards::v1::subsets::any::io::export::serializers::artifacts::obj::v3_0::any::obj_text(snapshot) };
            let text = text.map_err(|error| notice("mesh", format!("The mesh could not be written: {error}"), format!("Das Netz konnte nicht geschrieben werden: {error}")))?;
            file(&format!("fem-2d.{format}"), if format == "stl" { "model/stl" } else { "model/obj" }, text.into_bytes(), vec![mesh_notice])
        }
        "json" => file("fem-2d.json", "application/json", crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::json_text(snapshot).into_bytes(), Vec::new()),
        "txt" => file("fem-2d.txt", "text/plain", crate::standards::v1::subsets::any::io::export::serializers::artifacts::txt::v_utf_8::any::dsl_text(snapshot).into_bytes(), Vec::new()),
        other => Err(notice("format", format!("\"{other}\" is not an export format of the 2D model."), format!("\"{other}\" ist kein Exportformat des 2D-Modells."))),
    }
}

/// ➖️ A model holding only the straight lines of a DXF drawing: nodes, beams (bars for lines on layer `bars`), one default steel and one default section.
pub fn model_from_dxf(bytes: &[u8]) -> Result<(Fem2dSnapshot, Vec<Notice>), Notice> {
    let (segments, mut notices) = dxf_segments(bytes)?;
    if segments.iter().any(|segment| segment.from[2] != 0.0 || segment.to[2] != 0.0) {
        notices.push(notice("flattened", "The z coordinates were dropped: the model is planar.", "Die z-Koordinaten wurden verworfen: Das Modell ist eben."));
    }
    let flat: Vec<_> = segments.into_iter().map(|segment| Segment { from: [segment.from[0], segment.from[1], 0.0], to: [segment.to[0], segment.to[1], 0.0], layer: segment.layer }).collect();
    let lines = line_model(&flat)?;
    notices.push(notice("defaults", "Coordinates were read as metres. Every member has the default material and section; supports and loads are empty.", "Koordinaten wurden als Meter gelesen. Jeder Stab hat das Standardmaterial und den Standardquerschnitt; Lager und Lasten sind leer."));
    let text = |value: String| DslValue::String(value);
    let record = |fields: Vec<(&str, DslValue)>| DslValue::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect());
    let nodes = lines.nodes.iter().enumerate().map(|(index, node)| record(vec![("id", text(format!("n{}", index + 1))), ("x", DslValue::float(node[0])), ("y", DslValue::float(node[1]))])).collect();
    let elements = lines
        .members
        .iter()
        .enumerate()
        .map(|(index, (start, end, bar))| {
            let (id, start, end, material_id, section_id) = (format!("e{}", index + 1), format!("n{}", start + 1), format!("n{}", end + 1), "m1".to_owned(), "s1".to_owned());
            ToValue::to_value(&if *bar { FemElement::Bar { id, start, end, material_id, section_id } } else { FemElement::Beam { id, start, end, material_id, section_id } })
        })
        .collect();
    let materials = vec![record(vec![("id", text("m1".into())), ("name", text("Steel S235".into())), ("e", DslValue::float(2.1e11)), ("nu", DslValue::float(0.3)), ("rho", DslValue::float(7850.0))])];
    let sections = vec![record(vec![("id", text("s1".into())), ("name", text("Default".into())), ("area", DslValue::float(1e-2)), ("iy", DslValue::float(1e-4))])];
    let empty = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::empty_fem2d_snapshot();
    let mut model = ToValue::to_value(&empty);
    <Fem2dSnapshot as FromValue>::retire_decoded(empty);
    if let DslValue::Object(fields) = &mut model {
        for (key, list) in [("nodes", nodes), ("elements", elements), ("materials", materials), ("sections", sections)] {
            if let Some((_, value)) = fields.iter_mut().find(|(name, _)| name == key) {
                *value = DslValue::Array(list);
            }
        }
    }
    Ok((snapshot_of(&model)?, notices))
}

/// 📥️ The model a picked or dropped file makes of `current`: tables replace the lists they name, a DXF or JSON or document text replaces the whole model.
pub fn import_file(current: &Fem2dSnapshot, name: &str, bytes: &[u8]) -> Result<(Fem2dSnapshot, Vec<Notice>), Notice> {
    let (_, extension) = split_name(name);
    let utf8 = || std::str::from_utf8(bytes).map_err(|_| notice("utf-8", "The file is not UTF-8 text.", "Die Datei ist kein UTF-8-Text."));
    let unreadable = |error: String| notice("unreadable", format!("The file cannot be read: {error}"), format!("Die Datei kann nicht gelesen werden: {error}"));
    match extension.as_str() {
        "csv" | "zip" | "xlsx" => {
            let (model, notices) = merged_model(&ToValue::to_value(current), &read_tables(name, bytes)?)?;
            Ok((snapshot_of(&model)?, notices))
        }
        "dxf" => model_from_dxf(bytes),
        "json" => Ok((crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::from_json_text(utf8()?).map_err(|error| unreadable(error.to_string()))?, Vec::new())),
        "txt" => Ok((crate::standards::v1::subsets::any::io::import::deserializers::artifacts::txt::v_utf_8::any::from_dsl_text(utf8()?).map_err(|error| unreadable(error.to_string()))?, Vec::new())),
        other => Err(notice("format", format!("A .{other} file cannot be imported into the 2D model."), format!("Eine .{other}-Datei kann nicht in das 2D-Modell importiert werden."))),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
