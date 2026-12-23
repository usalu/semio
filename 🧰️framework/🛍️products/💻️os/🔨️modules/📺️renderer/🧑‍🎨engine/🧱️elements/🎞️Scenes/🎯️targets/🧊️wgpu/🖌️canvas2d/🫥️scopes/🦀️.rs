//! 🫥️ Canvas2d compositing scopes: which record groups and records need their own texture, over which rectangle, under which content revision, and which masks stay a cheap outline clip. See [`super`].

use super::*;
use crate::canvas2d_paint::{flatten, Affine, ScenePathSegment};
use semio_ui_draw_contract::{ScopeBlend, ScopeEffect, ScopeShadow};
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};

/// 🔢️ Above this many records a translucent group is taken to overlap itself instead of testing every pair.
const OVERLAP_TEST_LIMIT: usize = 128;

/// ⏱️ How long a zoom must rest before stretched filter pictures are filtered again.
const ZOOM_SETTLE_SECONDS: f32 = 0.12;

/// 🪜️ One step of the canvas paint in record order.
#[derive(Clone, Copy, Debug)]
pub(super) enum CanvasScopeStep {
    Begin { opacity: f32, blend: ScopeBlend, effect: Option<ScopeEffect>, bounds: Rect, region: Rect, revision: u64 },
    Layer { index: usize, opacity: f32 },
    End,
}

/// 🗺️ The paint steps of a canvas and the masked groups whose mask is a plain outline clip.
pub(super) struct CanvasScopePlan {
    pub(super) steps: Vec<CanvasScopeStep>,
    pub(super) hard_masks: BTreeSet<String>,
}

/// 📦️ A screen box `[left, top, right, bottom]`.
type Area = [f64; 4];

fn union(a: Option<Area>, b: Option<Area>) -> Option<Area> {
    match (a, b) {
        (Some(a), Some(b)) => Some([a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]),
        (a, b) => a.or(b),
    }
}

