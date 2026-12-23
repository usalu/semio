//! 🏷️ Node rows of the DAG model: every text, control and marker a node draws at one level and zoom, as rectangles that never overlap and never leave the node. The engine paints the markers, a presentation paints the text; both read these rows. See [`super`].

use super::*;

/// 🔍️ Half width of the zoom band in which two neighbouring levels cross-fade.
pub const DAG_LEVEL_FADE: f64 = ui_styling::metrics::dag::LEVEL_FADE_ZOOM;

const ICON_SCREEN_MIN: f64 = 14.0;
const ICON_SCREEN_MAX: f64 = 24.0;
const ICON_SCREEN_SMALLEST: f64 = 8.0;
const BADGE_SCREEN: f64 = 6.0;
const CONTROL_MIN_SCREEN_WIDTH: f64 = 24.0;
const CONTROL_HEIGHT: f64 = DAG_CHANNEL_ROW_HEIGHT - 1.0;
const INLINE_GAP: f64 = 4.0;
const FIT_EPSILON: f64 = 0.01;

/// 🔠️ Primary text size in px: one continuous function of zoom, the same at every level.
pub fn dag_text_px(zoom: f64) -> f64 {
    (ui_styling::metrics::label::DAG_TEXT_WORLD_PX * zoom).clamp(ui_styling::metrics::label::DAG_TEXT_MIN_PX, ui_styling::metrics::label::DAG_TEXT_MAX_PX)
}

/// 🔡️ Secondary text size in px.
pub fn dag_secondary_px(zoom: f64) -> f64 {
    (dag_text_px(zoom) * ui_styling::metrics::label::DAG_SECONDARY_RATIO).max(ui_styling::metrics::label::DAG_TEXT_MIN_PX)
}

/// 🌗️ The levels drawn at `zoom` with their opacities: one level, or two inside a fade band. Reduced motion switches the fade off.
pub fn dag_level_mix(zoom: f64, reduced_motion: bool) -> Vec<(DagDrawLod, f64)> {
    let level = dag_lod_index(zoom);
    if !reduced_motion {
        for (below, boundary) in ui_styling::metrics::dag::LOD_BAND_FLOOR_ZOOM.iter().skip(1).enumerate() {
            let share = (zoom - (boundary - DAG_LEVEL_FADE)) / (DAG_LEVEL_FADE * 2.0);
            if share > 1e-6 && share < 1.0 - 1e-6 {
                return vec![(DagDrawLod::from_scale_index(below), 1.0 - share), (DagDrawLod::from_scale_index(below + 1), share)];
            }
        }
    }
    vec![(DagDrawLod::from_scale_index(level), 1.0)]
}

/// 🎭️ What a row is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DagRowRole {
    Title,
    Port,
    Value,
    Type,
    Summary,
    Error,
    Control,
    Icon,
    Badge,
    Action,
    Picture,
}

impl DagRowRole {
    pub fn id(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Port => "port",
            Self::Value => "value",
            Self::Type => "type",
            Self::Summary => "summary",
            Self::Error => "error",
            Self::Control => "control",
            Self::Icon => "icon",
            Self::Badge => "badge",
            Self::Action => "action",
            Self::Picture => "picture",
        }
    }

    /// 🔤️ Whether a presentation draws the row's `text` as glyphs; every other row is painted by the engine.
    pub fn is_text(self) -> bool {
        matches!(self, Self::Title | Self::Port | Self::Value | Self::Type | Self::Summary | Self::Error | Self::Control)
    }
}

/// ↔️ Which point of the row's box `x` names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DagRowAlign {
    Left,
    Center,
    Right,
}

impl DagRowAlign {
    pub fn id(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }
}

/// 🎨️ Colour family of a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DagRowTone {
    Primary,
    Secondary,
    Error,
}

impl DagRowTone {
    pub fn id(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Error => "error",
        }
    }
}

/// 📰️ One row: `x`, `y` are the world anchor (`y` the vertical centre), `width`, `height` and `px` are screen px.
#[derive(Clone, Debug, PartialEq)]
pub struct DagTextRow {
    pub key: String,
    pub node: String,
    pub role: DagRowRole,
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub px: f64,
    pub align: DagRowAlign,
    pub tone: DagRowTone,
    pub opacity: f64,
    pub level: DagDrawLod,
    pub port: Option<String>,
    pub input: bool,
    pub control: Option<DagControlKind>,
    pub value: String,
    pub detail: String,
    pub ghost: bool,
}

impl DagTextRow {
    /// 📐️ The box in zoomed world coordinates (`x0`, `y0`, `x1`, `y1`): screen px up to the camera translation.
    pub fn zoomed_box(&self, zoom: f64) -> [f64; 4] {
        let x = self.x * zoom;
        let y = self.y * zoom;
        let left = match self.align {
            DagRowAlign::Left => x,
            DagRowAlign::Center => x - self.width * 0.5,
            DagRowAlign::Right => x - self.width,
        };
        [left, y - self.height * 0.5, left + self.width, y + self.height * 0.5]
    }
}

