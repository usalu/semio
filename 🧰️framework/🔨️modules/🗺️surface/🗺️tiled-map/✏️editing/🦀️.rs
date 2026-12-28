//! ✏️ Map editing for hosts without a DOM: the draw, vertex and measure tool state machine, snapping, measures, the always visible map texts and the preview painting.
//!
//! The twin of React `🧭️TiledMapHost`'s editing behaviour; both speak the commands `drawFeature` and `editVertex`.

use super::*;
use serde_json::json;

// #region 🔖️Measures
/// 🌍️ Mean earth radius (GRS80) in metres, the sphere lengths are measured on.
pub const MAP_MEAN_EARTH_RADIUS_METRES: f64 = 6_371_008.8;
/// 🌐️ Equatorial earth radius (WGS84) in metres, the sphere of areas.
pub const MAP_EQUATORIAL_EARTH_RADIUS_METRES: f64 = 6_378_137.0;

/// 📏️ Great circle (haversine) length of an open `[lon, lat]` path in metres.
pub fn map_path_length_metres(points: &[[f64; 2]]) -> f64 {
    points
        .windows(2)
        .map(|pair| {
            let (from_lat, to_lat) = (pair[0][1].to_radians(), pair[1][1].to_radians());
            let (half_lat, half_lon) = ((to_lat - from_lat) / 2.0, (pair[1][0] - pair[0][0]).to_radians() / 2.0);
            let chord = half_lat.sin().powi(2) + from_lat.cos() * to_lat.cos() * half_lon.sin().powi(2);
            2.0 * MAP_MEAN_EARTH_RADIUS_METRES * chord.sqrt().asin()
        })
        .sum()
}

/// 🔲️ Unsigned Chamberlain-Duquette area of an open `[lon, lat]` ring in square metres; edges take the short way across the antimeridian.
pub fn map_ring_area_square_metres(points: &[[f64; 2]]) -> f64 {
    let count = points.len();
    if count < 3 {
        return 0.0;
    }
    let sum: f64 = (0..count)
        .map(|index| {
            let span = points[(index + 1) % count][0] - points[(index + count - 1) % count][0];
            let span = if span > 180.0 { span - 360.0 } else if span < -180.0 { span + 360.0 } else { span };
            span.to_radians() * points[index][1].to_radians().sin()
        })
        .sum();
    (sum * MAP_EQUATORIAL_EARTH_RADIUS_METRES * MAP_EQUATORIAL_EARTH_RADIUS_METRES / 2.0).abs()
}

fn decimal(value: f64, decimals: usize, german: bool) -> String {
    let text = format!("{value:.decimals$}");
    if german { text.replace('.', ",") } else { text }
}

/// 🔢️ Two decimals below a thousand, else none.
fn measure(value: f64, german: bool) -> String {
    grouped(value, if value < 1000.0 { 2 } else { 0 }, german)
}

/// 🧮️ A non-negative `value` with `places` decimals and grouped thousands: `7,422,139.50` in English, `7.422.139,50` in German.
fn grouped(value: f64, places: usize, german: bool) -> String {
    let text = format!("{value:.places$}");
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
    let mut out = String::new();
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index) % 3 == 0 {
            out.push(if german { '.' } else { ',' });
        }
        out.push(digit);
    }
    if !fraction.is_empty() {
        out.push(if german { ',' } else { '.' });
        out.push_str(fraction);
    }
    out
}

/// 📏️ `"850 m"` or `"2.45 km"`, with the German decimal comma.
pub fn map_length_text(metres: f64, german: bool) -> String {
    if metres < 1000.0 { format!("{} m", grouped(metres, 0, german)) } else { format!("{} km", measure(metres / 1000.0, german)) }
}

/// 🔲️ `"850 m²"` or `"2.45 km²"`, with the German decimal comma.
pub fn map_area_text(square_metres: f64, german: bool) -> String {
    if square_metres < 1_000_000.0 { format!("{} m²", grouped(square_metres, 0, german)) } else { format!("{} km²", measure(square_metres / 1_000_000.0, german)) }
}

/// 📐️ The longest 1, 2 or 5 times a power of ten metres that fits `max_pixels`, with its length in pixels.
pub fn map_scale_bar(metres_per_pixel: f64, max_pixels: f64) -> Option<(f64, f64)> {
    let room = metres_per_pixel * max_pixels;
    if !room.is_finite() || room <= 0.0 {
        return None;
    }
    let base = 10.0_f64.powf(room.log10().floor());
    let metres = [5.0, 2.0, 1.0].into_iter().map(|step| step * base).find(|metres| *metres <= room)?;
    Some((metres, metres / metres_per_pixel))
}

/// 🏷️ The label of a scale bar length.
pub fn map_scale_text(metres: f64, german: bool) -> String {
    let text = if metres < 1000.0 { format!("{metres} m") } else { format!("{} km", metres / 1000.0) };
    if german { text.replace('.', ",") } else { text }
}

/// 🧭️ Latitude then longitude with five decimals, split by `;` where the comma is the decimal mark.
pub fn map_coordinate_text([lon, lat]: [f64; 2], german: bool) -> String {
    let text = if german { format!("{lat:.5}; {lon:.5}") } else { format!("{lat:.5}, {lon:.5}") };
    if german { text.replace('.', ",") } else { text }
}
// #endregion 🔖️Measures

