//! 🧠️ The ephemeral, local-only state of one DWG canvas window: armed tool, running gesture, view and aids. Never a document field and never undoable.

/// 🎚️ Values the armed tools use beyond the clicked points.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct DwgToolOptions {
    pub sides: u32,
    pub radius: f64,
    pub distance: f64,
    pub height: f64,
    pub text: String,
    pub block: u64,
    /// 📐️ The second chamfer distance, `0` for the same as the first.
    pub distance2: f64,
    pub hatch_patterned: bool,
    pub hatch_angle: f64,
    pub hatch_spacing: f64,
    /// 🪞️ Mirroring removes its source instead of keeping it.
    pub erase_source: bool,
    /// ⭕️ `""` centre and radius, `2p`, `3p` or `ttr`.
    pub circle_mode: String,
    pub circle_radius: f64,
    /// 🌙️ `""` three points or `sce` start, centre, end.
    pub arc_mode: String,
    pub ellipse_arc: bool,
    pub insert_scale: f64,
    /// 🔄️ Degrees.
    pub insert_rotation: f64,
    pub rows: u32,
    pub columns: u32,
    pub row_spacing: f64,
    pub column_spacing: f64,
    pub count: u32,
    /// 🎡️ Degrees a polar array fills.
    pub angle: f64,
    pub layer_filter: String,
    pub layer_page: u32,
    pub layer_open: u64,
}

impl Default for DwgToolOptions {
    fn default() -> Self {
        Self { sides: 6, radius: 0.0, distance: 10.0, height: 2.5, text: String::new(), block: 0, distance2: 0.0, hatch_patterned: false, hatch_angle: 0.0, hatch_spacing: 5.0, erase_source: false, circle_mode: String::new(), circle_radius: 10.0, arc_mode: String::new(), ellipse_arc: false, insert_scale: 1.0, insert_rotation: 0.0, rows: 2, columns: 2, row_spacing: 10.0, column_spacing: 10.0, count: 6, angle: 360.0, layer_filter: String::new(), layer_page: 0, layer_open: 0 }
    }
}

/// 🧠️ One window's session.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct DwgSession {
    /// 🗺️ `0` is model space, else the layout handle.
    pub space: u64,
    pub tool: String,
    pub points: Vec<[f64; 2]>,
    pub cursor: Option<[f64; 2]>,
    pub snap: String,
    pub press: Option<[f64; 2]>,
    pub hover: u64,
    pub grip_object: u64,
    pub grip_index: u32,
    pub typed: String,
    pub camera: [f64; 3],
    pub frame: [f64; 4],
    pub frame_revision: u32,
    pub ortho: bool,
    pub snap_grid: bool,
    pub input_open: bool,
    pub options: DwgToolOptions,
    pub polar: bool,
    pub osnap: bool,
    pub grid: bool,
    pub lineweights: bool,
    pub background: String,
    /// 📏️ The kind of the last measurement (`distance`, `area`, `angle`, `find`), its values in `measured`.
    pub measure: String,
    pub measured: Vec<f64>,
    /// 💬️ What the last step has to tell (see the labels) and the number it is about.
    pub notice: String,
    pub notice_count: u32,
    /// ⌨️ What the open entry line asks for: `""` a coordinate or command, `height`, `text`, `mtext`, `edit`, `override`.
    pub prompt: String,
    /// 🌱️ The text the entry line opened with; `typed` follows the keys.
    pub seed: String,
    pub editing: u64,
    /// 🧺️ A modify tool is still collecting its objects.
    pub selecting: bool,
    pub last_tool: String,
    /// 🌙️ One bulge per polyline segment drawn so far.
    pub bulges: Vec<f64>,
    /// 🌙️ The next polyline segment is an arc.
    pub arc: bool,
    /// 🎯️ The objects a tangent circle touches.
    pub picks: Vec<u64>,
    pub found: Vec<u64>,
    pub found_at: u32,
    pub viewport: [f64; 2],
    /// 🪪️ The document this session belongs to, and how often it changed.
    pub document: u64,
    pub epoch: u32,
    /// 🎨️ What new objects get; empty means `bylayer`, `0` the document's dimension style.
    pub current_color: String,
    pub current_linetype: String,
    pub current_lineweight: String,
    pub dimension_style: u64,
    pub dimension_text: String,
}

