#!/usr/bin/env python3
"""🖊️ Wires pen pressure and brush presets into the existing files. `--check` verifies every anchor and writes nothing.

Run from the repository root after the build round: python3 <this file> --check, then without it. Every anchor must match
exactly the stated number of times, else nothing at all is written."""
import re, sys, pathlib

ROOT = pathlib.Path.cwd()
RASTER = "✏️s/🔌️plugins/🖨️raster"
X = RASTER + "/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any"
E = X + "/✏️editor"
S = X + "/🧬️schema/🧬️mutations"
LEAF = S + "/🖌️paint-stroke"
PIX = "🧰️framework/🔨️modules/🔲️pixels"
PAINT = "🧰️framework/🔨️modules/🗺️surface/🎨️paint"
ENGINE = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements"
WGPU = ENGINE + "/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🖌️paint2d/🦀️.rs"
INTENT = ENGINE + "/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs"
HOST = ENGINE + "/🖌️Paint2dHost/✍️editing"

files, errors = {}, []

def read(path):
    if path not in files:
        files[path] = (ROOT / path).read_text(encoding="utf-8")
    return files[path]

def sub(path, old, new, count=1):
    text = read(path)
    found = text.count(old)
    if found != count:
        errors.append(f"{path}: {found}× instead of {count}× {old[:90]!r}")
        return
    files[path] = text.replace(old, new)

def literal_body(text, open_brace):
    depth = 0
    for at in range(open_brace, len(text)):
        depth += {"{": 1, "}": -1}.get(text[at], 0)
        if depth == 0:
            return text[open_brace + 1:at]
    return ""

def literals(directory, name, fields, wanted=lambda body: True):
    """Inserts `fields` into every struct literal `name { … }`; definitions, impls, return types and patterns are left alone."""
    for file in sorted((ROOT / directory).rglob("*.rs")):
        path = str(file.relative_to(ROOT))
        if "/target/" in path or "🗑️generated" in path:
            continue
        text = read(path)
        out, last = [], 0
        for match in re.finditer(r"(?<![A-Za-z0-9_])" + name + r"\s*\{", text):
            before = text[max(0, match.start() - 48):match.start()]
            if re.search(r"(struct|impl|for|enum|->)\s*(?:[\w:]+::)?$", before):
                continue
            body = literal_body(text, match.end() - 1)
            if ".." in re.sub(r"\d\.\.|\.\.=", "", body) or not wanted(body):
                continue
            out.append(text[last:match.end()] + " " + fields)
            last = match.end()
        if out:
            files[path] = "".join(out) + text[last:]

# --- every literal first, so that the anchored edits below see the final text of the files they share ---
literals(PIX, "PixelBrush", "pen: None,")
literals(PIX, "PixelAlphaBrush", "pen: None,")
for directory in (RASTER, "🧰️framework/🔨️modules/🔲️pixels"):
    literals(directory, "RasterStrokePoint", "pressure: 255,", lambda body: re.search(r"\bx\b", body) is not None)
    # the three literals built from a config or the wire get their real values below; a command handler's tests see the default config
    literals(directory, "RasterBrush", "pressure_size: false, pressure_opacity: false,", lambda body: "size" in body and "config." not in body and "*size" not in body)
literals(RASTER, "PaintStroke", "ps: None,", lambda body: "xs" in body and "brush" not in body)

for path, text in list(files.items()):
    if "/🎮️commands/🖌️paint-stroke/" in path and "/🧪️tests/" in path:
        files[path] = re.sub(r"(built\.brush, RasterBrush \{ )pressure_size: false", r"\1pressure_size: true", text)

# --- pixel kernel ---
EDITING = PIX + "/✍️editing/🦀️.rs"
sub(EDITING, "pub type PixelColor = [u8; 4];", '#[path = "../🖊️pressure/🦀️.rs"]\nmod pressure;\npub use pressure::{quantize_pressure, StrokePen, FULL_PRESSURE};\n\npub type PixelColor = [u8; 4];')
sub(EDITING, "    pub color: PixelColor,\n    pub erase: bool,\n}", "    pub color: PixelColor,\n    pub erase: bool,\n    pub pen: Option<StrokePen>,\n}")
sub(EDITING, "    pub hardness: f64,\n    pub alpha: u8,\n}", "    pub hardness: f64,\n    pub alpha: u8,\n    pub pen: Option<StrokePen>,\n}")
text = read(EDITING)
start = text.find("fn stroke_segment_coverage(")
end = text.find("\n}\n", start)
if start < 0 or end < 0:
    errors.append(EDITING + ": stroke_segment_coverage not found")
else:
    files[EDITING] = text[:start] + "fn stroke_segment_coverage(points:&[[f64;2]],pen:Option<&StrokePen>,size:f64,hardness:f64,x:u32,y:u32,index:usize)->f64{\n    f64::from(pressure::segment_coverage(points,pen,size,hardness,f64::from(x)+0.5,f64::from(y)+0.5,index))/255.0" + text[end:]
sub(EDITING, "    fn stroke(&self) -> Option<(&[[f64;2]], f64, f64, f64)> {", "    fn pen(&self) -> Option<&StrokePen> {\n        match self { Self::Stroke(brush) => brush.pen.as_ref(), Self::AlphaStroke(brush) => brush.pen.as_ref(), _ => None }\n    }\n\n    fn stroke(&self) -> Option<(&[[f64;2]], f64, f64, f64)> {")
sub(EDITING, "stroke_segment_coverage(points,size,hardness,x,y,index)));", "stroke_segment_coverage(points,self.pen(),size,hardness,x,y,index)));")
sub(EDITING, "stroke_segment_coverage(points, size, hardness, self.column, self.row, segments[self.pixel_scan])", "stroke_segment_coverage(points, operation.pen(), size, hardness, self.column, self.row, segments[self.pixel_scan])")
text = read(EDITING)
files[EDITING], n = re.subn(r"(self\.pixel_coverage=self\.pixel_coverage\.max\(stroke_segment_coverage\(points,)(size,hardness,)", r"\1self.operation.pen(),\2", text)
if n != 1:
    errors.append(f"{EDITING}: paged job coverage call matched {n}×")