// #region 🔖️Texts
const OSM_COPYRIGHT_URL: &str = "https://www.openstreetmap.org/copyright";

/// 🧾️ The legally required `(text, url)` credits of the tile sources a render mode draws, the texts of React `🧾️map-attribution`.
pub fn map_credits(render_mode: &str, german: bool) -> Vec<(&'static str, &'static str)> {
    let raster = (if german { "© OpenStreetMap-Mitwirkende" } else { "© OpenStreetMap contributors" }, OSM_COPYRIGHT_URL);
    let vector = [("OpenFreeMap", "https://openfreemap.org"), ("© OpenMapTiles", "https://www.openmaptiles.org"), (if german { "Daten von OpenStreetMap" } else { "Data from OpenStreetMap" }, OSM_COPYRIGHT_URL)];
    match render_mode {
        "image" => vec![raster],
        "vector" => vector.to_vec(),
        _ => std::iter::once(raster).chain(vector).collect(),
    }
}

/// ⏳️ Visible tiles in place against visible tiles wanted, and those given up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapTileStatus {
    pub done: usize,
    pub total: usize,
    pub failed: usize,
}

impl MapTileStatus {
    /// ⏳️ The loading line while tiles are still on their way.
    pub fn loading_text(&self, german: bool) -> Option<String> {
        (self.done + self.failed < self.total).then(|| if german { format!("Kartenkacheln werden geladen: {} von {}", self.done, self.total) } else { format!("Loading map tiles: {} of {}", self.done, self.total) })
    }

    /// ⚠️ The failure line while tiles are given up.
    pub fn failed_text(&self, german: bool) -> Option<String> {
        (self.failed > 0).then(|| if german { format!("Nicht geladene Kartenkacheln: {}", self.failed) } else { format!("Map tiles not loaded: {}", self.failed) })
    }
}

/// 🗂️ The legend name of one overlay geometry.
pub fn map_legend_text(geometry: MapOverlayGeometry, german: bool) -> &'static str {
    match (geometry, german) {
        (MapOverlayGeometry::Point, false) => "Positions",
        (MapOverlayGeometry::Point, true) => "Positionen",
        (MapOverlayGeometry::Line, false) => "Routes",
        (MapOverlayGeometry::Line, true) => "Routen",
        (MapOverlayGeometry::Area, false) => "Areas",
        (MapOverlayGeometry::Area, true) => "Gebiete",
    }
}
// #endregion 🔖️Texts

// #region 🔖️FeaturePaint
fn hex_color(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#').filter(|digits| digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit()))?;
    let value = u32::from_str_radix(digits, 16).ok()?;
    Some([(value >> 16) as u8, (value >> 8) as u8, value as u8])
}

/// 🌫️ `color` faded by the feature's opacity.
pub(super) fn feature_opacity(feature: &MapOverlayFeature, color: Color) -> Color {
    match feature.opacity {
        Some(opacity) if opacity.is_finite() => {
            let rgba = color.to_rgba8();
            Color::from_rgba8(rgba.r, rgba.g, rgba.b, (f64::from(rgba.a) * opacity.clamp(0.0, 1.0)).round() as u8)
        }
        _ => color,
    }
}

/// 🎨️ `themed` with the feature's own colour (a `translucent` fill keeps the themed alpha) and opacity.
pub(super) fn feature_paint(feature: &MapOverlayFeature, themed: Color, translucent: bool) -> Color {
    let color = match feature.color.as_deref().and_then(hex_color) {
        Some([r, g, b]) => Color::from_rgba8(r, g, b, if translucent { themed.to_rgba8().a } else { 255 }),
        None => themed,
    };
    feature_opacity(feature, color)
}
// #endregion 🔖️FeaturePaint

// #region 🔖️Session
/// 🧲️ Screen distance within which a placed vertex takes an existing vertex, and within which a press closes a polygon.
pub const MAP_SNAP_PX: f64 = 10.0;
const MAP_CLICK_SLOP_PX: f64 = 6.0;
const MAP_DRAG_PX: f64 = 3.0;
const MAP_DOUBLE_CLICK_MS: f64 = 400.0;
const MAP_DOUBLE_CLICK_PX: f64 = 5.0;
const MAP_HANDLE_HIT_PX: f64 = 12.0;
/// 🧮️ Draft vertices whose `coordinates` text still fits one action string.
pub const MAP_DRAFT_VERTEX_CAPACITY: usize = 160;

/// ⌨️ The keys the map tools read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapEditKey {
    Enter,
    Escape,
    Backspace,
    Delete,
    Space,
    Tab,
    Left,
    Right,
    Up,
    Down,
}

impl MapEditKey {
    /// ⌨️ From a DOM style key name.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "Enter" => Self::Enter,
            "Escape" => Self::Escape,
            "Backspace" => Self::Backspace,
            "Delete" => Self::Delete,
            "Space" | " " => Self::Space,
            "Tab" => Self::Tab,
            "ArrowLeft" => Self::Left,
            "ArrowRight" => Self::Right,
            "ArrowUp" => Self::Up,
            "ArrowDown" => Self::Down,
            _ => return None,
        })
    }
}

