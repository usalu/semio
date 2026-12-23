//! 🖌️ Owned paint records of a placed drawing, and the outline geometry formats without native strokes or clips need.

use semio_s_artifact_layout_card::drawing::{apply, rectangle};
use semio_s_artifact_layout_card::*;
use std::f64::consts::TAU;

/// 🧱️ What one primitive paints.
#[derive(Clone, Debug, PartialEq)]
pub enum CardShape {
    Path(CardPath),
    Image(CardImage),
    /// 🫧️ Starts a group whose picture up to the matching `Close` fades by this alpha as one unit.
    Open(f32),
    Close,
}

/// ✂️ One clip outline in the target space.
#[derive(Clone, Debug, PartialEq)]
pub struct CardClipPaint {
    pub segments: Vec<CardSegment>,
    pub even_odd: bool,
}

/// 🎨️ One primitive with its full map and every clip that bounds it, outermost first.
#[derive(Clone, Debug, PartialEq)]
pub struct CardPaint {
    pub shape: CardShape,
    pub map: CardAffine,
    pub clips: Vec<CardClipPaint>,
}

/// 🧮️ The owned primitives of `drawing` placed by `map`, in paint order.
pub fn paints(drawing: &CardDrawing, map: &CardAffine) -> Vec<CardPaint> {
    flatten(drawing, map).into_iter().map(|primitive| {
        let (shape, map, clip) = match primitive {
            CardPrimitive::Path { path, map, clip } => (CardShape::Path(path.clone()), map, clip),
            CardPrimitive::Image { image, map, clip } => (CardShape::Image(image.clone()), map, clip),
            CardPrimitive::Open { alpha } => (CardShape::Open(alpha), IDENTITY, None),
            CardPrimitive::Close => (CardShape::Close, IDENTITY, None),
        };
        let mut clips = Vec::new();
        let mut next = clip.as_deref();
        while let Some(clip) = next {
            clips.push(CardClipPaint { segments: clip.segments.clone(), even_odd: clip.rule == CardRule::EvenOdd });
            next = clip.parent.as_deref();
        }
        clips.reverse();
        CardPaint { shape, map, clips }
    }).collect()
}

/// 🖼️ The map that takes the unit rectangle at the origin of an image of `size` to the target space.
pub fn image_map(map: &CardAffine, image: &CardImage) -> CardAffine {
    semio_s_artifact_layout_card::drawing::compose(map, &[1.0, 0.0, 0.0, 1.0, image.at[0], image.at[1]])
}

/// 〰️ One flattened contour.
#[derive(Clone, Debug, PartialEq)]
pub struct CardLine {
    pub points: Vec<CardPoint>,
    pub closed: bool,
}

/// 〰️ The contours of `segments` under `map`, curves cut into 24 pieces.
pub fn lines(segments: &[CardSegment], map: &CardAffine) -> Vec<CardLine> {
    const PIECES: u32 = 24;
    let mut out: Vec<CardLine> = Vec::new();
    let mut current = CardLine { points: Vec::new(), closed: false };
    let mut first = apply(map, [0.0, 0.0]);
    let mut finish = |current: &mut CardLine, closed| {
        if current.points.len() > 1 {
            out.push(CardLine { points: std::mem::take(&mut current.points), closed });
        }
        current.points.clear();
    };
    for segment in segments {
        let segment = segment.map(|point| apply(map, point));
        if current.points.is_empty() && !matches!(segment, CardSegment::Move { .. } | CardSegment::Close) {
            current.points.push(first);
        }
        let from = current.points.last().copied().unwrap_or(first);
        match segment {
            CardSegment::Move { to } => {
                finish(&mut current, false);
                current.points.push(to);
                first = to;
            }
            CardSegment::Line { to } => current.points.push(to),
            CardSegment::Quad { ctrl, to } => current.points.extend((1..=PIECES).map(|piece| {
                let t = f64::from(piece) / f64::from(PIECES);
                std::array::from_fn::<f64, 2, _>(|axis| (1.0 - t).powi(2) * from[axis] + 2.0 * (1.0 - t) * t * ctrl[axis] + t * t * to[axis])
            })),
            CardSegment::Cubic { ctrl1, ctrl2, to } => current.points.extend((1..=PIECES).map(|piece| {
                let t = f64::from(piece) / f64::from(PIECES);
                std::array::from_fn::<f64, 2, _>(|axis| (1.0 - t).powi(3) * from[axis] + 3.0 * (1.0 - t).powi(2) * t * ctrl1[axis] + 3.0 * (1.0 - t) * t * t * ctrl2[axis] + t.powi(3) * to[axis])
            })),
            CardSegment::Close => finish(&mut current, true),
        }
    }
    finish(&mut current, false);
    out
}