MATERIAL = PIX + "/🪄️materialize/🖌️stroke/🦀️.rs"
sub(MATERIAL, "    let points = points[start..points.len().min(start + PAINT_CHUNK_POINTS)].to_vec();", "    let range = start..points.len().min(start + PAINT_CHUNK_POINTS);\n    let points = points[range.clone()].to_vec();")
sub(MATERIAL, "PixelAlphaBrush { pen: None, points, size: brush.size", "PixelAlphaBrush { pen: brush.pen.as_ref().map(|pen| pen.slice(range.clone())), points, size: brush.size")
sub(MATERIAL, "PixelBrush { pen: None, points, size: brush.size", "PixelBrush { pen: brush.pen.as_ref().map(|pen| pen.slice(range)), points, size: brush.size")

# --- the stroke leaf ---
L = LEAF + "/🦀️.rs"
sub(L, "PixelRect, StrokeRegion};", "PixelRect, StrokePen, StrokeRegion};")
sub(L, "pub struct RasterStrokePoint {\n    pub x: f64,\n    pub y: f64,\n}", "pub struct RasterStrokePoint {\n    pub x: f64,\n    pub y: f64,\n    pub pressure: u32,\n}")
sub(L, "        Self { x: near(x), y: near(y) }\n    }\n", "        Self { pressure: 255, x: near(x), y: near(y) }\n    }\n\n    /// 🖊️ The same point drawn with `pressure` of 0..=255.\n    pub fn with_pressure(self, pressure: u32) -> Self {\n        Self { pressure, ..self }\n    }\n")
sub(L, "Self { x: x as f64 / RASTER_STROKE_POINT_STEPS,", "Self { pressure: 255, x: x as f64 / RASTER_STROKE_POINT_STEPS,")
sub(L, "    pub opacity: f64,\n    pub color: Vec<f64>,\n}", "    pub opacity: f64,\n    pub color: Vec<f64>,\n    pub pressure_size: bool,\n    pub pressure_opacity: bool,\n}")
sub(L, "    put(&stroke.selection.as_ref().map_or(0, |spans| spans.len()).to_le_bytes());", "    put(&[u8::from(stroke.brush.pressure_size), u8::from(stroke.brush.pressure_opacity)]);\n    put(&stroke.selection.as_ref().map_or(0, |spans| spans.len()).to_le_bytes());")
sub(L, "put(&point.y.to_bits().to_le_bytes()); }", "put(&point.y.to_bits().to_le_bytes()); put(&point.pressure.to_le_bytes()); }")
sub(L, "*point == RasterStrokePoint::on_grid(point.x, point.y)) {", "point.pressure <= 255 && *point == RasterStrokePoint::on_grid(point.x, point.y).with_pressure(point.pressure)) {")
sub(L, "    operation_with_points(payload,points)\n}", "    operation_with_points(payload,points,0)\n}\n\n/// 🖊️ The pen of the `count` points from `first`.\nfn pen(payload: &PaintStroke, first: usize, count: usize) -> Option<StrokePen> {\n    StrokePen::new(payload.points.iter().skip(first).take(count).map(|point| point.pressure.min(255) as u8), payload.brush.pressure_size, payload.brush.pressure_opacity)\n}")
sub(L, "pub fn operation_with_points(payload:&PaintStroke,points:Vec<[f64;2]>)->PixelOperation {", "pub fn operation_with_points(payload:&PaintStroke,points:Vec<[f64;2]>,first:usize)->PixelOperation {")
sub(L, "    let erase = payload.tool == \"eraser\";\n", "    let erase = payload.tool == \"eraser\";\n    let pen = pen(payload, first, points.len());\n")
sub(L, "PixelAlphaBrush { points, ", "PixelAlphaBrush { pen, points, ") if "PixelAlphaBrush { points, " in read(L) else sub(L, "PixelAlphaBrush { pen: None, points, ", "PixelAlphaBrush { pen, points, ")
text = read(L)
files[L], n = re.subn(r"PixelOperation::Stroke\(PixelBrush \{(?: pen: None,)?\n            points,", "PixelOperation::Stroke(PixelBrush {\n            pen,\n            points,", text)
if n != 1:
    errors.append(f"{L}: colour brush matched {n}×")
sub(L, "&operation_with_points(payload, path[chunk].to_vec()), coverage)", "&operation_with_points(payload, path[chunk.clone()].to_vec(), chunk.start), coverage)")

COMPUTE = RASTER + "/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-compute/🦀️.rs"
sub(COMPUTE, "RasterStrokePoint::on_grid(point.x,point.y){", "RasterStrokePoint::on_grid(point.x,point.y).with_pressure(point.pressure){")
text = read(COMPUTE)
files[COMPUTE], n = re.subn(r"(paint_stroke::operation_with_points\(value,(?:[^()]|\([^()]*\))*)\)", r"\1,0)", text, count=1)
if n != 1:
    errors.append(f"{COMPUTE}: operation_with_points matched {n}×")

