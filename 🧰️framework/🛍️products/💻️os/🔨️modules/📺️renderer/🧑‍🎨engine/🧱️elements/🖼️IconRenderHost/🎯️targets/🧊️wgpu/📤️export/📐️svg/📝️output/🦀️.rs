//! 📝️ SVG text of one drawing: document frame, layer groups, fill paths and line chains.

use std::collections::BTreeMap;
use std::fmt::Write;

use semio_renderer_projected_linework::{
    cleanup::Polyline,
    regions::{Backing, Region},
};
use ui_scene::math::SceneViewportMask3d;

use super::layers::LayerTable;
use super::paint::{css_rgb, encode};

/// 🖊️ Stroke of one line class.
#[derive(Clone, Copy)]
pub(super) struct LineStyle {
    pub color: [f32; 4],
    pub width: f32,
    pub dashed: bool,
}

/// 🫙️ The paint of one fill region: target layer, encoded colour and opacity in thousandths.
pub(super) type Paint = (u32, [u8; 3], u16);

/// 🧱️ The cut face of one body, or the hatch segments of one ink and layer.
pub(super) struct CutPath {
    pub target: u32,
    pub color: [u8; 3],
    pub opacity: f32,
    pub loops: Vec<Vec<[f64; 2]>>,
}

/// 🧾️ One bounded piece of the document.
pub(super) enum Piece {
    Text(String),
    Loop(usize, usize),
    BackingLoop(usize, usize),
    Chain(usize),
    CapLoop(usize, usize),
    Hatch(usize, usize),
}

pub(super) struct Document<'a> {
    pub dimensions: (u32, u32),
    pub millimetres: (f64, f64),
    pub mask: SceneViewportMask3d,
    pub background: Option<[f32; 4]>,
    pub fill_opacity: f32,
    pub styles: [Option<LineStyle>; 4],
    pub layers: &'a LayerTable,
    pub paints: &'a [Paint],
    pub regions: &'a [Region],
    pub backings: &'a [Backing],
    pub chains: &'a [Polyline],
    pub caps: &'a [CutPath],
    pub hatches: &'a [CutPath],
    pub hatch_width: f32,
}

const CLASS_GROUPS: [&str; 4] = ["section-lines", "outline-lines", "visible-lines", "hidden-lines"];