/// 📥️ What one node's rows are laid out from.
#[derive(Clone, Copy)]
pub struct DagRowInput<'a> {
    pub node: &'a DagNodeSpec,
    pub facts: Option<&'a DagNodeFacts>,
    pub level: DagDrawLod,
    pub zoom: f64,
    pub status: DagNodeEvalStatusKind,
    pub ghost: bool,
    /// 👀️ Whether the node is hovered or has the focus, which shows its error below the Detail level.
    pub attention: bool,
}

/// 🧱️ Collects the rows of one node in priority order: a row that would leave the node or cover an earlier one is not drawn.
struct RowSink<'a> {
    input: DagRowInput<'a>,
    rows: Vec<DagTextRow>,
    boxes: Vec<[f64; 4]>,
    node_box: [f64; 4],
}

impl RowSink<'_> {
    fn left(&self) -> f64 {
        self.node_box[0]
    }

    fn top(&self) -> f64 {
        self.node_box[1]
    }

    fn right(&self) -> f64 {
        self.node_box[2]
    }

    fn zoomed(&self, world: f64) -> f64 {
        world * self.input.zoom
    }

    #[allow(clippy::too_many_arguments, reason = "one positional argument per field of a row")]
    fn push(&mut self, key: &str, role: DagRowRole, text: String, x: f64, y: f64, width: f64, height: f64, px: f64, align: DagRowAlign, tone: DagRowTone) -> Option<&mut DagTextRow> {
        let left = match align {
            DagRowAlign::Left => x,
            DagRowAlign::Center => x - width * 0.5,
            DagRowAlign::Right => x - width,
        };
        let found = [left, y - height * 0.5, left + width, y + height * 0.5];
        let node = self.node_box;
        if width <= 0.0 || height <= 0.0 || found[0] < node[0] - FIT_EPSILON || found[1] < node[1] - FIT_EPSILON || found[2] > node[2] + FIT_EPSILON || found[3] > node[3] + FIT_EPSILON {
            return None;
        }
        if self.boxes.iter().any(|other| found[0] < other[2] - FIT_EPSILON && found[2] > other[0] + FIT_EPSILON && found[1] < other[3] - FIT_EPSILON && found[3] > other[1] + FIT_EPSILON) {
            return None;
        }
        self.boxes.push(found);
        let zoom = self.input.zoom;
        self.rows.push(DagTextRow {
            key: format!("{}/{key}", self.input.node.id),
            node: self.input.node.id.clone(),
            role,
            text,
            x: x / zoom,
            y: y / zoom,
            width,
            height,
            px,
            align,
            tone,
            opacity: 1.0,
            level: self.input.level,
            port: None,
            input: false,
            control: None,
            value: String::new(),
            detail: String::new(),
            ghost: self.input.ghost,
        });
        self.rows.last_mut()
    }

    /// ✍️ Draws the first candidate that fits `budget`; returns the width used.
    #[allow(clippy::too_many_arguments, reason = "one positional argument per field of a row")]
    fn text(&mut self, key: &str, role: DagRowRole, candidates: &[&str], x: f64, y: f64, budget: f64, px: f64, align: DagRowAlign, tone: DagRowTone) -> Option<f64> {
        let (text, width) = dag_choose_label(candidates, budget, px)?;
        self.push(key, role, text, x, y, width, dag_line_height(px), px, align, tone).map(|_| width)
    }
}

/// 📏️ Line box height of a text of size `px`.
pub fn dag_line_height(px: f64) -> f64 {
    px * canvas::text::label_table_line_height()
}

/// 🥇️ The first non-empty candidate whose width at `px` fits `budget`.
pub fn dag_choose_label(candidates: &[&str], budget: f64, px: f64) -> Option<(String, f64)> {
    candidates.iter().map(|text| text.trim()).filter(|text| !text.is_empty()).find_map(|text| {
        let width = canvas::text::label_table_width(text, px);
        (width <= budget + FIT_EPSILON).then(|| (text.to_string(), width))
    })
}

/// ✂️ Text a person typed, cut with an ellipsis only when at least one of its characters stays.
pub fn dag_cut_typed_text(text: &str, budget: f64, px: f64) -> String {
    let cut = canvas::text::ellipsize_by_measure(text.lines().next().unwrap_or_default(), budget, |candidate| canvas::text::label_table_width(candidate, px));
    if cut == canvas::text::LABEL_ELLIPSIS {
        String::new()
    } else {
        cut
    }
}

