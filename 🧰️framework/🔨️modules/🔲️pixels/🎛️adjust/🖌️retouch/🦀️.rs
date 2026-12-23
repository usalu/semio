//! 🖌️ Retouch brushes. Clone, heal, dodge and burn keep the strongest coverage any stamp lays on a pixel and read the
//! original pixels only, so windows and stamp order do not matter. A smudge is sequential: each stamp drags what the
//! previous position held, one stamp per step.
use crate::fixed::{floor_div, luma, root, round_div, FULL};
use crate::heal::{brush_reach, cut, heal_radius, Tone};
use crate::job::check_window;
use crate::schema::{AdjustError, Retouch, Stroke, TonalRange, MAXIMUM_DABS, MAXIMUM_STROKE_POINTS};
use semio_framework_pixels_tiles::{Progress, Rect, MAXIMUM_SIDE};

type Dab = [i64; 2];

/// 🔘️ The stamp centres of a stroke in sixteenths of a pixel: one at the first point, then every `max(1 px, size / 8)`
/// along the path.
pub fn stroke_dabs(stroke: &Stroke) -> Result<Vec<[i64; 2]>, AdjustError> {
    if stroke.points.is_empty() || stroke.points.len() > MAXIMUM_STROKE_POINTS {
        return Err(AdjustError::Parameter("A stroke takes 1 to 8192 points"));
    }
    if !stroke.points.iter().flatten().all(|v| (-524_288..=524_287).contains(v)) {
        return Err(AdjustError::Parameter("Stroke point out of range"));
    }
    if !(16..=16_384).contains(&stroke.size) {
        return Err(AdjustError::Parameter("Brush size out of range"));
    }
    let mut trail = DabTrail::new(stroke.size);
    let mut dabs = Vec::new();
    for point in &stroke.points {
        trail.extend(point.map(i64::from), &mut dabs)?;
    }
    Ok(dabs)
}

/// 🐾️ The stamp walk one point at a time: the stamps of a longer stroke start with those of every prefix.
#[derive(Clone, Debug)]
pub(crate) struct DabTrail {
    spacing: i64,
    carry: i64,
    last: Option<Dab>,
}

impl DabTrail {
    pub(crate) fn new(size: u32) -> Self {
        Self { spacing: i64::from(size / 8).max(16), carry: 0, last: None }
    }

    /// 👣️ Appends the stamps `to` adds to `dabs`.
    pub(crate) fn extend(&mut self, to: Dab, dabs: &mut Vec<Dab>) -> Result<(), AdjustError> {
        let Some(from) = self.last.replace(to) else {
            dabs.push(to);
            return Ok(());
        };
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let length = root(dx * dx + dy * dy);
        let mut position = self.spacing - self.carry;
        while position <= length {
            if dabs.len() >= MAXIMUM_DABS {
                return Err(AdjustError::Parameter("The stroke is too long for its brush size"));
            }
            dabs.push([from[0] + round_div(dx * position, length), from[1] + round_div(dy * position, length)]);
            position += self.spacing;
        }
        self.carry = length - (position - self.spacing);
        Ok(())
    }
}

fn dab_box(dab: Dab, size: u32, width: u32, height: u32) -> Option<Rect> {
    let half = (i64::from(size) + 1) / 2;
    let left = floor_div(dab[0] - half - 8 + 15, 16).max(0);
    let right = floor_div(dab[0] + half - 8, 16).min(i64::from(width) - 1);
    let top = floor_div(dab[1] - half - 8 + 15, 16).max(0);
    let bottom = floor_div(dab[1] + half - 8, 16).min(i64::from(height) - 1);
    (left <= right && top <= bottom).then(|| Rect { x: left as u32, y: top as u32, width: (right - left + 1) as u32, height: (bottom - top + 1) as u32 })
}

fn intersect(a: Rect, b: Rect) -> Option<Rect> {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let (right, bottom) = ((a.x + a.width).min(b.x + b.width), (a.y + a.height).min(b.y + b.height));
    (right > x && bottom > y).then(|| Rect { x, y, width: right - x, height: bottom - y })
}

pub(crate) fn union(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    Rect { x, y, width: (a.x + a.width).max(b.x + b.width) - x, height: (a.y + a.height).max(b.y + b.height) - y }
}

fn dab_coverage(dab: Dab, size: u32, hardness: u8, x: u32, y: u32) -> i64 {
    let px = 16 * i64::from(x) + 8 - dab[0];
    let py = 16 * i64::from(y) + 8 - dab[1];
    let distance = root((px * px + py * py) * 256);
    let radius = i64::from(size) * 8;
    let core = radius * i64::from(hardness) / 255;
    if distance > radius {
        0
    } else if distance <= core {
        255
    } else {
        round_div(255 * (radius - distance), radius - core)
    }
}

