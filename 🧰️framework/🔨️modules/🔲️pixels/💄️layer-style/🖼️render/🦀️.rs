//! 🖼️ Layer styles over the shared raster stack compositor: [`StyledStackJob`] replaces every styled layer of a stack by a
//! group of its own rendering and the style planes, so compositing, export and merge stay the one [`RasterStackJob`].
//! Distances follow <https://doi.org/10.4086/toc.2012.v008a019>; the shadow blur is the shared Gaussian filter.

use semio_framework_pixels::compositing::effect::{CompositeEffect, EffectFilterJob};
use semio_framework_pixels::compositing::layers::{RasterStackContent, RasterStackInput, RasterStackJob, RasterStackLayer, RasterStackTransform};
use semio_framework_pixels::compositing::{inverse, multiply, CompositeBlend};
use semio_framework_pixels::editing::{validate_extent, PixelEditError, PixelProgress};
use semio_framework_pixels::retirement::{RasterLease, RasterSourceLease};
use semio_framework_pixels::{BlockingTurns, RasterImage};
use semio_framework_pixels_layer_style::{parse_style_color, LayerOutlinePosition, LayerStyle};
use semio_framework_value::work::RetainedWorkLedger;
use semio_framework_value::RetainedCloneGrant;
use std::collections::BTreeMap;
use std::sync::Arc;

const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 22, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 256 };
const FAR: f64 = 1e7;
const INSIDE: u8 = 128;
const TURN: usize = 1 << 16;

#[path = "🗃️cache/🦀️.rs"]
mod cache;
pub use cache::StyleCache;
use cache::{Cached, Compare, Paint, Stamp};

/// 🗺️ The painted surroundings of one styled silhouette, `pad` pixels larger than its content on every side.
pub struct StylePlanes {
    pub pad: u32,
    /// 🌑️ The outer outline over the outer glow over the shadow, painted below the content.
    pub under: RasterImage,
    /// 🖊️ The inner outline over the inner shadow, inner glow, colour and gradient overlay, painted atop the content.
    pub over: Option<RasterImage>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum Stage {
    Alpha,
    Columns,
    Rows,
    Coverage,
    Shift,
    Blur,
    Compose,
    Done,
}

/// 🔦️ One blurred copy of the silhouette, or of its inverse for an effect inside it.
#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
struct Cast {
    effect: Effect,
    color: [f64; 3],
    opacity: f64,
    offset: [f64; 2],
    deviation: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum Effect {
    Shadow,
    OuterGlow,
    InnerGlow,
    InnerShadow,
}

impl Effect {
    fn inside(self) -> bool {
        matches!(self, Self::InnerGlow | Self::InnerShadow)
    }

