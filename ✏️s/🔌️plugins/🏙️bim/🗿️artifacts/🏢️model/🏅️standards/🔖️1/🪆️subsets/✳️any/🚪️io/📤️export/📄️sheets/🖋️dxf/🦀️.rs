//! 🖋️ One sheet as an R12 DXF drawing (`s.stdio.dxf@r12/*`) in paper millimetres, y up, the bottom left corner of the paper at the origin: the frame, the linework of every viewport scaled and cut to its window, the placed schedules, the captions,
//! the title block and the revision table. It draws the `sheet-layout` and the marks ([`ink`]) the SVG and PDF writers draw. One layer per category: the kind of what a view depicts (`wall-cut`, `dimension-line`, …) and `sheet-…` for the ink of the sheet.
//! 🔖 `IoFidelity::Lossy`: fills become outlines, dimensions are exploded into lines and texts, a text whose anchor is outside its window is left out, R12 has no bold face.
//! 📎 https://help.autodesk.com/view/OARX/2023/ENU/?guid=GUID-235B22E0-A567-4CF6-92D3-38A2306D73F3

use semio_s_artifact_bim_model_incremental_tests::standards::v1::subsets::any::io::export::sheets::ink::{sheet_marks, Anchor, Mark, TitleLabels};
use semio_s_artifact_bim_model_incremental_tests::standards::v1::subsets::any::io::export::svg::drawing::lines_of;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::io::export::svg::path::snap;
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::io::export::svg::style::{annotated, kind_class, LABEL_SIZE, TAG_SIZE};
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanBounds, PlanKind, PlanStyle, PlanText, PlanVertex};
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::sheet_layout::{PaperRect, PlacedViewport, SheetLayout};
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::view_linework::ViewLinework;
use semio_s_artifact_bim_model_sheets::standards::v1::subsets::any::io::export::sheets::{drawings, file_stem, layouts};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_stdio_dxf_snapshot::standards::v_r12::subsets::any::io::text::snapshot::print_dxf_document;
use semio_s_artifact_stdio_dxf_snapshot::standards::v_r12::subsets::any::schema::snapshot::{DxfEntity, DxfHeaderVar, DxfLayer, DxfLine, DxfLinetype, DxfPolyline, DxfSnapshot, DxfStyle, DxfText, DxfValue, DxfVertex};
use std::collections::BTreeMap;

#[path = "✂️clip/🦀️.rs"]
pub mod clip;

/// 🗂️ The layers of the ink that belongs to the sheet itself.
pub const FRAME_LAYER: &str = "sheet-frame";
pub const SCHEDULE_LAYER: &str = "sheet-schedules";
pub const CAPTION_LAYER: &str = "sheet-captions";
pub const TITLE_LAYER: &str = "sheet-title-block";
pub const REVISION_LAYER: &str = "sheet-revisions";

const CONTINUOUS: &str = "CONTINUOUS";
const DASHED: &str = "DASHED";

fn real(value: f64) -> DxfValue {
    DxfValue::Double { value }
}

fn int(value: i64) -> DxfValue {
    DxfValue::Int { value }
}

/// 📄️ The entities and layers collected for a paper of a height: paper points (y down) come in, DXF points (y up) go out.
struct Page {
    height: f64,
    layers: Vec<String>,
    entities: Vec<DxfEntity>,
}

impl Page {
    fn layer(&mut self, name: &str) -> String {
        if !self.layers.iter().any(|layer| layer == name) {
            self.layers.push(name.to_string());
        }
        name.to_string()
    }

    fn point(&self, x: f64, y: f64) -> [f64; 3] {
        [snap(x), snap(self.height - y), 0.0]
    }

    fn path(&mut self, layer: &str, points: Vec<([f64; 3], f64)>, closed: bool, dashed: bool) {
        let layer = self.layer(layer);
        let vertices = points.into_iter().map(|(at, bulge)| DxfVertex { x: at[0], y: at[1], z: 0.0, bulge, unknown_group_codes: Vec::new() }).collect();
        let unknown_group_codes = if dashed { vec![(6, DxfValue::Str { value: DASHED.to_string() })] } else { Vec::new() };
        self.entities.push(DxfEntity::Polyline(DxfPolyline { vertices, closed, layer, unknown_group_codes }));
    }