/// 🔢️ A number written with the decimals its `step` has.
pub fn dag_format_number(value: f64, step: f64) -> String {
    let mut decimals = 0;
    let mut scaled = step.abs();
    while decimals < 6 && scaled > 0.0 && (scaled - scaled.round()).abs() > 1e-9 * scaled.max(1.0) {
        scaled *= 10.0;
        decimals += 1;
    }
    format!("{value:.decimals$}")
}

/// 🗜️ A shorter writing of a number, three significant digits; `None` for anything else.
fn compact_number(text: &str) -> Option<String> {
    let value: f64 = text.trim().parse().ok().filter(|value: &f64| value.is_finite())?;
    if value == 0.0 {
        return Some("0".into());
    }
    let magnitude = value.abs().log10().floor();
    if !(-3.0..6.0).contains(&magnitude) {
        return Some(format!("{value:.0e}"));
    }
    let decimals = (2.0 - magnitude).max(0.0) as usize;
    let written = format!("{value:.decimals$}");
    Some(if written.contains('.') { written.trim_end_matches('0').trim_end_matches('.').to_string() } else { written })
}

/// 🏷️ Title candidates of a node, longest first.
fn title_candidates<'a>(node: &'a DagNodeSpec, facts: Option<&'a DagNodeFacts>, level: DagDrawLod) -> [&'a str; 4] {
    let full = facts.and_then(|facts| facts.full_title.as_deref()).filter(|_| level == DagDrawLod::Micro);
    let title = facts.and_then(|facts| facts.title.as_deref()).unwrap_or(node.name.as_str());
    let short = facts.and_then(|facts| facts.short_title.as_deref()).unwrap_or(node.abbreviation.as_str());
    let code = node.abbreviation.char_indices().nth(2).map_or(node.abbreviation.as_str(), |(end, _)| &node.abbreviation[..end]);
    [full.unwrap_or_default(), title, short, code]
}

/// 🔌️ Port label candidates of one level, longest first; an id is never among them.
pub fn dag_port_candidates<'a>(port: &'a IoPortSpec, facts: Option<&'a DagPortFacts>, level: DagDrawLod) -> Vec<&'a str> {
    let short = facts.and_then(|facts| facts.short.as_deref());
    let name = facts.and_then(|facts| facts.name.as_deref());
    let full = facts.and_then(|facts| facts.full_name.as_deref()).or(Some(port.full_name.as_str()));
    let brief = [short, Some(port.abbreviation.as_str()), Some(port.label.as_str()), Some(port.code.as_str())];
    let long: &[Option<&str>] = match level {
        DagDrawLod::Micro => &[full, name, Some(port.label.as_str())],
        DagDrawLod::Detail => &[name, Some(port.label.as_str())],
        _ => &[],
    };
    long.iter().copied().chain(brief).flatten().filter(|text| !text.trim().is_empty()).collect()
}

/// 🏷️ The abbreviation that sizes a port's column.
pub fn dag_port_short_label(port: &IoPortSpec) -> &str {
    [port.abbreviation.as_str(), port.code.as_str(), port.label.as_str()].into_iter().find(|text| !text.trim().is_empty()).unwrap_or_default()
}

/// 🔢️ The count a cardinality sign stands for, as every other cardinality is written.
fn cardinality_words(sign: &str) -> &str {
    match sign {
        "!" => "1",
        "?" => "0..1",
        "*" => "0..*",
        "+" => "1..*",
        other => other,
    }
}

/// 📰️ Lays one node out.
pub fn dag_node_rows(input: DagRowInput<'_>) -> Vec<DagTextRow> {
    let node = input.node;
    let zoom = input.zoom.max(ui_styling::metrics::camera::ZOOM_MIN);
    let input = DagRowInput { zoom, ..input };
    let mut sink = RowSink {
        rows: Vec::new(),
        boxes: Vec::new(),
        node_box: [(node.x - node.width * 0.5) * zoom, (node.y - node.height * 0.5) * zoom, (node.x + node.width * 0.5) * zoom, (node.y + node.height * 0.5) * zoom],
        input,
    };
    match input.level {
        DagDrawLod::Minimap => minimap_rows(&mut sink),
        DagDrawLod::Overview => overview_rows(&mut sink),
        DagDrawLod::Compact => header_rows(&mut sink),
        DagDrawLod::Normal | DagDrawLod::Detail | DagDrawLod::Micro => {
            header_rows(&mut sink);
            control_rows(&mut sink);
            body_rows(&mut sink);
            port_rows(&mut sink);
            footer_rows(&mut sink);
        }
    }
    sink.rows
}