    fn gain(self) -> f64 {
        match self {
            Self::OuterGlow | Self::InnerGlow => 2.0,
            Self::Shadow | Self::InnerShadow => 1.0,
        }
    }
}

/// 🌈️ A gradient across the content box: its end colours and the direction of the axis.
#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
struct Ramp {
    from: [f64; 4],
    to: [f64; 4],
    direction: [f64; 2],
}

/// 🧭️ The unit vector at `degrees`, from additions and multiplications only, so every platform paints the same gradient.
fn heading(degrees: f64) -> [f64; 2] {
    let turns = degrees / 90.0;
    let quarter = (turns + 0.5).floor();
    let angle = (turns - quarter) * std::f64::consts::FRAC_PI_2;
    let square = angle * angle;
    let cosine = (1..=9_u32).rev().fold(1.0, |sum, term| 1.0 - sum * square / f64::from((2 * term - 1) * (2 * term)));
    let sine = angle * (1..=9_u32).rev().fold(1.0, |sum, term| 1.0 - sum * square / f64::from((2 * term) * (2 * term + 1)));
    match (quarter as i64).rem_euclid(4) {
        0 => [cosine, sine],
        1 => [-sine, cosine],
        2 => [-cosine, -sine],
        _ => [sine, -cosine],
    }
}

/// 🧅️ Lays `color` at `alpha` over the straight-alpha `base`.
fn lay(base: &mut [f64; 4], color: [f64; 3], alpha: f64) {
    if alpha <= 0.0 {
        return;
    }
    let total = alpha + base[3] * (1.0 - alpha);
    for channel in 0..3 {
        base[channel] = (color[channel] * alpha + base[channel] * base[3] * (1.0 - alpha)) / total;
    }
    base[3] = total;
}

#[derive(Default, semio_framework_value::RetireOwned)]
struct Scratch {
    line: Vec<f64>,
    sites: Vec<usize>,
    breaks: Vec<f64>,
}

/// 🧵️ Renders the style planes of one isolated layer image a line at a time; a line is the smallest resumable unit.
#[derive(semio_framework_value::RetireOwned)]
pub struct StyleRenderJob {
    content: RasterImage,
    frame: [f64; 4],
    pad: usize,
    width: usize,
    height: usize,
    reach: [f64; 2],
    outline: [f64; 4],
    casts: Vec<Cast>,
    flat: Option<[f64; 4]>,
    ramp: Option<Ramp>,
    drawn: Vec<Vec<u8>>,
    at_cast: usize,
    alpha: Vec<u8>,
    fields: [Vec<f64>; 2],
    cover: [Vec<f64>; 2],
    silhouette: Vec<f64>,
    cast: Vec<u8>,
    filter: Option<EffectFilterJob>,
    under: Vec<u8>,
    over: Vec<u8>,
    scratch: Scratch,
    stage: Stage,
    field: usize,
    line: usize,
    completed: usize,
    total: usize,
}

fn unit(color: [u8; 4]) -> [f64; 4] {
    color.map(|channel| f64::from(channel) / 255.0)
}

fn byte(value: f64) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// 📏️ Turns the squared column distances of one row into the Euclidean distance of every pixel centre to the nearest seed
/// pixel square: the parabolas of the pixel centres, read half a pixel to either side.
fn envelope(row: &mut [f64], scratch: &mut Scratch) {
    let length = row.len();
    scratch.line.clear();
    scratch.line.extend_from_slice(row);
    scratch.sites.clear();
    scratch.sites.resize(length, 0);
    scratch.breaks.clear();
    scratch.breaks.resize(length + 1, f64::INFINITY);
    scratch.breaks[0] = f64::NEG_INFINITY;
    let (line, sites, breaks) = (&scratch.line, &mut scratch.sites, &mut scratch.breaks);
    let meet = |q: usize, p: usize| ((line[q] + (q * q) as f64) - (line[p] + (p * p) as f64)) / (2 * (q - p)) as f64;
    let mut top = 0;
    for q in 1..length {
        let mut at = meet(q, sites[top]);
        while at <= breaks[top] {
            top -= 1;
            at = meet(q, sites[top]);
        }
        top += 1;
        sites[top] = q;
        breaks[top] = at;
        breaks[top + 1] = f64::INFINITY;
    }
    let mut nearest = 0;
    let mut read = |x: f64| {
        while breaks[nearest + 1] < x {
            nearest += 1;
        }
        let distance = x - sites[nearest] as f64;
        distance * distance + line[sites[nearest]]
    };
    for (x, out) in row.iter_mut().enumerate() {
        let before = read(x as f64 - 0.5);
        *out = line[x].min(before).min(read(x as f64 + 0.5)).sqrt();
    }
}

impl StyleRenderJob {
    /// 📥️ Admits a valid style over one image; nothing is computed until the first [`Self::advance`].
    pub fn new(content: RasterImage, style: &LayerStyle) -> Result<Self, PixelEditError> {
        let frame = [0.0, 0.0, f64::from(content.width), f64::from(content.height)];
        Self::windowed(content, style, frame)
    }