/// 🖱️ One input of the map tools in surface pixels; `Down` and `Up` are the primary button.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MapEditInput {
    Move { at: [f64; 2], alt: bool },
    Down { at: [f64; 2], alt: bool },
    Up { at: [f64; 2], alt: bool, time_ms: f64 },
    Leave,
    Cancel,
    Key { key: MapEditKey, shift: bool },
}

/// 📨️ One command a map tool dispatches, with camelCase arguments.
#[derive(Clone, Debug, PartialEq)]
pub struct MapEditCommand {
    pub name: &'static str,
    pub args: serde_json::Map<String, serde_json::Value>,
}

impl MapEditCommand {
    fn new(name: &'static str, args: serde_json::Value) -> Self {
        Self { name, args: match args { serde_json::Value::Object(map) => map, _ => serde_json::Map::new() } }
    }
}

/// 📬️ Whether the tool took the input, and the command it dispatches.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapEditOutcome {
    pub consumed: bool,
    pub command: Option<MapEditCommand>,
}

impl MapEditOutcome {
    fn taken(command: Option<MapEditCommand>) -> Self {
        Self { consumed: true, command }
    }

    fn passed() -> Self {
        Self::default()
    }
}

/// 🎯️ One selected line or area whose vertices can be edited.
#[derive(Clone, Debug, PartialEq)]
pub struct MapEditTarget {
    pub collection: String,
    pub feature_id: String,
    pub label: String,
    pub points: Vec<[f64; 2]>,
    /// ⭕️ The hole rings of an area.
    pub holes: Vec<Vec<[f64; 2]>>,
    pub closed: bool,
}

impl MapEditTarget {
    /// 💍️ Ring `0` is the line or outer ring, ring `n` the area's `n`th hole.
    pub fn ring(&self, ring: usize) -> Option<&Vec<[f64; 2]>> {
        if ring == 0 { Some(&self.points) } else { self.holes.get(ring - 1) }
    }

    fn ring_mut(&mut self, ring: usize) -> Option<&mut Vec<[f64; 2]>> {
        if ring == 0 { Some(&mut self.points) } else { self.holes.get_mut(ring - 1) }
    }
}

/// 🔘️ One vertex or segment midpoint handle of one ring; `index` is the vertex, or the position a midpoint inserts at.
#[derive(Clone, Debug, PartialEq)]
pub struct MapHandle {
    pub collection: String,
    pub feature_id: String,
    pub label: String,
    pub ring: usize,
    pub index: usize,
    pub midpoint: bool,
    pub at: [f64; 2],
}

impl MapHandle {
    fn same(&self, other: &Self) -> bool {
        self.ring == other.ring && self.index == other.index && self.midpoint == other.midpoint && self.feature_id == other.feature_id && self.collection == other.collection
    }

    /// 🗣️ The localized handle name.
    pub fn name(&self, german: bool) -> String {
        let Self { index, ring, .. } = self;
        let label = match (*ring, german) {
            (0, _) => self.label.clone(),
            (ring, false) => format!("{}, hole {ring}", self.label),
            (ring, true) => format!("{}, Loch {ring}", self.label),
        };
        match (self.midpoint, german) {
            (false, false) => format!("Vertex {} of {label}", index + 1),
            (false, true) => format!("Stützpunkt {} von {label}", index + 1),
            (true, false) => format!("Insert vertex after {index} of {label}"),
            (true, true) => format!("Stützpunkt nach {index} in {label} einfügen"),
        }
    }

    fn command(&self, operation: &str, [lon, lat]: [f64; 2]) -> MapEditCommand {
        let mut command = MapEditCommand::new("editVertex", json!({ "collection": self.collection, "featureId": self.feature_id, "operation": operation, "index": self.index, "lon": lon, "lat": lat }));
        if self.ring > 0 {
            command.args.insert("ring".into(), self.ring.into());
        }
        command
    }
}