/// 📏️ Every pixel of a `width` by `height` image that the stroke can change.
pub fn stroke_region(stroke: &Stroke, width: u32, height: u32) -> Result<Option<Rect>, AdjustError> {
    Ok(stroke_dabs(stroke)?.into_iter().filter_map(|dab| dab_box(dab, stroke.size, width, height)).reduce(union))
}

fn blend_pixel(pixels: &mut [u8], at: usize, source: &[u8], from: usize, weight: i64) {
    if weight == 0 {
        return;
    }
    let own = i64::from(pixels[at + 3]) * (FULL - weight);
    let other = i64::from(source[from + 3]) * weight;
    let total = own + other;
    let alpha = round_div(total, FULL);
    for c in 0..3 {
        pixels[at + c] = if alpha == 0 { 0 } else { round_div(i64::from(pixels[at + c]) * own + i64::from(source[from + c]) * other, total) as u8 };
    }
    pixels[at + 3] = alpha as u8;
}

/// 📤️ Where a clone reads for `rect`: the moved rectangle as `[x, y, width, height]`, which may leave the image; samples
/// outside it are never used.
pub fn clone_source(rect: Rect, offset: [i32; 2]) -> [i64; 4] {
    [i64::from(rect.x) + i64::from(offset[0]), i64::from(rect.y) + i64::from(offset[1]), rect.width.into(), rect.height.into()]
}

/// 🪟️ The samples one brush job works on: `rect` is what it changes, `pixels` are the original samples of its
/// [`brush_reach`] (which is `rect` itself except for a heal), `source` for a clone or heal those of [`clone_source`] of
/// that reach, and `selection` the coverage of `rect` when a selection clips the stroke.
pub struct BrushWindow {
    pub rect: Rect,
    pub pixels: Vec<u8>,
    pub source: Option<Vec<u8>>,
    pub selection: Option<Vec<u8>>,
}

/// 🖌️ Clone, heal, dodge or burn over one window: first one stamp after another into a coverage maximum, then bounded pixel
/// steps. Dropping the job cancels it.
pub struct BrushJob {
    retouch: Retouch,
    size: u32,
    hardness: u8,
    strength: u8,
    width: u32,
    height: u32,
    rect: Rect,
    pixels: Vec<u8>,
    original: Vec<u8>,
    source: Option<Vec<u8>>,
    selection: Option<Vec<u8>>,
    dabs: Vec<Dab>,
    mask: Vec<u8>,
    tone: Option<Tone>,
    dab: usize,
    at: usize,
}

impl BrushJob {
    /// 🚦️ A brush over `window` of a `width` by `height` image.
    pub fn new(retouch: Retouch, stroke: &Stroke, (width, height): (u32, u32), window: BrushWindow) -> Result<Self, AdjustError> {
        let BrushWindow { rect, mut pixels, source, selection } = window;
        let mut tone = None;
        if let Retouch::Heal { offset } = retouch {
            check_window(rect, &vec![0; rect.width as usize * rect.height as usize * 4], None)?;
            if rect.x + rect.width > width || rect.y + rect.height > height {
                return Err(AdjustError::Region);
            }
            let reach = brush_reach(retouch, stroke.size, (width, height), rect);
            check_window(reach, &pixels, None)?;
            if source.as_ref().is_none_or(|source| source.len() != pixels.len()) {
                return Err(AdjustError::Samples);
            }
            let own = cut(&pixels, reach, rect);
            tone = Some(Tone::new(offset, heal_radius(stroke.size), reach, std::mem::replace(&mut pixels, own), (width, height)));
        }
        let total = check_window(rect, &pixels, selection.as_deref())?;
        match retouch {
            Retouch::Smudge => return Err(AdjustError::Parameter("A smudge runs as SmudgeStroke")),
            Retouch::Clone { offset } | Retouch::Heal { offset } => {
                if offset.iter().any(|v| v.unsigned_abs() > MAXIMUM_SIDE) {
                    return Err(AdjustError::Parameter("Source offset out of range"));
                }
                if matches!(retouch, Retouch::Clone { .. }) && source.as_ref().is_none_or(|source| source.len() != pixels.len()) {
                    return Err(AdjustError::Samples);
                }
            }
            Retouch::Dodge { .. } | Retouch::Burn { .. } => {}
        }
        let dabs = stroke_dabs(stroke)?;
        let original = pixels.clone();
        Ok(Self { retouch, size: stroke.size, hardness: stroke.hardness, strength: stroke.strength, width, height, rect, pixels, original, source, selection, dabs, mask: vec![0; total], tone, dab: 0, at: 0 })
    }