    /// 🪟️ [`Self::new`] over a window of a larger picture, which `frame` places relative to the window as `[x, y, width, height]`
    /// so that a gradient runs across all of it.
    pub fn windowed(content: RasterImage, style: &LayerStyle, frame: [f64; 4]) -> Result<Self, PixelEditError> {
        style.validate().map_err(|fault| PixelEditError::Invalid(fault.code()))?;
        if content.pixels.len() != validate_extent(content.width, content.height)? * 4 {
            return Err(PixelEditError::Invalid("RGBA8 length does not match image extent"));
        }
        let mut reach = [0.0; 2];
        let mut outline = [0.0; 4];
        if let Some(line) = &style.outline {
            outline = unit(parse_style_color(&line.color, 4).map_err(|fault| PixelEditError::Invalid(fault.code()))?);
            reach = match line.position {
                LayerOutlinePosition::Outside => [line.width, 0.0],
                LayerOutlinePosition::Center => [line.width / 2.0, line.width / 2.0],
                LayerOutlinePosition::Inside => [0.0, line.width],
            };
        }
        let color = |value: &str, bytes: usize| parse_style_color(value, bytes).map(unit).map_err(|fault| PixelEditError::Invalid(fault.code()));
        let mut casts = Vec::new();
        for (effect, shadow) in [(Effect::Shadow, &style.drop_shadow), (Effect::InnerShadow, &style.inner_shadow)] {
            if let Some(shadow) = shadow {
                let tint = color(&shadow.color, 3)?;
                casts.push(Cast { effect, color: [tint[0], tint[1], tint[2]], opacity: shadow.opacity, offset: [shadow.offset_x, shadow.offset_y], deviation: shadow.blur / 2.0 });
            }
        }
        for (effect, glow) in [(Effect::OuterGlow, &style.outer_glow), (Effect::InnerGlow, &style.inner_glow)] {
            if let Some(glow) = glow {
                let tint = color(&glow.color, 3)?;
                casts.push(Cast { effect, color: [tint[0], tint[1], tint[2]], opacity: glow.opacity, offset: [0.0, 0.0], deviation: glow.size / 2.0 });
            }
        }
        casts.sort_by_key(|cast| cast.effect as u8);
        let flat = style.color_overlay.as_ref().map(|overlay| color(&overlay.color, 4)).transpose()?;
        let ramp = match &style.gradient_overlay {
            Some(gradient) => Some(Ramp { from: color(&gradient.from, 4)?, to: color(&gradient.to, 4)?, direction: heading(gradient.angle) }),
            None => None,
        };
        let spread = casts.iter().map(|cast| (cast.offset[0].abs().max(cast.offset[1].abs()) + 3.0 * cast.deviation).ceil() + 2.0).fold(0.0, f64::max);
        let pad = (reach[0].ceil() + 1.0 + spread) as usize;
        let (width, height) = (content.width as usize + 2 * pad, content.height as usize + 2 * pad);
        let count = validate_extent(width as u32, height as u32)?;
        let distances = reach.iter().filter(|value| **value > 0.0).count();
        let filtered: usize = casts.iter().map(|cast| 1 + 2 + 2 * if cast.deviation <= 0.0 { 0 } else if cast.deviation < 2.0 { 1 } else { 3 }).sum();
        let total = count * (3 + 2 * distances + filtered);
        Ok(Self { content, frame, pad, width, height, reach, outline, casts, flat, ramp, drawn: Vec::new(), at_cast: 0, alpha: Vec::new(), fields: [Vec::new(), Vec::new()], cover: [Vec::new(), Vec::new()], silhouette: Vec::new(), cast: Vec::new(), filter: None, under: Vec::new(), over: Vec::new(), scratch: Scratch::default(), stage: Stage::Alpha, field: 0, line: 0, completed: 0, total })
    }

    /// 🖊️ Whether anything is painted atop the content.
    fn atop(&self) -> bool {
        self.reach[1] > 0.0 || self.flat.is_some() || self.ramp.is_some() || self.casts.iter().any(|cast| cast.effect.inside())
    }

    pub fn done(&self) -> bool {
        self.stage == Stage::Done
    }

    pub fn progress(&self) -> PixelProgress {
        PixelProgress { completed: self.completed.min(self.total), total: self.total, done: self.done() }
    }

    /// ⏳️ Advances by about `budget` pixels and returns how many it covered.
    pub fn advance(&mut self, budget: usize) -> Result<usize, PixelEditError> {
        let mut spent = 0;
        while spent < budget && !self.done() {
            spent += self.step()?.max(1);
        }
        Ok(spent)
    }

    /// 🏁️ Returns the content unchanged together with its planes.
    pub fn finish(self) -> Result<(RasterImage, StylePlanes), PixelEditError> {
        if !self.done() {
            return Err(PixelEditError::Incomplete);
        }
        let (width, height) = (self.width as u32, self.height as u32);
        let over = self.atop().then(|| RasterImage { width, height, pixels: self.over });
        Ok((self.content, StylePlanes { pad: self.pad as u32, under: RasterImage { width, height, pixels: self.under }, over }))
    }

    fn inside(&self, at: usize) -> bool {
        self.alpha[at] >= INSIDE
    }

    fn next_line(&mut self, lines: usize, stage: Stage) {
        self.line += 1;
        if self.line == lines {
            self.line = 0;
            self.stage = stage;
        }
    }

    fn next_field(&mut self, lines: usize, stage: Stage) {
        self.line += 1;
        if self.line < lines {
            return;
        }
        self.line = 0;
        self.field += 1;
        while self.field < 2 && self.reach[self.field] <= 0.0 {
            self.field += 1;
        }
        if self.field == 2 {
            self.field = 0;
            self.stage = stage;
        }
    }

    fn first_field(&mut self, stage: Stage, empty: Stage) {
        match self.reach.iter().position(|value| *value > 0.0) {
            Some(field) => {
                self.field = field;
                self.stage = stage;
            }
            None => self.stage = empty,
        }
    }