fn overlap(a: Area, b: Area) -> Option<Area> {
    let area = [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
    (area[2] > area[0] && area[3] > area[1]).then_some(area)
}

fn inflated(area: Area, by: f64) -> Area {
    [area[0] - by, area[1] - by, area[2] + by, area[3] + by]
}

fn rect_of(area: Area) -> Rect {
    Rect { x: area[0] as f32, y: area[1] as f32, w: (area[2] - area[0]) as f32, h: (area[3] - area[1]) as f32 }
}

fn points_area(points: impl IntoIterator<Item = [f64; 2]>) -> Option<Area> {
    points.into_iter().filter(|point| point.iter().all(|value| value.is_finite())).fold(None, |area, [x, y]| union(area, Some([x, y, x, y])))
}

fn mapped(map: &Affine, [left, top, right, bottom]: Area) -> Option<Area> {
    points_area([[left, top], [right, top], [right, bottom], [left, bottom]].map(|point| map.apply(point)))
}

/// 📏️ A generous screen box of everything one record paints.
fn layer_area(layer: &CanvasLayer, camera: &Affine) -> Option<Area> {
    if canvas_layer_is_scene_node(layer) {
        let map = Affine::node(layer.transform.as_deref()).then(*camera);
        let outline = points_area(flatten(layer.segments.as_deref().unwrap_or_default(), &map).into_iter().flat_map(|contour| contour.points));
        let pad = layer.stroke.as_ref().map_or(0.0, |stroke| {
            let half = stroke.width.unwrap_or(1.0).max(0.0) * 0.5 * if stroke.screen_space { 1.0 } else { map.line_scale() };
            let reach = if matches!(stroke.join.as_deref(), None | Some("miter")) { stroke.miter_limit.unwrap_or(crate::canvas2d_paint::MITER_LIMIT) } else { 1.0 };
            half.max(0.5) * reach.max(1.5)
        });
        let text = layer.text.as_ref().and_then(|text| {
            let content = text.content.as_deref().filter(|content| !content.is_empty())?;
            let size = text.size.unwrap_or(14.0);
            let lines = content.split('\n').count() as f64;
            let longest = content.split('\n').map(|line| line.chars().count()).max().unwrap_or(0) as f64;
            mapped(&map, [layer.x, layer.y, layer.x + longest * size, layer.y + size * (lines * semio_framework_2d::text::DRAWING_TEXT_LINE_HEIGHT + 0.5)])
        });
        let image = layer.image.as_ref().and_then(|image| {
            let width = image.width.or((layer.width != 0.0).then_some(layer.width)).unwrap_or(64.0);
            let height = image.height.or((layer.height != 0.0).then_some(layer.height)).unwrap_or(64.0);
            mapped(&map, [0.0, 0.0, width, height])
        });
        return union(union(outline, text), image).map(|area| inflated(area, pad + 1.0));
    }
    if let Some(points) = layer.points.as_ref().filter(|points| !points.is_empty()) {
        return points_area(points.iter().map(|point| camera.apply(*point))).map(|area| inflated(area, 2.0 * camera.line_scale().max(1.0)));
    }
    if layer.kind == "line" || layer.x0.is_some() {
        let start = [layer.x0.unwrap_or(layer.x), layer.y0.unwrap_or(layer.y)];
        let end = [layer.x1.unwrap_or(layer.x + layer.width), layer.y1.unwrap_or(layer.y + layer.height)];
        return points_area([camera.apply(start), camera.apply(end)]).map(|area| inflated(area, 2.0 * camera.line_scale().max(1.0)));
    }
    let area = mapped(camera, [layer.x, layer.y, layer.x + layer.width, layer.y + layer.height])?;
    let label = if layer.name.is_empty() { &layer.id } else { &layer.name };
    Some(inflated([area[0], area[1], area[2].max(area[0] + 8.0 + 16.0 * label.chars().count() as f64), area[3].max(area[1] + 24.0)], 8.0))
}

fn solid_opaque(fill: &CanvasFillJson) -> bool {
    matches!(fill.kind.as_deref(), None | Some("solid")) && fill.ink.as_ref().map_or_else(|| fill.color.as_ref().is_some_and(|color| color.get(3).is_none_or(|alpha| *alpha >= 1.0)), |ink| ink.alpha.is_none_or(|alpha| alpha >= 1.0))
}

fn masked_id(layer: &CanvasLayer) -> Option<(usize, &str)> {
    let groups = layer.groups.as_deref().unwrap_or_default();
    let at = groups.iter().rposition(|group| group.blend_mode.starts_with("mask"))?;
    Some((at, groups[at].id.strip_suffix("#mask")?))
}

/// ✂️ The masked groups whose every matte is an opaque outline without stroke, text, image, blend or filter: clipping by outline paints the same and needs no texture.
fn hard_masks(layers: &[CanvasLayer]) -> BTreeSet<String> {
    let (mut hard, mut soft) = (BTreeSet::new(), BTreeSet::new());
    for layer in layers.iter().filter(|layer| layer.matte == Some(true) && layer.visible != Some(false)) {
        let Some((at, masked)) = masked_id(layer) else { continue };
        let groups = layer.groups.as_deref().unwrap_or_default();
        let plain = groups[at].blend_mode == "maskAlpha"
            && groups[at..].iter().enumerate().all(|(index, group)| group.opacity.unwrap_or(1.0) >= 1.0 && group.effect.is_none() && (index == 0 || matches!(group.blend_mode.as_str(), "" | "normal")))
            && layer.opacity.unwrap_or(1.0) >= 1.0
            && matches!(layer.blend_mode.as_deref(), None | Some("" | "normal"))
            && layer.segments.as_ref().is_some_and(|segments| !segments.is_empty())
            && layer.text.is_none()
            && layer.image.is_none()
            && layer.stroke.as_ref().is_none_or(|stroke| stroke.width.is_some_and(|width| width <= 0.0))
            && layer.fill.as_ref().is_some_and(solid_opaque);
        if plain {
            hard.insert(masked.to_owned());
        } else {
            soft.insert(masked.to_owned());
        }
    }
    hard.retain(|id| !soft.contains(id));
    hard
}

fn hash_floats(hasher: &mut impl Hasher, values: impl IntoIterator<Item = f64>) {
    for value in values {
        value.to_bits().hash(hasher);
    }
}

fn hash_fill(hasher: &mut impl Hasher, fill: Option<&CanvasFillJson>) {
    fill.is_some().hash(hasher);
    let Some(fill) = fill else { return };
    fill.kind.hash(hasher);
    fill.ink.as_ref().map(|ink| (&ink.role, ink.alpha.map(f64::to_bits))).hash(hasher);
    hash_floats(hasher, fill.color.iter().flatten().copied().chain([fill.x1, fill.y1, fill.x2, fill.y2, fill.cx, fill.cy, fill.r, fill.angle]));
    for stop in &fill.stops {
        hash_floats(hasher, std::iter::once(stop.offset).chain(stop.color.iter().flatten().copied()));
    }
}

fn hash_segments(hasher: &mut impl Hasher, segments: &[ScenePathSegment]) {
    for segment in segments {
        (&segment.kind, segment.large_arc, segment.sweep).hash(hasher);
        for point in [segment.to, segment.ctrl, segment.ctrl1, segment.ctrl2] {
            point.map(|point| point.map(f64::to_bits)).hash(hasher);
        }
        [segment.rx, segment.ry, segment.rotation].map(|value| value.map(f64::to_bits)).hash(hasher);
    }
}

/// 🔏️ Everything of one record that decides its pixels, in document space; `false` when it samples rasters, which may still be loading.
fn hash_record(hasher: &mut impl Hasher, layer: &CanvasLayer) -> bool {
    layer.viewport_anchored.hash(hasher);
    let paint = layer.stroke.as_ref().and_then(|stroke| stroke.paint.as_ref());
    if layer.image.is_some() || layer.data_url.is_some() || [layer.fill.as_ref(), paint].into_iter().flatten().any(|paint| paint.asset.is_some()) {
        return false;
    }
    (&layer.kind, &layer.name, layer.selected, &layer.fill_rule, &layer.blend_mode, layer.opacity.map(f32::to_bits)).hash(hasher);
    hash_floats(hasher, [layer.x, layer.y, layer.width, layer.height].into_iter().chain(layer.transform.iter().flatten().copied()));
    hash_floats(hasher, [layer.x0, layer.y0, layer.x1, layer.y1].into_iter().map(|value| value.unwrap_or(f64::NAN)));
    hash_floats(hasher, layer.points.iter().flatten().flatten().copied().chain(layer.clip_rect.into_iter().flatten()).chain(layer.clip_polygons.iter().flatten().flatten().flatten().copied()));
    hash_segments(hasher, layer.segments.as_deref().unwrap_or_default());
    for path in layer.clip_paths.iter().flatten() {
        path.fill_rule.hash(hasher);
        hash_segments(hasher, &path.segments);
    }
    hash_fill(hasher, layer.fill.as_ref());
    hash_fill(hasher, paint);
    if let Some(stroke) = layer.stroke.as_ref() {
        (&stroke.cap, &stroke.join, stroke.screen_space, stroke.ink.as_ref().map(|ink| &ink.role)).hash(hasher);
        hash_floats(hasher, stroke.color.iter().flatten().chain(stroke.dash.iter().flatten()).copied().chain([stroke.width.unwrap_or(1.0), stroke.dash_offset.unwrap_or(0.0), stroke.miter_limit.unwrap_or(-1.0)]));
    }
    if let Some(text) = layer.text.as_ref() {
        (&text.content, text.size.map(f64::to_bits), std::mem::discriminant(&text.font_family)).hash(hasher);
    }
    true
}

struct Group<'a> {
    record: &'a CanvasLayerGroup,
    opacity: f32,
    blend: ScopeBlend,
    effect: Option<ScopeEffect>,
    members: std::ops::Range<usize>,
    children: Vec<Node<'a>>,
}

