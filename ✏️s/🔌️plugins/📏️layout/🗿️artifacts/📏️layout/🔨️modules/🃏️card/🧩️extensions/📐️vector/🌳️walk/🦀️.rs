//! 🌳️ Turns the element tree into drawing nodes, one element at a time, with bounded `use` expansion.
//! @see https://www.w3.org/TR/SVG11/struct.html and https://www.w3.org/TR/SVG11/masking.html#ClippingPaths

use crate::issues::Issues;
use crate::paint::{self, Paint, Style, Stylesheet};
use crate::path::{self, bounded, EMPTY};
use crate::xml::{Child, Document, Element};
use semio_s_artifact_layout_card::drawing::{apply, compose, rectangle, IDENTITY};
use semio_s_artifact_layout_card::*;
use std::collections::BTreeMap;

const MAXIMUM_VISITS: usize = 50_000;
const MAXIMUM_SEGMENTS: usize = 400_000;
const MAXIMUM_USE_DEPTH: usize = 16;
const MAXIMUM_CLIP_DEPTH: usize = 8;
const MAXIMUM_DASHES: usize = 64;
const MAXIMUM_SCALE: f64 = 1e15;
const GREY: CardColor = [0.5, 0.5, 0.5, 1.0];

/// 🎛️ What the card changes about every paint.
#[derive(Clone, Copy, Debug)]
pub struct Tint {
    pub color: Option<CardColor>,
}

impl Tint {
    /// 🎨️ The colour as painted on the card.
    pub fn paint(&self, color: CardColor) -> CardColor {
        let [r, g, b, a] = self.color.map_or(color, |own| [own[0], own[1], own[2], color[3] * own[3]]);
        [r, g, b, a.clamp(0.0, 1.0)]
    }
}

type Wrap = (CardAffine, Option<CardClip>);

struct Seal {
    transform: CardAffine,
    inner: Vec<Wrap>,
    clip: Option<String>,
    alpha: f32,
}

impl Default for Seal {
    fn default() -> Self {
        Self { transform: IDENTITY, inner: Vec::new(), clip: None, alpha: 1.0 }
    }
}

struct Frame {
    element: usize,
    targets: Vec<usize>,
    next: usize,
    style: Style,
    view: [f64; 2],
    used: bool,
    sized: Option<[Option<f64>; 2]>,
    nodes: Vec<CardNode>,
    seal: Seal,
    map: CardAffine,
}

struct Own<'a> {
    element: &'a Element,
    style: Style,
    declared: Vec<(&'a str, &'a str)>,
}

impl<'a> Own<'a> {
    fn get(&self, name: &str) -> Option<&'a str> {
        self.declared.iter().rev().find(|(key, _)| *key == name).map(|(_, value)| value.trim())
    }

    fn set(&self, name: &str) -> bool {
        self.get(name).is_some_and(|value| !matches!(value, "none" | "normal" | ""))
    }

    fn hidden(&self) -> bool {
        self.get("display") == Some("none")
    }

    fn length(&self, name: &str, percent_of: f64) -> Option<f64> {
        self.get(name).and_then(|value| paint::length(value, percent_of, self.style.font_size))
    }

    fn at(&self, name: &str, percent_of: f64) -> f64 {
        self.length(name, percent_of).unwrap_or(0.0)
    }
}

struct Run {
    style: Style,
    text: String,
    x: Vec<f64>,
    y: Vec<f64>,
    dx: Vec<f64>,
    dy: Vec<f64>,
}

/// 🚶️ The walk between two elements.
pub struct Walk {
    document: Document,
    ids: BTreeMap<String, usize>,
    sheet: Stylesheet,
    tint: Tint,
    stack: Vec<Frame>,
    segments: usize,
    pub visits: usize,
    pub issues: Issues,
}

/// 🖼️ The intrinsic viewport of the root and the map from its view box into it.
pub struct Viewport {
    pub size: [f64; 2],
    pub view: CardAffine,
}

fn view_box(element: &Element) -> Option<[f64; 4]> {
    let values = path::numbers(element.attribute("viewBox")?);
    <[f64; 4]>::try_from(values).ok().filter(|view| view[2] >= 1e-6 && view[3] >= 1e-6)
}

fn href(element: &Element) -> Option<&str> {
    element.attribute("href").or_else(|| element.attribute("xlink:href")).map(str::trim)
}

