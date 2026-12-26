import os, re, json
R="/Users/ueli/Documents/semio"; F=R+"/🧰️framework"; P=F+"/🔨️modules/🗺️surface/🎨️paint"
def rd(p): return open(p,encoding="utf-8").read()
def wr(p,s):
    os.makedirs(os.path.dirname(p),exist_ok=True)
    tmp=p+".tmp-split"; open(tmp,"w",encoding="utf-8",newline="").write(s); os.replace(tmp,p)
def sub(p,old,new):
    s=rd(p); assert s.count(old)==1,(p,old,s.count(old)); wr(p,s.replace(old,new))

crates=[("🔄️transform-gesture","transform-gesture","Surface paint: pointer and keyboard math of the move, free transform and crop tools",
  'semio-framework-pixels-resample = { path = "../../../../../🔲️pixels/🔁️resample/📦️packages/🦀️rust" }\n','kurbo = "0.13.1"\nserde_json = { workspace = true }\n'),
 ("🧲️snapping","snapping","Surface paint: snapping of a document point to guides, canvas and layer edges and the grid","",""),
 ("📏️rulers","rulers","Surface paint: ruler ticks, grid spacing, guide picking and the guide drag",
  'semio-framework-surface-paint-snapping = { path = "../../../🧲️snapping/📦️packages/🦀️rust" }\n','serde_json = { workspace = true }\n'),
 ("🎹️pixel-keys","pixel-keys","Surface paint: key vocabulary, pixel cursor, marquee, announcements and stroke limits of the pixel keyboard",
  'semio-framework-canvas-camera = { path = "../../../../../🖼️canvas/📷️camera/📦️packages/🦀️rust" }\n','serde_json = { workspace = true }\n')]

# pixel keys source
kb=P+"/⌨️keyboard/🦀️.rs"; s=rd(kb)
a=s.index("/// 🌊️ Points a stroke buffers"); b=s.index("#[derive(Clone, Debug, Default)]\npub struct PixelKeyboard")
pure=s[a:b]
kept="const REPEAT_STRIDE: u32 = 8;\nconst CAMERA_SCREEN_STRIDE: f64 = 40.0;\n"
assert kept in pure; pure=pure.replace(kept,"")
assert pure.count("let zoom = camera::clamp_zoom;")==1
pure=pure.rstrip("\n")+"\n"
keys=("//! 🎹️ The host-independent part of the pixel keyboard: key vocabulary, pixel cursor, marquee, announcements, camera keys and the\n"
 "//! stroke length limit, the same functions and payload shapes as `🧱️elements/🖌️Paint2dHost/✍️editing/⌨️keyboard/🟦️.ts`.\n\n"
 "use semio_framework_canvas_camera::camera;\n\n"+pure+
 '\n#[cfg(test)]\n#[path = "../🧪️tests/🔬️unit/🎹️pixel-keys/🦀️.rs"]\nmod tests;\n')
wr(P+"/🎹️pixel-keys/🦀️.rs",keys)

# pixel keys test moved out of the host tests
ut=P+"/🧪️tests/🔬️unit/🦀️.rs"; t=rd(ut)
x=t.index("fn pair(value: &serde_json::Value)"); y=t.index("fn keyboard_host(utility: &str)")
block=t[x:y]
for n in ["pair(","cursor_of(","extent_of("]:
    assert n not in t[:x]+t[y:],n
test=("//! 🧪️ The shared keyboard fixture against the Rust pixel-key functions.\n\nuse super::*;\n\n"
 'fn keyboard_fixture() -> serde_json::Value {\n    serde_json::from_str(include_str!("../../🧫️fixtures/⌨️keyboard/🔣️.json")).unwrap()\n}\n\n'+block.rstrip("\n")+"\n")
wr(P+"/🧪️tests/🔬️unit/🎹️pixel-keys/🦀️.rs",test)
wr(ut,t[:x]+t[y:])

s=s[:a]+kept+"\n"+s[b:]
s=s.replace("use super::{camera, gesture, Affine, PaintTarget, RasterHost};",
 "use super::{cursor_announcement, gradient_announcement, keyboard_camera_step, keyboard_marquee, keyboard_stamp_path, source_announcement, step_keyboard_cursor};\n"
 "use super::{gesture, Affine, PaintTarget, PixelCursor, PixelExtent, PixelKeyInput, PixelKeyOutcome, PixelKeyTool, PixelMarquee, RasterHost};")
s=s.replace("//! ⌨️ Keyboard operation of the pixel tools: the pixel cursor, the marquee, stamping, the camera keys and the stroke length limit,\n//! the same functions and payload shapes as `🧱️elements/🖌️Paint2dHost/✍️editing/⌨️keyboard/🟦️.ts`.",
 "//! ⌨️ Keyboard operation of the pixel tools on the raster host: the cursor state, key handling and the overlay rectangle. The\n//! vocabulary and pure functions are the `semio-framework-surface-paint-pixel-keys` crate.")
assert "camera::" not in s
wr(kb,s)