fn minimap_rows(sink: &mut RowSink<'_>) {
    let node = sink.input.node;
    let px = ui_styling::metrics::label::DAG_TEXT_MIN_PX;
    let (x, y, budget) = (sink.zoomed(node.x), sink.zoomed(node.y), sink.zoomed(node.width));
    let titled = matches!(node.kind, DagNodeKind::Cluster { .. }) && sink.text("title", DagRowRole::Title, &title_candidates(node, sink.input.facts, DagDrawLod::Minimap), x, y, budget, px, DagRowAlign::Center, DagRowTone::Primary).is_some();
    let shape = dag_node_shape(node, sink.input.facts);
    let side = (sink.zoomed(node.width.min(node.height)) * 0.7).min(ICON_SCREEN_MIN);
    if !titled && shape != DagNodeShape::Operator && side >= BADGE_SCREEN {
        sink.push("icon", DagRowRole::Icon, format!("{DAG_SHAPE_ICON_PREFIX}{}", shape.id()), x, y, side, side, 0.0, DagRowAlign::Center, DagRowTone::Primary);
    }
}

/// 🖼️ What the icon row of a node names: the icon of an operator, else the glyph of its shape.
fn icon_name(sink: &RowSink<'_>) -> String {
    let node = sink.input.node;
    let shape = dag_node_shape(node, sink.input.facts);
    if shape == DagNodeShape::Operator && !node.icon.trim().is_empty() {
        node.icon.clone()
    } else {
        format!("{DAG_SHAPE_ICON_PREFIX}{}", shape.id())
    }
}

fn status_marker(sink: &mut RowSink<'_>, x: f64, y: f64) -> bool {
    let status = match sink.input.status {
        DagNodeEvalStatusKind::Ok if sink.input.facts.is_some_and(|facts| facts.error.is_some()) => DagNodeEvalStatusKind::Error,
        status => status,
    };
    let name = match status {
        DagNodeEvalStatusKind::Ok => return false,
        DagNodeEvalStatusKind::Computing => "computing",
        DagNodeEvalStatusKind::Queued => "queued",
        DagNodeEvalStatusKind::Error => "error",
        DagNodeEvalStatusKind::Blocked => "blocked",
    };
    let message = sink.input.facts.and_then(|facts| facts.error.as_ref()).map(|error| error.message.clone()).unwrap_or_default();
    sink.push("badge", DagRowRole::Badge, name.to_string(), x, y, BADGE_SCREEN, BADGE_SCREEN, 0.0, DagRowAlign::Center, DagRowTone::Error).map(|row| row.detail = message).is_some()
}

/// 🔁️ The word of a node that runs its body over a list or in rounds.
fn mode_row(sink: &mut RowSink<'_>, x: f64, y: f64, budget: f64, px: f64, align: DagRowAlign) -> Option<f64> {
    let word = sink.input.facts.and_then(|facts| facts.mode.as_deref())?;
    sink.text("mode", DagRowRole::Summary, &[word], x, y, budget, px, align, DagRowTone::Secondary)
}

fn overview_rows(sink: &mut RowSink<'_>) {
    let node = sink.input.node;
    let side = (sink.zoomed(node.width.min(node.height)) * 0.5).clamp(ICON_SCREEN_MIN, ICON_SCREEN_MAX);
    let (x, y) = (sink.zoomed(node.x), sink.zoomed(node.y));
    status_marker(sink, sink.right() - BADGE_SCREEN * 0.5, sink.top() + BADGE_SCREEN * 0.5);
    let icon = icon_name(sink);
    sink.push("icon", DagRowRole::Icon, icon, x, y, side, side, 0.0, DagRowAlign::Center, DagRowTone::Primary);
    mode_row(sink, x, sink.zoomed(node.y + node.height * 0.5) - dag_line_height(ui_styling::metrics::label::DAG_TEXT_MIN_PX) * 0.5, sink.zoomed(node.width), ui_styling::metrics::label::DAG_TEXT_MIN_PX, DagRowAlign::Center);
}