    /// 🔤️ A text whose baseline starts, is centred or ends at the DXF point `at`; `middle` centres it vertically, `angle` is counterclockwise in radians.
    fn text(&mut self, layer: &str, at: [f64; 3], size: f64, anchor: Anchor, middle: bool, angle: f64, value: &str) {
        if value.is_empty() {
            return;
        }
        let layer = self.layer(layer);
        let mut unknown_group_codes = Vec::new();
        if angle.abs() > 1e-9 {
            unknown_group_codes.push((50, real(angle.to_degrees())));
        }
        let across = match anchor {
            Anchor::Start => 0,
            Anchor::Middle => 1,
            Anchor::End => 2,
        };
        if across != 0 || middle {
            unknown_group_codes.extend([(72, int(across)), (11, real(at[0])), (21, real(at[1])), (31, real(0.0))]);
        }
        if middle {
            unknown_group_codes.push((73, int(2)));
        }
        self.entities.push(DxfEntity::Text(DxfText { position: at, height: snap(size), value: value.to_string(), layer, unknown_group_codes }));
    }

    fn mark(&mut self, layer: &str, mark: &Mark) {
        match mark {
            Mark::Rect { rect, .. } => {
                let corners = [(rect.x, rect.y), (rect.right(), rect.y), (rect.right(), rect.bottom()), (rect.x, rect.bottom())];
                let points = corners.iter().map(|(x, y)| (self.point(*x, *y), 0.0)).collect();
                self.path(layer, points, true, false);
            }
            Mark::Line { from, to, .. } => {
                let (start, end, layer) = (self.point(from.0, from.1), self.point(to.0, to.1), self.layer(layer));
                self.entities.push(DxfEntity::Line(DxfLine { start, end, layer, unknown_group_codes: Vec::new() }));
            }
            Mark::Text { x, y, size, anchor, text, .. } => {
                let at = self.point(*x, *y);
                self.text(layer, at, *size, *anchor, false, 0.0, text);
            }
        }
    }

    fn marks(&mut self, layer: &str, marks: &[Mark]) {
        for mark in marks {
            self.mark(layer, mark);
        }
    }

    fn stroke(&mut self, placed: &PlacedViewport, bounds: &PlanBounds, kind: PlanKind, style: PlanStyle, vertices: &[PlanVertex], closed: bool) {
        for piece in clip::clip_path(vertices, closed, bounds) {
            let points = piece
                .vertices
                .iter()
                .map(|vertex| {
                    let (x, y) = placed.map.point(&placed.window, vertex.x, vertex.y);
                    (self.point(x, y), vertex.bulge)
                })
                .collect();
            self.path(kind_class(kind), points, piece.closed, style == PlanStyle::Hidden);
        }
    }

    /// 🔤️ The lines of a view text, placed as the SVG writer places them: stacked about the anchor and turned with it.
    fn caption(&mut self, placed: &PlacedViewport, text: &PlanText) {
        let (x, y) = placed.map.point(&placed.window, text.x, text.y);
        let at = self.point(x, y);
        let grid = text.kind == PlanKind::GridLabel;
        let centred = annotated(text.kind) || grid || text.kind == PlanKind::SpaceTag;
        let size = if annotated(text.kind) && text.height > 0.0 { text.height * placed.map.mm } else if grid { LABEL_SIZE } else { TAG_SIZE };
        let lines = lines_of(text);
        let step = TAG_SIZE * 1.15;
        let (sin, cos) = text.rotation.sin_cos();
        for (index, line) in lines.iter().enumerate() {
            let down = (index as f64 - (lines.len() as f64 - 1.0) / 2.0) * step;
            let shifted = [snap(at[0] + down * sin), snap(at[1] - down * cos), 0.0];
            self.text(kind_class(text.kind), shifted, size, if centred { Anchor::Middle } else { Anchor::Start }, grid, text.rotation, line);
        }
    }

    /// 🖼️ The drawing of a view in its window: every path cut to what the window shows, every text whose anchor it shows.
    fn viewport(&mut self, placed: &PlacedViewport, drawing: &ViewLinework) {
        let bounds = window_bounds(placed);
        let plan = drawing.at(placed.scale);
        for region in &plan.regions {
            for ring in std::iter::once(&region.outer).chain(&region.holes) {
                self.stroke(placed, &bounds, region.kind, region.style, ring, true);
            }
        }
        for line in &plan.polylines {
            self.stroke(placed, &bounds, line.kind, line.style, &line.vertices, line.closed);
        }
        for text in plan.texts.iter().filter(|text| clip::inside(&bounds, text.x, text.y)) {
            self.caption(placed, text);
        }
    }
}