impl Document<'_> {
    /// 🗒️ The document as a list of pieces: header, background, fills, cut faces and their hatch, then hidden, visible,
    /// outline and section lines.
    pub(super) fn plan(&self) -> Vec<Piece> {
        let mut pieces = Vec::new();
        self.header(&mut pieces);
        self.fills(&mut pieces);
        self.caps(&mut pieces);
        self.hatches(&mut pieces);
        for class in [3, 2, 1, 0] {
            self.lines(&mut pieces, class);
        }
        pieces.push(Piece::Text(if self.mask == SceneViewportMask3d::Ellipse { "</g></svg>" } else { "</svg>" }.into()));
        pieces
    }

    fn header(&self, pieces: &mut Vec<Piece>) {
        let (width, height) = self.dimensions;
        let (half_width, half_height) = (f64::from(width) * 0.5, f64::from(height) * 0.5);
        let namespace = if self.layers.grouped() { " xmlns:inkscape=\"http://www.inkscape.org/namespaces/inkscape\"" } else { "" };
        let mut header = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\"{namespace} viewBox=\"{} {} {width} {height}\" width=\"{}mm\" height=\"{}mm\">",
            number(-half_width), number(-half_height), number(self.millimetres.0), number(self.millimetres.1)
        );
        if self.mask == SceneViewportMask3d::Ellipse {
            let _ = write!(header, "<defs><clipPath id=\"semio-icon-ellipse-clip\"><ellipse cx=\"0\" cy=\"0\" rx=\"{}\" ry=\"{}\"/></clipPath></defs><g clip-path=\"url(#semio-icon-ellipse-clip)\">", number(half_width), number(half_height));
        }
        if let Some([red, green, blue, alpha]) = self.background {
            let opacity = if alpha < 1.0 { format!(" fill-opacity=\"{}\"", scalar(f64::from(alpha))) } else { String::new() };
            let _ = write!(header, "<g id=\"background\"><rect x=\"{}\" y=\"{}\" width=\"{width}\" height=\"{height}\" fill=\"{}\"{opacity}/></g>", number(-half_width), number(-half_height), css_rgb(encode([red, green, blue])));
        }
        pieces.push(Piece::Text(header));
    }

    fn group(&self, id: &str, target: u32) -> String {
        let name = escape(&self.layers.targets[target as usize].name);
        format!("<g id=\"{id}\" inkscape:groupmode=\"layer\" inkscape:label=\"{name}\" data-layer=\"{name}\">")
    }

    fn fills(&self, pieces: &mut Vec<Piece>) {
        if self.regions.is_empty() {
            return;
        }
        let mut paths: BTreeMap<(u32, u32, u32), Vec<usize>> = BTreeMap::new();
        for (index, region) in self.regions.iter().enumerate() {
            let target = self.paints[region.paint as usize].0;
            paths.entry((region.layer, target, region.paint)).or_default().push(index);
        }
        let opacity = if self.fill_opacity < 1.0 { format!(" opacity=\"{}\"", scalar(f64::from(self.fill_opacity))) } else { String::new() };
        pieces.push(Piece::Text(format!("<g id=\"fills\"{opacity}>")));
        let mut backed = None;
        let mut open = None;
        for ((level, target, paint), regions) in paths {
            if self.layers.grouped() && open != Some((level, target)) {
                if open.is_some() {
                    pieces.push(Piece::Text("</g>".into()));
                }
                let id = if level == 0 { format!("fills-layer-{target}") } else { format!("fills-sheet-{level}-layer-{target}") };
                pieces.push(Piece::Text(self.group(&id, target)));
                open = Some((level, target));
            }
            if level == 0 && backed.replace(target) != Some(target) {
                for (index, backing) in self.backings.iter().enumerate().filter(|(_, backing)| backing.target == target) {
                    pieces.push(Piece::Text("<path data-role=\"backing\" d=\"".into()));
                    pieces.extend((0..backing.loops.len()).map(|ring| Piece::BackingLoop(index, ring)));
                    pieces.push(Piece::Text(backing_style(backing)));
                }
            }
            pieces.push(Piece::Text("<path d=\"".into()));
            pieces.extend(regions.into_iter().flat_map(|region| (0..self.regions[region].loops.len()).map(move |ring| Piece::Loop(region, ring))));
            let (_, color, alpha) = self.paints[paint as usize];
            pieces.push(Piece::Text(format!("\" fill-rule=\"evenodd\" style=\"fill:{};fill-opacity:{}\"/>", css_rgb(color), scalar(f64::from(alpha) / 1000.0))));
        }
        if open.is_some() {
            pieces.push(Piece::Text("</g>".into()));
        }
        pieces.push(Piece::Text("</g>".into()));
    }

    fn caps(&self, pieces: &mut Vec<Piece>) {
        self.cut_section(pieces, "section-fills", "", self.caps, |pieces, index, cap| {
            pieces.push(Piece::Text("<path d=\"".into()));
            pieces.extend((0..cap.loops.len()).map(|ring| Piece::CapLoop(index, ring)));
            pieces.push(Piece::Text(format!("\" fill-rule=\"evenodd\" style=\"fill:{};fill-opacity:{}\"/>", css_rgb(cap.color), scalar(f64::from(cap.opacity)))));
        });
    }

    fn hatches(&self, pieces: &mut Vec<Piece>) {
        let style = format!(" style=\"fill:none;stroke-width:{}\"", scalar(f64::from(self.hatch_width)));
        self.cut_section(pieces, "section-hatch", &style, self.hatches, |pieces, index, hatch| {
            pieces.push(Piece::Text("<path d=\"".into()));
            pieces.extend((0..hatch.loops.len()).map(|segment| Piece::Hatch(index, segment)));
            pieces.push(Piece::Text(format!("\" style=\"stroke:{}\"/>", css_rgb(hatch.color))));
        });
    }

    fn cut_section(&self, pieces: &mut Vec<Piece>, id: &str, style: &str, paths: &[CutPath], write: impl Fn(&mut Vec<Piece>, usize, &CutPath)) {
        let mut targets: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for (index, path) in paths.iter().enumerate().filter(|(_, path)| !path.loops.is_empty()) {
            targets.entry(path.target).or_default().push(index);
        }
        if targets.is_empty() {
            return;
        }
        pieces.push(Piece::Text(format!("<g id=\"{id}\"{style}>")));
        for (target, indices) in targets {
            if self.layers.grouped() {
                pieces.push(Piece::Text(self.group(&format!("{id}-layer-{target}"), target)));
            }
            for index in indices {
                write(pieces, index, &paths[index]);
            }
            if self.layers.grouped() {
                pieces.push(Piece::Text("</g>".into()));
            }
        }
        pieces.push(Piece::Text("</g>".into()));
    }

    fn lines(&self, pieces: &mut Vec<Piece>, class: usize) {
        let Some(style) = self.styles[class] else { return };
        let mut paths: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for (index, chain) in self.chains.iter().enumerate().filter(|(_, chain)| chain.class as usize == class) {
            paths.entry(chain.source).or_default().push(index);
        }
        let styled: Vec<_> = paths
            .into_iter()
            .filter_map(|(target, chains)| {
                let layer = &self.layers.targets[target as usize];
                let mapped = !style.dashed && class != 0;
                let width = layer.width.filter(|_| mapped).unwrap_or(style.width);
                (width > 0.0).then(|| (target, chains, layer.color.filter(|_| mapped).unwrap_or(style.color), width))
            })
            .collect();
        if styled.is_empty() {
            return;
        }
        pieces.push(Piece::Text(format!("<g id=\"{}\">", CLASS_GROUPS[class])));
        for (target, chains, color, width) in styled {
            if self.layers.grouped() {
                pieces.push(Piece::Text(self.group(&format!("{}-layer-{target}", CLASS_GROUPS[class]), target)));
            }
            pieces.push(Piece::Text("<path d=\"".into()));
            pieces.extend(chains.into_iter().map(Piece::Chain));
            let [red, green, blue, alpha] = color;
            let width = f64::from(width);
            let mut attributes = format!("\" style=\"fill:none;stroke:{};stroke-opacity:{};stroke-width:{};stroke-linecap:round;stroke-linejoin:round", css_rgb(encode([red, green, blue])), scalar(f64::from(alpha)), scalar(width));
            if style.dashed {
                let _ = write!(attributes, ";stroke-dasharray:{} {}", scalar(4.0 * width), scalar(3.0 * width));
            }
            attributes.push_str("\"/>");
            pieces.push(Piece::Text(attributes));
            if self.layers.grouped() {
                pieces.push(Piece::Text("</g>".into()));
            }
        }
        pieces.push(Piece::Text("</g>".into()));
    }
}