    fn step(&mut self) -> Result<usize, PixelEditError> {
        let (width, height, pad) = (self.width, self.height, self.pad);
        let count = width * height;
        let line = self.line;
        let covered = match self.stage {
            Stage::Alpha => {
                if self.alpha.is_empty() {
                    self.alpha = vec![0; count];
                }
                let (inner, rows) = (self.content.width as usize, self.content.height as usize);
                if line >= pad && line - pad < rows {
                    for x in 0..inner {
                        self.alpha[line * width + pad + x] = self.content.pixels[((line - pad) * inner + x) * 4 + 3];
                    }
                }
                self.line += 1;
                if self.line == height {
                    self.line = 0;
                    self.first_field(Stage::Columns, Stage::Coverage);
                }
                width
            }
            Stage::Columns => {
                let field = self.field;
                if self.fields[field].is_empty() {
                    self.fields[field] = vec![0.0; count];
                }
                let mut distance = FAR;
                for y in 0..height {
                    distance = if self.inside(y * width + line) == (field == 0) { 0.0 } else { distance + 1.0 };
                    self.fields[field][y * width + line] = distance;
                }
                distance = FAR;
                for y in (0..height).rev() {
                    let at = y * width + line;
                    distance = self.fields[field][at].min(distance + 1.0);
                    let edge = (distance - 0.5).max(0.0);
                    self.fields[field][at] = edge * edge;
                }
                self.next_field(width, Stage::Rows);
                if self.stage == Stage::Rows {
                    self.first_field(Stage::Rows, Stage::Coverage);
                }
                height
            }
            Stage::Rows => {
                envelope(&mut self.fields[self.field][line * width..(line + 1) * width], &mut self.scratch);
                self.next_field(height, Stage::Coverage);
                width
            }
            Stage::Coverage => {
                if self.silhouette.is_empty() {
                    self.silhouette = vec![0.0; count];
                    self.cover = [vec![0.0; count], vec![0.0; count]];
                }
                for x in 0..width {
                    let at = line * width + x;
                    let inside = self.inside(at);
                    let alpha = f64::from(self.alpha[at]) / 255.0;
                    if self.reach[0] > 0.0 {
                        self.cover[0][at] = if inside {
                            let edge = self.alpha[at] < 255 && [(x > 0, at.wrapping_sub(1)), (x + 1 < width, at + 1), (line > 0, at.wrapping_sub(width)), (line + 1 < height, at + width)].into_iter().any(|(exists, next)| exists && !self.inside(next));
                            if edge { 1.0 } else { 0.0 }
                        } else {
                            (self.reach[0] + 0.5 - self.fields[0][at]).clamp(0.0, 1.0)
                        };
                    }
                    if self.reach[1] > 0.0 {
                        self.cover[1][at] = if inside { (self.reach[1] + 0.5 - self.fields[1][at]).clamp(0.0, 1.0) } else if self.alpha[at] > 0 { self.reach[1].min(1.0) } else { 0.0 };
                    }
                    self.silhouette[at] = alpha + self.cover[0][at] * self.outline[3] * (1.0 - alpha);
                }
                let after = if self.casts.is_empty() { Stage::Compose } else { Stage::Shift };
                self.next_line(height, after);
                width
            }
            Stage::Shift => {
                let Cast { effect, offset, deviation, .. } = *self.casts.get(self.at_cast).ok_or(PixelEditError::Invalid("Shadow absent"))?;
                if self.cast.is_empty() {
                    self.cast = vec![0; count * 4];
                }
                let source = line as f64 - offset[1];
                let top = source.floor();
                let fy = source - top;
                let (silhouette, alpha) = (&self.silhouette, &self.alpha);
                let at = |x: f64, y: f64| {
                    let at = (x >= 0.0 && x < width as f64 && y >= 0.0 && y < height as f64).then(|| y as usize * width + x as usize);
                    if effect.inside() { at.map_or(1.0, |at| 1.0 - f64::from(alpha[at]) / 255.0) } else { at.map_or(0.0, |at| silhouette[at]) }
                };
                for x in 0..width {
                    let from = x as f64 - offset[0];
                    let left = from.floor();
                    let fx = from - left;
                    let value = (at(left, top) * (1.0 - fx) + at(left + 1.0, top) * fx) * (1.0 - fy) + (at(left, top + 1.0) * (1.0 - fx) + at(left + 1.0, top + 1.0) * fx) * fy;
                    self.cast[(line * width + x) * 4 + 3] = byte(value);
                }
                self.line += 1;
                if self.line == height {
                    self.line = 0;
                    self.stage = Stage::Blur;
                    let image = RasterImage { width: width as u32, height: height as u32, pixels: std::mem::take(&mut self.cast) };
                    self.filter = Some(EffectFilterJob::new(image, CompositeEffect { blur: deviation, shadow: None }));
                }
                width
            }
            Stage::Blur => {
                let filter = self.filter.as_mut().ok_or(PixelEditError::Invalid("Shadow filter absent"))?;
                let covered = filter.advance(&mut RetainedWorkLedger::new(STOCK), &mut None)?;
                if filter.done() {
                    self.drawn.push(filter.take()?.pixels.chunks_exact(4).map(|pixel| pixel[3]).collect());
                    self.filter = None;
                    self.at_cast += 1;
                    self.stage = if self.at_cast < self.casts.len() { Stage::Shift } else { Stage::Compose };
                }
                covered
            }
            Stage::Compose => {
                if self.under.is_empty() {
                    self.under = vec![0; count * 4];
                    if self.atop() {
                        self.over = vec![0; count * 4];
                    }
                }
                let outline = self.outline;
                let tint = [outline[0], outline[1], outline[2]];
                let [frame_x, frame_y, inner @ ..] = self.frame;
                for x in 0..width {
                    let at = line * width + x;
                    let shade = |index: usize| (f64::from(self.drawn[index][at]) / 255.0 * self.casts[index].effect.gain()).min(1.0) * self.casts[index].opacity;
                    let mut under = [0.0; 4];
                    let mut over = [0.0; 4];
                    for (index, cast) in self.casts.iter().enumerate().filter(|(_, cast)| !cast.effect.inside()) {
                        lay(&mut under, cast.color, shade(index));
                    }
                    lay(&mut under, tint, self.cover[0][at] * outline[3]);
                    if let Some(ramp) = self.ramp {
                        let [dx, dy] = ramp.direction;
                        let span = inner[0] * dx.abs() + inner[1] * dy.abs();
                        let from_centre = (x as f64 + 0.5 - pad as f64 - frame_x - inner[0] / 2.0) * dx + (line as f64 + 0.5 - pad as f64 - frame_y - inner[1] / 2.0) * dy;
                        let t = (from_centre / span.max(1.0) + 0.5).clamp(0.0, 1.0);
                        let mixed: [f64; 4] = std::array::from_fn(|c| ramp.from[c] + (ramp.to[c] - ramp.from[c]) * t);
                        lay(&mut over, [mixed[0], mixed[1], mixed[2]], mixed[3]);
                    }
                    if let Some(flat) = self.flat {
                        lay(&mut over, [flat[0], flat[1], flat[2]], flat[3]);
                    }
                    for (index, cast) in self.casts.iter().enumerate().filter(|(_, cast)| cast.effect.inside()) {
                        lay(&mut over, cast.color, shade(index));
                    }
                    lay(&mut over, tint, self.cover[1][at] * outline[3]);
                    for (plane, color) in [(&mut self.under, under), (&mut self.over, over)] {
                        if color[3] > 0.0 {
                            for channel in 0..4 {
                                plane[at * 4 + channel] = byte(color[channel]);
                            }
                        }
                    }
                }
                self.next_line(height, Stage::Done);
                width
            }
            Stage::Done => 0,
        };
        self.completed += covered;
        Ok(covered)
    }
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
enum Current {
    Render { job: Box<RasterStackJob>, parent: [f64; 6], stamp: Stamp },
    Compare { content: RasterImage, compare: Compare, parent: [f64; 6], origin: [f64; 2], stamp: Stamp },
    Paint { paint: Box<Paint>, parent: [f64; 6], origin: [f64; 2], stamp: Stamp },
}

/// 💄️ Rewrites a stack so the shared compositor paints its layer styles. Read the finished stack with [`Self::take_input`].
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct StyledStackJob {
    cache: StyleCache,
    input: RasterStackInput,
    styles: BTreeMap<String, LayerStyle>,
    order: Vec<String>,
    at: usize,
    anchor: Option<[f64; 2]>,
    current: Option<Current>,
    cancelled: bool,
    failed: Option<PixelEditError>,
}

const IDENTITY: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

fn matrix(value: RasterStackTransform) -> [f64; 6] {
    [value.a, value.b, value.c, value.d, value.x, value.y]
}

fn transform(value: [f64; 6]) -> RasterStackTransform {
    RasterStackTransform { a: value[0], b: value[1], c: value[2], d: value[3], x: value[4], y: value[5] }
}

/// 📋️ Styled visible layers, children before their group, so a group is rendered with the styles inside it.
fn plan(layers: &[RasterStackLayer], styles: &BTreeMap<String, LayerStyle>, order: &mut Vec<String>, depth: usize) {
    for layer in layers.iter().filter(|layer| layer.visible) {
        match &layer.content {
            RasterStackContent::Group(children) if depth < 32 => plan(children, styles, order, depth + 1),
            RasterStackContent::Group(_) | RasterStackContent::Pixel { .. } => {}
            _ => continue,
        }
        let masking = matches!(layer.blend_mode, CompositeBlend::MaskAlpha | CompositeBlend::MaskLuminance);
        if !masking && styles.get(&layer.id).is_some_and(|style| !style.is_empty()) {
            order.push(layer.id.clone());
        }
    }
}

fn locate(layers: &[RasterStackLayer], id: &str, world: [f64; 6], path: &mut Vec<usize>) -> Option<[f64; 6]> {
    for (index, layer) in layers.iter().enumerate() {
        path.push(index);
        if layer.id == id {
            return Some(world);
        }
        if let RasterStackContent::Group(children) = &layer.content {
            if let Some(found) = locate(children, id, multiply(world, matrix(layer.transform)), path) {
                return Some(found);
            }
        }
        path.pop();
    }
    None
}

fn level<'a>(mut layers: &'a mut Vec<RasterStackLayer>, path: &[usize]) -> Option<&'a mut Vec<RasterStackLayer>> {
    for index in path {
        layers = match &mut layers.get_mut(*index)?.content {
            RasterStackContent::Group(children) => children,
            _ => return None,
        };
    }
    Some(layers)
}

fn keys<'a>(layer: &'a RasterStackLayer, found: &mut Vec<&'a str>) {
    found.extend(layer.mask.as_ref().filter(|mask| mask.enabled).and_then(|mask| mask.image_key.as_deref()));
    match &layer.content {
        RasterStackContent::Pixel { image_key, .. } => found.extend(image_key.as_deref()),
        RasterStackContent::Group(children) => children.iter().for_each(|child| keys(child, found)),
        _ => {}
    }
}