fn header_rows(sink: &mut RowSink<'_>) {
    let node = sink.input.node;
    let zoom = sink.input.zoom;
    let header_center = |height: f64| sink.top() + sink.zoomed(DAG_HEADER_HEIGHT * 0.5).max(height * 0.5);
    let px = dag_text_px(zoom);
    let title_y = header_center(dag_line_height(px));
    let side = sink.zoomed(DAG_ICON_SIZE).min(ICON_SCREEN_MAX);
    let icon_y = header_center(side);
    let mut left = sink.left() + sink.zoomed(DAG_NODE_PADDING);
    let mut right = sink.right() - sink.zoomed(DAG_NODE_PADDING);
    if status_marker(sink, sink.right() - sink.zoomed(DAG_NODE_PADDING * 0.5).max(BADGE_SCREEN * 0.5), sink.top() + BADGE_SCREEN * 0.5) {
        right = right.min(sink.right() - BADGE_SCREEN - 2.0 * sink.zoomed(DAG_NODE_PADDING * 0.5));
    }
    if sink.input.level.shows_controls() && matches!(node.kind, DagNodeKind::Cluster { .. }) {
        if let Some((x0, y0, x1, y1)) = cluster_explode_hit_rect(node) {
            let (cx, cy, size) = (sink.zoomed((x0 + x1) * 0.5), sink.zoomed((y0 + y1) * 0.5), sink.zoomed((x1 - x0).min(y1 - y0)));
            if sink.push("explode", DagRowRole::Action, "explode".into(), cx, cy, size, size, 0.0, DagRowAlign::Center, DagRowTone::Secondary).is_some() {
                right = right.min(cx - size * 0.5 - INLINE_GAP);
            }
        }
    }
    let icon = icon_name(sink);
    if side >= ICON_SCREEN_SMALLEST && sink.push("icon", DagRowRole::Icon, icon, left, icon_y, side, side, 0.0, DagRowAlign::Left, DagRowTone::Primary).is_some() {
        left += side + sink.zoomed(DAG_ICON_GAP);
    }
    if let Some(width) = mode_row(sink, right, title_y, (right - left) * 0.5, dag_secondary_px(zoom), DagRowAlign::Right) {
        right -= width + INLINE_GAP;
    }
    let candidates = title_candidates(node, sink.input.facts, sink.input.level);
    sink.text("title", DagRowRole::Title, &candidates, left, title_y, right - left, px, DagRowAlign::Left, DagRowTone::Primary);
}

/// 🎛️ The control a node shows and the text of its value.
fn node_control(node: &DagNodeSpec, facts: Option<&DagNodeFacts>) -> Option<(DagControlKind, String, bool)> {
    if let Some(control) = facts.and_then(|facts| facts.control.as_ref()) {
        return Some((control.kind, control.value.clone(), control.kind == DagControlKind::Text));
    }
    match &node.kind {
        DagNodeKind::Slider { value, step, .. } => Some((DagControlKind::Slider, dag_format_number(*value, *step), false)),
        DagNodeKind::Select { options, selected, .. } => Some((DagControlKind::Choice, usize::try_from(*selected).ok().and_then(|index| options.get(index)).cloned().unwrap_or_default(), false)),
        DagNodeKind::Note { text, .. } => Some((DagControlKind::Text, text.clone(), true)),
        DagNodeKind::Action { label, .. } => Some((DagControlKind::Button, label.clone(), false)),
        DagNodeKind::Export { format, .. } => Some((DagControlKind::Button, format.to_uppercase(), false)),
        _ => None,
    }
}

fn control_rows(sink: &mut RowSink<'_>) {
    let node = sink.input.node;
    let Some((kind, value, typed)) = node_control(node, sink.input.facts) else {
        return;
    };
    let Some((x0, y0, x1, y1)) = dag_control_bounds(node) else {
        return;
    };
    let zoom = sink.input.zoom;
    let px = dag_text_px(zoom);
    let (left, mut right, center) = (sink.zoomed(x0), sink.zoomed(x1), sink.zoomed((y0 + y1) * 0.5));
    let height = sink.zoomed(y1 - y0);
    if kind == DagControlKind::Slider {
        let budget = (right - left - CONTROL_MIN_SCREEN_WIDTH - INLINE_GAP).max(0.0);
        let compact = compact_number(&value).unwrap_or_default();
        if let Some(width) = sink.text("readout", DagRowRole::Value, &[&value, &compact], right, center, budget, px, DagRowAlign::Right, DagRowTone::Primary) {
            right -= width + INLINE_GAP;
        }
    }
    let mark = if matches!(kind, DagControlKind::Choice | DagControlKind::Date) { 2.0 * height } else { 0.0 };
    let inner = right - left - 2.0 * INLINE_GAP - mark;
    let shown = if height + FIT_EPSILON < dag_line_height(px) {
        String::new()
    } else if typed {
        dag_cut_typed_text(&value, inner, px)
    } else if matches!(kind, DagControlKind::Slider | DagControlKind::Toggle | DagControlKind::Colour) {
        String::new()
    } else {
        dag_choose_label(&[&value, &compact_number(&value).unwrap_or_default()], inner, px).map(|(text, _)| text).unwrap_or_default()
    };
    if let Some(row) = sink.push("control", DagRowRole::Control, shown, (left + right) * 0.5, center, right - left, height, px, DagRowAlign::Center, DagRowTone::Primary) {
        row.control = Some(kind);
        row.value = value;
    }
}