/// 📍️ A place read off the screen, to 1e-7 degrees; snapped and listed vertices keep their own digits.
fn rounded(place: [f64; 2]) -> [f64; 2] {
    place.map(|value| (value * 1e7).round() / 1e7)
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// 🔭️ What a map tool reads from its host.
pub trait MapEditView {
    fn screen(&self, place: [f64; 2]) -> [f64; 2];
    fn place(&self, screen: [f64; 2]) -> Option<[f64; 2]>;
    fn centre(&self) -> [f64; 2];
    /// 🗂️ The collection features of `geometry` are drawn into.
    fn collection(&self, geometry: MapOverlayGeometry) -> Option<String>;
    fn targets(&self) -> Vec<MapEditTarget>;
    /// 🧲️ The nearest existing vertex within [`MAP_SNAP_PX`] of `screen`, leaving out vertex `except`.
    fn snap(&self, screen: [f64; 2], except: Option<&MapHandle>) -> Option<[f64; 2]>;
}

/// 🔘️ The handles of `targets`, ring by ring: every vertex, then every segment midpoint.
fn map_edit_handles(view: &dyn MapEditView, targets: Vec<MapEditTarget>) -> Vec<MapHandle> {
    let mut handles = Vec::new();
    for target in targets {
        for (ring, vertices) in std::iter::once(&target.points).chain(&target.holes).enumerate() {
            let handle = |index, midpoint, at| MapHandle { collection: target.collection.clone(), feature_id: target.feature_id.clone(), label: target.label.clone(), ring, index, midpoint, at };
            handles.extend(vertices.iter().enumerate().map(|(index, at)| handle(index, false, *at)));
            let count = vertices.len();
            let segments = if target.closed && count >= 3 { count } else { count.saturating_sub(1) };
            for start in 0..segments {
                let (a, b) = (view.screen(vertices[start]), view.screen(vertices[(start + 1) % count]));
                if let Some(at) = view.place([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]) {
                    handles.push(handle(start + 1, true, rounded(at)));
                }
            }
        }
    }
    handles
}

/// ✊️ A vertex or midpoint being dragged, with the place its preview shows.
#[derive(Clone, Debug, PartialEq)]
pub struct MapVertexDrag {
    pub handle: MapHandle,
    pub at: [f64; 2],
    pub moved: bool,
    start: [f64; 2],
}

/// ⏩️ The vertices an issued `editVertex` will leave, shown while the document still lists `listed`.
#[derive(Clone, Debug, PartialEq)]
struct MapPendingVertices {
    listed: MapEditTarget,
    shown: MapEditTarget,
}

/// ✏️ The preview state of the active map tool; nothing here is part of the document.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapEditSession {
    editing: MapEditing,
    draft: Vec<[f64; 2]>,
    finished: bool,
    press: Option<[f64; 2]>,
    panned: bool,
    pending: Vec<MapPendingVertices>,
    pointer: Option<[f64; 2]>,
    snapped: Option<[f64; 2]>,
    drag: Option<MapVertexDrag>,
    focus: Option<MapHandle>,
    keyboard: bool,
    last_click: Option<([f64; 2], f64)>,
}

impl MapEditSession {
    pub fn tool(&self) -> MapTool {
        self.editing.map_tool()
    }

    /// 🧰️ Takes the descriptor's tool and snap setting; another tool drops draft, drag and focus.
    pub fn set_editing(&mut self, editing: MapEditing) {
        if editing.tool != self.editing.tool {
            *self = Self { pointer: self.pointer, pending: std::mem::take(&mut self.pending), ..Self::default() };
        }
        self.editing = editing;
    }

    /// 📈️ The vertices placed so far.
    pub fn draft(&self) -> &[[f64; 2]] {
        &self.draft
    }

    pub fn pointer(&self) -> Option<[f64; 2]> {
        self.pointer
    }

    pub fn snapped(&self) -> Option<[f64; 2]> {
        self.snapped
    }

    pub fn drag(&self) -> Option<&MapVertexDrag> {
        self.drag.as_ref()
    }

    pub fn focus(&self) -> Option<&MapHandle> {
        self.focus.as_ref()
    }

    /// ⌨️ Whether the last input came from the keyboard, which shows the centre crosshair.
    pub fn keyboard(&self) -> bool {
        self.keyboard
    }

    /// 🎯️ The selected features with their issued, not yet listed vertex edits.
    pub fn targets(&self, view: &dyn MapEditView) -> Vec<MapEditTarget> {
        let mut targets = view.targets();
        for target in &mut targets {
            if let Some(pending) = self.pending.iter().find(|pending| pending.listed == *target) {
                target.clone_from(&pending.shown);
            }
        }
        targets
    }

    /// 🔘️ Every vertex and segment midpoint handle of the selected features.
    pub fn handles(&self, view: &dyn MapEditView) -> Vec<MapHandle> {
        map_edit_handles(view, self.targets(view))
    }

    /// 📨️ The `editVertex` command of `handle`, remembering the vertices it leaves unless a line or outer ring would go below
    /// its minimum; a hole left with fewer than three vertices is gone.
    fn edit(&mut self, handle: &MapHandle, operation: &str, at: [f64; 2], view: &dyn MapEditView) -> MapEditCommand {
        let matches = |target: &MapEditTarget| target.collection == handle.collection && target.feature_id == handle.feature_id;
        if let (Some(listed), Some(mut shown)) = (view.targets().into_iter().find(matches), self.targets(view).into_iter().find(matches)) {
            if let Some(vertices) = shown.ring_mut(handle.ring) {
                match operation {
                    "insert" => vertices.insert(handle.index.min(vertices.len()), at),
                    "delete" if handle.index < vertices.len() => drop(vertices.remove(handle.index)),
                    _ => {
                        if let Some(vertex) = vertices.get_mut(handle.index) {
                            *vertex = at;
                        }
                    }
                }
            }
            if handle.ring > 0 && shown.ring(handle.ring).is_some_and(|hole| hole.len() < 3) {
                shown.holes.remove(handle.ring - 1);
            }
            if handle.ring > 0 || shown.points.len() >= if shown.closed { 3 } else { 2 } {
                self.pending.retain(|pending| pending.listed.collection != handle.collection || pending.listed.feature_id != handle.feature_id);
                self.pending.push(MapPendingVertices { listed, shown });
            }
        }
        handle.command(operation, at)
    }