impl Default for DwgSession {
    fn default() -> Self {
        Self { space: 0, tool: String::new(), points: Vec::new(), cursor: None, snap: String::new(), press: None, hover: 0, grip_object: 0, grip_index: 0, typed: String::new(), camera: [0.0, 0.0, 1.0], frame: [0.0; 4], frame_revision: 0, ortho: false, snap_grid: false, input_open: false, options: DwgToolOptions::default(), polar: false, osnap: true, grid: true, lineweights: true, background: String::new(), measure: String::new(), measured: Vec::new(), notice: String::new(), notice_count: 0, prompt: String::new(), seed: String::new(), editing: 0, selecting: false, last_tool: String::new(), bulges: Vec::new(), arc: false, picks: Vec::new(), found: Vec::new(), found_at: 0, viewport: [1000.0, 700.0], document: 0, epoch: 0, current_color: String::new(), current_linetype: String::new(), current_lineweight: String::new(), dimension_style: 0, dimension_text: String::new() }
    }
}

impl DwgSession {
    /// 🧰️ The armed tool, selection when none is armed.
    pub fn tool(&self) -> &str {
        if self.tool.is_empty() { "select" } else { &self.tool }
    }

    /// 🧽️ Drops the running gesture and keeps the tool and aids.
    pub fn cancel(&mut self) {
        self.points.clear();
        self.press = None;
        self.grip_object = 0;
        self.grip_index = 0;
        self.measure.clear();
        self.measured.clear();
        self.notice.clear();
        self.notice_count = 0;
        self.selecting = false;
        self.bulges.clear();
        self.arc = false;
        self.picks.clear();
        self.close_entry();
    }

    /// ⌨️ Closes the entry line and forgets what it asked for.
    pub fn close_entry(&mut self) {
        self.input_open = false;
        self.typed.clear();
        self.seed.clear();
        self.prompt.clear();
        self.editing = 0;
    }

    /// ⌨️ Opens the entry line asking for `prompt`, starting from `seed`.
    pub fn open_entry(&mut self, prompt: &str, seed: String) {
        self.input_open = true;
        self.prompt = prompt.into();
        self.typed = seed.clone();
        self.seed = seed;
    }

    /// 💬️ Keeps a message about the last step.
    pub fn tell(&mut self, notice: &str, count: usize) {
        self.notice = notice.into();
        self.notice_count = count as u32;
    }

    /// 🧰️ Arms `tool`. While a polyline is drawn, the arc and line tools only switch its next segment and the answer is `true`:
    /// the caller has to arm the polyline tool again.
    pub fn adopt_tool(&mut self, tool: &str) -> bool {
        if tool == self.tool() { return false; }
        if self.tool == "polyline" && !self.points.is_empty() && matches!(tool, "arc" | "line") {
            self.arc = tool == "arc";
            return true;
        }
        self.cancel();
        self.tool = tool.into();
        if !matches!(tool, "select" | "pan" | "zoom-window") { self.last_tool = tool.into(); }
        false
    }

    /// 🔄️ Forgets everything that belongs to one document: sheet, gesture, search results, current properties and framing.
    pub fn reset(&mut self, document: u64) {
        self.cancel();
        let defaults = Self::default();
        (self.space, self.camera, self.frame, self.frame_revision, self.viewport) = (0, defaults.camera, defaults.frame, 0, self.viewport);
        (self.cursor, self.hover, self.found, self.found_at) = (None, 0, Vec::new(), 0);
        (self.current_color, self.current_linetype, self.current_lineweight, self.dimension_style, self.dimension_text) = (String::new(), String::new(), String::new(), 0, String::new());
        self.options.block = 0;
        self.options.layer_page = 0;
        self.options.layer_open = 0;
        self.document = document;
        self.epoch = self.epoch.wrapping_add(1);
    }

    /// 🔍️ Screen pixels per world unit.
    pub fn zoom(&self) -> f64 {
        if self.camera[2] > 0.0 { self.camera[2] } else { 1.0 }
    }

    /// 🖼️ Asks the host to frame `bounds` (canvas coordinates) once.
    pub fn frame(&mut self, bounds: [f64; 4]) {
        self.frame = bounds;
        self.frame_revision = self.frame_revision.wrapping_add(1).max(1);
    }

    /// 📝️ The JSON this session is stored as.
    pub fn encode(&self) -> String {
        semio_framework_pack_json::to_json_string(self)
    }

    /// 📖️ Reads a stored session, the default for an empty or unreadable one.
    pub fn decode(text: &str) -> Self {
        semio_framework_pack_json::parse_bytes(text.as_bytes(), semio_framework_pack_json::JsonMemberPolicy::Reject)
            .ok()
            .and_then(|parsed| <Self as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).ok())
            .unwrap_or_default()
    }
}