fn body_rows(sink: &mut RowSink<'_>) {
    let node = sink.input.node;
    let zoom = sink.input.zoom;
    let px = dag_text_px(zoom);
    let (x0, y0, x1, y1) = dag_body_bounds(node, sink.input.facts);
    let (left, top, right, bottom) = (sink.zoomed(x0), sink.zoomed(y0), sink.zoomed(x1), sink.zoomed(y1));
    if right <= left || bottom <= top {
        return;
    }
    let picture = |sink: &mut RowSink<'_>, name: &str| {
        sink.push("picture", DagRowRole::Picture, name.to_string(), (left + right) * 0.5, (top + bottom) * 0.5, right - left, bottom - top, 0.0, DagRowAlign::Center, DagRowTone::Secondary);
    };
    match &node.kind {
        DagNodeKind::Cluster { .. } if sink.input.level.shows_detail_text() => picture(sink, "cluster"),
        DagNodeKind::Image { .. } => picture(sink, "image"),
        DagNodeKind::Screen { .. } => picture(sink, "screen"),
        DagNodeKind::Preview { content, expanded, .. } => match content {
            DagPreviewContent::Image { .. } => picture(sink, "image"),
            DagPreviewContent::Empty => {
                sink.text("preview", DagRowRole::Value, &["—"], (left + right) * 0.5, (top + bottom) * 0.5, right - left, px, DagRowAlign::Center, DagRowTone::Secondary);
            }
            DagPreviewContent::Scalar { text } => {
                let compact = compact_number(text).unwrap_or_else(|| dag_cut_typed_text(text, right - left, px));
                sink.text("preview", DagRowRole::Value, &[text, &compact], (left + right) * 0.5, (top + bottom) * 0.5, right - left, px, DagRowAlign::Center, DagRowTone::Primary);
            }
            DagPreviewContent::Tree { json } => {
                let row_height = sink.zoomed(DAG_PREVIEW_ROW_HEIGHT);
                for (index, row) in preview_tree_rows(json, expanded, "", 0).iter().take(DAG_BODY_ROWS_MAX).enumerate() {
                    let y = top + (index as f64 + 0.5) * row_height;
                    let indent = sink.zoomed(row.depth as f64 * DAG_PREVIEW_TREE_INDENT);
                    let toggle = sink.zoomed(DAG_PREVIEW_TOGGLE_WIDTH);
                    let mut text_left = left + indent;
                    if row.has_children {
                        sink.push(&format!("toggle/{}", row.path), DagRowRole::Action, if row.expanded { "collapse" } else { "expand" }.into(), text_left + toggle * 0.5, y, toggle, toggle, 0.0, DagRowAlign::Center, DagRowTone::Secondary);
                        text_left += toggle + 2.0;
                    }
                    let line = format!("{}: {}", row.label, row.summary);
                    let cut = dag_cut_typed_text(&line, right - text_left, px);
                    let full = if row.has_children && row.expanded { row.label.as_str() } else { line.as_str() };
                    sink.text(&format!("preview/{}", row.path), DagRowRole::Value, &[full, &row.label, &cut], text_left, y, right - text_left, px, DagRowAlign::Left, DagRowTone::Primary);
                }
            }
        },
        _ => {}
    }
}

/// ⚖️ Screen width of each port column, shared by the widths of the abbreviations so a node that is not at its widest fits them all.
fn column_budgets(sink: &RowSink<'_>) -> (f64, f64) {
    let node = sink.input.node;
    let (left, right) = dag_column_world_widths(node);
    let inner = sink.zoomed(node.width - 2.0 * DAG_NODE_PADDING);
    if left <= 0.0 || right <= 0.0 {
        return (inner, inner);
    }
    let shared = inner - sink.zoomed(DAG_COLUMN_GAP);
    (shared * left / (left + right), shared * right / (left + right))
}

/// 📊️ Value candidates beside a port, longest first: the value, a shorter number, the item count, a typed text cut, a dot.
fn value_candidates(facts: &DagPortFacts, level: DagDrawLod, budget: f64, px: f64) -> Vec<String> {
    let Some(value) = facts.value.as_deref() else {
        return facts.item_count.map(|count| format!("[{count}]")).into_iter().collect();
    };
    let count = facts.item_count.map(|count| format!("[{count}]"));
    let mut candidates = Vec::new();
    if let Some(count) = count.clone().filter(|_| level == DagDrawLod::Detail) {
        candidates.push(count);
    }
    candidates.push(value.to_string());
    candidates.extend(compact_number(value));
    candidates.extend(count);
    if facts.value_is_typed_text {
        candidates.push(dag_cut_typed_text(value, budget, px));
    }
    candidates.push("•".to_string());
    candidates
}