    /// 🖱️ Where the preview line of an unfinished draft ends.
    pub fn preview_end(&self, view: &dyn MapEditView) -> Option<[f64; 2]> {
        if self.finished || self.draft.is_empty() {
            return None;
        }
        self.snapped.or_else(|| self.pointer.and_then(|at| view.place(at)))
    }

    /// 📏️ Running length and, from three points, area of the measured path.
    pub fn measure(&self, view: &dyn MapEditView) -> Option<(f64, Option<f64>)> {
        if self.tool() != MapTool::Measure {
            return None;
        }
        let mut points = self.draft.clone();
        points.extend(self.preview_end(view));
        (points.len() >= 2).then(|| (map_path_length_metres(&points), (points.len() >= 3).then(|| map_ring_area_square_metres(&points))))
    }

    /// 🕹️ Advances the tool by one input.
    pub fn apply(&mut self, input: MapEditInput, view: &dyn MapEditView) -> MapEditOutcome {
        match input {
            MapEditInput::Move { at, .. } | MapEditInput::Down { at, .. } | MapEditInput::Up { at, .. } => {
                self.pointer = Some(at);
                self.keyboard = false;
            }
            MapEditInput::Leave => self.pointer = None,
            MapEditInput::Key { .. } => self.keyboard = true,
            MapEditInput::Cancel => {}
        }
        match self.tool() {
            MapTool::Select => MapEditOutcome::passed(),
            MapTool::EditVertices => self.apply_vertex(input, view),
            tool => self.apply_draft(tool, input, view),
        }
    }

    fn snap_at(&self, view: &dyn MapEditView, at: [f64; 2], alt: bool, except: Option<&MapHandle>) -> Option<[f64; 2]> {
        (self.editing.snap && !alt).then(|| view.snap(at, except)).flatten()
    }

    fn apply_draft(&mut self, tool: MapTool, input: MapEditInput, view: &dyn MapEditView) -> MapEditOutcome {
        match input {
            MapEditInput::Move { at, alt } => {
                self.panned |= self.press.is_some_and(|press| distance(press, at) >= MAP_CLICK_SLOP_PX);
                self.snapped = self.snap_at(view, at, alt, None);
                MapEditOutcome::taken(None)
            }
            MapEditInput::Down { at, .. } => {
                self.press = Some(at);
                self.panned = false;
                MapEditOutcome::taken(None)
            }
            MapEditInput::Up { at, alt, time_ms } => {
                let Some(press) = self.press.take() else { return MapEditOutcome::passed() };
                if self.panned || distance(press, at) >= MAP_CLICK_SLOP_PX {
                    return MapEditOutcome::taken(None);
                }
                let again = self.last_click.is_some_and(|(last, then)| time_ms - then <= MAP_DOUBLE_CLICK_MS && distance(last, at) <= MAP_DOUBLE_CLICK_PX);
                self.last_click = Some((at, time_ms));
                if again && tool != MapTool::DrawPoint {
                    self.last_click = None;
                    return MapEditOutcome::taken(self.finish(tool, view));
                }
                self.snapped = self.snap_at(view, at, alt, None);
                if tool == MapTool::DrawPolygon && self.draft.len() >= 3 && distance(view.screen(self.draft[0]), at) <= MAP_SNAP_PX {
                    return MapEditOutcome::taken(self.finish(tool, view));
                }
                MapEditOutcome::taken(self.snapped.or_else(|| view.place(at).map(rounded)).and_then(|place| self.place_vertex(tool, place, view)))
            }
            MapEditInput::Leave => {
                self.snapped = None;
                MapEditOutcome::passed()
            }
            MapEditInput::Cancel => {
                self.press = None;
                MapEditOutcome::passed()
            }
            MapEditInput::Key { key, .. } => match key {
                MapEditKey::Enter if !self.draft.is_empty() && !self.finished => MapEditOutcome::taken(self.finish(tool, view)),
                MapEditKey::Space => {
                    let centre = view.centre();
                    self.snapped = self.snap_at(view, centre, false, None);
                    MapEditOutcome::taken(self.snapped.or_else(|| view.place(centre).map(rounded)).and_then(|place| self.place_vertex(tool, place, view)))
                }
                MapEditKey::Escape if !self.draft.is_empty() => {
                    self.draft.clear();
                    self.finished = false;
                    MapEditOutcome::taken(None)
                }
                MapEditKey::Backspace if !self.draft.is_empty() => {
                    self.draft.pop();
                    self.finished = false;
                    MapEditOutcome::taken(None)
                }
                _ => MapEditOutcome::passed(),
            },
        }
    }

    fn place_vertex(&mut self, tool: MapTool, place: [f64; 2], view: &dyn MapEditView) -> Option<MapEditCommand> {
        if tool == MapTool::DrawPoint {
            return view.collection(MapOverlayGeometry::Point).map(|collection| draw_command(collection, &[place]));
        }
        if std::mem::take(&mut self.finished) {
            self.draft.clear();
        }
        if self.draft.len() < MAP_DRAFT_VERTEX_CAPACITY && self.draft.last() != Some(&place) {
            self.draft.push(place);
        }
        None
    }