struct Node<'a> {
    content: Option<Area>,
    output: Option<Area>,
    kind: NodeKind<'a>,
}

enum NodeKind<'a> {
    Layer(usize),
    Group(Group<'a>),
}

/// 🌫️ A group's filters in screen pixels, `None` when they change nothing.
fn screen_effect(group: &CanvasLayerGroup, zoom: f64, interactive: bool) -> Option<ScopeEffect> {
    let effect = group.effect.as_ref()?;
    let blur = (effect.blur * zoom).max(0.0) as f32;
    let shadow = effect.shadow.as_ref().filter(|shadow| shadow.color[3] > 0.0).map(|shadow| ScopeShadow {
        offset: [(shadow.dx * zoom) as f32, (shadow.dy * zoom) as f32],
        sigma: (shadow.blur * zoom).max(0.0) as f32,
        color: shadow.color.map(|channel| channel.clamp(0.0, 1.0) as f32),
    });
    (blur > 0.0 || shadow.is_some()).then_some(ScopeEffect { blur, shadow, interactive })
}

fn filtered(content: Area, effect: Option<ScopeEffect>) -> Area {
    let Some(effect) = effect else { return content };
    let blurred = inflated(content, 3.0 * f64::from(effect.blur));
    let Some(shadow) = effect.shadow else { return blurred };
    let [x, y] = shadow.offset.map(f64::from);
    let cast = inflated([blurred[0] + x, blurred[1] + y, blurred[2] + x, blurred[3] + y], 3.0 * f64::from(shadow.sigma));
    [blurred[0].min(cast[0]), blurred[1].min(cast[1]), blurred[2].max(cast[2]), blurred[3].max(cast[3])]
}