/// 🔢️ A coordinate with at most three decimals.
pub(super) fn number(value: f64) -> String {
    trimmed(format!("{value:.3}"))
}

/// ⚖️ A width or opacity with at most six decimals.
fn scalar(value: f64) -> String {
    trimmed(format!("{value:.6}"))
}

fn trimmed(mut text: String) -> String {
    while text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    if text == "-0" {
        text.remove(0);
    }
    text
}

fn point(path: &mut String, command: char, at: [f64; 2]) {
    path.push(command);
    for (axis, value) in at.into_iter().enumerate() {
        if axis == 1 {
            path.push(',');
        }
        let start = path.len();
        let _ = write!(path, "{value:.3}");
        path.truncate(start + path[start..].trim_end_matches('0').trim_end_matches('.').len());
        if &path[start..] == "-0" {
            path.remove(start);
        }
    }
}

/// 🫗️ The paint closing the path under the fills of one target layer and colour range.
fn backing_style(backing: &Backing) -> String {
    let color = [16, 8, 0].map(|shift| (backing.color >> shift) as u8);
    format!("\" fill-rule=\"evenodd\" style=\"fill:{}\"/>", css_rgb(color))
}

/// ⭕️ One closed subpath.
pub(super) fn loop_path(ring: &[[f64; 2]]) -> String {
    let mut path = String::new();
    for (index, &corner) in ring.iter().enumerate() {
        point(&mut path, if index == 0 { 'M' } else { 'L' }, corner);
    }
    path.push('Z');
    path
}

/// ➖️ One open subpath.
pub(super) fn segment_path(segment: &[[f64; 2]]) -> String {
    let mut path = String::new();
    for (index, &corner) in segment.iter().enumerate() {
        point(&mut path, if index == 0 { 'M' } else { 'L' }, corner);
    }
    path
}

/// 〰️ One subpath per chain; `easing` rounds every corner by a quadratic of at most that radius.
pub(super) fn chain_path(chain: &Polyline, easing: f64) -> String {
    let points = &chain.points;
    let count = points.len();
    let mut path = String::new();
    let trim = |at: usize, toward: usize| {
        let (vertex, other) = (points[at], points[toward]);
        let delta = [other[0] - vertex[0], other[1] - vertex[1]];
        let length = delta[0].hypot(delta[1]);
        let reach = if length > 0.0 { easing.min(length * 0.5) / length } else { 0.0 };
        [vertex[0] + delta[0] * reach, vertex[1] + delta[1] * reach]
    };
    let rounded = easing > 0.0 && count > 2;
    let corner = |path: &mut String, at: usize| {
        let (entry, exit) = (trim(at, (at + count - 1) % count), trim(at, (at + 1) % count));
        point(path, 'L', entry);
        point(path, 'Q', points[at]);
        point(path, ' ', exit);
    };
    match (rounded, chain.closed) {
        (false, closed) => {
            for (index, &vertex) in points.iter().enumerate() {
                point(&mut path, if index == 0 { 'M' } else { 'L' }, vertex);
            }
            if closed {
                path.push('Z');
            }
        }
        (true, false) => {
            point(&mut path, 'M', points[0]);
            (1..count - 1).for_each(|at| corner(&mut path, at));
            point(&mut path, 'L', points[count - 1]);
        }
        (true, true) => {
            point(&mut path, 'M', trim(0, 1));
            (1..=count).for_each(|at| corner(&mut path, at % count));
            path.push('Z');
        }
    }
    path
}

fn escape(name: &str) -> String {
    name.chars()
        .filter(|character| !matches!(character, '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}'))
        .map(|character| match character {
            '&' => "&amp;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '"' => "&quot;".to_string(),
            '\t' => "&#9;".to_string(),
            '\n' => "&#10;".to_string(),
            '\r' => "&#13;".to_string(),
            other => other.to_string(),
        })
        .collect()
}
