#!/usr/bin/env python3
"""🔒️ Wires the transparency lock and the magic eraser into existing files.

Every edit is anchored and counted. `--check` applies everything in memory and writes nothing; without it the files are
written only when every anchor matched. Run after the Rust build round, and last of the colour-wave2 scripts (curves,
pressure presets, notices). Usage: python3 colour-wave2-lock-eraser-apply.py [--check]
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[7]
RASTER = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster"
X = RASTER + "/🏅️standards/🔖️1/🪆️subsets/✳️any"
S = X + "/🧬️schema"
M = S + "/🧬️mutations"
E = X + "/✏️editor"
IO = X + "/🚪️io"
OWNED = RASTER + "/🔨️modules/🏠️host/🧰️owned"
PIXELS = "🧰️framework/🔨️modules/🔲️pixels"
PAINT = "🧰️framework/🔨️modules/🗺️surface/🎨️paint"
WGPU = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🖌️paint2d/🦀️.rs"

files = {}
failures = []


def load(path):
    if path not in files:
        files[path] = (ROOT / path).read_text(encoding="utf-8")
    return files[path]


def rep(path, old, new, count=1):
    text = load(path)
    found = text.count(old)
    if found != count:
        failures.append(f"{path}: expected {count}× {old[:90]!r}, found {found}")
        return
    files[path] = text.replace(old, new)


def after(path, anchor, addition, count=1):
    rep(path, anchor, anchor + addition, count)


def before(path, anchor, addition, count=1):
    rep(path, anchor, addition + anchor, count)


def line_after(path, prefix, addition, count=1):
    """Inserts `addition` as new lines after the line(s) containing `prefix`."""
    text = load(path)
    lines = text.split("\n")
    hits = [index for index, line in enumerate(lines) if prefix in line]
    if len(hits) != count:
        failures.append(f"{path}: expected {count} line(s) with {prefix[:90]!r}, found {len(hits)}")
        return
    for index in reversed(hits):
        lines.insert(index + 1, addition)
    files[path] = "\n".join(lines)


def grow(path, pattern, addition):
    """Inserts `addition` between the two groups of the one match of `pattern`, whatever other fields were added before."""
    text = load(path)
    found = list(re.finditer(pattern, text))
    if len(found) != 1:
        failures.append(f"{path}: expected 1 match of {pattern!r}, found {len(found)}")
        return
    files[path] = text[: found[0].end(1)] + addition + text[found[0].end(1) :]


def block_end(text, open_at):
    depth = 0
    index = open_at
    while index < len(text):
        char = text[index]
        if char == '"':
            index += 1
            while text[index] != '"':
                index += 2 if text[index] == "\\" else 1
        elif char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return index
        index += 1
    raise ValueError("unbalanced block")


def json_property_after(path, key, addition):
    text = load(path)
    at = text.find(f'"{key}": {{')
    if at < 0:
        failures.append(f"{path}: property {key!r} not found")
        return
    end = block_end(text, text.index("{", at))
    files[path] = text[: end + 1] + addition + text[end + 1 :]


# region 🧮️PixelKernels
line_after(PIXELS + "/✍️editing/🦀️.rs", "pub use flood::{", '#[path="🔒️alpha-lock/🦀️.rs"]\npub mod alpha_lock;\n#[path="🧽️similar/🦀️.rs"]\npub mod similar;')
ownership = PIXELS + "/🧪️testing/🧭️ownership/🔣️.json"
text = load(ownership)
for suffix, extra in (("✍️editing/🟦️.ts", ("✍️editing/🔒️alpha-lock/🟦️.ts", "✍️editing/🧽️similar/🟦️.ts")), ("✍️editing/🧪️tests/🟦️.ts", ("✍️editing/🔒️alpha-lock/🧪️tests/🟦️.ts", "✍️editing/🧽️similar/🧪️tests/🟦️.ts"))):
    match = re.search(r'([ \t]*)"([^"\n]*?)' + re.escape(suffix) + r'"', text)
    if match:
        indent, prefix = match.group(1), match.group(2)
        text = text[: match.end()] + "".join(f',\n{indent}"{prefix}{item}"' for item in extra) + text[match.end() :]
    else:
        failures.append(f"{ownership}: {suffix} not listed")
files[ownership] = text
# endregion 🧮️PixelKernels

# region 🧬️Model
model = S + "/📐️layer-model/🦀️.rs"
text = load(model)
match = re.search(r"\n    Pixel \{.*?\n(?P<indent>[ \t]+)clipping: bool,\n", text, re.S)
if match:
    indent = match.group("indent")
    text = text[: match.end()] + f'{indent}#[value(default, skip_serializing_if = "is_false")]\n{indent}alpha_locked: bool,\n' + text[match.end() :]
    files[model] = text
else:
    failures.append(f"{model}: Pixel variant clipping field not found")

patch = S + "/🖼️asset-content-and-patch/🦀️.rs"
rep(patch, "    pub clipping: Option<bool>,\n", "    pub clipping: Option<bool>,\n    #[value(default, skip_serializing_if = \"Option::is_none\")]\n    pub alpha_locked: Option<bool>,\n")

helpers = S + "/🌳️layer-tree-helpers/🦀️.rs"
rep(helpers, "RasterLayerNode::Pixel { name, visible, locked, clipping, ", "RasterLayerNode::Pixel { name, visible, locked, clipping, alpha_locked, ")
text = load(helpers)
start = text.find("RasterLayerNode::Pixel { name, visible, locked, clipping, alpha_locked, ")
at = text.find("clipping: *clipping,", start)
if start >= 0 and at >= 0:
    end = at + len("clipping: *clipping,")
    files[helpers] = text[:end] + "\n            alpha_locked: *alpha_locked," + text[end:]
else:
    failures.append(f"{helpers}: pixel clone not found")

clone = OWNED + "/🧬️snapshot-clone/🦀️.rs"
rep(clone, "RasterLayerNode::Pixel { visible, locked, clipping, ", "RasterLayerNode::Pixel { visible, locked, clipping, alpha_locked, ")
text = load(clone)
start = text.find("RasterLayerNode::Pixel { visible, locked, clipping, alpha_locked, ")
at = text.find("clipping: *clipping,", start)
if start >= 0 and at >= 0:
    end = at + len("clipping: *clipping,")
    files[clone] = text[:end] + "\n                alpha_locked: *alpha_locked," + text[end:]
else:
    failures.append(f"{clone}: pixel skeleton not found")

apply_tree = S + "/🔺️diff/🌲️layer-tree-apply/🦀️.rs"
rep(apply_tree, "RasterLayerNode::Pixel { name, visible, locked, clipping, ", "RasterLayerNode::Pixel { name, visible, locked, clipping, alpha_locked, ")
text = load(apply_tree)
line = "            if let Some(value)=patch.clipping {inverse.clipping=Some(*clipping);*clipping=value;}\n"
first = text.find(line)
if first >= 0:
    end = first + len(line)
    files[apply_tree] = text[:end] + "            if let Some(value)=patch.alpha_locked {inverse.alpha_locked=Some(*alpha_locked);*alpha_locked=value;}\n" + text[end:]
else:
    failures.append(f"{apply_tree}: clipping apply line not found")

absorb = S + "/🔺️diff/🧮️inverse-and-absorb/🦀️.rs"
rep(absorb, "RasterLayerNode::Pixel { name, visible, locked, clipping, ", "RasterLayerNode::Pixel { name, visible, locked, clipping, alpha_locked, ")
text = load(absorb)
line = "inverse.clipping = patch.clipping.map(|_| *clipping);"
first = text.find(line)
if first >= 0:
    end = first + len(line)
    files[absorb] = text[:end] + "\n            inverse.alpha_locked = patch.alpha_locked.map(|_| *alpha_locked);" + text[end:]
else:
    failures.append(f"{absorb}: clipping inverse line not found")
rep(absorb, "    take!(clipping);\n", "    take!(clipping);\n    take!(alpha_locked);\n")

# Every literal constructor of a pixel layer states the new field next to its clipping flag.
for source in sorted((ROOT / "✏️s/🔌️plugins/🖨️raster").rglob("*.rs")):
    if "🗑️generated" in source.parts:
        continue
    path = source.relative_to(ROOT).as_posix()
    text = load(path)
    edits = []
    for found in re.finditer(r"RasterLayerNode::Pixel\s*\{", text):
        open_at = found.end() - 1
        body = text[open_at : block_end(text, open_at) + 1]
        literal = re.search(r"\bclipping\s*:\s*(true|false|row\.clipping)\b", body)
        if literal and "alpha_locked" not in body:
            value = "row.alpha_locked" if literal.group(1) == "row.clipping" else "false"
            edits.append((open_at + literal.end(), f", alpha_locked: {value}"))
    for at, addition in reversed(edits):
        text = text[:at] + addition + text[at:]
    files[path] = text
# endregion 🧬️Model

# region 🗃️Persistence
sqlite = IO + "/🪶️sqlite/📸️snapshot"
rep(sqlite + "/🗄️.sql", "CREATE TABLE raster_pixel(id INTEGER PRIMARY KEY REFERENCES raster_layer(id), width INTEGER, height INTEGER, image_key TEXT);", "CREATE TABLE raster_pixel(id INTEGER PRIMARY KEY REFERENCES raster_layer(id), width INTEGER, height INTEGER, image_key TEXT, alpha_locked INTEGER NOT NULL);")
rep(sqlite + "/🦀️.rs", "RasterLayerNode::Pixel{width,height,image_key,content,..}=>{p.insert_key(\"raster_pixel\",key,&[optional_unsigned(*width),optional_unsigned(*height),image_key.as_deref().map(Cell::Text).unwrap_or(Cell::Null)])?;",
    "RasterLayerNode::Pixel{width,height,image_key,content,alpha_locked,..}=>{p.insert_key(\"raster_pixel\",key,&[optional_unsigned(*width),optional_unsigned(*height),image_key.as_deref().map(Cell::Text).unwrap_or(Cell::Null),Cell::Integer(i64::from(*alpha_locked))])?;")
rep(sqlite + "/🦀️.rs", "(\"raster_pixel\",4)", "(\"raster_pixel\",5)")
rep(sqlite + "/🦀️.rs", "mask,width:Self::optional_unsigned(v,1)?,", "mask,alpha_locked:Self::boolean(v,4)?,width:Self::optional_unsigned(v,1)?,")
rep(sqlite + "/🟦️.ts", "v.imageKey===undefined?null:text(v.imageKey)],id);if(v.content", "v.imageKey===undefined?null:text(v.imageKey),bool(v.alphaLocked===true)],id);if(v.content")
rep(sqlite + "/🟦️.ts", "if(key!==undefined)node.imageKey=key;", "if(key!==undefined)node.imageKey=key;if(boolean(row,4))node.alphaLocked=true;")
independent = sqlite + "/🧪️tests/🧫️fixtures/🔬️independent/🔣️.json"
text = load(independent)
match = re.search(r'("raster_pixel": \{\s*"columns": \[[^\]]*?"image_key")(\s*\],\s*"rows": \[\s*\[[^\]]*?)(\n\s*\])', text)
if match:
    files[independent] = text[: match.start()] + match.group(1) + ',\n        "alpha_locked"' + match.group(2) + ',\n          "0"' + match.group(3) + text[match.end() :]
else:
    failures.append(f"{independent}: raster_pixel table not found")

record = IO + "/📝️text/📸️snapshot/📦️record/🦀️.rs"
rep(record, " clipping:bool,\n opacity:f32,\n", " clipping:bool,\n alpha_locked:bool,\n opacity:f32,\n")
rep(record, "clipping:*clipping,opacity:*opacity,", "clipping:*clipping,alpha_locked:false,opacity:*opacity,")
rep(record, "RasterLayerNode::Pixel{width,height,image_key,content,..}=>{if let Some(content)=content{", "RasterLayerNode::Pixel{width,height,image_key,content,alpha_locked,..}=>{layer.alpha_locked=*alpha_locked;if let Some(content)=content{")
rep(record, "\"group\"=>{if row.width.is_some()", "\"group\"=>{if row.alpha_locked||row.width.is_some()")
rep(record, "\"adjustment\"=>{if row.width.is_some()", "\"adjustment\"=>{if row.alpha_locked||row.width.is_some()")
rep(IO + "/📝️text/📸️snapshot/📦️record/🪄️paged-transform/🧪️tests/🦀️.rs", "clipping: false, opacity: 1.0,", "clipping: false, alpha_locked: false, opacity: 1.0,")
rep(IO + "/📝️text/📸️snapshot/📖️.grammar.semio", '{"clipping" "=" BOOL} |', '{"clipping" "=" BOOL} | {"alpha-locked" "=" BOOL} |')
rep(IO + "/📝️text/📸️snapshot/🟦️.ts", 'if (node.kind === "pixel") return { ...common, ', 'if (node.kind === "pixel") return { ...common, ...(node.alphaLocked ? { alphaLocked: true } : {}), ')
# endregion 🗃️Persistence

# region 📐️Schemas
json_property_after(S + "/🔣️.json", "clipping", ',\n            "alphaLocked": {\n              "type": "boolean",\n              "x-semio-ui": {\n                "widget": "toggle",\n                "role": "value",\n                "label": {\n                  "en": "Lock transparent pixels",\n                  "de": "Transparente Pixel sperren"\n                },\n                "description": {\n                  "en": "Edits change colours only; transparency stays as it is.",\n                  "de": "Bearbeitungen ändern nur Farben; die Transparenz bleibt erhalten."\n                },\n                "group": "appearance",\n                "order": 66\n              }\n            }')
text = load(S + "/🔗️.graphql")
at = text.find("  clipping: Boolean!\n")
if at >= 0:
    end = at + len("  clipping: Boolean!\n")
    files[S + "/🔗️.graphql"] = text[:end] + "  alphaLocked: Boolean\n" + text[end:]
else:
    failures.append(S + "/🔗️.graphql: clipping not found")
text = load(S + "/🟦️.ts")
at = text.find("  clipping?: boolean;\n")
if at >= 0:
    end = at + len("  clipping?: boolean;\n")
    files[S + "/🟦️.ts"] = text[:end] + "  alphaLocked?: boolean;\n" + text[end:]
else:
    failures.append(S + "/🟦️.ts: clipping not found")
line_after(S + "/🟦️.ts", '...(row["content"] == null ? {} : { content: parseRasterLayerContent(', '      ...(row["alphaLocked"] === undefined ? {} : { alphaLocked: rasterRasterArtifactGuardBoolean(row["alphaLocked"], `${at}.alphaLocked`) }),')
rep(S + "/🛰️.proto", "  optional semio.s.raster.content.v1.RasterLayerContent content = 13;\n}", "  optional semio.s.raster.content.v1.RasterLayerContent content = 13;\n  bool alpha_locked = 14;\n}")
json_property_after(S + "/🔺️diff/🔣️.json", "clipping", ',\n        "alphaLocked": {\n          "type": [\n            "boolean",\n            "null"\n          ]\n        }')
rep(S + "/🔺️diff/🔗️.graphql", "  clipping: Boolean\n", "  clipping: Boolean\n  alphaLocked: Boolean\n")
rep(S + "/🔺️diff/🟦️.ts", "  clipping?: boolean;\n", "  clipping?: boolean;\n  alphaLocked?: boolean;\n")
line_after(S + "/🔺️diff/🟦️.ts", '...(row["clipping"] == null ? {} :', '    ...(row["alphaLocked"] == null ? {} : { alphaLocked: rasterRasterDiffGuardBoolean(row["alphaLocked"], `${at}.alphaLocked`) }),')
rep(S + "/🔺️diff/🛰️.proto", "  optional bool clipping = 15;\n", "  optional bool clipping = 15;\n  optional bool alpha_locked = 17;\n")
# endregion 📐️Schemas

# region 🔒️ColdEnforcement
canvas = S + "/🔺️diff/🖌️repaint-canvas/🦀️.rs"
rep(canvas, "    pub mask: Option<RasterLayerMask>,\n", "    pub mask: Option<RasterLayerMask>,\n    pub alpha_locked: bool,\n")
rep(canvas, "mask: Some(mask), extent: (None, None), placement }", "mask: Some(mask), extent: (None, None), placement, alpha_locked: false }")
rep(canvas, "Ok(Canvas { source, previous: image_key.clone(), mask: None, extent: (*width, *height), placement })",
    "let alpha_locked = matches!(layer, RasterLayerNode::Pixel { alpha_locked: true, .. });\n    Ok(Canvas { source, previous: image_key.clone(), mask: None, extent: (*width, *height), placement, alpha_locked })")
rep(canvas, "pub fn painted(canvas: Canvas, pixels: Vec<u8>, layer_id: &str) -> Painted {\n",
    "pub fn painted(canvas: Canvas, mut pixels: Vec<u8>, layer_id: &str) -> Painted {\n    if canvas.alpha_locked {\n        if let Some(frame) = canvas.source.frames.first() {\n            semio_framework_pixels::editing::alpha_lock::lock_alpha(&frame.rgba8, &mut pixels);\n        }\n    }\n")
text = load(canvas)
region = text.find("pub fn painted_region")
if region >= 0:
    call = re.search(r"\bpainted\((target|canvas)\b", text[region:])
    if call:
        start = region + call.start()
        name = call.group(1)
        files[canvas] = text[:start] + f"painted(Canvas {{ alpha_locked: false, ..{name} }}" + text[start + len(call.group(0)) :]
    else:
        failures.append(f"{canvas}: painted call inside painted_region not found")
else:
    failures.append(f"{canvas}: painted_region not found")

paint_stroke = M + "/🖌️paint-stroke/🦀️.rs"
rep(paint_stroke, "let canvas = canvas(&payload.layer_id, &payload.target, base)?;\n    let Some(frame)",
    "let canvas = canvas(&payload.layer_id, &payload.target, base)?;\n    if canvas.alpha_locked && payload.tool == \"eraser\" {\n        return Err(Refusal::Error(\"mutation.target-mismatch\", format!(\"Layer \\\"{}\\\" has its transparent pixels locked.\", payload.layer_id)));\n    }\n    let Some(frame)")
apply_filter = M + "/🌈️apply-filter/🦀️.rs"
rep(apply_filter, "let canvas = canvas(&payload.layer_id, FILTER_TARGET, base)?;\n",
    "let canvas = canvas(&payload.layer_id, FILTER_TARGET, base)?;\n    if canvas.alpha_locked && moves_alpha(&payload.filter) {\n        return Err(Refusal::Error(\"mutation.target-mismatch\", format!(\"Layer \\\"{}\\\" has its transparent pixels locked.\", payload.layer_id)));\n    }\n")
before(apply_filter, "/// 🌈️ Runs `payload` on `base`'s target image", "/// 🫥️ Whether `filter` takes transparency away or moves it, which a locked layer refuses.\npub fn moves_alpha(filter: &str) -> bool {\n    matches!(filter, \"clear\" | \"flipHorizontal\" | \"flipVertical\")\n}\n\n")
# endregion 🔒️ColdEnforcement

# region 🧵️ChunkedCompute
compute = OWNED + "/🔲️pixel-compute/🦀️.rs"
before(compute, "#[derive(Default,semio_framework_value::RetireOwned)]\nstruct ComputeOwned", "#[path=\"🔒️alpha-lock/🦀️.rs\"]\nmod alpha_lock;\n#[path=\"🧽️erase-similar/🦀️.rs\"]\nmod erase_similar_pixels;\n\n")
rep(compute, "paint_stroke,retouch_stroke,transform_image,write_pixel_region};", "paint_stroke,retouch_stroke,transform_image,write_pixel_region,erase_similar};")
rep(compute, "AdmitKernel,Kernel,Done", "AdmitKernel,Kernel,LockAlpha,Erase,Done")
rep(compute, "        RasterMutation::RetouchStroke(value) => Some((&value.layer_id,\"pixels\")),\n",
    "        RasterMutation::RetouchStroke(value) => Some((&value.layer_id,\"pixels\")),\n        RasterMutation::EraseSimilar(value) => Some((&value.layer_id,&value.target)),\n")
rep(compute, "        RasterMutation::RetouchStroke(value) => value.selection.as_ref(),\n",
    "        RasterMutation::RetouchStroke(value) => value.selection.as_ref(),\n        RasterMutation::EraseSimilar(value) => value.selection.as_ref(),\n")
rep(compute, "        RasterMutation::RetouchStroke(value) => retouch_stroke::invariant(value).is_ok(),\n",
    "        RasterMutation::RetouchStroke(value) => retouch_stroke::invariant(value).is_ok(),\n        RasterMutation::EraseSimilar(value) => erase_similar::invariant(value).is_ok(),\n")
before(compute, "fn compute_error(message: &'static str)", "/// 🌱️ The seed and tolerance of an operation that first floods the connected region.\nfn flood_seed(operation:&RasterMutation)->Option<(u32,u32,u32)>{\n    match operation{\n        RasterMutation::FillRegion(value)=>Some((value.seed.x,value.seed.y,value.tolerance)),\n        RasterMutation::EraseSimilar(value) if value.contiguous=>Some((value.seed.x,value.seed.y,value.tolerance)),\n        _=>None,\n    }\n}\n\n")
rep(compute, "Phase::Operation=>if matches!(operation,RasterMutation::FillRegion(_))&&!self.flood_complete{", "Phase::Operation=>if flood_seed(operation).is_some()&&!self.flood_complete{")
rep(compute, "            Phase::Done=>{},\n",
    "            Phase::LockAlpha=>demand.copy_bytes=((self.count()?-self.cursor)*4).min(body.min(32768)/4*4).max(4),\n            Phase::Erase=>{let remaining=self.count()?*4-data.after.as_ref().map_or(0,|image|image.pixels.len());demand.copy_bytes=if remaining==0{0}else{remaining.min(body.min(32768)/4*4).max(4)};},\n            Phase::Done=>{},\n")
rep(compute, "if source.geometry_ready()&&source.descriptor()?.protected{return Err(compute_error(\"pixel layer is protected\"))}",
    "if source.geometry_ready()&&source.descriptor()?.protected{return Err(compute_error(\"pixel layer is protected\"))}if alpha_lock::locked(snapshot,operation)&&alpha_lock::erases(operation){return Err(compute_error(\"pixel layer transparency is locked\"))}")
rep(compute, "        if matches!(self.phase,Phase::Seed|Phase::FillWindow|Phase::Merge){return self.advance_pixels(snapshot,operation,demand,grant,work_budget);}\n",
    "        if matches!(self.phase,Phase::Seed|Phase::FillWindow|Phase::Merge){return self.advance_pixels(snapshot,operation,demand,grant,work_budget);}\n        if self.phase==Phase::LockAlpha{return self.advance_lock(snapshot,operation,demand,grant,work_budget);}\n        if self.phase==Phase::Erase{return self.advance_erase(operation,demand,grant,work_budget);}\n")
rep(compute, "else if let RasterMutation::FillRegion(value)=operation {\n                    if self.flood_complete {\n                        data.operation=Some(fill_region::fill_operation(&value.target,&value.color));\n                        self.phase=Phase::AdmitEdit;\n",
    "else if let Some((x,y,_))=flood_seed(operation) {\n                    if self.flood_complete {\n                        if let RasterMutation::FillRegion(value)=operation{data.operation=Some(fill_region::fill_operation(&value.target,&value.color));self.phase=Phase::AdmitEdit;}else{self.phase=Phase::ReserveWrite;}\n")
rep(compute, "if value.seed.x>=image.width || value.seed.y>=image.height {return Err", "if x>=image.width || y>=image.height {return Err")
rep(compute, "                else if kernel_intent(operation).is_some(){self.phase=Phase::AdmitKernel;}\n",
    "                else if matches!(operation,RasterMutation::EraseSimilar(_)){self.phase=Phase::ReserveWrite;}\n                else if kernel_intent(operation).is_some(){self.phase=Phase::AdmitKernel;}\n")
rep(compute, "let RasterMutation::FillRegion(value)=operation else{return Err(compute_error(\"flood operation missing\"));};",
    "let Some((x,y,tolerance))=flood_seed(operation) else{return Err(compute_error(\"flood operation missing\"));};")
rep(compute, "PixelFloodSelectionJob::new(source.clone(),value.seed.x,value.seed.y,value.tolerance as u8)", "PixelFloodSelectionJob::new(source.clone(),x,y,tolerance as u8)")
rep(compute, "data.after=Some(RasterImage{width:image.width,height:image.height,pixels});self.phase=Phase::Write;}",
    "data.after=Some(RasterImage{width:image.width,height:image.height,pixels});self.phase=if matches!(operation,RasterMutation::EraseSimilar(_)){Phase::Erase}else{Phase::Write};}")
rep(compute, "data.segments=storage.scratch;self.phase=Phase::Done;}", "data.segments=storage.scratch;self.phase=self.finished_phase(snapshot,operation);}")
rep(compute, "data.after=data.before.take();self.stroke_changed=Some(self.seeded||self.merged);self.phase=Phase::Done;}",
    "data.after=data.before.take();self.stroke_changed=Some(self.seeded||self.merged);self.phase=self.finished_phase(snapshot,operation);}")
text = load(compute)
kernel = next((line for line in text.split("\n") if line.lstrip().startswith("Phase::Kernel=>{")), None)
if kernel and kernel.count("self.phase=Phase::Done;") == 1:
    files[compute] = text.replace(kernel, kernel.replace("self.phase=Phase::Done;", "self.phase=self.finished_phase(snapshot,operation);"))
else:
    failures.append(f"{compute}: Kernel arm not found")
rep(compute, "Phase::Begin|Phase::Source|Phase::Seed|Phase::FillWindow|Phase::Merge=>unreachable!(),",
    "Phase::Begin|Phase::Source|Phase::Seed|Phase::FillWindow|Phase::Merge|Phase::LockAlpha|Phase::Erase=>unreachable!(),")

candidate = OWNED + "/🧩️mutation-candidate/🦀️.rs"
rep(candidate, "            RasterMutation::GradientFill(value) => Some(&value.layer_id),\n",
    "            RasterMutation::GradientFill(value) => Some(&value.layer_id),\n            RasterMutation::EraseSimilar(value) => Some(&value.layer_id),\n            RasterMutation::ChangeLayerAlphaLocked(value) => Some(&value.layer_id),\n")
before(candidate, "            RasterMutation::ChangeLayerVisible(value) => {\n",
    "            RasterMutation::ChangeLayerAlphaLocked(value) => {\n                if !admit_clone(cx,size_of::<bool>(),0,0) {\n                    return Ok(false);\n                }\n                let RasterLayerNode::Pixel { alpha_locked, .. } =\n                    RasterLayerLocator::node_at_mut(snapshot, self.primary.ok_or(\"raster-store.mutation-address\")?).ok_or(\"raster-store.mutation-target-lost\")? else { return Err(\"raster-store.mutation-target-kind\") };\n                *alpha_locked = value.alpha_locked;\n                record_clone(cx,size_of::<bool>(),0,0)?;\n            }\n")
rep(candidate, "| RasterMutation::RetouchStroke(_) => {\n                return Err(\"raster-store.pixel-publication-dispatch\");",
    "| RasterMutation::RetouchStroke(_) | RasterMutation::EraseSimilar(_) => {\n                return Err(\"raster-store.pixel-publication-dispatch\");")
rep(OWNED + "/🧩️mutation-candidate/📜️demands/🦀️.rs", "|RasterMutation::ChangeLayerClipping(_)=>", "|RasterMutation::ChangeLayerClipping(_)|RasterMutation::ChangeLayerAlphaLocked(_)=>")
inverse = OWNED + "/🧩️mutation-candidate/↩️inverse/🦀️.rs"
rep(inverse, "change_guides,change_layer_clipping};", "change_guides,change_layer_clipping,change_layer_alpha_locked};")
rep(inverse, "Clipping(&'a str,bool),", "Clipping(&'a str,bool),AlphaLocked(&'a str,bool),")
rep(inverse, "Self::Clipping(id,_)=>[Some(id),None,None],", "Self::Clipping(id,_)=>[Some(id),None,None],Self::AlphaLocked(id,_)=>[Some(id),None,None],")
line_after(inverse, "Self::Clipping(id,clipping)=>RasterMutation::ChangeLayerClipping(", "  Self::AlphaLocked(id,alpha_locked)=>RasterMutation::ChangeLayerAlphaLocked(change_layer_alpha_locked::ChangeLayerAlphaLocked{layer_id:text(id),alpha_locked}),")
before(inverse, "   RasterMutation::MoveLayer(_)=>{let transform=", "   RasterMutation::ChangeLayerAlphaLocked(_)=>match layer{RasterLayerNode::Pixel{alpha_locked,..}=>Some(Row::AlphaLocked(id,*alpha_locked)),_=>None},\n")
# endregion 🧵️ChunkedCompute

# region 🧬️MutationRegistry
line_after(M + "/🏷️layer-properties/🦀️.rs", "pub mod change_layer_clipping;", "#[path = \"../🔒️change-layer-alpha-locked/🦀️.rs\"]\npub mod change_layer_alpha_locked;")
line_after(M + "/🖌️pixels/🦀️.rs", "pub mod gradient_fill;", "#[path = \"../🧽️erase-similar/🦀️.rs\"]\npub mod erase_similar;")
registry = M + "/🦀️.rs"
line_after(registry, "use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_clipping;", "use semio_s_artifact_raster_raster_mutations_pixels::erase_similar;\nuse semio_s_artifact_raster_raster_mutations_layer_props::change_layer_alpha_locked;")
line_after(registry, "ChangeLayerContent(change_layer_content::ChangeLayerContent),", "    ChangeLayerAlphaLocked(change_layer_alpha_locked::ChangeLayerAlphaLocked),\n    EraseSimilar(erase_similar::EraseSimilar),")
rep(registry, "GradientFill, RetouchStroke))]", "GradientFill, RetouchStroke, EraseSimilar))]")
rep(registry, "RasterMutation::RetouchStroke(_) | RasterMutation::ChangeLayerContent(_)) => {", "RasterMutation::RetouchStroke(_) | RasterMutation::ChangeLayerContent(_) | RasterMutation::EraseSimilar(_)) => {")
rep(M + "/🌉️codec-bridge/🦀️.rs", "\"change-layer-content\"];", "\"change-layer-content\", \"change-layer-alpha-locked\", \"erase-similar\"];")
rep(M + "/🎯️targets/🦀️.rs", "RasterMutation::FillRegion(value)=>[\"layer/\",&value.layer_id]",
    "RasterMutation::FillRegion(value)=>[\"layer/\",&value.layer_id],RasterMutation::ChangeLayerAlphaLocked(value)=>[\"layer/\",&value.layer_id],RasterMutation::EraseSimilar(value)=>[\"layer/\",&value.layer_id]")
after(M + "/🔣️.json", '"$ref": "https://json.schemas.assets.semio-tech.com/s/raster/raster/mutation/change-layer-content/schema.json"\n    }',
    ',\n    {\n      "$ref": "https://json.schemas.assets.semio-tech.com/s/raster/raster/mutation/change-layer-alpha-locked/schema.json"\n    },\n    {\n      "$ref": "https://json.schemas.assets.semio-tech.com/s/raster/raster/mutation/erase-similar/schema.json"\n    }')
for leaf, tag in (("🔒️change-layer-alpha-locked", 30), ("🧽️erase-similar", 31)):
    rep(f"{M}/{leaf}/🔣️.json", "\"binaryTag\": 0,", f"\"binaryTag\": {tag},")
gql = M + "/🔗️.graphql"
rep(gql, "  | ChangeLayerContent\n", "  | ChangeLayerContent\n  | ChangeLayerAlphaLocked\n  | EraseSimilar\n")
line_after(gql, "type ChangeLayerContent {", "type ChangeLayerAlphaLocked { layerId: String! alphaLocked: Boolean! }\ntype EraseSimilar { layerId: String!, target: String!, seed: RasterSeed!, tolerance: Int!, contiguous: Boolean!, selection: [RasterSelectionSpan!] }")
proto = M + "/🛰️.proto"
line_after(proto, "message ChangeLayerContent {", "message ChangeLayerAlphaLocked { string layer_id = 1; bool alpha_locked = 2; }\nmessage EraseSimilar { string layer_id = 1; string target = 2; RasterSeed seed = 3; uint32 tolerance = 4; bool contiguous = 5; optional RasterSelection selection = 6; }")
rep(proto, "    ChangeLayerContent change_layer_content = 30;\n", "    ChangeLayerContent change_layer_content = 30;\n    ChangeLayerAlphaLocked change_layer_alpha_locked = 31;\n    EraseSimilar erase_similar = 32;\n")
ts = M + "/🟦️.ts"
rep(ts, "  | ({ mutation: 'changeLayerContent' } & ChangeLayerContent);", "  | ({ mutation: 'changeLayerContent' } & ChangeLayerContent)\n  | { mutation: 'changeLayerAlphaLocked'; layerId: string; alphaLocked: boolean }\n  | ({ mutation: 'eraseSimilar' } & EraseSimilar);")
line_after(ts, "export interface RetouchStroke {", "/** 🧽️ One magic eraser click: the pixels similar to the seed become transparent. */\nexport interface EraseSimilar { layerId: string; target: \"pixels\" | \"mask\"; seed: RasterSeed; tolerance: number; contiguous: boolean; selection: RasterSelectionSpan[] | null }")
# endregion 🧬️MutationRegistry

# region 🚪️Codecs
borrowed = IO + "/💾️binary/🧬️mutations/borrowed.rs"
before(borrowed, "            (RasterMutation::WritePixelRegion(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2, 3, 4, 5, 6, 7])),\n",
    "            (RasterMutation::EraseSimilar(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2, 3, 4, 5, 6])),\n            (RasterMutation::EraseSimilar(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),\n            (RasterMutation::EraseSimilar(value), [1]) => Ok(FieldProjectionView::Text(&value.target)),\n            (RasterMutation::EraseSimilar(value), [2]) => Ok(FieldProjectionView::UInt(u64::from(value.seed.x))),\n            (RasterMutation::EraseSimilar(value), [3]) => Ok(FieldProjectionView::UInt(u64::from(value.seed.y))),\n            (RasterMutation::EraseSimilar(value), [4]) => Ok(FieldProjectionView::UInt(u64::from(value.tolerance))),\n            (RasterMutation::EraseSimilar(value), [5]) => Ok(FieldProjectionView::Bool(value.contiguous)),\n            (RasterMutation::EraseSimilar(value), [6, rest @ ..]) => selection(&value.selection, rest),\n")
before(borrowed, "            (RasterMutation::ChangeLayerContent(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2, 3, 4])),\n",
    "            (RasterMutation::ChangeLayerAlphaLocked(_), []) => Ok(FieldProjectionView::Record(&[0, 1])),\n            (RasterMutation::ChangeLayerAlphaLocked(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),\n            (RasterMutation::ChangeLayerAlphaLocked(value), [1]) => Ok(FieldProjectionView::Bool(value.alpha_locked)),\n")
line_after(borrowed, "RasterMutation::RetouchStroke(_) => \"retouch-stroke\",", "        RasterMutation::ChangeLayerAlphaLocked(_) => \"change-layer-alpha-locked\",\n        RasterMutation::EraseSimilar(_) => \"erase-similar\",")
line_after(IO + "/💾️binary/🧬️mutations/📡️.protocol.semio", "record change-layer-content tag=29", "field payload bytes\n# Whether the transparent pixels of a layer are locked.\nrecord change-layer-alpha-locked tag=30\nfield payload bytes\n# One magic eraser click.\nrecord erase-similar tag=31")
original = IO + "/💾️binary/🧬️mutations/original.rs"
rep(original, "fill_region::{FillRegion as Fill, RasterSeed},", "fill_region::{FillRegion as Fill, RasterSeed}, erase_similar::EraseSimilar as Erase,")
rep(original, "        | RasterMutationDsl::FillRegion { selection, .. }\n", "        | RasterMutationDsl::FillRegion { selection, .. }\n        | RasterMutationDsl::EraseSimilar { selection, .. }\n")
before(original, "            ApplyFilter { layer_id,filter,params,.. } => {\n",
    "            EraseSimilar { layer_id,target,x,y,tolerance,contiguous,.. } => {\n                *output=Some(Self::EraseSimilar(Erase {\n                    layer_id:take(layer_id),target:take(target),seed:RasterSeed {x:*x,y:*y},\n                    tolerance:*tolerance,contiguous:*contiguous,selection:state.selection.take(),\n                }));\n            }\n")
textual = IO + "/📝️text/🧬️mutations/🦀️.rs"
before(textual, "    ApplyFilter {\n        #[dsl(key = \"id\")]\n", "    EraseSimilar {\n        #[dsl(key = \"id\")]\n        layer_id: String,\n        target: String,\n        x: u32,\n        y: u32,\n        tolerance: u32,\n        contiguous: bool,\n        #[dsl(key = \"selection\")]\n        selection: Option<Vec<RasterSelectionSpan>>,\n    },\n")
before(textual, "    ChangeLayerContent {\n        #[dsl(key = \"id\")]\n", "    ChangeLayerAlphaLocked {\n        #[dsl(key = \"id\")]\n        layer_id: String,\n        alpha_locked: bool,\n    },\n")
before(textual, "        RasterMutation::ApplyFilter(payload) => RasterMutationDsl::ApplyFilter {\n",
    "        RasterMutation::EraseSimilar(payload) => RasterMutationDsl::EraseSimilar {\n            layer_id: payload.layer_id.clone(),\n            target: payload.target.clone(),\n            x: payload.seed.x,\n            y: payload.seed.y,\n            tolerance: payload.tolerance,\n            contiguous: payload.contiguous,\n            selection: payload.selection.as_ref().map(|spans| spans.iter().copied().collect()),\n        },\n        RasterMutation::ChangeLayerAlphaLocked(payload) => RasterMutationDsl::ChangeLayerAlphaLocked { layer_id: payload.layer_id.clone(), alpha_locked: payload.alpha_locked },\n")
line_after(textual, "RasterMutationDsl::ChangeLayerClipping { layer_id, clipping } => RasterMutation::ChangeLayerClipping(", "        RasterMutationDsl::ChangeLayerAlphaLocked { layer_id, alpha_locked } => RasterMutation::ChangeLayerAlphaLocked(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_alpha_locked::ChangeLayerAlphaLocked { layer_id, alpha_locked }),")
rep(textual, "        | RasterMutationDsl::FillRegion { .. }\n", "        | RasterMutationDsl::FillRegion { .. }\n        | RasterMutationDsl::EraseSimilar { .. }\n")
grammar = IO + "/📝️text/🧬️mutations/📖️.grammar.semio"
rep(grammar, "/ change-layer-clipping / change-layer-content", "/ change-layer-clipping / change-layer-content / change-layer-alpha-locked / erase-similar")
line_after(grammar, "change-layer-content = \"change-layer-content\"", "change-layer-alpha-locked = \"change-layer-alpha-locked\" \"id\" \"=\" value \"alpha-locked\" \"=\" BOOL\nerase-similar = \"erase-similar\" SP \"id=\" id SP text SP number SP number SP number SP BOOL SP (\"selection=\" selection-spans)?")
legacy = IO + "/📝️text/🧬️mutations/📖️mutations.grammar.semio"
rep(legacy, "| change-layer-clipping | change-layer-content", "| change-layer-clipping | change-layer-content | change-layer-alpha-locked")
line_after(legacy, "change-layer-content = \"change-layer-content\"", "change-layer-alpha-locked = \"change-layer-alpha-locked\" \"id\" \"=\" value \"alpha-locked\" \"=\" BOOL")
# endregion 🚪️Codecs

# region ✏️Editor
commands = E + "/🎮️commands"
line_after(commands + "/🎨️paint-commands/🦀️.rs", "pub mod paint_gradient;", "    #[path = \"../🧽️magic-erase/🦀️.rs\"]\n    pub mod magic_erase;")
rep(commands + "/🦀️.rs", "commands::{paint_gradient, retouch_stroke,", "commands::{magic_erase, paint_gradient, retouch_stroke,")
line_after(commands + "/🦀️.rs", "\"paintGradient\" as \"paint-gradient\" => paint_gradient::PaintGradient,", "        \"magicErase\" as \"magic-erase\" => magic_erase::MagicErase,")
rep(commands + "/🦀️.rs", "use crate::commands::{set_filter_kind, set_filter_parameter, paint_gradient,", "use crate::commands::{set_filter_kind, set_filter_parameter, magic_erase, paint_gradient,")
line_after(E + "/🔁️action-bridge/🦀️.rs", "\"paintGradient\" => RasterCommand::PaintGradient(", "        \"magicErase\" => RasterCommand::MagicErase(decode(action, layer())?),")
line_after(E + "/🔌️app-assembly/🦀️.rs", ".action_interactive_job(\"paintGradient\",",
    "            .command(raster_internal_command(\"magicErase\", LocalizedLabel::native(\"Magic Erase\", \"Magisch radieren\"), \"document\", ActionKind::Mutation))\n            .action_describe(\"magicErase\", LocalizedLabel::native(\"Erases to transparency the pixels similar to the clicked one on the selected layer's pixels or mask, within the colour tolerance and the pixel selection, either the connected region or every similar pixel. One undoable edit.\", \"Radiert die dem angeklickten ähnlichen Pixel der Pixel oder der Maske der gewählten Ebene auf Transparenz, innerhalb der Farbtoleranz und der Pixelauswahl, entweder den zusammenhängenden Bereich oder alle ähnlichen Pixel. Ein rückgängig machbarer Schritt.\"))\n            .action_interactive_job(\"magicErase\", InteractiveJobClassification::Migrated)")
contracts = commands + "/🔭️view/📇️contracts/🦀️.rs"
line_after(contracts, "    \"paintGradient\",", "    \"magicErase\",")
line_after(contracts, "ArtifactToolPublicationContract { tool_id: \"paintGradient\"", "    ArtifactToolPublicationContract { tool_id: \"magicErase\", lanes: &[ArtifactToolPublicationLane::Artifact] },")
rep(E + "/🖥️app/🦀️.rs", "\"paintGradient\", \"retouchStroke\",", "\"paintGradient\", \"magicErase\", \"retouchStroke\",")

patch_layer = commands + "/🩹️patch-layer/🦀️.rs"
line_after(patch_layer, "\"clipping\" => Some(RasterMutation::ChangeLayerClipping(", "        \"alphaLocked\" => matches!(prior, RasterLayerNode::Pixel { .. }).then_some(value.as_bool()).flatten().map(|alpha_locked| RasterMutation::ChangeLayerAlphaLocked(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_alpha_locked::ChangeLayerAlphaLocked { layer_id: layer_id.into(), alpha_locked })),")
rep(patch_layer, "\"visible\" | \"locked\" | \"clipping\" |", "\"visible\" | \"locked\" | \"clipping\" | \"alphaLocked\" |")

inspection = E + "/📌️panels/🔍️inspection/🦀️.rs"
line_after(inspection, "        \"clipping\" => { let (RasterLayerNode::Pixel { clipping, .. }", "        \"alphaLocked\" => matches!(layer, RasterLayerNode::Pixel { alpha_locked: true, .. }).to_string(),")
rep(inspection, "\"locked\" | \"visible\" | \"clipping\" |", "\"locked\" | \"visible\" | \"clipping\" | \"alphaLocked\" |")
before(inspection, "        if selected.iter().all(|layer| matches!(layer, RasterLayerNode::Pixel { .. } | RasterLayerNode::Group { .. })) {\n            transform_rows",
    "        if selected.iter().all(|layer| matches!(layer, RasterLayerNode::Pixel { .. })) {\n            rows.push(field_row(\"alphaLocked\", labels.alpha_lock, &selected, labels, document)?);\n        }\n")
before(E + "/📌️panels/🗿️artifact/🦀️.rs", "    let row_id = layer_row_id(layer);\n",
    "    let description = if matches!(layer, RasterLayerNode::Pixel { alpha_locked: true, .. }) { format!(\"{description} · {}\", labels.alpha_lock.as_str()) } else { description };\n")
line_after(E + "/🗣️terminology/🦀️.rs", "        clipping_mask: native_en \"Clipping mask\"",
    "        alpha_lock: native_en \"Lock transparent pixels\", native_de \"Transparente Pixel sperren\", reuse_en \"Lock transparent pixels\", reuse_de \"Transparente Pixel sperren\";\n        magic_contiguous: native_en \"Contiguous\", native_de \"Zusammenhängend\", reuse_en \"Contiguous\", reuse_de \"Zusammenhängend\";")

refusal = commands + "/🚫️paint-refusal/🦀️.rs"
rep(refusal, "[(&str, LocalizedLabel); 25]", "[(&str, LocalizedLabel); 26]")
notice = "(\"raster.paint.alpha-locked\", LocalizedLabel::native(\"The layer's transparent pixels are locked. Unlock them to erase or clear.\", \"Die transparenten Pixel der Ebene sind gesperrt. Zum Radieren oder Leeren entsperren.\")),"
line_after(refusal, "(\"raster.paint.layer-hidden\",", "            " + notice)
if "\"raster.paint.alpha-locked\"" not in (ROOT / (S + "/📢️fault-notices/🦀️.rs")).read_text(encoding="utf-8"):
    line_after(S + "/📢️fault-notices/🦀️.rs", "(\"raster.paint.content-layer\",", "            " + notice)
locked_layer = "matches!(semio_s_artifact_raster_raster_model::find_layer(&{doc}.layers, {layer}), Some(semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel {{ alpha_locked: true, .. }}))"
before(commands + "/🖌️paint-stroke/🦀️.rs", "    let target = config.paint_target.as_str();\n    let color = match target {",
    "    if payload.tool == \"eraser\" && config.paint_target == \"pixels\" && " + locked_layer.format(doc="document", layer="&payload.layer_id") + " {\n        return Err(raster_fault(\"raster.paint.alpha-locked\"));\n    }\n")
filter_command = commands + "/🌈️apply-filter/🦀️.rs"
line_after(filter_command, "    paint_target_refusal(&payload.layer_id, document, config).map_or(Ok(()), Err)?;",
    "    if semio_s_artifact_raster_raster_mutations_pixels::apply_filter::moves_alpha(&payload.filter) && " + locked_layer.format(doc="document", layer="&payload.layer_id") + " {\n        return Err(Fault::from(\"raster.paint.alpha-locked\"));\n    }")
before(commands + "/🧹️delete-selection/🦀️.rs", "    selection.validate()?;\n",
    "    if " + locked_layer.format(doc="doc.snapshot", layer="layer_id") + " {\n        return Err(Fault::from(\"raster.paint.alpha-locked\"));\n    }\n")

config = E + "/🎚️config"
tools = config + "/🖌️paint-tools/🦀️.rs"
line_after(tools, "    pub text_edit: String,", "    #[state(config)]\n    pub magic_contiguous: bool,")
grow(tools, r"(fn default\(\) -> Self \{ Self \{ gradient_shape:[^\n]*?)( \} \})", ", magic_contiguous: true")
grow(config + "/🖌️paint-tools/🧬️schema/🔣️.json", r'("required":\["gradientShape"[^\]]*)(\])', ',"magicContiguous"')
grow(config + "/🧬️schema/🔣️.json", r'("required": \["gradientShape"[^\]]*)(\])', ', "magicContiguous"')
grow(config + "/🧬️schema/🟦️.ts", r'(export interface RasterPaintTools \{.*)(\}\n)', ";magicContiguous:boolean")
grow(config + "/🧬️schema/🟦️.ts", r'(\["gradientShape","gradientDither"[^\]]*)(\])', ',"magicContiguous"')
rep(config + "/🖌️paint-tools/🧬️schema/🔣️.json", '"textEdit":{"type":"string","pattern":"^$|^(new|layer):"}', '"textEdit":{"type":"string","pattern":"^$|^(new|layer):"},"magicContiguous":{"type":"boolean"}')
rep(config + "/🧬️schema/🔣️.json", '"textEdit": { "type": "string", "pattern": "^$|^(new|layer):" }', '"textEdit": { "type": "string", "pattern": "^$|^(new|layer):" },\n        "magicContiguous": { "type": "boolean" }')
proto_config = config + "/🧬️schema/🛰️.proto"
message = re.search(r"message RasterPaintTools \{\n(.*?)\n\}", load(proto_config), re.S)
if message:
    free = max(int(number) for number in re.findall(r"= (\d+);", message.group(1))) + 1
    files[proto_config] = load(proto_config)[: message.end(1)] + f"\n  bool magic_contiguous = {free};" + load(proto_config)[message.end(1) :]
else:
    failures.append(f"{proto_config}: RasterPaintTools not found")
rep(config + "/🧬️schema/🔗️.graphql", "  textEdit: String! @state(class: CONFIG)\n", "  textEdit: String! @state(class: CONFIG)\n  magicContiguous: Boolean! @state(class: CONFIG)\n")
rep(config + "/🧬️schema/🟦️.ts", "return {gradientShape:", "return {magicContiguous:rasterRasterConfigGuardBoolean(row.magicContiguous,`${at}.magicContiguous`),gradientShape:")
line_after(commands + "/🖌️set-paint-tool/🦀️.rs", "\"gradientDither\" => tools.gradient_dither = payload.value.as_bool()?,", "        \"magicContiguous\" => tools.magic_contiguous = payload.value.as_bool()?,")

mode = E + "/🎭️modes/✏️edit"
rep(mode + "/🦀️.rs", "RASTER_TOOLS: [&str; 21]", "RASTER_TOOLS: [&str; 22]")
rep(mode + "/🦀️.rs", "\"paintEraser\", \"paintBucket\",", "\"paintEraser\", \"paintMagicEraser\", \"paintBucket\",")
before(mode + "/🦀️.rs", "    (\"paintBucket\", [\"Bucket\"", "    (\"paintMagicEraser\", [\"Magic Eraser\", \"Magischer Radierer\"], \"eraser\", \"shift+e\"),\n")
line_after(mode + "/🛠️tools/🦀️.rs", "        \"paintBucket\" => vec![", "        \"paintMagicEraser\" => vec![fill::measure(config, labels, false), paint_tools::magic_eraser(config, labels), target::measure(config, labels)],")
before(mode + "/🛠️tools/🌈️paint-tools/🦀️.rs", "/// 🌈️ Shape, dithering, opacity",
    "/// 🧽️ Whether the magic eraser takes only the connected region or every similar pixel.\npub fn magic_eraser(config: &RasterConfig, labels: &RasterPlayLabels) -> WindowMeasure {\n    let choices = [(\"on\", labels.gradient_dither_on.as_str()), (\"off\", labels.gradient_dither_off.as_str())];\n    let value = if config.paint_tools.magic_contiguous { \"on\" } else { \"off\" }.into();\n    select(\"raster-magic-contiguous\".into(), labels.magic_contiguous.as_str(), value, &choices, set_tool(\"magicContiguous\"))\n}\n\n")
rep(mode + "/🧪️tests/🧫️fixtures/tools.json", "\"paintEraser\",\n", "\"paintEraser\",\n  \"paintMagicEraser\",\n")
before(mode + "/🧪️tests/🧫️fixtures/tool-options.json", "  [\n    \"paintBucket\",",
    "  [\n    \"paintMagicEraser\",\n    [\n      \"setFillTolerance\",\n      \"setPaintTool\",\n      \"setPaintTarget\",\n      \"setMaskValue\"\n    ]\n  ],\n")
# endregion ✏️Editor

# region 🖥️Hosts
rep(PAINT + "/🖥️raster-host/🦀️.rs", "\"paintBucket\" => self.paint_edit = gesture::PaintGesture::click(",
    "\"paintMagicEraser\" => self.paint_edit = gesture::PaintGesture::magic_click(self, self.screen_to_world(sx, sy)),\n                \"paintBucket\" => self.paint_edit = gesture::PaintGesture::click(")
gesture = PAINT + "/✍️gesture/🦀️.rs"
before(gesture, "    /// 🎯️ Whether the gesture still holds",
    "    /// 🧽️ One magic eraser click, placed like a bucket click.\n    pub fn magic_click(host:&RasterHost,point:Point)->Option<PaintEditCommand>{\n        Self::click(host,point).map(|mut command|{command.tool=\"magic\";command})\n    }\n\n")
rep(gesture, "if self.tool==\"bucket\"{\"fillRegion\"}else{\"paintStroke\"}", "if self.tool==\"bucket\"{\"fillRegion\"}else if self.tool==\"magic\"{\"magicErase\"}else{\"paintStroke\"}")
keyboard = PAINT + "/⌨️keyboard/🦀️.rs"
pixel_keys = PAINT + "/🎹️pixel-keys/🦀️.rs"
rep(pixel_keys, "    Bucket,\n    SampleColor,", "    Bucket,\n    MagicEraser,\n    SampleColor,")
rep(pixel_keys, "\"paintBucket\" => Self::Bucket,", "\"paintBucket\" => Self::Bucket,\n            \"paintMagicEraser\" => Self::MagicEraser,")
rep(keyboard, "PixelKeyTool::Bucket => match gesture::PaintGesture::keyboard_edit(self, \"bucket\", vec![center]) {",
    "PixelKeyTool::Bucket | PixelKeyTool::MagicEraser => match gesture::PaintGesture::keyboard_edit(self, if tool == PixelKeyTool::Bucket { \"bucket\" } else { \"magic\" }, vec![center]) {")
rep(WGPU, "let fill = action == \"fillRegion\";", "let fill = matches!(action, \"fillRegion\" | \"magicErase\");")
rep(WGPU, "a bucket click as `fillRegion` `{ surfaceId, layerId, x, y }`", "a bucket or magic eraser click as `fillRegion` or `magicErase` `{ surfaceId, layerId, x, y }`")
# endregion 🖥️Hosts

rep("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📢️fault-notices/🔣️.json", '  "notFault": [\n', '  "notFault": [\n    "raster-magic-contiguous",\n')
if failures:
    print(f"{len(failures)} anchor(s) failed:")
    print("\n".join(failures))
    sys.exit(1)
changed = [path for path, text in files.items() if text != (ROOT / path).read_text(encoding="utf-8")]
if "--check" in sys.argv:
    print(f"check ok: {len(changed)} files would change")
else:
    for path in changed:
        (ROOT / path).write_text(files[path], encoding="utf-8")
    print(f"applied: {len(changed)} files changed")