fn group(id: String, transform: RasterStackTransform, children: Vec<RasterStackLayer>) -> RasterStackLayer {
    RasterStackLayer { id, visible: true, clipping: false, opacity: 1.0, blend_mode: CompositeBlend::Normal, transform, mask: None, content: RasterStackContent::Group(children) }
}

impl StyledStackJob {
    /// 📥️ `styles` is keyed by layer id; `anchor` is the pixel grid the final composite samples on, its frame origin or anchor.
    pub fn new(input: RasterStackInput, styles: BTreeMap<String, LayerStyle>, anchor: Option<[f64; 2]>) -> Self {
        let mut order = Vec::new();
        plan(&input.layers, &styles, &mut order, 0);
        Self { cache: StyleCache::default(), input, styles, order, at: 0, anchor, current: None, cancelled: false, failed: None }
    }

    /// ♻️ Renders with the planes an earlier composite left in `cache`.
    pub fn reusing(mut self, mut cache: StyleCache) -> Self {
        cache.entries.retain(|id, _| self.styles.contains_key(id));
        self.cache = cache;
        self
    }

    /// 📤️ Moves the rendered layers out for the next composite, finished ones also after a cancel or a failure.
    pub fn take_cache(&mut self) -> StyleCache {
        std::mem::take(&mut self.cache)
    }