fn port_rows(sink: &mut RowSink<'_>) {
    let node = sink.input.node;
    let zoom = sink.input.zoom;
    let level = sink.input.level;
    let px = dag_text_px(zoom);
    let secondary = dag_secondary_px(zoom);
    let (left_budget, right_budget) = column_budgets(sink);
    let row_height = sink.zoomed(DAG_CHANNEL_ROW_HEIGHT);
    let two_lines = level == DagDrawLod::Micro && dag_line_height(px) + dag_line_height(secondary) <= row_height + FIT_EPSILON;
    for (inputs, ports) in [(true, node.inputs()), (false, node.outputs())] {
        let (edge, align, budget) = if inputs {
            (sink.left() + sink.zoomed(DAG_NODE_PADDING), DagRowAlign::Left, left_budget)
        } else {
            (sink.right() - sink.zoomed(DAG_NODE_PADDING), DagRowAlign::Right, right_budget)
        };
        for (index, port) in ports.iter().enumerate() {
            if !port.visible || port.shape == PortShape::Triangle {
                continue;
            }
            let facts = sink.input.facts.and_then(|facts| if inputs { facts.input(&port.id) } else { facts.output(&port.id) });
            let row_top = sink.top() + sink.zoomed(DAG_HEADER_HEIGHT + index as f64 * DAG_CHANNEL_ROW_HEIGHT);
            let y = if two_lines { row_top + dag_line_height(px) * 0.5 } else { row_top + row_height * 0.5 };
            let side = if inputs { "in" } else { "out" };
            let unresolved = port.resolved == Some(false);
            let marked: Vec<String> = if unresolved { dag_port_candidates(port, facts, level).iter().map(|text| format!("{text} ?")).chain(["?".to_string()]).collect() } else { Vec::new() };
            let candidates = if unresolved { marked.iter().map(String::as_str).collect() } else { dag_port_candidates(port, facts, level) };
            let tone = if unresolved { DagRowTone::Error } else { DagRowTone::Primary };
            let shortest = candidates.iter().map(|text| canvas::text::label_table_width(text, px)).fold(f64::INFINITY, f64::min);
            let beside = facts.filter(|_| !inputs && level.shows_detail_text()).map(|facts| value_candidates(facts, level, budget - shortest - INLINE_GAP, px)).unwrap_or_default();
            let reserved = beside.iter().filter(|text| !text.is_empty() && *text != "•").map(|text| canvas::text::label_table_width(text, px) + INLINE_GAP).fold(f64::INFINITY, f64::min);
            let name_budget = if reserved.is_finite() && budget - reserved >= shortest { budget - reserved } else { budget };
            let mut taken = 0.0;
            let ending: Vec<&str> = candidates.iter().copied().chain(["•"]).collect();
            if let Some((text, width)) = dag_choose_label(&ending, name_budget, px) {
                if let Some(row) = sink.push(&format!("{side}/{}", port.id), DagRowRole::Port, text, edge, y, width, dag_line_height(px), px, align, tone) {
                    row.port = Some(port.id.clone());
                    row.input = inputs;
                    taken = width + INLINE_GAP;
                }
            }
            if !beside.is_empty() {
                let refs: Vec<&str> = beside.iter().map(String::as_str).collect();
                if let Some((text, width)) = dag_choose_label(&refs, budget - taken, px) {
                    if let Some(row) = sink.push(&format!("value/{}", port.id), DagRowRole::Value, text, edge - taken, y, width, dag_line_height(px), px, align, DagRowTone::Secondary) {
                        row.port = Some(port.id.clone());
                    }
                }
            }
            if two_lines {
                let kind = facts.and_then(|facts| facts.type_label.as_deref()).unwrap_or_default();
                let cardinality = if port.resolved == Some(false) { "?" } else { facts.and_then(|facts| facts.cardinality.as_deref()).unwrap_or_else(|| cardinality_words(&port.cardinality)) };
                let join = |parts: &[&str]| parts.iter().copied().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" · ");
                let default = facts.and_then(|facts| facts.default.as_deref()).map(|value| format!("= {value}")).unwrap_or_default();
                let lines = [join(&[kind, cardinality, &default]), join(&[kind, cardinality]), cardinality.to_string()];
                let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
                let below = row_top + dag_line_height(px) + dag_line_height(secondary) * 0.5;
                if let Some((text, width)) = dag_choose_label(&refs, budget, secondary) {
                    if let Some(row) = sink.push(&format!("type/{side}/{}", port.id), DagRowRole::Type, text, edge, below, width, dag_line_height(secondary), secondary, align, DagRowTone::Secondary) {
                        row.port = Some(port.id.clone());
                        row.input = inputs;
                    }
                }
            }
        }
    }
    if zoom >= DAG_VARIADIC_PLUS_ZOOM_THRESHOLD {
        for (inputs, rows) in [(true, variadic_input_insert_positions(node)), (false, variadic_output_insert_positions(node))] {
            for (index, x, y) in rows {
                let size = sink.zoomed(DAG_ICON_SIZE).min(ICON_SCREEN_MAX);
                let (key, align) = if inputs { ("add-input", DagRowAlign::Left) } else { ("add-output", DagRowAlign::Right) };
                let (x, y) = (sink.zoomed(x), sink.zoomed(y));
                if let Some(row) = sink.push(&format!("{key}/{index}"), DagRowRole::Action, key.into(), x, y, size, size, 0.0, align, DagRowTone::Secondary) {
                    row.input = inputs;
                }
            }
        }
    }
}