# --- codecs ---
TEXT = X + "/🚪️io/📝️text/🧬️mutations/🦀️.rs"
sub(TEXT, "        #[dsl(key = \"opens\")]\n        opens: Option<bool>,\n    },", "        #[dsl(key = \"opens\")]\n        opens: Option<bool>,\n        #[dsl(key = \"pressures\")]\n        pressures: Option<Vec<i64>>,\n        #[dsl(key = \"pressure-size\")]\n        pressure_size: Option<bool>,\n        #[dsl(key = \"pressure-opacity\")]\n        pressure_opacity: Option<bool>,\n    },")
sub(TEXT, "            opens: payload.split.as_ref().filter(|split| split.opens).map(|split| split.opens),\n        },", "            opens: payload.split.as_ref().filter(|split| split.opens).map(|split| split.opens),\n            pressures: payload.points.iter().any(|point| point.pressure != 255).then(|| payload.points.iter().map(|point| i64::from(point.pressure)).collect()),\n            pressure_size: payload.brush.pressure_size.then_some(true),\n            pressure_opacity: payload.brush.pressure_opacity.then_some(true),\n        },")
sub(X + "/🚪️io/📝️text/🧬️mutations/📖️.grammar.semio", '(SP "original=" text)? (SP "opens=" bool)?\n', '(SP "original=" text)? (SP "opens=" bool)? (SP "pressures=" numbers)? (SP "pressure-size=" bool)? (SP "pressure-opacity=" bool)?\n')
B = X + "/🚪️io/💾️binary/🧬️mutations/borrowed.rs"
sub(B, "Record(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])),\n            (RasterMutation::PaintStroke(value), [0])", "Record(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14])),\n            (RasterMutation::PaintStroke(value), [0])")
sub(B, "(RasterMutation::FillRegion(_), []) =>", "(RasterMutation::PaintStroke(value), [12]) => Ok(if value.points.iter().any(|point| point.pressure != 255) { FieldProjectionView::List(value.points.len()) } else { FieldProjectionView::Absent }),\n            (RasterMutation::PaintStroke(value), [12, row]) => Ok(FieldProjectionView::Int(i64::from(value.points.get(*row).ok_or_else(projection_path_error)?.pressure))),\n            (RasterMutation::PaintStroke(value), [13]) => Ok(if value.brush.pressure_size { FieldProjectionView::Bool(true) } else { FieldProjectionView::Absent }),\n            (RasterMutation::PaintStroke(value), [14]) => Ok(if value.brush.pressure_opacity { FieldProjectionView::Bool(true) } else { FieldProjectionView::Absent }),\n            (RasterMutation::FillRegion(_), []) =>")
O = X + "/🚪️io/💾️binary/🧬️mutations/original.rs"
sub(O, "color,dx,dy,original,opens,.. } => {\n                let count=stroke_count(dx,dy)?;", "color,dx,dy,original,opens,pressures,pressure_size,pressure_opacity,.. } => {\n                let count=stroke_count(dx,dy)?;\n                if pressures.as_ref().is_some_and(|values|values.len()!=count) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue,\"Raster stroke needs one pressure per point\")); }")
sub(O, "y.saturating_add(dy[index])));", "y.saturating_add(dy[index])).with_pressure(pressures.as_ref().map_or(255,|values|u32::try_from(values[index]).unwrap_or(u32::MAX))));")
sub(O, "hardness:*hardness,opacity:*opacity,color:take(color) };", "hardness:*hardness,opacity:*opacity,color:take(color),pressure_size:pressure_size.unwrap_or(false),pressure_opacity:pressure_opacity.unwrap_or(false) };")

# --- paint command ---
C = E + "/🎮️commands/🖌️paint-stroke/🦀️.rs"
sub(C, "    pub gesture: Option<String>,\n}\n//#endregion 🔖️Payload", "    pub gesture: Option<String>,\n    pub ps: Option<Vec<f64>>,\n}\n\nimpl PaintStroke {\n    /// 📍️ The dispatched samples on the stroke grid, each with its pressure byte.\n    fn samples(&self) -> Vec<RasterStrokePoint> {\n        self.xs.iter().zip(&self.ys).enumerate().map(|(index, (x, y))| RasterStrokePoint::on_grid(*x, *y).with_pressure(u32::from(self.ps.as_ref().and_then(|ps| ps.get(index)).map_or(FULL_PRESSURE, |value| quantize_pressure(*value))))).collect()\n    }\n}\n//#endregion 🔖️Payload")
sub(C, "pub use semio_s_artifact_raster_raster_editor_commands_paint::commands::paint_refusal::", "use semio_framework_pixels::editing::{quantize_pressure, FULL_PRESSURE};\npub use semio_s_artifact_raster_raster_editor_commands_paint::commands::paint_refusal::")
sub(C, "opacity: unit(config.brush_opacity), color };", "opacity: unit(config.brush_opacity), color, pressure_size: config.paint_tools.pressure_size, pressure_opacity: config.paint_tools.pressure_opacity };")
sub(C, "    let points = payload.xs.iter().zip(&payload.ys).map(|(x, y)| RasterStrokePoint::on_grid(*x, *y)).collect();\n", "    let points = payload.samples();\n")
sub(C, "points: payload.xs.iter().zip(&payload.ys).map(|(x, y)| RasterStrokePoint::on_grid(*x, *y)).collect() };", "points: payload.samples() };")
sub(C, "if payload.xs.len() != payload.ys.len() || ", "if payload.xs.len() != payload.ys.len() || payload.ps.as_ref().is_some_and(|ps| ps.len() != payload.xs.len()) || ", 2)
W = E + "/🎮️commands/🖌️paint-stroke/🧵️work/🦀️.rs"
sub(W, "opacity:unit(config.brush_opacity),color}", "opacity:unit(config.brush_opacity),color,pressure_size:config.paint_tools.pressure_size,pressure_opacity:config.paint_tools.pressure_opacity}")
sub(W, "self.columns.advance(&payload.xs,&payload.ys,", "self.columns.advance(&payload.xs,&payload.ys,payload.ps.as_deref(),")
M = E + "/🎮️commands/🖌️paint-stroke/🧵️work/📍️samples/🦀️.rs"
sub(M, "xs:&[f64],ys:&[f64],maximum_work", "xs:&[f64],ys:&[f64],ps:Option<&[f64]>,maximum_work")
sub(M, "if self.failed||xs.len()!=ys.len()||", "if self.failed||xs.len()!=ys.len()||ps.is_some_and(|ps|ps.len()!=xs.len())||")
sub(M, "self.points.push(RasterStrokePoint::on_grid(x,y));", "let pressure=ps.map_or(semio_framework_pixels::editing::FULL_PRESSURE,|ps|semio_framework_pixels::editing::quantize_pressure(ps[self.cursor-1]));self.points.push(RasterStrokePoint::on_grid(x,y).with_pressure(u32::from(pressure)));")
MT = E + "/🎮️commands/🖌️paint-stroke/🧵️work/📍️samples/🧪️tests/🦀️.rs"
text = read(MT)
files[MT], n = re.subn(r"(\.advance\((?:&xs,&ys|&\[0\.0,1\.0,2\.0,3\.0\],&\[0\.0,1\.0,2\.0,3\.0\]),)", r"\1None,", text)
if n != 3:
    errors.append(f"{MT}: advance matched {n}×")