    fn stamp(&mut self, dab: Dab) -> usize {
        let Some(area) = dab_box(dab, self.size, self.width, self.height).and_then(|area| intersect(area, self.rect)) else { return 1 };
        for y in area.y..area.y + area.height {
            for x in area.x..area.x + area.width {
                let at = (y - self.rect.y) as usize * self.rect.width as usize + (x - self.rect.x) as usize;
                self.mask[at] = self.mask[at].max(dab_coverage(dab, self.size, self.hardness, x, y) as u8);
            }
        }
        area.width as usize * area.height as usize
    }

    fn paint(&mut self, at: usize, healing: Option<&mut (Tone, Vec<u8>)>) {
        let coverage = i64::from(self.mask[at]);
        if coverage == 0 {
            return;
        }
        let selected = self.selection.as_ref().map_or(255, |selection| i64::from(selection[at]));
        let weight = round_div(coverage * i64::from(self.strength) * selected, 255);
        let index = at * 4;
        let (range, dodge) = match self.retouch {
            Retouch::Smudge => return,
            Retouch::Clone { offset } => {
                let width = self.rect.width as usize;
                let x = i64::from(self.rect.x) + (at % width) as i64 + i64::from(offset[0]);
                let y = i64::from(self.rect.y) + (at / width) as i64 + i64::from(offset[1]);
                if let Some(source) = &self.source {
                    if x >= 0 && y >= 0 && x < i64::from(self.width) && y < i64::from(self.height) {
                        blend_pixel(&mut self.pixels, index, source, index, weight);
                    }
                }
                return;
            }
            Retouch::Heal { .. } => {
                let width = self.rect.width as usize;
                let (x, y) = (self.rect.x + (at % width) as u32, self.rect.y + (at / width) as u32);
                let healed = match healing {
                    Some((tone, source)) => tone.heal(source, x, y),
                    None => match (self.tone.as_mut(), self.source.as_deref()) {
                        (Some(tone), Some(source)) => tone.heal(source, x, y),
                        _ => None,
                    },
                };
                if let Some(healed) = healed {
                    blend_pixel(&mut self.pixels, index, &healed, 0, weight);
                }
                return;
            }
            Retouch::Dodge { range } => (range, true),
            Retouch::Burn { range } => (range, false),
        };
        let tone = round_div(luma(self.pixels[index], self.pixels[index + 1], self.pixels[index + 2]), 10_000);
        let share = match range {
            TonalRange::Shadows => round_div((255 - tone) * (255 - tone), 255),
            TonalRange::Highlights => round_div(tone * tone, 255),
            TonalRange::Midtones => round_div(4 * tone * (255 - tone), 255),
            TonalRange::All => 255,
        };
        for c in 0..3 {
            let v = i64::from(self.pixels[index + c]);
            let next = if dodge { v + round_div((255 - v) * weight * share, FULL * 255) } else { v - round_div(v * weight * share, FULL * 255) };
            self.pixels[index + c] = next as u8;
        }
    }

    /// 👣️ Stamps one further dab of a stroke in flight and repaints from the original pixels what it raised, for a job over
    /// the whole image: the samples then equal those of a job over every dab stamped so far. A heal reads only the
    /// surroundings of the stamp. `None` when it raised nothing.
    pub(crate) fn extend(&mut self, dab: Dab) -> Option<Rect> {
        let area = dab_box(dab, self.size, self.width, self.height).and_then(|area| intersect(area, self.rect))?;
        let mut healing = match (self.retouch, self.source.as_deref()) {
            (Retouch::Heal { offset }, Some(source)) => {
                let reach = brush_reach(self.retouch, self.size, (self.width, self.height), area);
                Some((Tone::new(offset, heal_radius(self.size), reach, cut(&self.original, self.rect, reach), (self.width, self.height)), cut(source, self.rect, reach)))
            }
            _ => None,
        };
        let mut changed: Option<Rect> = None;
        for y in area.y..area.y + area.height {
            for x in area.x..area.x + area.width {
                let at = (y - self.rect.y) as usize * self.rect.width as usize + (x - self.rect.x) as usize;
                let coverage = dab_coverage(dab, self.size, self.hardness, x, y) as u8;
                if coverage <= self.mask[at] {
                    continue;
                }
                self.mask[at] = coverage;
                self.pixels[at * 4..at * 4 + 4].copy_from_slice(&self.original[at * 4..at * 4 + 4]);
                self.paint(at, healing.as_mut());
                let pixel = Rect { x, y, width: 1, height: 1 };
                changed = Some(changed.map_or(pixel, |rect| union(rect, pixel)));
            }
        }
        changed
    }

    /// 🪟️ The samples as painted so far.
    pub(crate) fn current(&self) -> &[u8] {
        &self.pixels
    }