impl Walk {
    /// 📥️ Indexes ids and stylesheets and enters the root.
    pub fn new(document: Document, tint: Tint, mut issues: Issues) -> (Self, Viewport) {
        let mut ids = BTreeMap::new();
        let mut sheet = Stylesheet::default();
        for (index, element) in document.elements.iter().enumerate() {
            if let Some(id) = element.attribute("id") {
                ids.entry(id.to_owned()).or_insert(index);
            }
            if element.name == "style" {
                let css: String = element.children.iter().filter_map(|child| if let Child::Text(text) = child { Some(text.as_str()) } else { None }).collect();
                sheet.add(&css);
            }
        }
        if sheet.skipped {
            issues.note("vector.css");
        }
        if sheet.external || document.external || document.stylesheet_link {
            issues.note("vector.external");
        }
        if document.truncated {
            issues.note("vector.limit");
        }
        let root = &document.elements[0];
        let view = view_box(root);
        let side = |name: &str| root.attribute(name).filter(|value| !value.trim().ends_with('%')).and_then(|value| paint::length(value, 0.0, 16.0)).filter(|side| *side >= 1e-6);
        let size = match (side("width"), side("height"), view) {
            (Some(width), Some(height), _) => [width, height],
            (Some(width), None, Some(view)) => [width, width * view[3] / view[2]],
            (None, Some(height), Some(view)) => [height * view[2] / view[3], height],
            (None, None, Some(view)) => [view[2], view[3]],
            (width, height, None) => [width.unwrap_or(300.0), height.unwrap_or(150.0)],
        };
        let map = view.map_or(IDENTITY, |view| paint::fit_view(view, size, root.attribute("preserveAspectRatio").unwrap_or_default()));
        let inner = view.map_or(size, |view| [view[2], view[3]]);
        let mut walk = Self { document, ids, sheet, tint, stack: Vec::new(), segments: 0, visits: 0, issues };
        let own = walk.own(0, &Style::default());
        let (style, hidden) = (own.style.clone(), own.hidden());
        let targets = if hidden { Vec::new() } else { walk.element_children(0) };
        walk.stack.push(Frame { element: 0, targets, next: 0, style, view: inner, used: false, sized: None, nodes: Vec::new(), seal: Seal::default(), map });
        (walk, Viewport { size, view: map })
    }

    /// 👣️ Visits one element; `Some` holds the nodes once the walk is over. The second value is the work spent.
    pub fn step(&mut self, services: &dyn CardServices) -> (Option<Vec<CardNode>>, usize) {
        let before = self.segments;
        let exhausted = self.visits >= MAXIMUM_VISITS || self.segments >= MAXIMUM_SEGMENTS;
        let Some(frame) = self.stack.last_mut() else { return (Some(Vec::new()), 1) };
        if let Some(&target) = frame.targets.get(frame.next).filter(|_| !exhausted) {
            frame.next += 1;
            self.visit(target, services);
        } else {
            if exhausted {
                self.issues.note("vector.limit");
            }
            let frame = self.stack.pop().expect("a frame was just read");
            let nodes = self.seal(frame.nodes, frame.seal, services);
            match self.stack.last_mut() {
                Some(parent) => parent.nodes.extend(nodes),
                None => return (Some(nodes), 1),
            }
        }
        (None, 1 + (self.segments - before) / 256)
    }

    /// 👀️ What is drawn so far, unclipped frames included.
    pub fn partial(&self) -> Vec<CardNode> {
        let mut nodes: Vec<CardNode> = Vec::new();
        let mut wraps: Vec<Wrap> = Vec::new();
        for frame in self.stack.iter().rev() {
            let mut own = frame.nodes.clone();
            own.extend(group(wraps, nodes));
            wraps = std::iter::once((frame.seal.transform, None)).chain(frame.seal.inner.clone()).collect();
            nodes = own;
        }
        nodes
    }

    fn element_children(&self, index: usize) -> Vec<usize> {
        self.document.elements[index].children.iter().filter_map(|child| if let Child::Element(child) = child { Some(*child) } else { None }).collect()
    }