# --- config: paint tool options and the setPaintTool command ---
P = E + "/🎚️config/🖌️paint-tools/🦀️.rs"
sub(P, "use super::RasterConfig;", 'use super::RasterConfig;\n\n#[path = "🖊️presets/🦀️.rs"]\nmod presets;\npub use presets::*;')
sub(P, "    #[state(config)]\n    pub text_edit: String,\n}", "    #[state(config)]\n    pub text_edit: String,\n    #[state(config)]\n    pub pressure_size: bool,\n    #[state(config)]\n    pub pressure_opacity: bool,\n    #[state(config)]\n    pub brush_presets: String,\n}")
sub(P, "text_edit: String::new() } }", "text_edit: String::new(), pressure_size: true, pressure_opacity: false, brush_presets: String::new() } }")
sub(P, "            && (self.gradient_stops.is_empty() ||", "            && parse_brush_presets(&self.brush_presets).is_some()\n            && (self.gradient_stops.is_empty() ||")
CFG = E + "/🎚️config/🦀️.rs"
text = read(CFG)
files[CFG], n = re.subn(r"(pub use paint_tools::\{)", r"\1all_brush_presets, automatic_preset_name, delete_brush_preset, save_brush_preset, stepped_brush_preset, BrushPreset, ", text)
if n != 1:
    errors.append(f"{CFG}: paint_tools re-export matched {n}×")
SET = E + "/🎮️commands/🖌️set-paint-tool/🦀️.rs"
sub(SET, "use crate::config::{gradient_stops_text,", "use crate::config::{all_brush_presets, automatic_preset_name, delete_brush_preset, save_brush_preset, stepped_brush_preset, brush_preset_edits, current_brush, gradient_stops_text,")
sub(SET, "        \"tonalRange\" => tools.tonal_range = payload.value.as_str()?.to_string(),\n", "        \"tonalRange\" => tools.tonal_range = payload.value.as_str()?.to_string(),\n        \"pressureSize\" => tools.pressure_size = payload.value.as_bool()?,\n        \"pressureOpacity\" => tools.pressure_opacity = payload.value.as_bool()?,\n        \"savePreset\" => {\n            let mut brush = current_brush(config, payload.value.as_str().unwrap_or(\"\").trim());\n            if brush.name.is_empty() {\n                brush.name = automatic_preset_name(&brush);\n            }\n            tools.brush_presets = save_brush_preset(&tools.brush_presets, &brush)?;\n        }\n        \"deletePreset\" => {\n            let name = payload.value.as_str().unwrap_or(\"\");\n            let current = current_brush(config, \"\");\n            let matching = || crate::config::all_brush_presets(&config.paint_tools.brush_presets).into_iter().skip(4).find(|preset| preset.sets_the_same(&current)).map(|preset| preset.name);\n            let name = if name.is_empty() { matching()? } else { name.to_string() };\n            tools.brush_presets = delete_brush_preset(&tools.brush_presets, &name)?;\n        }\n")
sub(SET, "    let Some(tools) = stage(payload, cfg.snapshot) else {", "    if matches!(payload.name.as_str(), \"choosePreset\" | \"nextPreset\" | \"previousPreset\") {\n        let presets = all_brush_presets(&cfg.snapshot.paint_tools.brush_presets);\n        let preset = match payload.name.as_str() {\n            \"choosePreset\" => payload.value.as_str().and_then(|name| presets.iter().find(|preset| preset.name == name)),\n            step => stepped_brush_preset(&presets, &current_brush(cfg.snapshot, \"\"), step == \"nextPreset\"),\n        };\n        let Some(preset) = preset else { return Err(crate::commands::paint_refusal::raster_fault(\"raster.paint-tool.invalid\")) };\n        return Ok(Emit::config(brush_preset_edits(preset, cfg.snapshot)));\n    }\n    let Some(tools) = stage(payload, cfg.snapshot) else {")

# --- schemas ---
CS = E + "/🎚️config/🧬️schema"
sub(CS + "/🔣️.json", '"gradientStops", "tonalRange", "shapeKind", "shapeSides", "textEdit"],', '"gradientStops", "tonalRange", "shapeKind", "shapeSides", "textEdit", "pressureSize", "pressureOpacity", "brushPresets"],')
sub(CS + "/🔣️.json", '"textEdit": { "type": "string", "pattern": "^$|^(new|layer):" }\n', '"textEdit": { "type": "string", "pattern": "^$|^(new|layer):" },\n        "pressureSize": { "type": "boolean" },\n        "pressureOpacity": { "type": "boolean" },\n        "brushPresets": { "type": "string", "pattern": "^$|^(\\\\d{2,6}:\\\\d{1,4}:\\\\d{1,4}:[0-3]:[^\\\\n]{1,40})(\\\\n\\\\d{2,6}:\\\\d{1,4}:\\\\d{1,4}:[0-3]:[^\\\\n]{1,40}){0,23}$" }\n')
sub(CS + "/🟦️.ts", "shapeKind:\"rectangle\"|\"roundedRectangle\"|\"ellipse\"|\"line\"|\"polygon\";shapeSides:number;textEdit:string}", "shapeKind:\"rectangle\"|\"roundedRectangle\"|\"ellipse\"|\"line\"|\"polygon\";shapeSides:number;textEdit:string;pressureSize:boolean;pressureOpacity:boolean;brushPresets:string}")
sub(CS + "/🟦️.ts", '["gradientShape","gradientDither","gradientStops","tonalRange","shapeKind","shapeSides","textEdit"]', '["gradientShape","gradientDither","gradientStops","tonalRange","shapeKind","shapeSides","textEdit","pressureSize","pressureOpacity","brushPresets"]')
sub(CS + "/🟦️.ts", 'textEdit:rasterRasterConfigGuardString(row.textEdit,`${at}.textEdit`,{pattern:"^$|^(new|layer):"})};', 'textEdit:rasterRasterConfigGuardString(row.textEdit,`${at}.textEdit`,{pattern:"^$|^(new|layer):"}),pressureSize:rasterRasterConfigGuardBoolean(row.pressureSize,`${at}.pressureSize`),pressureOpacity:rasterRasterConfigGuardBoolean(row.pressureOpacity,`${at}.pressureOpacity`),brushPresets:rasterRasterConfigGuardString(row.brushPresets,`${at}.brushPresets`)};')
sub(CS + "/🛰️.proto", "  uint32 shape_sides = 7;\n}", "  uint32 shape_sides = 7;\n  bool pressure_size = 8;\n  bool pressure_opacity = 9;\n  string brush_presets = 10;\n}")
text = read(CS + "/🔗️.graphql")
files[CS + "/🔗️.graphql"], n = re.subn(r"(type RasterPaintTools \{(?:.*\n)*?)\}", r"\1  pressureSize: Boolean! @state(class: CONFIG)\n  pressureOpacity: Boolean! @state(class: CONFIG)\n  brushPresets: String! @state(class: CONFIG)\n}", text, count=1)
if n != 1:
    errors.append("config graphql: RasterPaintTools not found")