    fn finish(&mut self, tool: MapTool, view: &dyn MapEditView) -> Option<MapEditCommand> {
        let (geometry, minimum) = match tool {
            MapTool::DrawLine => (MapOverlayGeometry::Line, 2),
            MapTool::DrawPolygon => (MapOverlayGeometry::Area, 3),
            MapTool::Measure => {
                self.finished = !self.draft.is_empty();
                return None;
            }
            _ => return None,
        };
        let distinct = self.draft.iter().enumerate().filter(|(index, place)| !self.draft[..*index].contains(place)).count();
        if distinct < minimum {
            return None;
        }
        let collection = view.collection(geometry)?;
        Some(draw_command(collection, &std::mem::take(&mut self.draft)))
    }

    fn drag_to(&mut self, at: [f64; 2], alt: bool, view: &dyn MapEditView) -> bool {
        let Some(mut drag) = self.drag.take() else { return false };
        drag.moved |= distance(drag.start, at) >= MAP_DRAG_PX;
        if drag.moved {
            self.snapped = self.snap_at(view, at, alt, Some(&drag.handle));
            drag.at = self.snapped.or_else(|| view.place(at).map(rounded)).unwrap_or(drag.at);
        }
        self.drag = Some(drag);
        true
    }

    fn apply_vertex(&mut self, input: MapEditInput, view: &dyn MapEditView) -> MapEditOutcome {
        match input {
            MapEditInput::Move { at, alt } => {
                if self.drag_to(at, alt, view) {
                    return MapEditOutcome::taken(None);
                }
                self.snapped = None;
                MapEditOutcome::passed()
            }
            MapEditInput::Down { at, .. } => {
                let handles = self.handles(view);
                let hit = [false, true].into_iter().find_map(|midpoint| {
                    handles.iter().filter(|handle| handle.midpoint == midpoint && distance(view.screen(handle.at), at) <= MAP_HANDLE_HIT_PX).min_by(|a, b| distance(view.screen(a.at), at).total_cmp(&distance(view.screen(b.at), at)))
                });
                self.focus = hit.cloned();
                self.drag = hit.map(|handle| MapVertexDrag { handle: handle.clone(), at: handle.at, moved: false, start: at });
                if self.drag.is_some() { MapEditOutcome::taken(None) } else { MapEditOutcome::passed() }
            }
            MapEditInput::Up { at, alt, .. } => {
                self.drag_to(at, alt, view);
                self.snapped = None;
                let Some(drag) = self.drag.take() else { return MapEditOutcome::passed() };
                let operation = match (drag.handle.midpoint, drag.moved) {
                    (true, _) => "insert",
                    (false, true) => "move",
                    (false, false) => return MapEditOutcome::taken(None),
                };
                self.focus = Some(MapHandle { midpoint: false, at: drag.at, ..drag.handle.clone() });
                let command = self.edit(&drag.handle, operation, drag.at, view);
                MapEditOutcome::taken(Some(command))
            }
            MapEditInput::Leave => MapEditOutcome::passed(),
            MapEditInput::Cancel => {
                self.drag = None;
                self.snapped = None;
                MapEditOutcome::passed()
            }
            MapEditInput::Key { key, shift } => self.apply_vertex_key(key, shift, view),
        }
    }

    fn apply_vertex_key(&mut self, key: MapEditKey, shift: bool, view: &dyn MapEditView) -> MapEditOutcome {
        if key == MapEditKey::Escape {
            let held = self.drag.take().is_some() || self.focus.take().is_some();
            self.snapped = None;
            return if held { MapEditOutcome::taken(None) } else { MapEditOutcome::passed() };
        }
        let handles = self.handles(view);
        let current = self.focus.as_ref().and_then(|focus| handles.iter().position(|handle| handle.same(focus)));
        if key == MapEditKey::Tab {
            let next = match current {
                Some(index) if shift => index.checked_sub(1),
                Some(index) => Some(index + 1),
                None if shift => handles.len().checked_sub(1),
                None => Some(0),
            };
            self.focus = next.and_then(|index| handles.get(index)).cloned();
            return if self.focus.is_some() { MapEditOutcome::taken(None) } else { MapEditOutcome::passed() };
        }
        let Some(handle) = current.map(|index| handles[index].clone()) else { return MapEditOutcome::passed() };
        if handle.midpoint {
            return match key {
                MapEditKey::Enter | MapEditKey::Space => {
                    self.focus = Some(MapHandle { midpoint: false, ..handle.clone() });
                    MapEditOutcome::taken(Some(self.edit(&handle, "insert", handle.at, view)))
                }
                _ => MapEditOutcome::passed(),
            };
        }
        let step = if shift { 10.0 } else { 1.0 };
        let [x, y] = view.screen(handle.at);
        let target = match key {
            MapEditKey::Delete | MapEditKey::Backspace => {
                let count = handles.iter().filter(|other| !other.midpoint && other.ring == handle.ring && other.collection == handle.collection && other.feature_id == handle.feature_id).count();
                let index = if count == handle.index + 1 { handle.index.saturating_sub(1) } else { handle.index };
                self.focus = (handle.ring == 0 || count > 3).then(|| MapHandle { index, ..handle.clone() });
                return MapEditOutcome::taken(Some(self.edit(&handle, "delete", handle.at, view)));
            }
            MapEditKey::Left => [x - step, y],
            MapEditKey::Right => [x + step, y],
            MapEditKey::Up => [x, y - step],
            MapEditKey::Down => [x, y + step],
            _ => return MapEditOutcome::passed(),
        };
        MapEditOutcome::taken(view.place(target).map(|place| self.edit(&handle, "move", rounded(place), view)))
    }
}