fn footer_rows(sink: &mut RowSink<'_>) {
    let node = sink.input.node;
    let level = sink.input.level;
    let persistent = sink.input.facts.and_then(|facts| facts.error.as_ref()).is_some_and(|error| error.persistent);
    let failed = sink.input.facts.is_some_and(|facts| facts.error.is_some());
    if !level.shows_detail_text() && !((persistent || (sink.input.attention && failed)) && level.shows_controls()) {
        return;
    }
    let zoom = sink.input.zoom;
    let px = dag_secondary_px(zoom);
    let left = sink.left() + sink.zoomed(DAG_NODE_PADDING);
    let budget = sink.zoomed(node.width - 2.0 * DAG_NODE_PADDING);
    let y = sink.zoomed(node.y + node.height * 0.5 - DAG_FOOTER_HEIGHT * 0.5);
    let facts = sink.input.facts;
    if let Some(error) = facts.and_then(|facts| facts.error.as_ref()) {
        sink.text("error", DagRowRole::Error, &[&error.message, &error.short, "!"], left, y, budget, px, DagRowAlign::Left, DagRowTone::Error);
        return;
    }
    if let Some(notice) = facts.and_then(|facts| facts.notice.as_deref()) {
        sink.text("notice", DagRowRole::Summary, &[notice, &dag_cut_typed_text(notice, budget, px), "ℹ"], left, y, budget, px, DagRowAlign::Left, DagRowTone::Secondary);
        return;
    }
    if level != DagDrawLod::Micro {
        return;
    }
    let summary = facts.and_then(|facts| facts.summary.as_deref()).unwrap_or_default();
    let first = node.outputs().first().and_then(|port| facts.and_then(|facts| facts.output(&port.id)));
    let preview = first.and_then(|port| port.value.as_deref()).unwrap_or_default();
    let cut = if first.is_some_and(|port| port.value_is_typed_text) { dag_cut_typed_text(preview, budget, px) } else { compact_number(preview).unwrap_or_default() };
    sink.text("summary", DagRowRole::Summary, &[summary, preview, &cut], left, y, budget, px, DagRowAlign::Left, DagRowTone::Secondary);
}

/// 🌗️ The rows drawn at `zoom`: the rows of the level, or inside a fade band the rows of both levels, those both share at full opacity.
pub fn dag_rows_at_zoom(input: DagRowInput<'_>, pinned: Option<DagDrawLod>, reduced_motion: bool) -> Vec<DagTextRow> {
    let mix = match pinned {
        Some(level) => vec![(level, 1.0)],
        None => dag_level_mix(input.zoom, reduced_motion),
    };
    let mut rows: Vec<DagTextRow> = Vec::new();
    for (level, opacity) in mix {
        let found = dag_node_rows(DagRowInput { level, ..input });
        let shared = rows.len();
        for mut row in found {
            row.opacity = opacity;
            let same = rows[..shared].iter_mut().find(|other| other.key == row.key && other.text == row.text && other.x == row.x && other.y == row.y && other.width == row.width && other.height == row.height);
            match same {
                Some(other) => other.opacity = (other.opacity + opacity).min(1.0),
                None => rows.push(row),
            }
        }
    }
    rows
}

/// 📤️ The wire form of one row.
pub fn dag_text_row_value(row: &DagTextRow) -> Value {
    let mut entries = vec![
        ("key".to_string(), Value::from(row.key.clone())),
        ("id".to_string(), Value::from(row.node.clone())),
        ("role".to_string(), Value::from(row.role.id())),
        ("text".to_string(), Value::from(row.text.clone())),
        ("x".to_string(), Value::from(row.x)),
        ("y".to_string(), Value::from(row.y)),
        ("w".to_string(), Value::from(row.width)),
        ("h".to_string(), Value::from(row.height)),
        ("px".to_string(), Value::from(row.px)),
        ("align".to_string(), Value::from(row.align.id())),
        ("tone".to_string(), Value::from(row.tone.id())),
        ("opacity".to_string(), Value::from(row.opacity)),
        ("level".to_string(), Value::from(row.level.label())),
        ("ghost".to_string(), Value::from(row.ghost)),
    ];
    if let Some(port) = &row.port {
        entries.push(("port".to_string(), Value::from(port.clone())));
        entries.push(("side".to_string(), Value::from(if row.input { "input" } else { "output" })));
    }
    if let Some(control) = row.control {
        entries.push(("control".to_string(), Value::from(control.id())));
        entries.push(("value".to_string(), Value::from(row.value.clone())));
    }
    if !row.detail.is_empty() {
        entries.push(("detail".to_string(), Value::from(row.detail.clone())));
    }
    semio_framework_pack_json::object(entries)
}