/// 📐️ How far the Gaussians of `effect` reach past the content: the margin of a filtered scope's texture.
fn margin(effect: Option<ScopeEffect>) -> f64 {
    effect.map_or(0.0, |effect| 3.0 * f64::from(effect.blur) + effect.shadow.map_or(0.0, |shadow| 3.0 * f64::from(shadow.sigma)))
}

/// 🌒️ How far from a shadow the content casting it may lie.
fn cast(effect: Option<ScopeEffect>) -> f64 {
    effect.and_then(|effect| effect.shadow).map_or(0.0, |shadow| f64::from(shadow.offset[0].abs().max(shadow.offset[1].abs())))
}

struct Planner<'a> {
    layers: &'a [CanvasLayer],
    camera: &'a Affine,
    canvas: Area,
    zoom: f64,
    interactive: bool,
    paint_seed: u64,
    indices: Vec<usize>,
    hard_mattes: BTreeMap<&'a str, Vec<usize>>,
    steps: Vec<CanvasScopeStep>,
}

impl<'a> Planner<'a> {
    fn tree(&self, range: std::ops::Range<usize>, depth: usize) -> Vec<Node<'a>> {
        let layers = self.layers;
        let group_at = |at: usize| layers[self.indices[at]].groups.as_deref().and_then(|groups| groups.get(depth));
        let mut nodes = Vec::new();
        let mut at = range.start;
        while at < range.end {
            let Some(record) = group_at(at) else {
                let index = self.indices[at];
                let camera = crate::canvas2d_paint::layer_camera(layers[index].viewport_anchored, *self.camera, self.canvas[0], self.canvas[1]);
                let area = layer_area(&layers[index], &camera);
                nodes.push(Node { content: area, output: area, kind: NodeKind::Layer(index) });
                at += 1;
                continue;
            };
            let end = at + (at..range.end).take_while(|next| group_at(*next).is_some_and(|group| group.id == record.id)).count();
            let children = self.tree(at..end, depth + 1);
            let blend = ScopeBlend::of(&record.blend_mode);
            let effect = screen_effect(record, self.zoom, self.interactive);
            let painted = children.iter().filter(|child| !child.masks()).fold(None, |area, child| union(area, child.output));
            let content = children.iter().filter(|child| child.masks()).fold(painted, |area, mask| area.zip(mask.output).and_then(|(area, mask)| overlap(area, mask)));
            let output = content.map(|area| filtered(area, effect));
            nodes.push(Node { content, output, kind: NodeKind::Group(Group { record, opacity: record.opacity.unwrap_or(1.0).clamp(0.0, 1.0), blend, effect, members: at..end, children }) });
            at = end;
        }
        nodes
    }

    /// 🔖️ The revision of an effect group's picture: its records, its filters in document units and the document rectangle its texture shows, never the camera. Zero while it samples rasters.
    fn revision(&self, group: &Group<'a>, region: Area) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (&group.record.id, self.paint_seed).hash(&mut hasher);
        let [x, y] = self.camera.apply([0.0, 0.0]);
        for (value, origin) in region.into_iter().zip([x, y, x, y]) {
            (((value - origin) / self.zoom * 4.0).round() as i64).hash(&mut hasher);
        }
        let mut masked = BTreeSet::new();
        for index in &self.indices[group.members.clone()] {
            let layer = &self.layers[*index];
            for member in layer.groups.iter().flatten() {
                (&member.id, &member.blend_mode, member.opacity.map(f32::to_bits)).hash(&mut hasher);
                if let Some(effect) = member.effect.as_ref() {
                    hash_floats(&mut hasher, std::iter::once(effect.blur).chain(effect.shadow.iter().flat_map(|shadow| [shadow.dx, shadow.dy, shadow.blur].into_iter().chain(shadow.color))));
                }
                if self.hard_mattes.contains_key(member.id.as_str()) {
                    masked.insert(member.id.as_str());
                }
            }
            if !hash_record(&mut hasher, layer) {
                return 0;
            }
        }
        for id in masked {
            for index in &self.hard_mattes[id] {
                if !hash_record(&mut hasher, &self.layers[*index]) {
                    return 0;
                }
            }
        }
        hasher.finish().max(1)
    }

    /// 🪟️ The canvas grown to the next lines of a grid half its size that moves with the document, so a large filtered scope keeps its texture while the view stays between them.
    fn window(&self) -> Area {
        let [x, y] = self.camera.apply([0.0, 0.0]);
        let [left, top, right, bottom] = self.canvas;
        let (across, down) = (((right - left) * 0.5).max(1.0), ((bottom - top) * 0.5).max(1.0));
        let low = |value: f64, origin: f64, step: f64| origin + (((value - origin) / step).floor() - 1.0) * step;
        let high = |value: f64, origin: f64, step: f64| origin + (((value - origin) / step).ceil() + 1.0) * step;
        [low(left, x, across).max(0.0), low(top, y, down).max(0.0), high(right, x, across), high(bottom, y, down)]
    }

    fn emit(&mut self, node: &Node<'a>, factor: f32, clip: Area, filtered_ancestor: bool) {
        match &node.kind {
            NodeKind::Layer(index) => {
                let layer = &self.layers[*index];
                let opacity = layer.opacity.unwrap_or(1.0).clamp(0.0, 1.0) * factor;
                let blend = ScopeBlend::of(layer.blend_mode.as_deref().unwrap_or_default());
                let stroked = layer.stroke.is_some() && canvas_layer_is_scene_node(layer);
                if blend == ScopeBlend::Normal && (opacity >= 1.0 || !stroked) {
                    self.steps.push(CanvasScopeStep::Layer { index: *index, opacity });
                } else if let Some(area) = node.output.map_or(Some(clip), |area| overlap(area, clip)) {
                    self.steps.push(CanvasScopeStep::Begin { opacity, blend, effect: None, bounds: rect_of(area), region: rect_of(area), revision: 0 });
                    self.steps.push(CanvasScopeStep::Layer { index: *index, opacity: 1.0 });
                    self.steps.push(CanvasScopeStep::End);
                }
            }
            NodeKind::Group(group) => {
                let opacity = group.opacity * factor;
                let masks = group.blend.masks();
                let needed = group.blend != ScopeBlend::Normal || group.effect.is_some() || group.children.iter().any(Node::masks) || node.isolates(self.layers) || (opacity < 1.0 && node.overlaps(self.canvas));
                if !needed {
                    for child in &group.children {
                        self.emit(child, opacity, clip, filtered_ancestor);
                    }
                    return;
                }
                let bounds = if masks { Some(clip) } else { node.output.and_then(|area| overlap(area, clip)) };
                let Some(bounds) = bounds else { return };
                let margin = margin(group.effect);
                let reach = if group.effect.is_some() && !filtered_ancestor { self.window() } else { inflated(clip, margin + cast(group.effect)) };
                let region = match node.content.and_then(|area| overlap(inflated(area, margin), reach)) {
                    Some(region) => region,
                    None if masks => [clip[0], clip[1], clip[0] + 1.0, clip[1] + 1.0],
                    None => return,
                };
                let revision = group.effect.map_or(0, |_| self.revision(group, region));
                self.steps.push(CanvasScopeStep::Begin { opacity, blend: group.blend, effect: group.effect, bounds: rect_of(bounds), region: rect_of(region), revision });
                for child in &group.children {
                    self.emit(child, 1.0, region, filtered_ancestor || group.effect.is_some());
                }
                self.steps.push(CanvasScopeStep::End);
            }
        }
    }
}