sub(S + "/🔗️.graphql", "type RasterStrokePoint { x: Float!, y: Float! }", "type RasterStrokePoint { x: Float!, y: Float!, pressure: Int! }")
sub(S + "/🔗️.graphql", "opacity: Float!, color: [Float!]! }\n", "opacity: Float!, color: [Float!]!, pressureSize: Boolean!, pressureOpacity: Boolean! }\n")
sub(S + "/🛰️.proto", "message RasterStrokePoint { double x = 1; double y = 2; }", "message RasterStrokePoint { double x = 1; double y = 2; uint32 pressure = 3; }")
sub(S + "/🛰️.proto", "repeated double color = 4; }\n", "repeated double color = 4; bool pressure_size = 5; bool pressure_opacity = 6; }\n", 1)
TS = S + "/🟦️.ts"
sub(TS, "export interface RasterStrokePoint { x: number; y: number }", "export interface RasterStrokePoint { x: number; y: number; pressure: number }")
sub(TS, "color: [number, number, number, number] }\n/** ✂️", "color: [number, number, number, number]; pressureSize: boolean; pressureOpacity: boolean }\n/** ✂️")
sub(TS, '["size", "hardness", "opacity", "color"], "brush");', '["size", "hardness", "opacity", "color", "pressureSize", "pressureOpacity"], "brush");\n  if (typeof brush.pressureSize !== "boolean" || typeof brush.pressureOpacity !== "boolean") throw new TypeError("Invalid brush pressure");')
sub(TS, 'record(point, ["x", "y"], "stroke point");', 'record(point, ["x", "y", "pressure"], "stroke point");')
sub(TS, '    const at = { x: number(entry.x, "stroke point"), y: number(entry.y, "stroke point") };', '    const at = { x: number(entry.x, "stroke point"), y: number(entry.y, "stroke point"), pressure: number(entry.pressure, "stroke pressure", 0, 255) };\n    if (!Number.isInteger(at.pressure)) throw new TypeError("Invalid stroke pressure");')
sub(TS, 'opacity: number(brush.opacity, "brush opacity", 0, 1), color },', 'opacity: number(brush.opacity, "brush opacity", 0, 1), color, pressureSize: brush.pressureSize, pressureOpacity: brush.pressureOpacity },')

J = LEAF + "/🧬️schema/🔣️.json"
sub(J, '        "opacity",\n        "color"\n      ],\n      "properties": {\n        "size": {', '        "opacity",\n        "color",\n        "pressureSize",\n        "pressureOpacity"\n      ],\n      "properties": {\n        "pressureSize": {\n          "type": "boolean",\n          "x-semio-ui": { "widget": "toggle", "role": "value", "label": { "en": "Pressure sets size", "de": "Druck steuert Größe" }, "order": 60 }\n        },\n        "pressureOpacity": {\n          "type": "boolean",\n          "x-semio-ui": { "widget": "toggle", "role": "value", "label": { "en": "Pressure sets opacity", "de": "Druck steuert Deckkraft" }, "order": 70 }\n        },\n        "size": {')
text = read(J)
files[J], n = re.subn(r'("title": "RasterStrokePoint",(?:.*\n)*?        "required": \[\n          "x",\n          "y")(\n        \],\n        "properties": \{\n)', r'\1,\n          "pressure"\2          "pressure": {\n            "type": "integer",\n            "minimum": 0,\n            "maximum": 255,\n            "x-semio-ui": { "widget": "stepper", "role": "value", "label": { "en": "Pressure", "de": "Druck" }, "step": 1, "precision": 0, "order": 30 }\n          },\n', text, count=1)
if n != 1:
    errors.append("paint-stroke schema: points item not found")

# --- language-neutral stroke fixtures: full pressure, both scalings off ---
for file in sorted((ROOT / X).rglob("*.json")):
    path = str(file.relative_to(ROOT))
    if "🧫️fixtures" not in path and "🧪️tests" not in path:
        continue
    text = read(path)
    if '"brush"' not in text or '"points"' not in text:
        continue
    text = re.sub(r'(\{\s*"x":\s*-?[\d.]+,\s*"y":\s*-?[\d.]+)(\s*\})', r'\1, "pressure": 255\2', text)
    files[path] = re.sub(r'("color":\s*\[[^\]]*\])(\s*\})(?=,\s*"points")', r'\1, "pressureSize": false, "pressureOpacity": false\2', text)