    /// ⏱️ Stamps or paints about `maximum_pixels` further pixels.
    pub fn advance(&mut self, maximum_pixels: usize) -> Progress {
        let total = self.mask.len();
        if self.dab < self.dabs.len() {
            let mut spent = 0;
            while self.dab < self.dabs.len() && spent < maximum_pixels.max(1) {
                spent += self.stamp(self.dabs[self.dab]);
                self.dab += 1;
            }
        } else {
            let end = total.min(self.at.saturating_add(maximum_pixels.max(1)));
            for at in self.at..end {
                self.paint(at, None);
            }
            self.at = end;
        }
        Progress { completed: self.dab + self.at, total: self.dabs.len() + total, done: self.dab == self.dabs.len() && self.at == total }
    }

    /// 📤️ The changed samples of a finished job.
    pub fn into_result(self) -> Result<Vec<u8>, AdjustError> {
        if self.dab == self.dabs.len() && self.at == self.mask.len() {
            Ok(self.pixels)
        } else {
            Err(AdjustError::Unfinished)
        }
    }
}

/// 🫳️ A smudge stroke. One stamp is one step: read the step's window from the current pixels, apply, write it back, then
/// ask for the next. Stopping between steps cancels it.
pub struct SmudgeStroke {
    dabs: Vec<Dab>,
    size: u32,
    hardness: u8,
    strength: u8,
    width: u32,
    height: u32,
}

impl SmudgeStroke {
    /// 🚦️ Checks the stroke and lays its stamps.
    pub fn new(stroke: &Stroke, (width, height): (u32, u32)) -> Result<Self, AdjustError> {
        Ok(Self { dabs: stroke_dabs(stroke)?, size: stroke.size, hardness: stroke.hardness, strength: stroke.strength, width, height })
    }

    /// ➕️ The next stamp of a stroke in flight.
    pub(crate) fn follow(&mut self, dab: Dab) {
        self.dabs.push(dab);
    }

    /// 🔢️ How many steps the stroke takes.
    pub fn steps(&self) -> usize {
        self.dabs.len() - 1
    }

    fn offset(&self, step: usize) -> [i64; 2] {
        [round_div(self.dabs[step + 1][0], 16) - round_div(self.dabs[step][0], 16), round_div(self.dabs[step + 1][1], 16) - round_div(self.dabs[step][1], 16)]
    }

    /// 🪟️ The pixels step `step` reads and writes, `None` when it changes nothing or there is no such step.
    pub fn window(&self, step: usize) -> Option<Rect> {
        if step >= self.steps() {
            return None;
        }
        let area = dab_box(self.dabs[step + 1], self.size, self.width, self.height)?;
        let [ox, oy] = self.offset(step);
        if ox == 0 && oy == 0 {
            return None;
        }
        let column = |x: u32| (i64::from(x) - ox).clamp(0, i64::from(self.width) - 1) as u32;
        let row = |y: u32| (i64::from(y) - oy).clamp(0, i64::from(self.height) - 1) as u32;
        let (left, right) = (column(area.x), column(area.x + area.width - 1));
        let (top, bottom) = (row(area.y), row(area.y + area.height - 1));
        Some(union(area, Rect { x: left, y: top, width: right - left + 1, height: bottom - top + 1 }))
    }

    /// ✍️ Applies step `step` to the samples of its [`Self::window`].
    pub fn apply(&self, step: usize, pixels: &mut [u8], selection: Option<&[u8]>) -> Result<(), AdjustError> {
        let Some(rect) = self.window(step) else { return Ok(()) };
        check_window(rect, pixels, selection)?;
        let before = pixels.to_vec();
        let dab = self.dabs[step + 1];
        let [ox, oy] = self.offset(step);
        let Some(area) = dab_box(dab, self.size, self.width, self.height) else { return Ok(()) };
        let stride = rect.width as usize;
        for y in area.y..area.y + area.height {
            for x in area.x..area.x + area.width {
                let at = (y - rect.y) as usize * stride + (x - rect.x) as usize;
                let sx = (i64::from(x) - ox).clamp(0, i64::from(self.width) - 1);
                let sy = (i64::from(y) - oy).clamp(0, i64::from(self.height) - 1);
                let from = (sy - i64::from(rect.y)) as usize * stride + (sx - i64::from(rect.x)) as usize;
                let selected = selection.map_or(255, |selection| i64::from(selection[at]));
                let weight = round_div(dab_coverage(dab, self.size, self.hardness, x, y) * i64::from(self.strength) * selected, 255);
                blend_pixel(pixels, at * 4, &before, from * 4, weight);
            }
        }
        Ok(())
    }
}