# rulers / snapping
ru=P+"/📏️rulers/🦀️.rs"
sub(ru,"use super::{Guide, GuideAxis, Snapper};","use semio_framework_surface_paint_snapping::{Guide, GuideAxis, Snapper};")
wr(ru,rd(ru).rstrip("\n")+'\n\n#[cfg(test)]\n#[path = "../🧪️tests/🔬️unit/🧲️view-aids/🦀️.rs"]\nmod tests;\n')
sub(P+"/🧪️tests/🔬️unit/🧲️view-aids/🦀️.rs","use crate::{grid_step, guide_at, line_positions, ruler_minor_count, ruler_step, Guide, GuideAxis, GuideDrag, GuideEdit, SnapBox, SnapScene, Snapper};\n",
 "use super::*;\nuse semio_framework_surface_paint_snapping::{SnapBox, SnapScene};\n")

# manifests
for folder,cid,desc,deps,dev in crates:
    d=P+"/"+folder+"/📦️packages/🦀️rust"
    m=f'''[package]
workspace = "../../../../../.."
name = "semio-framework-surface-paint-{cid}"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "{desc}"

[package.metadata.semio]
role = "framework"
id = "surface-paint-{cid}"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"
'''
    if deps: m+="\n[dependencies]\n"+deps
    if dev: m+="\n[dev-dependencies]\n"+dev
    wr(d+"/Cargo.toml",m)
    wr(d+"/📋️project.json",json.dumps({"name":f"@semio-tech/framework-surface-paint-{cid}-rs","tags":["scope:framework","language:rust"]},indent=2)+"\n")

# facade crate
lib=P+"/🦀️.rs"
sub(lib,'#[path = "⌨️keyboard/🦀️.rs"]\nmod keyboard;\npub use keyboard::*;\n',
 'pub use semio_framework_surface_paint_pixel_keys::{cursor_announcement, gradient_announcement, keyboard_camera_step, keyboard_marquee, keyboard_stamp_path, rollover_stroke, source_announcement, step_keyboard_cursor, stroke_limit_state};\n'
 'pub use semio_framework_surface_paint_pixel_keys::{PixelCursor, PixelExtent, PixelKeyInput, PixelKeyOutcome, PixelKeyTool, PixelMarquee, StrokeLimit, StrokeRollover, STROKE_POINT_CAP, STROKE_WARNING_POINTS};\n\n'
 '#[path = "⌨️keyboard/🦀️.rs"]\nmod keyboard;\npub use keyboard::PixelKeyboard;\n')
sub(lib,'#[path = "🔄️transform-gesture/🦀️.rs"]\npub mod transform_gesture;\n','pub use semio_framework_surface_paint_transform_gesture as transform_gesture;\n')
sub(lib,'#[path = "🧲️snapping/🦀️.rs"]\nmod snapping;\npub use snapping::*;\n','pub use semio_framework_surface_paint_snapping::{Guide, GuideAxis, SnapBox, SnapScene, Snapped, Snapper, SNAP_SCREEN_TOLERANCE};\n')
sub(lib,'#[path = "📏️rulers/🦀️.rs"]\nmod rulers;\npub use rulers::*;\n','pub use semio_framework_surface_paint_rulers::{grid_step, guide_at, line_positions, ruler_axis_at, ruler_minor_count, ruler_step, GuideDrag, GuideEdit, GRID_MINIMUM_SPACING, GUIDE_GRAB_DISTANCE, LINE_LIMIT, RULER_LABEL_SPACING, RULER_SIZE};\n')
sub(lib,'#[cfg(test)]\n#[path = "🧪️tests/🔬️unit/🧲️view-aids/🦀️.rs"]\nmod view_aid_tests;\n\n','')

mf=P+"/📦️packages/🦀️rust/Cargo.toml"
sub(mf,'ui_styling = { path = "../../../../🖱️ui/🎨️styling/📦️packages/🦀️rust", package = "semio-ui-styling" }\n',
 'ui_styling = { path = "../../../../🖱️ui/🎨️styling/📦️packages/🦀️rust", package = "semio-ui-styling" }\n'
 +"".join(f'semio-framework-surface-paint-{c} = {{ path = "../../{f}/📦️packages/🦀️rust" }}\n' for f,c,*_ in crates))

# workspace
sub(F+"/Cargo.toml",'    "🔨️modules/🗺️surface/🎨️paint/📦️packages/🦀️rust",\n',
 '    "🔨️modules/🗺️surface/🎨️paint/📦️packages/🦀️rust",\n'+"".join(f'    "🔨️modules/🗺️surface/🎨️paint/{f}/📦️packages/🦀️rust",\n' for f,*_ in crates))

# build owners
bo=R+"/📋️build-owners.json"
anchor='''    {
      "name": "@semio-tech/framework-surface-paint-rs",'''
entries="".join(f'''    {{
      "name": "@semio-tech/framework-surface-paint-{c}-rs",
      "root": "🧰️framework/🔨️modules/🗺️surface/🎨️paint/{f}/📦️packages/🦀️rust",
      "manifest": "🧰️framework/🔨️modules/🗺️surface/🎨️paint/{f}/📦️packages/🦀️rust/📋️project.json",
      "packages": []
    }},
''' for f,c,*_ in sorted(crates,key=lambda r:r[1]))
sub(bo,anchor,entries+anchor)
json.loads(rd(bo))

sc=F+"/🔨️modules/🗺️surface/📦️packages/🦀️rust/📜️script.ts"
sub(sc,'"semio-framework-surface-terrain", "semio-framework-surface-paint",','"semio-framework-surface-terrain", '+"".join(f'"semio-framework-surface-paint-{c}", ' for c in ["snapping","rulers","transform-gesture","pixel-keys"])+'"semio-framework-surface-paint",')