# --- wgpu: the surface paint host samples the pen ---
G = PAINT + "/✍️gesture/🦀️.rs"
sub(G, "    pub points:Vec<[f64;2]>,\n    pub params:EditParams,", "    pub points:Vec<[f64;2]>,\n    /// 🖊️ One pressure byte per point.\n    pub pressures:Vec<u8>,\n    pub params:EditParams,")
sub(G, "    pub(super) points:Vec<[f64;2]>,\n    gesture:String,", "    pub(super) points:Vec<[f64;2]>,\n    pub(super) pressures:Vec<u8>,\n    gesture:String,")
sub(G, "tool,points:Vec::new(),params:host.edit_params(tool)", "tool,points:Vec::new(),pressures:Vec::new(),params:host.edit_params(tool)")
sub(G, "points:Vec::with_capacity(STROKE_POINT_CAP)", "points:Vec::with_capacity(STROKE_POINT_CAP),pressures:Vec::with_capacity(STROKE_POINT_CAP)")
sub(G, "gesture.command.points=std::mem::take(&mut gesture.points);", "gesture.command.points=std::mem::take(&mut gesture.points);\n        gesture.command.pressures=std::mem::take(&mut gesture.pressures);")
sub(G, "layer_id:id.clone(),target:host.paint_target,tool,points,params:", "layer_id:id.clone(),target:host.paint_target,tool,pressures:vec![255;points.len()],points,params:", count=2)
sub(G, "        self.points=rolled.points;self.sent=rolled.sent;\n        Some(PaintEditCommand{points:rolled.batch,", "        let batch=self.pressures[self.sent.min(self.pressures.len())..].to_vec();\n        self.pressures.drain(..self.pressures.len().saturating_sub(1));\n        self.points=rolled.points;self.sent=rolled.sent;\n        Some(PaintEditCommand{points:rolled.batch,pressures:batch,")
sub(G, "pub fn push(&mut self,world:Point){", "pub fn push(&mut self,world:Point,pressure:u8){")
sub(G, "self.points.truncate(1);}", "self.points.truncate(1);self.pressures.truncate(1);}")
sub(G, "if self.points.last()!=Some(&point){self.points.push(point);}", "if self.points.last()!=Some(&point){self.points.push(point);self.pressures.push(pressure);}")
sub(G, "        let points=self.points[self.sent..].to_vec();\n", "        let points=self.points[self.sent..].to_vec();\n        let pressures=self.pressures[self.sent..].to_vec();\n")
sub(G, "Some(PaintEditCommand{points,phase:Some(\"stream\")", "Some(PaintEditCommand{points,pressures,phase:Some(\"stream\")")
sub(G, "points:self.points.split_off(self.sent),", "points:self.points.split_off(self.sent),pressures:self.pressures.split_off(self.sent),")
sub(G, "        self.command.points=std::mem::take(&mut self.points);\n", "        self.command.points=std::mem::take(&mut self.points);\n        self.command.pressures=std::mem::take(&mut self.pressures);\n")
sub(G, "PaintEditCommand{points:Vec::new(),phase:Some(\"abort\")", "PaintEditCommand{points:Vec::new(),pressures:Vec::new(),phase:Some(\"abort\")")
sub(G, "if self.points.pop().is_some()||self.gesture.pop().is_some(){", "if self.points.pop().is_some()||self.pressures.pop().is_some()||self.gesture.pop().is_some(){")
sub(G, "if self.layer_id.pop().is_some()||self.points.pop().is_some()||", "if self.layer_id.pop().is_some()||self.points.pop().is_some()||self.pressures.pop().is_some()||")
sub(G, "gesture.push(point);Some(gesture)", "gesture.push(point,host.pointer_pressure);Some(gesture)")
HR = PAINT + "/🖥️raster-host/🦀️.rs"
sub(HR, "    pub(super) paint_edit: Option<PaintEditCommand>,\n", "    pub(super) paint_edit: Option<PaintEditCommand>,\n    pub(super) pointer_pressure: u8,\n")
sub(HR, "            paint_edit: None,\n", "            paint_edit: None,\n            pointer_pressure: 255,\n")
sub(HR, "            gesture.push(world);", "            gesture.push(world, self.pointer_pressure);")
sub(HR, "            gesture.push(self.screen_to_world(sx, sy));\n", "            let pressure = gesture.pressures.last().copied().unwrap_or(255);\n            gesture.push(self.screen_to_world(sx, sy), pressure);\n")
sub(HR, "                    release.points.splice(0..0, pending.points);\n", "                    release.points.splice(0..0, pending.points);\n                    release.pressures.splice(0..0, pending.pressures);\n")
sub(HR, "    pub fn paint_edit(&self)", "    /// 🖊️ The pen pressure of the pointer event about to be handled; `None` for every pointer without one.\n    pub fn set_pointer_pressure(&mut self, pressure: Option<f32>) { self.pointer_pressure = pressure.map_or(255, |value| (f64::from(value).clamp(0.0, 1.0) * 255.0).round() as u8); }\n    pub fn paint_edit(&self)")
HRET = PAINT + "/🧹️host-retirement/🦀️.rs"
sub(HRET, "            paint_edit,\n            keyboard: _,", "            paint_edit,\n            pointer_pressure: _,\n            keyboard: _,")
sub(WGPU, "pub fn paint2d_pointer_modifiers(", "/// 🖊️ Hands the surface the pen pressure of the pointer event about to be routed.\npub fn paint2d_pointer_pressure(surface_id: &str, pressure: Option<f32>) {\n    with_raster_host_mut(surface_id, |host| host.set_pointer_pressure(pressure));\n}\n\npub fn paint2d_pointer_modifiers(")
sub(WGPU, "                for (key, axis) in [(\"xs\", 0), (\"ys\", 1)] {\n                    builder.begin_array(Some(key))?;\n                    for point in points {\n                        builder.number(None, point[axis])?;\n                    }\n                    builder.end_container()?;\n                }\n", "                for (key, axis) in [(\"xs\", 0), (\"ys\", 1)] {\n                    builder.begin_array(Some(key))?;\n                    for point in points {\n                        builder.number(None, point[axis])?;\n                    }\n                    builder.end_container()?;\n                }\n                if matches!(params, EditParams::None) && edit.pressures.iter().any(|pressure| *pressure != 255) {\n                    builder.begin_array(Some(\"ps\"))?;\n                    for pressure in &edit.pressures {\n                        builder.number(None, f64::from(*pressure) / 255.0)?;\n                    }\n                    builder.end_container()?;\n                }\n")
sub(WGPU, "EditParams::None => fields.extend([\"tool\", edit.tool, \"xs\", \"ys\"]),", "EditParams::None => {\n            fields.extend([\"tool\", edit.tool, \"xs\", \"ys\"]);\n            fields.extend(edit.pressures.iter().any(|pressure| *pressure != 255).then_some(\"ps\"));\n        }")
sub(INTENT, "            let result = match intent.event {\n                SceneIntentEvent::PointerDown { x, y, button, modifiers } => semio_renderer_wgpu_engine_board::paint2d::", "            semio_renderer_wgpu_engine_board::paint2d::paint2d_pointer_pressure(&scene.host_id, semio_renderer_wgpu_scene_state::canvas_pen_pressure());\n            let result = match intent.event {\n                SceneIntentEvent::PointerDown { x, y, button, modifiers } => semio_renderer_wgpu_engine_board::paint2d::")