    fn own<'a>(&'a self, index: usize, parent: &Style) -> Own<'a> {
        let element = &self.document.elements[index];
        let declared = self.sheet.cascade(element);
        let mut style = parent.clone();
        for first in [true, false] {
            for (name, value) in declared.iter().filter(|(name, _)| (*name == "font-size") == first) {
                style.apply(name, value, parent);
            }
        }
        Own { element, style, declared }
    }

    fn visit(&mut self, index: usize, services: &dyn CardServices) {
        self.visits += 1;
        let frame = self.stack.last().expect("visits happen inside a frame");
        let (parent, view, sized) = (frame.style.clone(), frame.view, frame.sized);
        let mut issues = std::mem::take(&mut self.issues);
        let name = self.document.elements[index].name.as_str();
        match name {
            "g" | "a" | "svg" | "switch" | "use" | "path" | "rect" | "circle" | "ellipse" | "line" | "polyline" | "polygon" | "text" => {}
            "symbol" if sized.is_some() => {}
            "script" => issues.note("vector.script"),
            "image" => issues.note("vector.image"),
            "foreignObject" => issues.note("vector.foreign-object"),
            "animate" | "animateTransform" | "animateMotion" | "animateColor" | "set" => issues.note("vector.animation"),
            "defs" | "title" | "desc" | "metadata" | "style" | "clipPath" | "symbol" | "marker" | "linearGradient" | "radialGradient" | "pattern" | "mask" | "filter" => {}
            other if other.contains(':') => {}
            _ => issues.note("vector.element"),
        }
        let drawn = matches!(name, "g" | "a" | "svg" | "switch" | "use" | "path" | "rect" | "circle" | "ellipse" | "line" | "polyline" | "polygon" | "text" | "image") || (name == "symbol" && sized.is_some());
        self.issues = issues;
        if !drawn {
            return;
        }
        let own = self.own(index, &parent);
        if own.hidden() {
            return;
        }
        let opacity = own.get("opacity").and_then(|value| value.parse::<f32>().ok()).map_or(1.0, |value| value.clamp(0.0, 1.0));
        let mut notes = Vec::new();
        for (property, code) in [("filter", "vector.filter"), ("mask", "vector.mask"), ("marker", "vector.marker"), ("marker-start", "vector.marker"), ("marker-mid", "vector.marker"), ("marker-end", "vector.marker"), ("mix-blend-mode", "vector.blend")] {
            if own.set(property) {
                notes.push(code);
            }
        }
        if own.get("vector-effect") == Some("non-scaling-stroke") {
            notes.push("vector.vector-effect");
        }
        let clip = own.get("clip-path").and_then(paint::reference);
        if matches!(clip, Some(Err(()))) {
            notes.push("vector.external");
        }
        let transform = own.element.attribute("transform").map_or(IDENTITY, paint::transform);
        let mut seal = Seal { transform, inner: Vec::new(), clip: clip.and_then(Result::ok).map(|(id, _)| id.to_owned()), alpha: opacity };
        let style = own.style.clone();
        let determinant = transform[0] * transform[3] - transform[1] * transform[2];
        if !(determinant.abs() > 1e-12 && transform.iter().all(|value| value.abs() < 1e12)) {
            return;
        }
        let child = |targets, view, used, sized, seal| Some(Frame { element: index, targets, next: 0, style: style.clone(), view, used, sized, nodes: Vec::new(), seal, map: IDENTITY });
        let (mut frame, mut leaf) = (None, Vec::new());
        match own.element.name.as_str() {
            "g" | "a" => frame = child(self.element_children(index), view, false, None, seal),
            "switch" => {
                let first = self.element_children(index).into_iter().find(|child| self.document.elements[*child].attribute("requiredExtensions").is_none());
                frame = child(first.into_iter().collect(), view, false, None, seal);
            }
            "svg" | "symbol" => {
                let side = |axis: usize, name: &str| sized.and_then(|sized| sized[axis]).or_else(|| own.length(name, view[axis])).unwrap_or(view[axis]);
                let size = [side(0, "width"), side(1, "height")];
                if size[0] > 0.0 && size[1] > 0.0 {
                    if own.element.name == "svg" {
                        seal.transform = compose(&seal.transform, &[1.0, 0.0, 0.0, 1.0, own.at("x", view[0]), own.at("y", view[1])]);
                    }
                    if !matches!(own.get("overflow"), Some("visible" | "auto")) {
                        seal.inner.push((IDENTITY, Some(CardClip { segments: rectangle(0.0, 0.0, size[0], size[1]), rule: CardRule::NonZero })));
                    }
                    let inner = view_box(own.element);
                    if let Some(box_) = inner {
                        seal.inner.push((paint::fit_view(box_, size, own.element.attribute("preserveAspectRatio").unwrap_or_default()), None));
                    }
                    frame = child(self.element_children(index), inner.map_or(size, |box_| [box_[2], box_[3]]), false, None, seal);
                }
            }
            "use" => {
                seal.transform = compose(&seal.transform, &[1.0, 0.0, 0.0, 1.0, own.at("x", view[0]), own.at("y", view[1])]);
                let size = [own.length("width", view[0]), own.length("height", view[1])];
                match href(own.element).map(|href| href.strip_prefix('#').map(|id| self.ids.get(id))) {
                    Some(Some(Some(&target))) => {
                        let cycle = self.stack.iter().any(|frame| frame.element == target) || target == index;
                        if cycle || self.stack.iter().filter(|frame| frame.used).count() >= MAXIMUM_USE_DEPTH {
                            notes.push("vector.limit");
                        } else {
                            frame = child(vec![target], view, true, Some(size), seal);
                        }
                    }
                    Some(None) => notes.push("vector.external"),
                    _ => {}
                }
            }
            "image" => {
                if href(own.element).is_some_and(|href| !href.starts_with("data:")) {
                    notes.push("vector.external");
                }
                let size = [own.at("width", view[0]), own.at("height", view[1])];
                if size[0] > 0.0 && size[1] > 0.0 && style.visible {
                    let segments = rectangle(own.at("x", view[0]), own.at("y", view[1]), size[0], size[1]);
                    leaf.push(CardNode::Path(CardPath { segments, rule: CardRule::NonZero, fill: Some(self.tint.paint([GREY[0], GREY[1], GREY[2], style.fade])), stroke: None }));
                    leaf = self.seal(leaf, seal, services);
                }
            }
            "text" => {
                let mut used = 0;
                let runs = self.layout(&own, view, &mut used, &mut notes, services);
                for (segments, style) in runs {
                    used += segments.len();
                    leaf.extend(self.painted(segments, &style, view, true, &mut notes));
                }
                self.segments += used;
                leaf = self.seal(leaf, seal, services);
            }
            _ => {
                let (segments, fillable) = self.geometry(&own, view, &mut notes);
                self.segments += segments.len();
                leaf = self.painted(segments, &style, view, fillable, &mut notes);
                leaf = self.seal(leaf, seal, services);
            }
        }
        for code in notes {
            self.issues.note(code);
        }
        if let Some(mut frame) = frame {
            let outer = self.stack.last().map_or(IDENTITY, |parent| parent.map);
            frame.map = std::iter::once(&frame.seal.transform).chain(frame.seal.inner.iter().map(|wrap| &wrap.0)).fold(outer, |map, next| compose(&map, next));
            if frame.map.iter().all(|value| value.abs() < MAXIMUM_SCALE) {
                self.stack.push(frame);
            } else {
                self.issues.note("vector.limit");
            }
        }
        if let Some(parent) = self.stack.last_mut() {
            parent.nodes.extend(leaf);
        }
    }

    fn geometry(&self, own: &Own<'_>, view: [f64; 2], notes: &mut Vec<&'static str>) -> (Vec<CardSegment>, bool) {
        let diagonal = (view[0] * view[0] + view[1] * view[1]).sqrt() / std::f64::consts::SQRT_2;
        let room = MAXIMUM_SEGMENTS.saturating_sub(self.segments);
        let radii = |x: &str, y: &str, of: [f64; 2]| {
            let (rx, ry) = (own.length(x, of[0]).filter(|radius| *radius >= 0.0), own.length(y, of[1]).filter(|radius| *radius >= 0.0));
            [rx.or(ry).unwrap_or(0.0), ry.or(rx).unwrap_or(0.0)]
        };
        let segments = match own.element.name.as_str() {
            "path" => {
                let (segments, cut) = path::parse(own.element.attribute("d").unwrap_or_default(), room);
                if cut {
                    notes.push("vector.limit");
                }
                segments
            }
            "rect" => {
                let size = [own.at("width", view[0]), own.at("height", view[1])];
                if size[0] > 0.0 && size[1] > 0.0 {
                    path::rounded([own.at("x", view[0]), own.at("y", view[1])], size, radii("rx", "ry", view))
                } else {
                    Vec::new()
                }
            }
            "circle" | "ellipse" => {
                let radius = if own.element.name == "circle" { [own.at("r", diagonal); 2] } else { radii("rx", "ry", view) };
                if radius[0] > 0.0 && radius[1] > 0.0 {
                    path::ellipse([own.at("cx", view[0]), own.at("cy", view[1])], radius)
                } else {
                    Vec::new()
                }
            }
            "line" => vec![
                CardSegment::Move { to: [own.at("x1", view[0]), own.at("y1", view[1])] },
                CardSegment::Line { to: [own.at("x2", view[0]), own.at("y2", view[1])] },
            ],
            name @ ("polyline" | "polygon") => {
                let values = path::numbers(own.element.attribute("points").unwrap_or_default());
                let mut segments: Vec<_> = values.chunks_exact(2).take(room).enumerate().map(|(index, pair)| {
                    let to = [pair[0], pair[1]];
                    if index == 0 { CardSegment::Move { to } } else { CardSegment::Line { to } }
                }).collect();
                if name == "polygon" && !segments.is_empty() {
                    segments.push(CardSegment::Close);
                }
                segments
            }
            _ => Vec::new(),
        };
        (segments, own.element.name != "line")
    }

    fn resolve(&self, paint: &Paint, current: CardColor, notes: &mut Vec<&'static str>) -> Option<CardColor> {
        match paint {
            Paint::None => None,
            Paint::Color(color) => Some(*color),
            Paint::Current => Some(current),
            Paint::Reference(id, fallback) => {
                if id.is_empty() {
                    notes.push("vector.external");
                    return fallback.or(Some(GREY));
                }
                let Some(&target) = self.ids.get(id) else { return *fallback };
                match self.document.elements[target].name.as_str() {
                    "linearGradient" | "radialGradient" => {
                        notes.push("vector.gradient");
                        self.average_stop(target, current).or(*fallback)
                    }
                    "pattern" => {
                        notes.push("vector.pattern");
                        let mut queue = self.element_children(target);
                        queue.truncate(64);
                        let found = queue.iter().find_map(|child| match self.own(*child, &Style::default()).style.fill {
                            Paint::Color(color) => Some(color),
                            _ => None,
                        });
                        found.or(*fallback).or(Some(GREY))
                    }
                    _ => *fallback,
                }
            }
        }
    }

    fn average_stop(&self, gradient: usize, current: CardColor) -> Option<CardColor> {
        let mut at = gradient;
        for _ in 0..MAXIMUM_CLIP_DEPTH {
            let stops: Vec<CardColor> = self.element_children(at).into_iter().filter(|child| self.document.elements[*child].name == "stop").take(256).map(|child| {
                let own = self.own(child, &Style::default());
                let color = own.get("stop-color").and_then(|value| if value == "currentColor" { Some(current) } else { paint::color(value) }).unwrap_or([0.0, 0.0, 0.0, 1.0]);
                let opacity = own.get("stop-opacity").and_then(|value| value.parse::<f32>().ok()).map_or(1.0, |value| value.clamp(0.0, 1.0));
                [color[0], color[1], color[2], color[3] * opacity]
            }).collect();
            if !stops.is_empty() {
                return Some(std::array::from_fn(|channel| stops.iter().map(|stop| stop[channel]).sum::<f32>() / stops.len() as f32));
            }
            at = *self.ids.get(href(&self.document.elements[at])?.strip_prefix('#')?)?;
        }
        None
    }

    fn painted(&self, segments: Vec<CardSegment>, style: &Style, view: [f64; 2], fillable: bool, notes: &mut Vec<&'static str>) -> Vec<CardNode> {
        if segments.is_empty() || !style.visible {
            return Vec::new();
        }
        let diagonal = (view[0] * view[0] + view[1] * view[1]).sqrt() / std::f64::consts::SQRT_2;
        let mut shade = |paint: &Paint, opacity: f32| {
            let color = self.resolve(paint, style.color, notes)?;
            let color = self.tint.paint([color[0], color[1], color[2], color[3] * opacity * style.fade]);
            (color[3] > 0.0).then_some(color)
        };
        let fill = shade(&style.fill, style.fill_opacity).filter(|_| fillable);
        let stroke = shade(&style.stroke, style.stroke_opacity).and_then(|color| {
            let width = paint::length(&style.width, diagonal, style.font_size).filter(|width| *width > 0.0)?;
            let mut dash: Vec<f64> = style.dash.split([',', ' ', '\t', '\n', '\r']).filter(|part| !part.is_empty() && *part != "none").take(MAXIMUM_DASHES).map(|part| paint::length(part, diagonal, style.font_size).unwrap_or(-1.0)).collect();
            if dash.iter().any(|dash| *dash < 0.0) || dash.iter().sum::<f64>() <= 0.0 {
                dash.clear();
            } else if dash.len() % 2 == 1 {
                dash.extend_from_within(..);
            }
            let dash_offset = paint::length(&style.dash_offset, diagonal, style.font_size).filter(|_| !dash.is_empty()).unwrap_or(0.0);
            Some(CardStroke { color, width, cap: style.cap, join: style.join, miter_limit: style.miter, dash, dash_offset })
        });
        let path = |segments, fill, stroke| CardNode::Path(CardPath { segments, rule: style.rule, fill, stroke });
        match (fill, stroke) {
            (None, None) => Vec::new(),
            (Some(fill), Some(stroke)) if style.stroke_first => vec![path(segments.clone(), None, Some(stroke)), path(segments, Some(fill), None)],
            (fill, stroke) => vec![path(segments, fill, stroke)],
        }
    }

    fn seal(&mut self, nodes: Vec<CardNode>, seal: Seal, services: &dyn CardServices) -> Vec<CardNode> {
        let alpha = seal.alpha;
        let nodes = self.enclose(nodes, seal, services);
        if alpha < 1.0 && !nodes.is_empty() {
            return vec![CardNode::Group { transform: IDENTITY, clip: None, alpha, children: nodes }];
        }
        nodes
    }

    fn enclose(&mut self, nodes: Vec<CardNode>, seal: Seal, services: &dyn CardServices) -> Vec<CardNode> {
        if nodes.is_empty() {
            return nodes;
        }
        let nodes = group(seal.inner, nodes);
        let mut wraps = vec![(seal.transform, None)];
        if let Some(id) = seal.clip {
            let mut bounds = EMPTY;
            extend_nodes(&mut bounds, &nodes, &IDENTITY, false);
            match self.clips(&id, bounds, 0, services) {
                Some(clips) if clips.iter().any(|clip| clip.segments.is_empty()) => return Vec::new(),
                Some(clips) => {
                    for (index, clip) in clips.into_iter().enumerate() {
                        if index == 0 {
                            wraps[0].1 = Some(clip);
                        } else {
                            wraps.push((IDENTITY, Some(clip)));
                        }
                    }
                }
                None => {}
            }
        }
        group(wraps, nodes)
    }

    fn clips(&mut self, id: &str, bounds: [f64; 4], depth: usize, services: &dyn CardServices) -> Option<Vec<CardClip>> {
        let &target = self.ids.get(id)?;
        let element = &self.document.elements[target];
        if element.name != "clipPath" || depth >= MAXIMUM_CLIP_DEPTH {
            return None;
        }
        let mut base = element.attribute("transform").map_or(IDENTITY, paint::transform);
        if element.attribute("clipPathUnits") == Some("objectBoundingBox") {
            base = compose(&base, &[bounds[2] - bounds[0], 0.0, 0.0, bounds[3] - bounds[1], bounds[0], bounds[1]]);
        }
        let next = self.own(target, &Style::default()).get("clip-path").and_then(paint::reference).and_then(Result::ok).map(|(id, _)| id.to_owned());
        let inherited = self.own(target, &Style::default()).style;
        let mut outlines = Vec::new();
        let mut notes = Vec::new();
        for child in self.element_children(target) {
            self.clip_shape(child, &inherited, &base, &mut outlines, &mut notes, 0, services);
        }
        for code in notes {
            self.issues.note(code);
        }
        let rule = if outlines.len() == 1 { outlines[0].1 } else { CardRule::NonZero };
        let single = outlines.len() == 1;
        let segments = outlines.into_iter().flat_map(|(segments, _)| if single { segments } else { path::oriented(segments) }).collect();
        let mut out = vec![CardClip { segments, rule }];
        if let Some(next) = next.filter(|next| next != id) {
            out.extend(self.clips(&next, bounds, depth + 1, services).unwrap_or_default());
        }
        Some(out)
    }

    fn clip_shape(&mut self, index: usize, parent: &Style, map: &CardAffine, out: &mut Vec<(Vec<CardSegment>, CardRule)>, notes: &mut Vec<&'static str>, depth: usize, services: &dyn CardServices) {
        if self.visits >= MAXIMUM_VISITS || self.segments >= MAXIMUM_SEGMENTS {
            notes.push("vector.limit");
            return;
        }
        self.visits += 1;
        let view = self.stack.last().map_or([0.0; 2], |frame| frame.view);
        let own = self.own(index, parent);
        if own.hidden() || !own.style.visible {
            return;
        }
        if own.set("clip-path") {
            notes.push("vector.clip");
        }
        let mut map = compose(map, &own.element.attribute("transform").map_or(IDENTITY, paint::transform));
        let (rule, style) = (own.style.clip_rule, own.style.clone());
        let segments = match own.element.name.as_str() {
            "use" => {
                map = compose(&map, &[1.0, 0.0, 0.0, 1.0, own.at("x", view[0]), own.at("y", view[1])]);
                let target = href(own.element).and_then(|href| href.strip_prefix('#')).and_then(|id| self.ids.get(id)).copied();
                if let Some(target) = target.filter(|target| *target != index && depth == 0) {
                    self.clip_shape(target, &style, &map, out, notes, depth + 1, services);
                }
                return;
            }
            "text" => {
                let mut used = 0;
                self.layout(&own, view, &mut used, notes, services).into_iter().flat_map(|(segments, _)| segments).collect()
            }
            _ => self.geometry(&own, view, notes).0,
        };
        if !segments.is_empty() {
            self.segments += segments.len();
            out.push((segments.into_iter().map(|segment| segment.map(|point| apply(&map, point).map(bounded))).collect(), rule));
        }
    }

    fn runs(&self, own: &Own<'_>, view: [f64; 2], used: &mut usize, notes: &mut Vec<&'static str>, out: &mut Vec<Run>) {
        let list = |name: &str, percent_of: f64| -> Vec<f64> {
            let value = own.element.attribute(name).unwrap_or_default();
            value.split([',', ' ']).filter(|part| !part.is_empty()).take(4096).map_while(|part| paint::length(part, percent_of, own.style.font_size)).collect()
        };
        for attribute in ["rotate", "textLength"] {
            if own.element.attribute(attribute).is_some() {
                notes.push("vector.text-feature");
            }
        }
        if own.set("text-decoration") || own.set("letter-spacing") || own.set("word-spacing") || own.element.name == "textPath" {
            notes.push("vector.text-feature");
        }
        let mut position = Some((list("x", view[0]), list("y", view[1]), list("dx", view[0]), list("dy", view[1])));
        let run = |text: String, position: &mut Option<(Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>)>| {
            let (x, y, dx, dy) = position.take().unwrap_or_default();
            Run { style: own.style.clone(), text, x, y, dx, dy }
        };
        for child in &own.element.children {
            match child {
                Child::Text(text) => out.push(run(text.clone(), &mut position)),
                Child::Element(child) => {
                    let inner = self.own(*child, &own.style);
                    if !matches!(inner.element.name.as_str(), "tspan" | "textPath" | "a") || inner.hidden() || *used >= MAXIMUM_VISITS {
                        continue;
                    }
                    *used += 1;
                    let mut inner = inner;
                    inner.style.fade *= inner.get("opacity").and_then(|value| value.parse::<f32>().ok()).map_or(1.0, |value| value.clamp(0.0, 1.0));
                    if position.is_some() {
                        out.push(run(String::new(), &mut position));
                    }
                    self.runs(&inner, view, used, notes, out);
                }
            }
        }
    }

    fn layout(&self, own: &Own<'_>, view: [f64; 2], used: &mut usize, notes: &mut Vec<&'static str>, services: &dyn CardServices) -> Vec<(Vec<CardSegment>, Style)> {
        let mut runs = Vec::new();
        self.runs(own, view, used, notes, &mut runs);
        let mut space = true;
        for run in &mut runs {
            let preserve = run.style.preserve_space;
            run.text = run.text.chars().filter_map(|character| {
                let character = if matches!(character, '\t' | '\n' | '\r') { ' ' } else { character };
                let drop = !preserve && character == ' ' && space;
                space = character == ' ';
                (!drop).then_some(character)
            }).collect();
        }
        if let Some(last) = runs.iter_mut().rev().find(|run| !run.text.is_empty()).filter(|run| !run.style.preserve_space) {
            last.text.truncate(last.text.trim_end().len());
        }
        let mut out: Vec<(Vec<CardSegment>, Style)> = Vec::new();
        let mut pen = [0.0, 0.0];
        let mut chunk = (0usize, 0.0, 0.0);
        let close = |out: &mut Vec<(Vec<CardSegment>, Style)>, chunk: (usize, f64, f64), end: f64| {
            let shift = -chunk.2 * (end - chunk.1);
            for (segments, _) in &mut out[chunk.0..] {
                segments.iter_mut().for_each(|segment| *segment = segment.map(|point| [bounded(point[0] + shift), point[1]]));
            }
        };
        let (mut x, mut y, mut dx, mut dy) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for run in runs {
            for (queue, list) in [(&mut x, run.x), (&mut y, run.y), (&mut dx, run.dx), (&mut dy, run.dy)] {
                if !list.is_empty() {
                    *queue = list;
                    queue.reverse();
                }
            }
            let mut rest = run.text.as_str();
            while !rest.is_empty() {
                let single = x.len() > 1 || y.len() > 1 || dx.len() > 1 || dy.len() > 1;
                let length = if single { rest.chars().next().map_or(0, char::len_utf8) } else { rest.len() };
                let (text, tail) = rest.split_at(length);
                rest = tail;
                if let Some(at) = x.pop() {
                    close(&mut out, chunk, pen[0]);
                    pen[0] = at;
                    chunk = (out.len(), at, run.style.anchor);
                } else if out.len() == chunk.0 {
                    chunk = (out.len(), pen[0], run.style.anchor);
                }
                pen[1] = y.pop().unwrap_or(pen[1]);
                pen = [bounded(pen[0] + dx.pop().unwrap_or(0.0)), bounded(pen[1] + dy.pop().unwrap_or(0.0))];
                *used += text.len();
                if *used >= MAXIMUM_VISITS {
                    notes.push("vector.limit");
                    break;
                }
                let size = run.style.font_size;
                if size <= 0.0 {
                    continue;
                }
                if !run.style.font_plain {
                    notes.push("vector.font-style");
                }
                let mut line = services.outline(text, &run.style.font_family, size).unwrap_or_else(|| {
                    notes.push("vector.font");
                    let advance = text.chars().count() as f64 * size * 0.55;
                    let segments = if text.trim().is_empty() { Vec::new() } else { rectangle(0.0, -size * 0.5, advance, size * 0.5) };
                    CardOutline { segments, advance, ascent: size * 0.8, descent: size * 0.2 }
                });
                let lift = match run.style.baseline.as_str() {
                    "middle" | "central" => (line.ascent - line.descent) / 2.0,
                    "hanging" | "text-before-edge" | "text-top" => line.ascent,
                    "text-after-edge" | "text-bottom" | "ideographic" => -line.descent,
                    _ => 0.0,
                };
                let at = [pen[0], pen[1] + lift];
                line.segments.iter_mut().for_each(|segment| *segment = segment.map(|point| [bounded(point[0] + at[0]), bounded(point[1] + at[1])]));
                pen[0] = bounded(pen[0] + line.advance);
                out.push((line.segments, run.style.clone()));
            }
        }
        close(&mut out, chunk, pen[0]);
        out
    }
}