fn draw_command(collection: String, places: &[[f64; 2]]) -> MapEditCommand {
    MapEditCommand::new("drawFeature", json!({ "collection": collection, "coordinates": json!(places).to_string(), "label": "" }))
}
// #endregion 🔖️Session

// #region 🔖️Host
impl MapEditView for MapHost {
    fn screen(&self, [lon, lat]: [f64; 2]) -> [f64; 2] {
        let point = map_viewport::world_to_screen(&self.camera, &self.viewport, projection::lonlat_to_world(lon, lat));
        [point.x, point.y]
    }

    fn place(&self, [x, y]: [f64; 2]) -> Option<[f64; 2]> {
        let world = map_viewport::screen_to_world(&self.camera, &self.viewport, Point::new(x, y));
        let (lon, lat) = projection::world_to_lonlat(world.x, world.y);
        ((-180.0..=180.0).contains(&lon) && (-projection::MAX_LAT..=projection::MAX_LAT).contains(&lat)).then_some([lon, lat])
    }

    fn centre(&self) -> [f64; 2] {
        [f64::from(self.viewport.width) * 0.5, f64::from(self.viewport.height) * 0.5]
    }

    fn collection(&self, geometry: MapOverlayGeometry) -> Option<String> {
        self.policy().overlay_layers().iter().find(|layer| layer.geometry == geometry).map(|layer| layer.id.clone())
    }

    fn targets(&self) -> Vec<MapEditTarget> {
        self.pickable_overlays()
            .filter(|layer| layer.geometry != MapOverlayGeometry::Point && self.layer_visible(&MapLayerTarget::Overlay(layer.id.clone())))
            .flat_map(|layer| {
                let selected = layer.granularity.as_deref().and_then(|granularity| self.selected.get(granularity));
                selected.into_iter().flatten().filter_map(move |id| self.overlays.feature(&layer.id, id)).map(move |feature| MapEditTarget {
                    collection: layer.id.clone(),
                    feature_id: feature.id.clone(),
                    label: feature.label.clone().filter(|label| !label.trim().is_empty()).unwrap_or_else(|| feature.id.clone()),
                    points: feature.coordinates.clone(),
                    holes: if layer.geometry == MapOverlayGeometry::Area { feature.holes.clone() } else { Vec::new() },
                    closed: layer.geometry == MapOverlayGeometry::Area,
                })
            })
            .collect()
    }

    fn snap(&self, screen: [f64; 2], except: Option<&MapHandle>) -> Option<[f64; 2]> {
        let query = self.world_bounds_of_screen(&[Point::new(screen[0], screen[1])], MAP_SNAP_PX);
        let mut best: Option<(f64, [f64; 2])> = None;
        for layer in self.policy().overlay_layers().iter().filter(|layer| self.layer_visible(&MapLayerTarget::Overlay(layer.id.clone()))) {
            for entry in self.overlay_index().candidates(&layer.id, query) {
                let Some(feature) = self.overlays.feature(&layer.id, &entry.id) else { continue };
                for (ring, index, place) in std::iter::once(&feature.coordinates).chain(&feature.holes).enumerate().flat_map(|(ring, vertices)| vertices.iter().enumerate().map(move |(index, place)| (ring, index, place))) {
                    if except.is_some_and(|handle| !handle.midpoint && handle.ring == ring && handle.index == index && handle.feature_id == feature.id && handle.collection == layer.id) {
                        continue;
                    }
                    let near = distance(MapEditView::screen(self, *place), screen);
                    if near <= MAP_SNAP_PX && best.is_none_or(|(nearest, _)| near < nearest) {
                        best = Some((near, *place));
                    }
                }
            }
        }
        best.map(|(_, place)| place)
    }
}

impl MapHost {
    /// 🖍️ Makes this host paint the editing preview itself.
    pub fn paint_editing_preview(&mut self) {
        self.paints_editing = true;
    }

    pub fn edit_session(&self) -> &MapEditSession {
        &self.edit
    }

    /// 🧮️ The session after `input`, for [`Self::commit_edit`] once its command is admitted.
    pub fn plan_edit(&self, input: MapEditInput) -> (MapEditSession, MapEditOutcome) {
        let mut next = self.edit.clone();
        let outcome = next.apply(input, self);
        (next, outcome)
    }

    pub fn commit_edit(&mut self, next: MapEditSession) {
        self.edit = next;
    }

    /// 🧭️ The coordinate readout of the pointer, or of the map centre while the keyboard drives.
    pub fn edit_readout(&self, german: bool) -> Option<String> {
        let at = if self.edit.keyboard() { Some(MapEditView::centre(self)) } else { self.edit.pointer() };
        at.and_then(|at| MapEditView::place(self, at)).map(|place| map_coordinate_text(place, german))
    }