# --- React: a pen's samples carry their pressure ---
R = HOST + "/🟦️.tsx"
sub(R, "let strokePress=0;\n", "let strokePress=0;\n/** 🖊️ The pressures of a pen's samples, by sample; a mouse or finger has none and paints at full strength. */\nconst samplePressure=new WeakMap<PixelPoint,number>();\nconst pressureArgs=(path:readonly PixelPoint[]):{ps?:number[]}=>path.some(point=>samplePressure.has(point))?{ps:path.map(point=>samplePressure.get(point)??1)}:{};\n")
sub(R, "    return layerPoint(active,view.x+(event.clientX-area.left-area.width/2)/view.zoom,view.y+(event.clientY-area.top-area.height/2)/view.zoom);\n", "    const point=layerPoint(active,view.x+(event.clientX-area.left-area.width/2)/view.zoom,view.y+(event.clientY-area.top-area.height/2)/view.zoom);\n    if(event.pointerType===\"pen\"&&event.pressure>0)samplePressure.set(point,event.pressure);\n    return point;\n")
sub(R, "xs:rolled.batch.map(sample=>sample[0]),ys:rolled.batch.map(sample=>sample[1]),", "xs:rolled.batch.map(sample=>sample[0]),ys:rolled.batch.map(sample=>sample[1]),...pressureArgs(rolled.batch as PixelPoint[]),")
sub(R, "xs:batch.map(point=>point[0]),ys:batch.map(point=>point[1]),", "xs:batch.map(point=>point[0]),ys:batch.map(point=>point[1]),...pressureArgs(batch),")
sub(R, "xs:rest.map(point=>point[0]),ys:rest.map(point=>point[1]),", "xs:rest.map(point=>point[0]),ys:rest.map(point=>point[1]),...pressureArgs(rest),")

# --- the helpers both preset routes share ---
sub(P, "/// 🔎️ The stops of the text form,", "/// 🖌️ The brush as it is set now, as a preset called `name`.\npub fn current_brush(config: &RasterConfig, name: &str) -> BrushPreset {\n    BrushPreset::new(name, config.brush_size, config.brush_hardness, config.brush_opacity, config.paint_tools.pressure_size, config.paint_tools.pressure_opacity)\n}\n\n/// 🖊️ The edits choosing `preset` makes: the brush's size, hardness, opacity and what its pressure scales.\npub fn brush_preset_edits(preset: &BrushPreset, config: &RasterConfig) -> Vec<RasterConfigMutation> {\n    let tools = RasterPaintTools { pressure_size: preset.pressure_size, pressure_opacity: preset.pressure_opacity, ..config.paint_tools.clone() };\n    let mut edits = vec![RasterConfigMutation::SetBrushSize(SetBrushSizeEdit { value: preset.size }), RasterConfigMutation::SetBrushHardness(SetBrushHardnessEdit { value: preset.hardness }), RasterConfigMutation::SetBrushOpacity(SetBrushOpacityEdit { value: preset.opacity })];\n    if tools != config.paint_tools {\n        edits.push(RasterConfigMutation::SetPaintTools(tools));\n    }\n    edits\n}\n\n/// 🔎️ The stops of the text form,")
sub(P, "use super::RasterConfig;", "use super::{RasterConfig, RasterConfigMutation, SetBrushHardnessEdit, SetBrushOpacityEdit, SetBrushSizeEdit};")
files[CFG] = read(CFG).replace("pub use paint_tools::{", "pub use paint_tools::{brush_preset_edits, current_brush, ", 1)

# --- keyboard: the next and previous preset ---
V = E + "/🎮️commands/🔭️view"
sub(V + "/🦀️.rs", "    #[path = \"♻️reset-colors/🦀️.rs\"]", "    #[path = \"🖊️brush-presets/🦀️.rs\"]\n    pub mod brush_presets;\n    pub use brush_presets::{next_brush_preset, previous_brush_preset};\n    #[path = \"♻️reset-colors/🦀️.rs\"]")
K = V + "/📇️contracts/🦀️.rs"
sub(K, "    \"increaseBrushHardness\",\n", "    \"increaseBrushHardness\",\n    \"nextBrushPreset\",\n    \"previousBrushPreset\",\n")
sub(K, "    ArtifactToolPublicationContract { tool_id: \"increaseBrushHardness\", lanes: &[ArtifactToolPublicationLane::Config] },\n", "    ArtifactToolPublicationContract { tool_id: \"increaseBrushHardness\", lanes: &[ArtifactToolPublicationLane::Config] },\n    ArtifactToolPublicationContract { tool_id: \"nextBrushPreset\", lanes: &[ArtifactToolPublicationLane::Config] },\n    ArtifactToolPublicationContract { tool_id: \"previousBrushPreset\", lanes: &[ArtifactToolPublicationLane::Config] },\n")
sub(K, "\"view\", \"mod+0,shift+1\"),\n", "\"view\", \"mod+0,shift+1\"),\n    (\"nextBrushPreset\", [\"Next Brush Preset\", \"Nächste Pinselvorgabe\"], [\"Sets the brush to the next saved or built-in preset.\", \"Stellt den Pinsel auf die nächste gespeicherte oder mitgelieferte Vorgabe.\"], \"painting\", \".\"),\n    (\"previousBrushPreset\", [\"Previous Brush Preset\", \"Vorherige Pinselvorgabe\"], [\"Sets the brush to the previous saved or built-in preset.\", \"Stellt den Pinsel auf die vorherige gespeicherte oder mitgelieferte Vorgabe.\"], \"painting\", \",\"),\n")
CM = E + "/🎮️commands/🦀️.rs"
sub(CM, "increase_brush_hardness, reset_colors, set_brush_color,", "increase_brush_hardness, next_brush_preset, previous_brush_preset, reset_colors, set_brush_color,")
sub(CM, "        \"increaseBrushHardness\" as \"increase-brush-hardness\" => increase_brush_hardness::IncreaseBrushHardness,\n", "        \"increaseBrushHardness\" as \"increase-brush-hardness\" => increase_brush_hardness::IncreaseBrushHardness,\n        \"nextBrushPreset\" as \"next-brush-preset\" => next_brush_preset::NextBrushPreset,\n        \"previousBrushPreset\" as \"previous-brush-preset\" => previous_brush_preset::PreviousBrushPreset,\n")
sub(CM, "use crate::commands::{decrease_brush_hardness, increase_brush_hardness, ", "use crate::commands::{decrease_brush_hardness, increase_brush_hardness, next_brush_preset, previous_brush_preset, ")
sub(E + "/🔁️action-bridge/🦀️.rs", "        \"increaseBrushHardness\" => RasterCommand::IncreaseBrushHardness(decode(action, plain())?),\n", "        \"increaseBrushHardness\" => RasterCommand::IncreaseBrushHardness(decode(action, plain())?),\n        \"nextBrushPreset\" => RasterCommand::NextBrushPreset(decode(action, plain())?),\n        \"previousBrushPreset\" => RasterCommand::PreviousBrushPreset(decode(action, plain())?),\n")
sub(E + "/🖥️app/🦀️.rs", "\"setBrushHardness\", \"setPaintTarget\",", "\"setBrushHardness\", \"nextBrushPreset\", \"previousBrushPreset\", \"setPaintTarget\",")
SC = E + "/🔌️app-assembly/🧪️tests/shortcuts.json"
sub(SC, '"de": "In Fenster einpassen" }', '"de": "In Fenster einpassen" },\n    { "keys": ".", "action": "nextBrushPreset", "en": "Next Brush Preset", "de": "Nächste Pinselvorgabe" },\n    { "keys": ",", "action": "previousBrushPreset", "en": "Previous Brush Preset", "de": "Vorherige Pinselvorgabe" }')