    pub fn done(&self) -> bool {
        !self.cancelled && self.failed.is_none() && self.at == self.order.len()
    }

    /// 📊️ A thousand steps per styled layer: half for its own rendering, half for its planes.
    pub fn progress(&self) -> PixelProgress {
        let share = |progress: PixelProgress| 499 * progress.completed.min(progress.total) / progress.total.max(1);
        let part = match &self.current {
            Some(Current::Render { job, .. }) => share(job.progress()),
            Some(Current::Compare { content, compare, .. }) => 499 + compare.rows() / (content.height as usize).max(1),
            Some(Current::Paint { paint, .. }) => {
                let (painted, tiles) = paint.tiles();
                500 + 499 * painted.min(tiles) / tiles.max(1)
            }
            None => 0,
        };
        PixelProgress { completed: self.at * 1000 + part, total: self.order.len() * 1000, done: self.done() }
    }

    /// 🛑️ Releases every intermediate buffer; later calls answer [`PixelEditError::Cancelled`].
    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.current = None;
    }

    /// ⏳️ Advances by about `budget` pixels.
    pub fn advance(&mut self, budget: usize) -> Result<PixelProgress, PixelEditError> {
        if self.cancelled {
            return Err(PixelEditError::Cancelled);
        }
        if let Some(error) = &self.failed {
            return Err(error.clone());
        }
        let mut spent = 0;
        while spent < budget && self.at < self.order.len() {
            match self.step((budget - spent).clamp(1, TURN)) {
                Ok(covered) => spent += covered.max(1),
                Err(error) => {
                    self.current = None;
                    self.failed = Some(error.clone());
                    return Err(error);
                }
            }
        }
        Ok(self.progress())
    }

    /// 📤️ Moves the rewritten stack out once.
    pub fn take_input(&mut self) -> Result<RasterStackInput, PixelEditError> {
        if !self.done() {
            return Err(PixelEditError::Incomplete);
        }
        Ok(RasterStackInput { layers: std::mem::take(&mut self.input.layers), images: std::mem::take(&mut self.input.images) })
    }

    fn step(&mut self, budget: usize) -> Result<usize, PixelEditError> {
        let id = self.order[self.at].clone();
        match self.current.take() {
            None => {
                let mut path = Vec::new();
                let parent = locate(&self.input.layers, &id, IDENTITY, &mut path).ok_or(PixelEditError::Invalid("Styled layer is missing"))?;
                let index = path.pop().ok_or(PixelEditError::Invalid("Styled layer is missing"))?;
                let mut own = level(&mut self.input.layers, &path).and_then(|layers| layers.get(index).cloned()).ok_or(PixelEditError::Invalid("Styled layer is missing"))?;
                own.visible = true;
                own.clipping = false;
                own.opacity = 1.0;
                own.blend_mode = CompositeBlend::Normal;
                let mut wanted = Vec::new();
                keys(&own, &mut wanted);
                let images = self.input.images.iter().filter(|(key, _)| wanted.contains(&key.as_str())).cloned().collect();
                let layers = vec![group("\u{1}style-frame".into(), transform(parent), vec![own])];
                let stamp = Stamp { anchor: self.anchor, layers: layers.clone(), images };
                let style = self.styles.get(&id).ok_or(PixelEditError::Invalid("Layer style is missing"))?;
                if let Some(held) = self.cache.entries.get(&id).filter(|held| held.style == *style && held.stamp.same(&stamp)) {
                    let (origin, content, under, over, pad) = (held.origin, held.content.clone(), held.under.clone(), held.over.clone(), held.pad);
                    self.replace(&id, parent, origin, content, under, over, pad)?;
                    self.at += 1;
                    return Ok(1);
                }
                let mut job = RasterStackJob::new(RasterStackInput { layers, images: stamp.images.clone() });
                if let Some(anchor) = self.anchor {
                    job.anchor(anchor);
                }
                self.current = Some(Current::Render { job: Box::new(job), parent, stamp });
                Ok(1)
            }
            Some(Current::Render { mut job, parent, stamp }) => {
                let progress = job.advance(budget, &mut RetainedWorkLedger::new(STOCK), &mut None)?;
                let covered = job.last_turn_work() as usize;
                if !progress.done {
                    self.current = Some(Current::Render { job, parent, stamp });
                    return Ok(covered);
                }
                let result = (*job).into_result(&mut BlockingTurns::new(65536))?;
                if result.empty || result.image.pixels.chunks_exact(4).all(|pixel| pixel[3] == 0) {
                    self.cache.entries.remove(&id);
                    self.at += 1;
                    return Ok(covered);
                }
                let (content, origin) = (result.image, result.origin);
                let style = self.styles.get(&id).ok_or(PixelEditError::Invalid("Layer style is missing"))?;
                let comparable = self.cache.entries.get(&id).is_some_and(|held| held.style == *style && held.origin == origin && held.content.width == content.width && held.content.height == content.height);
                self.current = Some(if comparable {
                    Current::Compare { content, compare: Compare::new(), parent, origin, stamp }
                } else {
                    Current::Paint { paint: Box::new(Paint::new(content, style, None, [0; 4])?), parent, origin, stamp }
                });
                Ok(covered)
            }
            Some(Current::Compare { content, mut compare, parent, origin, stamp }) => {
                let width = content.width as usize;
                let held = self.cache.entries.get(&id).ok_or(PixelEditError::Invalid("Cached layer style is missing"))?;
                let Some(dirty) = compare.step(&held.content, &content) else {
                    self.current = Some(Current::Compare { content, compare, parent, origin, stamp });
                    return Ok(width);
                };
                let (under, over, pad) = (held.under.clone(), held.over.clone(), held.pad);
                match dirty {
                    Some(dirty) => {
                        let style = self.styles.get(&id).ok_or(PixelEditError::Invalid("Layer style is missing"))?;
                        self.current = Some(Current::Paint { paint: Box::new(Paint::new(content, style, Some((under, over)), dirty)?), parent, origin, stamp });
                    }
                    None => {
                        let content = held.content.clone();
                        self.keep(&id, stamp, origin, content.clone(), under.clone(), over.clone(), pad)?;
                        self.replace(&id, parent, origin, content, under, over, pad)?;
                        self.at += 1;
                    }
                }
                Ok(width)
            }
            Some(Current::Paint { mut paint, parent, origin, stamp }) => {
                let style = self.styles.get(&id).ok_or(PixelEditError::Invalid("Layer style is missing"))?;
                let covered = paint.step(style, budget)?;
                if !paint.done() {
                    self.current = Some(Current::Paint { paint, parent, origin, stamp });
                    return Ok(covered);
                }
                let pad = paint.pad as u32;
                let (content, under, over) = (*paint).finish();
                let lease = |image| RasterLease(Arc::new(image));
                let (content, under, over) = (lease(content), lease(under), over.map(lease));
                self.keep(&id, stamp, origin, content.clone(), under.clone(), over.clone(), pad)?;
                self.replace(&id, parent, origin, content, under, over, pad)?;
                self.at += 1;
                Ok(covered)
            }
        }
    }

    #[expect(clippy::too_many_arguments, reason = "The fields of one cache entry.")]
    fn keep(&mut self, id: &str, stamp: Stamp, origin: [f64; 2], content: RasterLease, under: RasterLease, over: Option<RasterLease>, pad: u32) -> Result<(), PixelEditError> {
        let style = self.styles.get(id).ok_or(PixelEditError::Invalid("Layer style is missing"))?.clone();
        self.cache.entries.insert(id.to_owned(), Cached { stamp, style, origin, content, under, over, pad });
        Ok(())
    }

    #[expect(clippy::too_many_arguments, reason = "The placement and the three planes of one layer.")]
    fn replace(&mut self, id: &str, parent: [f64; 6], origin: [f64; 2], content: RasterLease, under: RasterLease, over: Option<RasterLease>, pad: u32) -> Result<(), PixelEditError> {
        let back = inverse(parent)?;
        let pad = f64::from(pad);
        let images = &mut self.input.images;
        let mut plane = |part: &str, image: RasterLease, corner: [f64; 2], clipping: bool| {
            let key = format!("\u{1}style:{id}:{part}");
            let center = [corner[0] + f64::from(image.width) / 2.0, corner[1] + f64::from(image.height) / 2.0];
            images.push((key.clone(), RasterSourceLease::Contiguous(image)));
            RasterStackLayer { id: key.clone(), visible: true, clipping, opacity: 1.0, blend_mode: CompositeBlend::Normal, transform: transform(multiply(back, [1.0, 0.0, 0.0, 1.0, center[0], center[1]])), mask: None, content: RasterStackContent::Pixel { width: None, height: None, image_key: Some(key) } }
        };
        let outer = [origin[0] - pad, origin[1] - pad];
        let mut children = vec![plane("under", under, outer, false), plane("content", content, origin, false)];
        let over = over.map(|image| plane("over", image, outer, true));
        let mut path = Vec::new();
        locate(&self.input.layers, id, IDENTITY, &mut path).ok_or(PixelEditError::Invalid("Styled layer is missing"))?;
        let index = path.pop().ok_or(PixelEditError::Invalid("Styled layer is missing"))?;
        let siblings = level(&mut self.input.layers, &path).ok_or(PixelEditError::Invalid("Styled layer is missing"))?;
        let layer = siblings.remove(index);
        if !layer.clipping {
            let clipped = siblings[index..].iter().take_while(|next| next.clipping).count();
            children.extend(siblings.drain(index..index + clipped));
        }
        children.extend(over);
        let mut styled = group(layer.id, transform(IDENTITY), children);
        styled.visible = layer.visible;
        styled.clipping = layer.clipping;
        styled.opacity = layer.opacity;
        styled.blend_mode = layer.blend_mode;
        siblings.insert(index, styled);
        Ok(())
    }
}

/// 🧱️ Applies the styles of a stack to completion at a blocking edge such as export.
pub fn styled_input(input: RasterStackInput, styles: BTreeMap<String, LayerStyle>, anchor: Option<[f64; 2]>) -> Result<RasterStackInput, PixelEditError> {
    let mut job = StyledStackJob::new(input, styles, anchor);
    while !job.advance(TURN)?.done {}
    job.take_input()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