/// 🖼️ What the window of a viewport shows, in the metres of its view.
pub fn window_bounds(placed: &PlacedViewport) -> PlanBounds {
    let PaperRect { width, height, .. } = placed.window;
    let map = placed.map;
    PlanBounds { min_x: map.min_x, min_y: map.max_y - height / map.mm, max_x: map.min_x + width / map.mm, max_y: map.max_y }
}

fn header(name: &str, group_code: i32, value: DxfValue) -> DxfHeaderVar {
    DxfHeaderVar { name: name.to_string(), group_code, value, extra_group_codes: Vec::new() }
}

fn linetype(name: &str, description: &str, dashes: &[f64]) -> DxfLinetype {
    let mut codes = vec![(72, int(65)), (73, int(dashes.len() as i64)), (40, real(dashes.iter().map(|dash| dash.abs()).sum()))];
    codes.extend(dashes.iter().map(|dash| (49, real(*dash))));
    DxfLinetype { name: name.to_string(), flags: 0, description: description.to_string(), unknown_group_codes: codes }
}

/// 🗂️ The DXF document of the sheet `layout`: its viewports draw the linework of `drawings` (by view id), its marks use the headings of `labels`.
pub fn sheet_dxf_snapshot(layout: &SheetLayout, drawings: &BTreeMap<&str, &ViewLinework>, labels: &TitleLabels) -> DxfSnapshot {
    let marks = sheet_marks(layout, labels);
    let mut page = Page { height: layout.height, layers: Vec::new(), entities: Vec::new() };
    page.marks(FRAME_LAYER, &marks.frame);
    for placed in layout.viewports.iter().filter(|placed| placed.kind.is_some()) {
        if let Some(drawing) = drawings.get(placed.view.as_str()) {
            page.viewport(placed, drawing);
        }
    }
    for (_, table) in &marks.schedules {
        page.marks(SCHEDULE_LAYER, table);
    }
    page.marks(CAPTION_LAYER, &marks.captions);
    page.marks(TITLE_LAYER, &marks.title_block);
    page.marks(REVISION_LAYER, &marks.revisions);
    let mut snapshot = DxfSnapshot::default();
    snapshot.header_vars = vec![header("$ACADVER", 1, DxfValue::Str { value: "AC1009".to_string() }), header("$INSUNITS", 70, int(4))];
    snapshot.tables.linetypes = vec![linetype(CONTINUOUS, "Solid line", &[]), linetype(DASHED, "Dashed", &[1.5, -0.75])];
    snapshot.tables.styles = vec![DxfStyle { name: "STANDARD".to_string(), flags: 0, font_name: "txt".to_string(), unknown_group_codes: vec![(40, real(0.0)), (41, real(1.0)), (50, real(0.0)), (71, int(0))] }];
    snapshot.tables.layers = page.layers.into_iter().map(|name| DxfLayer { name, color: 7, linetype: CONTINUOUS.to_string(), flags: 0, unknown_group_codes: Vec::new() }).collect();
    snapshot.entities = page.entities;
    snapshot
}

/// ✍️ The DXF text of the sheet `sheet`, none when the model has no layout for it.
pub fn sheet_dxf(inferred: &ModelInference, sheet: &str, labels: &TitleLabels) -> Option<String> {
    inferred.sheet_layouts.get(sheet).map(|layout| print_dxf_document(&sheet_dxf_snapshot(layout, &drawings(inferred), labels)))
}

/// 📚️ One file name and DXF text per sheet `only` names, or per sheet of the set in print order (a DXF file has one model space, so a sheet set is several files).
pub fn sheets_dxf(model: &ModelSnapshot, inferred: &ModelInference, only: Option<&str>, labels: &TitleLabels) -> Vec<(String, String)> {
    let drawings = drawings(inferred);
    layouts(model, inferred, only).into_iter().map(|layout| (format!("{}.dxf", file_stem(&layout.number)), print_dxf_document(&sheet_dxf_snapshot(layout, &drawings, labels)))).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