# --- the options bar: presets and the two pressure switches under brush, pencil and eraser ---
TOOLS = E + "/🎭️modes/✏️edit/🛠️tools"
sub(TOOLS + "/🌈️paint-tools/🦀️.rs", "/// ✏️ Size, opacity and colour of the pencil.", "/// 🖊️ The brush presets and what the pen's pressure sets.\npub fn presets(config: &RasterConfig, labels: &RasterPlayLabels) -> WindowMeasure {\n    let current = crate::config::current_brush(config, \"\");\n    let all = crate::config::all_brush_presets(&config.paint_tools.brush_presets);\n    let built_in = [labels.preset_fine.as_str(), labels.preset_soft.as_str(), labels.preset_hard.as_str(), labels.preset_airbrush.as_str()];\n    let selected = all.iter().find(|preset| preset.sets_the_same(&current)).map_or_else(String::new, |preset| preset.name.clone());\n    let mut items: Vec<(&str, &str)> = all.iter().enumerate().map(|(index, preset)| (preset.name.as_str(), built_in.get(index).copied().unwrap_or(preset.name.as_str()))).collect();\n    if selected.is_empty() {\n        items.insert(0, (\"\", labels.preset_custom.as_str()));\n    }\n    let toggle = |name: &str, icon: &str, label: &str, pressed: bool| WindowMeasure::Toggle { id: format!(\"raster-brush-{name}\"), icon_id: icon.into(), label: Some(label.to_owned()), pressed, text: Some(label.to_owned()), on_change: set_tool(name) };\n    let mut children = vec![select(\"raster-brush-preset\".into(), labels.preset.as_str(), selected.clone(), &items, set_tool(\"choosePreset\")), toggle(\"savePreset\", \"plus\", labels.preset_save.as_str(), false)];\n    if all.iter().skip(built_in.len()).any(|preset| preset.name == selected) {\n        children.push(toggle(\"deletePreset\", \"minus\", labels.preset_delete.as_str(), false));\n    }\n    children.push(toggle(\"pressureSize\", \"pencil\", labels.pressure_size.as_str(), config.paint_tools.pressure_size));\n    children.push(toggle(\"pressureOpacity\", \"pencil\", labels.pressure_opacity.as_str(), config.paint_tools.pressure_opacity));\n    group(\"raster-tool-options-presets\", labels.preset.as_str(), children)\n}\n\n/// ✏️ Size, opacity and colour of the pencil.")
sub(TOOLS + "/🦀️.rs", "vec![brush::measure(config, labels, tool == \"paintEraser\"), ", "vec![brush::measure(config, labels, tool == \"paintEraser\"), paint_tools::presets(config, labels), ")
sub(TOOLS + "/🦀️.rs", "vec![paint_tools::pencil(config, labels), ", "vec![paint_tools::pencil(config, labels), paint_tools::presets(config, labels), ")
TERM = E + "/🗣️terminology/🦀️.rs"
labels = [("preset", "Brush preset", "Pinselvorgabe"), ("preset_custom", "Own settings", "Eigene Einstellung"), ("preset_save", "Save preset", "Vorgabe speichern"), ("preset_delete", "Delete preset", "Vorgabe löschen"), ("preset_fine", "Fine", "Fein"), ("preset_soft", "Soft", "Weich"), ("preset_hard", "Hard", "Hart"), ("preset_airbrush", "Airbrush", "Sprühpistole"), ("pressure_size", "Pressure sets size", "Druck steuert Größe"), ("pressure_opacity", "Pressure sets opacity", "Druck steuert Deckkraft")]
sub(TERM, "        eraser: native_en \"Eraser\",", "".join(f'        {key}: native_en "{en}", native_de "{de}", reuse_en "{en}", reuse_de "{de}";\n' for key, en, de in labels) + "        eraser: native_en \"Eraser\",")
sub("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📢️fault-notices/🔣️.json", '  "notFault": [\n', '  "notFault": [\n    "raster-brush-preset",\n    "raster-tool-options-presets",\n')

if errors:
    print("\n".join(errors))
    sys.exit(f"{len(errors)} anchors failed; nothing written")
if "--check" not in sys.argv:
    for path, text in files.items():
        if text != (ROOT / path).read_text(encoding="utf-8"):
            (ROOT / path).write_text(text, encoding="utf-8")
print(sum(text != (ROOT / path).read_text(encoding="utf-8") for path, text in files.items()) if "--check" in sys.argv else len(files), "files", "would change" if "--check" in sys.argv else "read")
