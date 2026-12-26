# 🎬️ `semio-s-artifact-stdio-dwg-scene` public API

Crate folder: `AC/🎬️scene` (package `AC/🎬️scene/📦️packages/🦀️rust`). Dependency line: `semio-s-artifact-stdio-dwg-scene = { workspace = true }`.
All items are exported at the crate root. Coordinates are world XY (layout: paper units), y up, f64. Subtract `origin()` before handing to an f32 renderer.

```rust
pub enum DwgSpace { Model, Layout(u64) }                       // layout object handle (or its block record handle); Default = Model
pub enum DwgSegment { Move([f64; 2]), Line([f64; 2]), Cubic([f64; 2], [f64; 2], [f64; 2]), Close }
pub enum DwgTextAlign { Left, Center, Right }
pub struct DwgTextRun { pub text: String, pub font: String, pub bold: bool, pub italic: bool, pub underline: bool, pub overline: bool, pub color: Option<[f64; 4]>, pub height_factor: f64 }
pub struct DwgSceneText { pub anchor: [f64; 2], pub align: DwgTextAlign, pub height: f64, pub rotation: f64, pub width_factor: f64, pub oblique: f64, pub mirrored: bool, pub fit_width: Option<f64>, pub runs: Vec<DwgTextRun>, pub corners: [[f64; 2]; 4] }   // anchor = baseline point
pub struct DwgFill { pub color: [f64; 4], pub foreground: bool }   // interior of the item's `segments` or of `outline`, even-odd
pub struct DwgSceneItem {
    pub handle: u64,            // selectable top-level entity of the space (0 = paper outline)
    pub source: u64,            // the entity that produced the geometry (inside blocks differs from handle)
    pub layer_handle: u64,
    pub color: [f64; 4],
    pub foreground: bool,       // ACI 7: black on light, white on dark
    pub width: f64,             // lineweight in mm; 0 = hairline
    pub dashes: Vec<f64>,       // drawing units, [on, off, ...]; empty = continuous
    pub segments: Vec<DwgSegment>,
    pub stroke: bool,           // false: segments only bound the fill
    pub fill: Option<DwgFill>,
    pub texts: Vec<DwgSceneText>,
    pub bounds: [f64; 4],       // [min_x, min_y, max_x, max_y]
    pub clip: Option<[f64; 4]>, // viewport content: clip texts to this rectangle (geometry is already clipped)
    pub locked: bool,
    pub plottable: bool,
}
impl DwgSceneItem { pub fn resolved_color(&self, dark: bool) -> [f64; 4]; }

pub struct DwgSnapKinds { pub endpoint: bool, pub midpoint: bool, pub center: bool, pub quadrant: bool, pub intersection: bool, pub perpendicular: bool, pub tangent: bool, pub nearest: bool, pub node: bool, pub insertion: bool, pub grid: Option<f64> }   // Default: all off
impl DwgSnapKinds { pub fn all() -> Self; }
pub enum DwgSnapKind { Endpoint, Midpoint, Center, Quadrant, Intersection, Perpendicular, Tangent, Nearest, Node, Insertion, Grid }
pub struct DwgSnap { pub point: [f64; 2], pub kind: DwgSnapKind, pub handle: Option<u64> }
pub enum DwgGripKind { Vertex(usize), Midpoint(usize), Center, Quadrant(usize), Insertion, Control(usize), Node }
pub struct DwgGrip { pub handle: u64, pub kind: DwgGripKind, pub point: [f64; 2] }

pub struct DwgSceneBuild { .. }                               // cooperative build: progress and cancellation (drop it)
impl DwgSceneBuild {
    pub fn new(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgSpace) -> Self;
    pub fn step(&mut self, drawing: &DwgLogicalDrawing, entities: usize) -> std::task::Poll<DwgScene>;
    pub fn progress(&self) -> (usize, usize);
}
impl DwgScene {
    pub fn build(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgSpace) -> Self;
    pub fn update(&mut self, drawing: &DwgLogicalDrawing, changed: &[u64]);   // put and removed handles of any object
    pub fn items(&self) -> &[DwgSceneItem];                                    // draw order
    pub fn origin(&self) -> [f64; 2];
    pub fn bounds(&self) -> Option<[f64; 4]>;
    pub fn bounds_of(&self, handles: &[u64]) -> Option<[f64; 4]>;
    pub fn visible(&self, rect: [f64; 4], pixel_size: f64) -> Vec<usize>;      // indices into items(), draw order, sub-pixel dropped
    pub fn pick(&self, point: [f64; 2], tolerance: f64) -> Option<u64>;
    pub fn region(&self, rect: [f64; 4], crossing: bool) -> Vec<u64>;
    pub fn snap(&self, point: [f64; 2], tolerance: f64, kinds: DwgSnapKinds, from: Option<[f64; 2]>) -> Option<DwgSnap>;
    pub fn grips(&self, handle: u64) -> Vec<DwgGrip>;
    pub fn length(&self, handle: u64) -> Option<f64>;
    pub fn area(&self, handle: u64) -> Option<f64>;
    pub fn svg(&self, options: DwgSvgOptions) -> String;
}
pub struct DwgSvgOptions { pub width: u32, pub height: u32, pub dark: bool }   // Default 800×600, light
pub const DWG_PREVIEW_CANVAS: (u32, u32);
pub fn preview_svg(drawing: &DwgLogicalDrawing) -> String;                     // drop-in replacement for drawing::preview::preview_svg
```

The old `✏️drawing/🖼️preview` is removed (no callers left); `preview_svg` and `DWG_PREVIEW_CANVAS` live here only.

Also exported: `aci(index) -> [u8; 3]`, `text_runs(value) -> Vec<DwgTextRun>`, `mtext_lines(value, height) -> Vec<Vec<DwgTextRun>>`.
`DwgSceneItem` has private fields, so only the scene constructs items. `items()` is rebuilt in place by `update`; do not keep indices across updates, keep handles.