impl Node<'_> {
    fn masks(&self) -> bool {
        matches!(&self.kind, NodeKind::Group(group) if group.blend.masks())
    }

    /// 🫧️ Whether something inside blends with its backdrop, which must then be this group alone.
    fn isolates(&self, layers: &[CanvasLayer]) -> bool {
        let NodeKind::Group(group) = &self.kind else { return false };
        group.children.iter().any(|child| match &child.kind {
            NodeKind::Layer(index) => ScopeBlend::of(layers[*index].blend_mode.as_deref().unwrap_or_default()) != ScopeBlend::Normal,
            NodeKind::Group(inner) => (inner.blend != ScopeBlend::Normal && !inner.blend.masks()) || child.isolates(layers),
        })
    }

    fn leaves(&self, unbounded: Area, areas: &mut Vec<Area>) {
        match &self.kind {
            NodeKind::Layer(_) => areas.push(self.output.unwrap_or(unbounded)),
            NodeKind::Group(group) => group.children.iter().for_each(|child| child.leaves(unbounded, areas)),
        }
    }

    /// 🧅️ Whether two records of this group may paint the same pixel, so fading them one by one would show.
    fn overlaps(&self, unbounded: Area) -> bool {
        let mut areas = Vec::new();
        self.leaves(unbounded, &mut areas);
        areas.len() > OVERLAP_TEST_LIMIT || areas.iter().enumerate().any(|(index, area)| areas[index + 1..].iter().any(|other| overlap(*area, *other).is_some()))
    }
}