fn distance(a: CardPoint, b: CardPoint) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn blend(a: CardPoint, b: CardPoint, t: f64) -> CardPoint {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// ╌️ The "on" stretches of the contours under a dash pattern; an empty or invalid pattern keeps them whole.
pub fn dashed(contours: Vec<CardLine>, dash: &[f64], offset: f64) -> Vec<CardLine> {
    let mut pattern = dash.to_vec();
    if pattern.len() % 2 == 1 {
        pattern.extend_from_slice(dash);
    }
    let period: f64 = pattern.iter().sum();
    if !(period > 1e-9 && period.is_finite()) || pattern.iter().any(|length| !(*length >= 0.0)) {
        return contours;
    }
    let mut out = Vec::new();
    for contour in contours {
        let mut points = contour.points;
        if contour.closed {
            points.push(points[0]);
        }
        let mut phase = if offset.is_finite() { offset.rem_euclid(period) } else { 0.0 };
        let mut index = 0;
        while phase >= pattern[index] && pattern[index] > 0.0 {
            phase -= pattern[index];
            index = (index + 1) % pattern.len();
        }
        let mut left = pattern[index] - phase;
        let mut run: Vec<CardPoint> = if index % 2 == 0 { vec![points[0]] } else { Vec::new() };
        for pair in points.windows(2) {
            let length = distance(pair[0], pair[1]);
            let mut at = 0.0;
            while length - at > left {
                at += left;
                let cut = blend(pair[0], pair[1], at / length);
                if index % 2 == 0 {
                    run.push(cut);
                    out.push(CardLine { points: std::mem::take(&mut run), closed: false });
                } else {
                    run = vec![cut];
                }
                index = (index + 1) % pattern.len();
                left = pattern[index];
            }
            left -= length - at;
            if index % 2 == 0 {
                run.push(pair[1]);
            }
        }
        if run.len() > 1 {
            out.push(CardLine { points: run, closed: false });
        }
    }
    out
}

fn contour(out: &mut Vec<CardSegment>, mut points: Vec<CardPoint>) {
    let area: f64 = points.iter().zip(points.iter().cycle().skip(1)).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum();
    if area < 0.0 {
        points.reverse();
    }
    out.extend(points.iter().enumerate().map(|(index, &to)| if index == 0 { CardSegment::Move { to } } else { CardSegment::Line { to } }));
    out.push(CardSegment::Close);
}

fn disc(out: &mut Vec<CardSegment>, at: CardPoint, radius: f64) {
    contour(out, (0..32).map(|step| {
        let (sin, cos) = (f64::from(step) / 32.0 * TAU).sin_cos();
        [at[0] + cos * radius, at[1] + sin * radius]
    }).collect());
}

/// 🖊️ The area a stroke covers, as contours of one orientation to be filled nonzero, in the path's local units.
pub fn stroke_outline(segments: &[CardSegment], stroke: &CardStroke) -> Vec<CardSegment> {
    let half = stroke.width * 0.5;
    let mut out = Vec::new();
    for mut line in dashed(lines(segments, &IDENTITY), &stroke.dash, stroke.dash_offset) {
        line.points.dedup_by(|a, b| distance(*a, *b) < 1e-9);
        if line.closed && line.points.len() > 1 && distance(line.points[0], line.points[line.points.len() - 1]) < 1e-9 {
            line.points.pop();
        }
        let count = line.points.len();
        if count < 2 {
            if stroke.cap == CardCap::Round && count == 1 {
                disc(&mut out, line.points[0], half);
            }
            continue;
        }
        let pieces = if line.closed { count } else { count - 1 };
        let direction = |index: usize| {
            let (a, b) = (line.points[index % count], line.points[(index + 1) % count]);
            let length = distance(a, b);
            [(b[0] - a[0]) / length, (b[1] - a[1]) / length]
        };
        for index in 0..pieces {
            let (mut a, mut b) = (line.points[index], line.points[(index + 1) % count]);
            let along = direction(index);
            if !line.closed && stroke.cap == CardCap::Square {
                if index == 0 {
                    a = [a[0] - along[0] * half, a[1] - along[1] * half];
                }
                if index + 1 == pieces {
                    b = [b[0] + along[0] * half, b[1] + along[1] * half];
                }
            }
            let normal = [-along[1] * half, along[0] * half];
            contour(&mut out, vec![[a[0] + normal[0], a[1] + normal[1]], [b[0] + normal[0], b[1] + normal[1]], [b[0] - normal[0], b[1] - normal[1]], [a[0] - normal[0], a[1] - normal[1]]]);
        }
        let joins = if line.closed { 0..count } else { 1..count - 1 };
        for index in joins {
            let at = line.points[index];
            let (before, after) = (direction((index + count - 1) % count), direction(index));
            let turn = before[0] * after[1] - before[1] * after[0];
            if stroke.join == CardJoin::Round {
                disc(&mut out, at, half);
                continue;
            }
            if turn.abs() < 1e-9 {
                continue;
            }
            let side = if turn > 0.0 { -half } else { half };
            let a = [at[0] - before[1] * side, at[1] + before[0] * side];
            let b = [at[0] - after[1] * side, at[1] + after[0] * side];
            let cosine = before[0] * after[0] + before[1] * after[1];
            let ratio = (2.0 / (1.0 + cosine).max(1e-12)).sqrt();
            if stroke.join == CardJoin::Miter && ratio <= stroke.miter_limit {
                let scale = 1.0 / (1.0 + cosine);
                let tip = [at[0] + (a[0] - at[0] + b[0] - at[0]) * scale, at[1] + (a[1] - at[1] + b[1] - at[1]) * scale];
                contour(&mut out, vec![at, a, tip, b]);
            } else {
                contour(&mut out, vec![at, a, b]);
            }
        }
        if !line.closed && stroke.cap == CardCap::Round {
            disc(&mut out, line.points[0], half);
            disc(&mut out, line.points[count - 1], half);
        }
    }
    out
}

fn inside(contours: &[CardLine], point: CardPoint, even_odd: bool) -> bool {
    let mut winding = 0i32;
    for line in contours {
        for (&a, &b) in line.points.iter().zip(line.points.iter().cycle().skip(1)) {
            if (a[1] <= point[1]) != (b[1] <= point[1]) && a[0] + (point[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) > point[0] {
                winding += if b[1] > a[1] { 1 } else { -1 };
            }
        }
    }
    if even_odd { winding % 2 != 0 } else { winding != 0 }
}

/// ✂️ The parts of the lines inside every clip.
pub fn clipped(contours: Vec<CardLine>, clips: &[CardClipPaint]) -> Vec<CardLine> {
    let mut contours = contours;
    for clip in clips {
        let bounds = lines(&clip.segments, &IDENTITY);
        let mut kept: Vec<CardLine> = Vec::new();
        for line in contours {
            let mut points = line.points;
            if line.closed {
                points.push(points[0]);
            }
            let start = kept.len();
            let (mut run, mut whole) = (Vec::new(), true);
            for pair in points.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let mut cuts = vec![0.0, 1.0];
                for edge in &bounds {
                    for (&c, &d) in edge.points.iter().zip(edge.points.iter().cycle().skip(1)) {
                        let (r, s) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
                        let cross = r[0] * s[1] - r[1] * s[0];
                        if cross.abs() > 1e-12 {
                            let t = ((c[0] - a[0]) * s[1] - (c[1] - a[1]) * s[0]) / cross;
                            let u = ((c[0] - a[0]) * r[1] - (c[1] - a[1]) * r[0]) / cross;
                            if t > 1e-9 && t < 1.0 - 1e-9 && (0.0..=1.0).contains(&u) {
                                cuts.push(t);
                            }
                        }
                    }
                }
                cuts.sort_by(f64::total_cmp);
                for span in cuts.windows(2) {
                    if inside(&bounds, blend(a, b, (span[0] + span[1]) * 0.5), clip.even_odd) {
                        if run.is_empty() {
                            run.push(blend(a, b, span[0]));
                        }
                        run.push(blend(a, b, span[1]));
                    } else {
                        whole = false;
                        if run.len() > 1 {
                            kept.push(CardLine { points: std::mem::take(&mut run), closed: false });
                        }
                        run.clear();
                    }
                }
            }
            if whole && line.closed && !run.is_empty() {
                run.pop();
                kept.push(CardLine { points: run, closed: true });
            } else if run.len() > 1 {
                kept.push(CardLine { points: run, closed: false });
            }
            debug_assert!(kept.len() >= start);
        }
        contours = kept;
    }
    contours
}

/// 📐️ The centre lines of a path primitive in the target space, for formats that carry only geometry: curves stay curves
/// unless a dash or a clip must be applied to them.
pub fn outlines(paint: &CardPaint) -> Vec<Vec<CardSegment>> {
    let CardShape::Path(path) = &paint.shape else { return Vec::new() };
    let dash = path.stroke.as_ref().filter(|stroke| !stroke.dash.is_empty() && path.fill.is_none_or(|fill| fill[3] <= 0.0));
    if paint.clips.is_empty() && dash.is_none() {
        return if path.segments.is_empty() { Vec::new() } else { vec![path.segments.iter().map(|segment| segment.map(|point| apply(&paint.map, point))).collect()] };
    }
    let mut contours = lines(&path.segments, &IDENTITY);
    if let Some(stroke) = dash {
        contours = dashed(contours, &stroke.dash, stroke.dash_offset);
    }
    for line in &mut contours {
        line.points.iter_mut().for_each(|point| *point = apply(&paint.map, *point));
    }
    clipped(contours, &paint.clips).into_iter().map(|line| {
        let mut segments: Vec<_> = line.points.iter().enumerate().map(|(index, &to)| if index == 0 { CardSegment::Move { to } } else { CardSegment::Line { to } }).collect();
        if line.closed {
            segments.push(CardSegment::Close);
        }
        segments
    }).collect()
}

/// ▭️ The outline of an image primitive in the target space.
pub fn image_outline(map: &CardAffine, image: &CardImage) -> Vec<CardSegment> {
    rectangle(image.at[0], image.at[1], image.size[0], image.size[1]).into_iter().map(|segment| segment.map(|point| apply(map, point))).collect()
}

/// 🔷️ The area inside every region, each a set of contours under its fill rule, as trapezoids and triangles
/// whose corners run around them. Contours close themselves.
pub fn trapezoids(regions: &[(Vec<CardLine>, bool)]) -> Vec<Vec<CardPoint>> {
    struct Edge {
        top: CardPoint,
        bottom: CardPoint,
        winding: i32,
        region: usize,
    }
    impl Edge {
        fn x(&self, y: f64) -> f64 {
            self.top[0] + (y - self.top[1]) / (self.bottom[1] - self.top[1]) * (self.bottom[0] - self.top[0])
        }
    }
    const EPSILON: f64 = 1e-9;
    let mut edges: Vec<Edge> = regions.iter().enumerate().flat_map(|(region, (contours, _))| {
        contours.iter().flat_map(move |line| line.points.iter().zip(line.points.iter().cycle().skip(1)).filter(|(a, b)| (a[1] - b[1]).abs() > EPSILON).map(move |(&a, &b)| {
            let (top, bottom, winding) = if a[1] < b[1] { (a, b, 1) } else { (b, a, -1) };
            Edge { top, bottom, winding, region }
        }))
    }).collect();
    edges.sort_by(|a, b| a.top[1].total_cmp(&b.top[1]));
    let mut levels: Vec<f64> = edges.iter().flat_map(|edge| [edge.top[1], edge.bottom[1]]).collect();
    for (index, a) in edges.iter().enumerate() {
        for b in edges[index + 1..].iter().take_while(|b| b.top[1] < a.bottom[1]) {
            let (from, to) = (b.top[1], a.bottom[1].min(b.bottom[1]));
            let (before, after) = (a.x(from) - b.x(from), a.x(to) - b.x(to));
            if before * after < 0.0 {
                levels.push(from + (to - from) * before / (before - after));
            }
        }
    }
    levels.sort_by(f64::total_cmp);
    levels.dedup_by(|a, b| (*a - *b).abs() <= EPSILON);
    let mut spans: Vec<(usize, usize, f64, f64)> = Vec::new();
    let (mut open, mut active, mut next) = (Vec::<usize>::new(), Vec::<usize>::new(), 0);
    for slab in levels.windows(2) {
        let (top, bottom) = (slab[0], slab[1]);
        let middle = (top + bottom) * 0.5;
        while next < edges.len() && edges[next].top[1] < middle {
            active.push(next);
            next += 1;
        }
        active.retain(|&edge| edges[edge].bottom[1] > middle);
        active.sort_by(|&a, &b| edges[a].x(middle).total_cmp(&edges[b].x(middle)));
        let mut winding = vec![0i32; regions.len()];
        let (mut left, mut continued) = (None, Vec::new());
        for &edge in &active {
            winding[edges[edge].region] += edges[edge].winding;
            let inside = winding.iter().zip(regions).all(|(&turns, (_, even_odd))| if *even_odd { turns % 2 != 0 } else { turns != 0 });
            match (left, inside) {
                (None, true) => left = Some(edge),
                (Some(start), false) => {
                    left = None;
                    let same = open.iter().copied().find(|&span| (spans[span].0, spans[span].1) == (start, edge));
                    let span = same.unwrap_or_else(|| {
                        spans.push((start, edge, top, bottom));
                        spans.len() - 1
                    });
                    spans[span].3 = bottom;
                    continued.push(span);
                }
                _ => {}
            }
        }
        open = continued;
    }
    spans.into_iter().filter_map(|(left, right, top, bottom)| {
        let (left, right) = (&edges[left], &edges[right]);
        let mut corners = vec![[left.x(top), top], [right.x(top), top], [right.x(bottom), bottom], [left.x(bottom), bottom]];
        corners.dedup_by(|a, b| distance(*a, *b) <= 1e-7);
        if corners.len() > 2 && distance(corners[0], corners[corners.len() - 1]) <= 1e-7 {
            corners.pop();
        }
        (corners.len() > 2).then_some(corners)
    }).collect()
}

/// 🔬️ The 4×4 subpixel coverage of one path paint, clips applied; contours are flattened once.
#[derive(Clone, Debug)]
pub struct CardRaster {
    fill: Vec<CardLine>,
    even_odd: bool,
    stroke: Vec<CardLine>,
    clips: Vec<(Vec<CardLine>, bool)>,
}

impl CardRaster {
    /// 🏗️ The raster of `paint`, whose map takes local units to pixels.
    pub fn new(paint: &CardPaint) -> Self {
        let clips = paint.clips.iter().map(|clip| (lines(&clip.segments, &IDENTITY), clip.even_odd)).collect();
        let CardShape::Path(path) = &paint.shape else { return Self { fill: Vec::new(), even_odd: false, stroke: Vec::new(), clips } };
        Self {
            fill: path.fill.map_or_else(Vec::new, |_| lines(&path.segments, &paint.map)),
            even_odd: path.rule == CardRule::EvenOdd,
            stroke: path.stroke.as_ref().map_or_else(Vec::new, |stroke| lines(&stroke_outline(&path.segments, stroke), &paint.map)),
            clips,
        }
    }

    fn samples(&self, x: u32, y: u32, covers: impl Fn(CardPoint) -> bool) -> f32 {
        let inside_clips = |point| self.clips.iter().all(|(contours, even_odd)| inside(contours, point, *even_odd));
        let hit = (0..16u32).map(|sample| [f64::from(x) + (f64::from(sample % 4) + 0.5) * 0.25, f64::from(y) + (f64::from(sample / 4) + 0.5) * 0.25]).filter(|&point| covers(point) && inside_clips(point)).count();
        hit as f32 / 16.0
    }

    /// 🎨️ Fill and stroke coverage of pixel `(x, y)`.
    pub fn sample(&self, x: u32, y: u32) -> [f32; 2] {
        [(&self.fill, self.even_odd), (&self.stroke, false)].map(|(contours, even_odd)| if contours.is_empty() { 0.0 } else { self.samples(x, y, |point| inside(contours, point, even_odd)) })
    }

    /// ✂️ The part of pixel `(x, y)` inside every clip.
    pub fn clip_coverage(&self, x: u32, y: u32) -> f32 {
        if self.clips.is_empty() { 1.0 } else { self.samples(x, y, |_| true) }
    }
}

/// 🖼️ The straight-alpha RGBA picture of `drawing` on a transparent ground, at most four pixels a unit and
/// `limit` pixels in all, with its columns, rows and pixels per unit.
pub fn picture(drawing: &CardDrawing, limit: usize) -> (u32, u32, f64, Vec<u8>) {
    let [width, height] = drawing.size.map(|side| side.max(1.0));
    let scale = (limit as f64 / (width * height)).sqrt().min(4.0);
    let [columns, rows] = [width, height].map(|side| ((side * scale).floor() as u32).max(1));
    let mut canvas = vec![[0.0f32; 4]; columns as usize * rows as usize];
    let mut below = Vec::new();
    let over = |pixel: &mut [f32; 4], color: [f32; 4], coverage: f32| {
        let alpha = color[3] * coverage;
        for channel in 0..4 {
            pixel[channel] = pixel[channel] * (1.0 - alpha) + if channel == 3 { alpha } else { color[channel] * alpha };
        }
    };
    for paint in paints(drawing, &[scale, 0.0, 0.0, scale, 0.0, 0.0]) {
        match &paint.shape {
            CardShape::Open(alpha) => below.push((*alpha, canvas.clone())),
            CardShape::Close => {
                if let Some((alpha, under)) = below.pop() {
                    for (pixel, under) in canvas.iter_mut().zip(under) {
                        *pixel = std::array::from_fn(|channel| under[channel] + (pixel[channel] - under[channel]) * alpha);
                    }
                }
            }
            CardShape::Path(path) => {
                let raster = CardRaster::new(&paint);
                let points = raster.fill.iter().chain(&raster.stroke).flat_map(|line| &line.points);
                let [left, top, right, bottom] = points.fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |[left, top, right, bottom], &[x, y]| [left.min(x), top.min(y), right.max(x), bottom.max(y)]);
                for y in top.max(0.0) as u32..(bottom.ceil().max(0.0) as u32).min(rows) {
                    for x in left.max(0.0) as u32..(right.ceil().max(0.0) as u32).min(columns) {
                        let [fill, stroke] = raster.sample(x, y);
                        let pixel = &mut canvas[(y * columns + x) as usize];
                        if let Some(color) = path.fill {
                            over(pixel, color, fill);
                        }
                        if let Some(line) = &path.stroke {
                            over(pixel, line.color, stroke);
                        }
                    }
                }
            }
            CardShape::Image(image) => {
                let raster = CardRaster::new(&paint);
                let [a, b, c, d, e, f] = image_map(&paint.map, image);
                let determinant = a * d - b * c;
                if determinant.abs() < 1e-12 || image.columns == 0 || image.rows == 0 {
                    continue;
                }
                for y in 0..rows {
                    for x in 0..columns {
                        let [dx, dy] = [f64::from(x) + 0.5 - e, f64::from(y) + 0.5 - f];
                        let at = [(d * dx - c * dy) / determinant / image.size[0], (a * dy - b * dx) / determinant / image.size[1]];
                        if at.iter().any(|part| !(0.0..1.0).contains(part)) {
                            continue;
                        }
                        let [column, row] = [(at[0] * f64::from(image.columns)) as usize, (at[1] * f64::from(image.rows)) as usize];
                        let source = (row * image.columns as usize + column) * 4;
                        let color = std::array::from_fn(|channel| f32::from(image.pixels[source + channel]) / 255.0);
                        over(&mut canvas[(y * columns + x) as usize], color, raster.clip_coverage(x, y));
                    }
                }
            }
        }
    }
    let byte = |value: f32| (value * 255.0).round().clamp(0.0, 255.0) as u8;
    let pixels = canvas.into_iter().flat_map(|[r, g, b, a]| {
        let straight = |value: f32| if a > 0.0 { byte(value / a) } else { 0 };
        [straight(r), straight(g), straight(b), byte(a)]
    }).collect();
    (columns, rows, scale, pixels)
}