    /// 📏️ The measure line of the measure tool.
    pub fn edit_measure_text(&self, german: bool) -> Option<String> {
        let (length, area) = self.edit.measure(self)?;
        let length = format!("{}: {}", if german { "Länge" } else { "Length" }, map_length_text(length, german));
        Some(match area {
            Some(area) => format!("{length} · {}: {}", if german { "Fläche" } else { "Area" }, map_area_text(area, german)),
            None => length,
        })
    }

    /// 📐️ The scale bar at the latitude of the map centre.
    pub fn scale_bar(&self, max_pixels: f64) -> Option<(f64, f64)> {
        let (_, lat) = projection::world_to_lonlat(self.camera.x, self.camera.y);
        let world_pixels = projection::WORLD_VISIBLE_SPAN * self.camera.zoom;
        map_scale_bar(std::f64::consts::TAU * MAP_MEAN_EARTH_RADIUS_METRES * lat.to_radians().cos() / world_pixels, max_pixels)
    }

    /// 🗂️ `(geometry, colour)` of every visible overlay layer that holds features.
    pub fn legend(&self) -> Vec<(MapOverlayGeometry, Color)> {
        self.policy()
            .overlay_layers()
            .iter()
            .rev()
            .filter(|layer| self.layer_visible(&MapLayerTarget::Overlay(layer.id.clone())) && self.overlays.features(&layer.id).next().is_some())
            .map(|layer| (layer.geometry, self.theme.slot(if layer.geometry == MapOverlayGeometry::Line { layer.stroke } else { layer.fill })))
            .collect()
    }

    /// 🖍️ Draft, handles, drag preview, snap target and keyboard crosshair above the overlays.
    pub(super) fn append_editing(&self, scene: &mut Scene) {
        if !self.paints_editing || self.edit.tool() == MapTool::Select {
            return;
        }
        let ink = self.theme.selection_stroke;
        let paper = self.theme.label_halo;
        let screen = |place: [f64; 2]| {
            let [x, y] = MapEditView::screen(self, place);
            Point::new(x, y)
        };
        let line = |scene: &mut Scene, places: &[[f64; 2]], closed: bool| {
            let Some((first, rest)) = places.split_first() else { return };
            let mut path = BezPath::new();
            path.move_to(screen(*first));
            for place in rest {
                path.line_to(screen(*place));
            }
            if closed {
                path.line_to(screen(*first));
            }
            scene.stroke(&Stroke::new(2.0), Affine::IDENTITY, ink, None, &path);
        };
        let dot = |scene: &mut Scene, at: Point, radius: f64| {
            let circle = Circle::new(at, radius);
            scene.fill(FillRule::NonZero, Affine::IDENTITY, paper, None, &circle);
            scene.stroke(&Stroke::new(2.0), Affine::IDENTITY, ink, None, &circle);
        };
        let mut draft = self.edit.draft().to_vec();
        draft.extend(self.edit.preview_end(self));
        line(scene, &draft, self.edit.tool() == MapTool::DrawPolygon && draft.len() >= 3);
        for place in self.edit.draft() {
            dot(scene, screen(*place), 4.0);
        }
        if self.edit.tool() == MapTool::EditVertices {
            if let Some(drag) = self.edit.drag().filter(|drag| drag.moved) {
                if let Some(target) = self.edit.targets(self).into_iter().find(|target| target.collection == drag.handle.collection && target.feature_id == drag.handle.feature_id) {
                    let mut points = target.ring(drag.handle.ring).cloned().unwrap_or_default();
                    if drag.handle.midpoint {
                        points.insert(drag.handle.index.min(points.len()), drag.at);
                    } else if let Some(point) = points.get_mut(drag.handle.index) {
                        *point = drag.at;
                    }
                    line(scene, &points, target.closed);
                }
            }
            for handle in self.edit.handles(self) {
                let radius = if handle.midpoint { 3.0 } else { 5.0 };
                if self.edit.focus().is_some_and(|focus| focus.same(&handle)) {
                    scene.stroke(&Stroke::new(2.0), Affine::IDENTITY, self.theme.hover_stroke, None, &Circle::new(screen(handle.at), radius + 4.0));
                }
                dot(scene, screen(handle.at), radius);
            }
        }
        if let Some(place) = self.edit.snapped() {
            scene.stroke(&Stroke::new(2.0), Affine::IDENTITY, self.theme.hover_stroke, None, &Circle::new(screen(place), MAP_SNAP_PX));
        }
        if self.edit.keyboard() && self.edit.tool() != MapTool::EditVertices {
            let [x, y] = MapEditView::centre(self);
            let mut cross = BezPath::new();
            cross.move_to(Point::new(x - 8.0, y));
            cross.line_to(Point::new(x + 8.0, y));
            cross.move_to(Point::new(x, y - 8.0));
            cross.line_to(Point::new(x, y + 8.0));
            scene.stroke(&Stroke::new(2.0), Affine::IDENTITY, ink, None, &cross);
        }
    }
}
// #endregion 🔖️Host