/// 🫥️ Plans the paint of `layers` under `camera` on a canvas of screen rectangle `canvas`: a group gets a scope only for a blend, a mask, a filter, an isolated blend inside it or an opacity over overlapping records; otherwise its opacity moves onto its records.
pub(super) fn plan_canvas_scopes(layers: &[CanvasLayer], camera: &Affine, zoom: f64, canvas: Rect, paint_seed: u64) -> CanvasScopePlan {
    let hard_masks = hard_masks(layers);
    let mut hard_mattes: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    let mut indices = Vec::with_capacity(layers.len());
    for (index, layer) in layers.iter().enumerate() {
        let matte = layer.matte == Some(true) && layer.visible != Some(false) && layer.role.as_deref() != Some("meta");
        match masked_id(layer).filter(|(_, id)| matte && hard_masks.contains(*id)) {
            Some((_, id)) => hard_mattes.entry(id).or_default().push(index),
            None if matte || canvas_layer_should_render(layer) => indices.push(index),
            None => {}
        }
    }
    let area = [f64::from(canvas.x), f64::from(canvas.y), f64::from(canvas.x + canvas.w), f64::from(canvas.y + canvas.h)];
    let interactive = layers.iter().any(|layer| layer.role.as_deref() == Some("meta") && layer.gesture == Some(true));
    let count = indices.len();
    let mut planner = Planner { layers, camera, canvas: area, zoom, interactive, paint_seed, indices, hard_mattes, steps: Vec::with_capacity(count) };
    for node in planner.tree(0..count, 0) {
        planner.emit(&node, 1.0, area, false);
    }
    CanvasScopePlan { steps: planner.steps, hard_masks }
}

/// 🎨️ The theme colours a record's ink roles resolve against, part of every revision.
pub(super) fn canvas_paint_seed(theme: &Theme) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for color in [theme.canvas_clear, theme.text, theme.text_muted, theme.accent, theme.info_ink, theme.success_ink, theme.warning_ink, theme.error_ink] {
        [color.r, color.g, color.b, color.a].map(f32::to_bits).hash(&mut hasher);
    }
    hasher.finish()
}

thread_local! {
    static ZOOMS: std::cell::RefCell<BTreeMap<String, (f32, f32)>> = const { std::cell::RefCell::new(BTreeMap::new()) };
}

/// 🔍️ Whether the zoom of `host` changed within the settle time of `now`, in the frame clock's seconds.
pub(super) fn canvas_zoom_settling(host: &str, zoom: f32, now: f32) -> bool {
    ZOOMS.with(|zooms| {
        let mut zooms = zooms.borrow_mut();
        let entry = zooms.entry(host.to_owned()).or_insert((zoom, f32::NEG_INFINITY));
        if entry.0 != zoom {
            *entry = (zoom, now);
        }
        now - entry.1 < ZOOM_SETTLE_SECONDS
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