fn group(wraps: Vec<Wrap>, mut nodes: Vec<CardNode>) -> Vec<CardNode> {
    for (transform, clip) in wraps.into_iter().rev() {
        if !nodes.is_empty() && (clip.is_some() || transform != IDENTITY) {
            nodes = vec![CardNode::Group { transform, clip, alpha: 1.0, children: nodes }];
        }
    }
    nodes
}

/// 📏️ Grows `bounds` by every outline; `inked` adds the widest reach of each stroke.
pub fn extend_nodes(bounds: &mut [f64; 4], nodes: &[CardNode], map: &CardAffine, inked: bool) {
    for node in nodes {
        match node {
            CardNode::Path(path) => {
                let mut own = EMPTY;
                path::extend(&mut own, &path.segments, |point| point);
                let reach = path.stroke.as_ref().filter(|_| inked).map_or(0.0, |stroke| stroke.width / 2.0 * stroke.miter_limit.max(std::f64::consts::SQRT_2));
                if own[0] <= own[2] {
                    for corner in [[own[0] - reach, own[1] - reach], [own[2] + reach, own[1] - reach], [own[0] - reach, own[3] + reach], [own[2] + reach, own[3] + reach]] {
                        path::include(bounds, apply(map, corner));
                    }
                }
            }
            CardNode::Image(_) => {}
            CardNode::Group { transform, children, .. } => extend_nodes(bounds, children, &compose(map, transform), inked),
        }
    }
}
