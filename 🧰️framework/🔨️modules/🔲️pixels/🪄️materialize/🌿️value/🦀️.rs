//! 🌿️ The fold rules of a layer value: identity and edit. Pure, synchronous, never reading a tile.
use crate::schema::{Action, Channel, Derived, Distribution, Effect, Filter, Intent, LayerImage, MaterializeError, Matrix, PixelWrite, Retouch, Selection, Shape, Stroke, TonalRange, ValueId, Witness, MAXIMUM_PAINT_POINTS, MAXIMUM_WRITE_SAMPLE_BYTES, PAINT_CHUNK_POINTS};
use crate::selection::check;
use crate::stroke::chunk;
use semio_framework_pixels::editing::{PixelEditError, PixelOperation};
use semio_framework_pixels::RasterImage;
use semio_framework_pixels_adjust::{stroke_dabs, Kernel, SmudgeStroke};
use semio_framework_pixels_resample::{Rect as Window, ResizeJob, SampleKind, TransformJob};
use semio_framework_pixels_tiles::{TiledImageRef, MAXIMUM_PIXELS, MAXIMUM_SIDE};
use std::sync::Arc;

fn number(out: &mut Vec<u8>, value: f64) {
    out.extend_from_slice(&(value + 0.0).to_bits().to_le_bytes());
}

fn stroke(out: &mut Vec<u8>, points: &[[f64; 2]], size: f64, opacity: f64, hardness: f64) {
    out.extend_from_slice(&(points.len() as u32).to_le_bytes());
    for value in points.iter().flatten().copied().chain([size, opacity, hardness]) {
        number(out, value);
    }
}

fn operation_bytes(out: &mut Vec<u8>, operation: &PixelOperation) {
    use PixelOperation as Op;
    let tag = match operation {
        Op::Invert => 0,
        Op::Grayscale => 1,
        Op::Clear => 2,
        Op::FlipHorizontal => 3,
        Op::FlipVertical => 4,
        Op::RotateClockwise => 5,
        Op::RotateCounterclockwise => 6,
        Op::Brightness(_) => 7,
        Op::Contrast(_) => 8,
        Op::Saturation(_) => 9,
        Op::Gamma(_) => 10,
        Op::Threshold(_) => 11,
        Op::Posterize(_) => 12,
        Op::Blur(_) => 13,
        Op::Sharpen(_) => 14,
        Op::Resize { .. } => 15,
        Op::Crop { .. } => 16,
        Op::Fill(_) => 17,
        Op::Stroke(_) => 18,
        Op::AlphaStroke(_) => 19,
        Op::AlphaFill { .. } => 20,
    };
    out.push(tag);
    match operation {
        Op::Brightness(value) | Op::Contrast(value) | Op::Saturation(value) | Op::Gamma(value) | Op::Threshold(value) | Op::Sharpen(value) => number(out, *value),
        Op::Posterize(levels) => out.extend_from_slice(&levels.to_le_bytes()),
        Op::Blur(radius) => out.push(*radius),
        Op::Resize { width, height, bilinear } => {
            out.extend([*width, *height].into_iter().flat_map(u32::to_le_bytes));
            out.push(u8::from(*bilinear));
        }
        Op::Crop { x, y, width, height } => out.extend([*x, *y, *width, *height].into_iter().flat_map(u32::to_le_bytes)),
        Op::Fill(color) => out.extend_from_slice(color),
        Op::Stroke(brush) => {
            stroke(out, &brush.points, brush.size, brush.opacity, brush.hardness);
            out.extend_from_slice(&brush.color);
            out.push(u8::from(brush.erase));
        }
        Op::AlphaStroke(brush) => {
            stroke(out, &brush.points, brush.size, brush.opacity, brush.hardness);
            out.push(brush.alpha);
        }
        Op::AlphaFill { alpha, opacity } => {
            out.push(*alpha);
            number(out, *opacity);
        }
        _ => {}
    }
}

fn words(out: &mut Vec<u8>, values: &[u32]) {
    out.extend(values.iter().flat_map(|value| value.to_le_bytes()));
}

fn signed(out: &mut Vec<u8>, values: &[i32]) {
    out.extend(values.iter().flat_map(|value| value.to_le_bytes()));
}

fn map(out: &mut Vec<u8>, matrix: &Matrix, filter: Filter) {
    matrix.iter().for_each(|value| number(out, *value));
    out.push(match filter {
        Filter::Nearest => 0,
        Filter::Bilinear => 1,
        Filter::Bicubic => 2,
        Filter::Lanczos3 => 3,
    });
}

fn channel(channel: Channel) -> u8 {
    match channel {
        Channel::Rgb => 0,
        Channel::Red => 1,
        Channel::Green => 2,
        Channel::Blue => 3,
    }
}

fn effect_bytes(out: &mut Vec<u8>, effect: &Effect) {
    match effect {
        Effect::Levels { channel: part, input_black, input_white, gamma, output_black, output_white } => {
            out.extend([0, channel(*part), *input_black, *input_white]);
            words(out, &[*gamma]);
            out.extend([*output_black, *output_white]);
        }
        Effect::Curves { channel: part, points } => {
            out.extend([1, channel(*part)]);
            words(out, &[points.len() as u32]);
            out.extend(points.iter().flatten());
        }
        Effect::HueSaturation { hue, saturation, lightness } => {
            out.push(2);
            signed(out, &[*hue, *saturation, *lightness]);
        }
        Effect::ColorBalance { shadows, midtones, highlights, preserve_luminosity } => {
            out.push(3);
            [shadows, midtones, highlights].iter().for_each(|balance| signed(out, *balance));
            out.push(u8::from(*preserve_luminosity));
        }
        Effect::Threshold { level } => out.extend([4, *level]),
        Effect::Posterize { levels } => {
            out.push(5);
            words(out, &[*levels]);
        }
        Effect::Noise { seed, amount, distribution, monochrome } => {
            out.push(6);
            words(out, &[*seed]);
            out.extend([*amount, u8::from(*distribution == Distribution::Gaussian), u8::from(*monochrome)]);
        }
        Effect::Gradient { shape, start, end, stops, dither, opacity } => {
            out.extend([7, u8::from(*shape == Shape::Radial)]);
            signed(out, start);
            signed(out, end);
            words(out, &[stops.len() as u32]);
            for stop in stops {
                words(out, &[stop.at]);
                out.extend(stop.color);
            }
            out.extend([u8::from(*dither), *opacity]);
        }
        Effect::Exposure { exposure, offset, gamma } => {
            out.push(8);
            signed(out, &[*exposure, *offset]);
            words(out, &[*gamma]);
        }
        Effect::Vibrance { vibrance, saturation } => {
            out.push(9);
            signed(out, &[*vibrance, *saturation]);
        }
        Effect::Lut { size, table, amount } => {
            out.push(10);
            words(out, &[*size]);
            out.extend(table.iter().flatten());
            out.push(*amount);
        }
    }
}

fn retouch_bytes(out: &mut Vec<u8>, retouch: Retouch, stroke: &Stroke) {
    let tone = |range| match range {
        TonalRange::Shadows => 0,
        TonalRange::Midtones => 1,
        TonalRange::Highlights => 2,
        TonalRange::All => 3,
    };
    match retouch {
        Retouch::Clone { offset } => {
            out.push(0);
            signed(out, &offset);
        }
        Retouch::Smudge => out.push(1),
        Retouch::Dodge { range } => out.extend([2, tone(range)]),
        Retouch::Burn { range } => out.extend([3, tone(range)]),
        Retouch::Heal { offset } => {
            out.push(4);
            signed(out, &offset);
        }
    }
    words(out, &[stroke.points.len() as u32]);
    stroke.points.iter().for_each(|point| signed(out, point));
    words(out, &[stroke.size]);
    out.extend([stroke.hardness, stroke.strength]);
}

fn write_bytes(out: &mut Vec<u8>, write: &PixelWrite) {
    words(out, &[write.x, write.y, write.width, write.height, write.runs.len() as u32]);
    write.runs.iter().for_each(|run| words(out, &[run.start, run.length]));
    words(out, &[write.samples.len() as u32]);
    out.extend_from_slice(&write.samples);
}

/// 🚦️ Whether the rectangle lies inside the image, its runs inside the rectangle, and the samples match the named pixels.
fn writable(write: &PixelWrite, width: u32, height: u32) -> bool {
    let inside = write.width > 0 && write.height > 0 && u64::from(write.x) + u64::from(write.width) <= u64::from(width) && u64::from(write.y) + u64::from(write.height) <= u64::from(height);
    if !inside || write.samples.len() > MAXIMUM_WRITE_SAMPLE_BYTES {
        return false;
    }
    let area = u64::from(write.width) * u64::from(write.height);
    let (mut end, mut covered) = (0, 0);
    for run in write.runs.iter() {
        let (start, length) = (u64::from(run.start), u64::from(run.length));
        if length == 0 || start < end || start + length > area {
            return false;
        }
        end = start + length;
        covered += length;
    }
    write.samples.len() as u64 == 4 * if write.runs.is_empty() { area } else { covered }
}

/// 🖌️ A stroke of any admitted length: the brush is checked on its first chunk, the points as a whole.
fn paintable(operation: &PixelOperation, probe: &RasterImage, selected: bool) -> Result<(), MaterializeError> {
    if let Some(points) = operation.stroke_points().filter(|points| points.len() > PAINT_CHUNK_POINTS) {
        if points.len() > MAXIMUM_PAINT_POINTS || !points.iter().flatten().all(|value| value.is_finite()) {
            return Err(PixelEditError::Invalid("Invalid brush stroke").into());
        }
    }
    Ok(chunk(operation, 0).validate(probe, selected)?)
}

fn identity(input: ValueId, intent: &Intent) -> ValueId {
    let mut bytes = Vec::new();
    match &intent.action {
        Action::Operation(operation) => {
            bytes.push(0);
            operation_bytes(&mut bytes, operation);
        }
        Action::Flood { x, y, tolerance, operation } => {
            bytes.push(1);
            bytes.extend([*x, *y].into_iter().flat_map(u32::to_le_bytes));
            bytes.push(*tolerance);
            operation_bytes(&mut bytes, operation);
        }
        Action::Resize { width, height, filter } => {
            bytes.push(2);
            words(&mut bytes, &[*width, *height]);
            bytes.push(match filter {
                Filter::Nearest => 0,
                Filter::Bilinear => 1,
                Filter::Bicubic => 2,
                Filter::Lanczos3 => 3,
            });
        }
        Action::Transform { width, height, matrix, filter } => {
            bytes.push(3);
            words(&mut bytes, &[*width, *height]);
            map(&mut bytes, matrix, *filter);
        }
        Action::TransformSelection { x, y, width, height, matrix, filter } => {
            bytes.push(4);
            signed(&mut bytes, &[*x, *y]);
            words(&mut bytes, &[*width, *height]);
            map(&mut bytes, matrix, *filter);
        }
        Action::Effect(effect) => {
            bytes.push(5);
            effect_bytes(&mut bytes, effect);
        }
        Action::Retouch { retouch, stroke } => {
            bytes.push(6);
            retouch_bytes(&mut bytes, *retouch, stroke);
        }
        Action::StrokePart { operation, original } => {
            bytes.push(7);
            operation_bytes(&mut bytes, operation);
            bytes.extend_from_slice(&original.id());
        }
        Action::NormaliseMask => bytes.push(8),
        Action::MaskGradient(effect) => {
            bytes.push(9);
            effect_bytes(&mut bytes, effect);
        }
        Action::Write(write) => {
            bytes.push(10);
            write_bytes(&mut bytes, write);
        }
    }
    match &intent.selection {
        None => {}
        Some(Selection::Spans(spans)) => {
            bytes.push(1);
            bytes.extend_from_slice(&(spans.len() as u32).to_le_bytes());
            for span in spans.iter() {
                bytes.extend([span.start, span.length].into_iter().flat_map(u32::to_le_bytes));
                bytes.push(span.coverage);
            }
        }
        Some(Selection::Mask(mask)) => {
            bytes.push(2);
            bytes.extend_from_slice(&mask.root);
        }
    }
    let mut node = b"SMTD".to_vec();
    node.extend_from_slice(&input);
    node.extend_from_slice(semio_framework_hash::hash(&bytes).as_bytes());
    *semio_framework_hash::hash(&node).as_bytes()
}

fn extent(width: u32, height: u32, intent: &Intent) -> Result<(u32, u32), MaterializeError> {
    let probe = RasterImage { width: 1, height: 1, pixels: Vec::new() };
    let selected = intent.selection.is_some();
    let size = match &intent.action {
        Action::Operation(PixelOperation::Resize { .. }) => return Err(MaterializeError::Unsupported),
        Action::Operation(PixelOperation::Crop { x, y, width: cut_width, height: cut_height }) => {
            if selected {
                return Err(PixelEditError::Invalid("Geometry operations require an unrestricted image").into());
            }
            let fits = *cut_width > 0 && *cut_height > 0 && u64::from(*x) + u64::from(*cut_width) <= u64::from(width) && u64::from(*y) + u64::from(*cut_height) <= u64::from(height);
            if !fits {
                return Err(PixelEditError::Invalid("Invalid operation parameter").into());
            }
            (*cut_width, *cut_height)
        }
        Action::Operation(operation) => {
            paintable(operation, &probe, selected)?;
            if matches!(operation, PixelOperation::RotateClockwise | PixelOperation::RotateCounterclockwise) { (height, width) } else { (width, height) }
        }
        Action::Flood { x, y, operation, .. } => {
            if !matches!(operation, PixelOperation::Fill(_) | PixelOperation::AlphaFill { .. }) {
                return Err(MaterializeError::Unsupported);
            }
            operation.validate(&probe, selected)?;
            if *x >= width || *y >= height {
                return Err(PixelEditError::Invalid("Invalid flood selection seed or tolerance").into());
            }
            (width, height)
        }
        Action::Resize { width: to_width, height: to_height, filter } => {
            if selected {
                return Err(PixelEditError::Invalid("Geometry operations require an unrestricted image").into());
            }
            ResizeJob::new((width, height), (*to_width, *to_height), *filter, Window { x: 0, y: 0, width: 1, height: 1 })?;
            (*to_width, *to_height)
        }
        Action::Transform { width: to_width, height: to_height, matrix, filter } => {
            if selected {
                return Err(PixelEditError::Invalid("Geometry operations require an unrestricted image").into());
            }
            TransformJob::new((width, height), *matrix, *filter, SampleKind::Pixels, Window { x: 0, y: 0, width: 1, height: 1 })?;
            (*to_width, *to_height)
        }
        Action::TransformSelection { x, y, width: to_width, height: to_height, matrix, filter } => {
            if !selected || x.unsigned_abs() > MAXIMUM_SIDE || y.unsigned_abs() > MAXIMUM_SIDE || *to_width == 0 || *to_height == 0 {
                return Err(PixelEditError::Invalid("A moved selection needs a selection and a result window").into());
            }
            TransformJob::new((width, height), *matrix, *filter, SampleKind::Pixels, Window { x: 0, y: 0, width: 1, height: 1 })?;
            (*to_width, *to_height)
        }
        Action::Effect(effect) => {
            Kernel::new(effect)?;
            (width, height)
        }
        Action::Retouch { retouch, stroke } => {
            match retouch {
                Retouch::Smudge => drop(SmudgeStroke::new(stroke, (width, height))?),
                Retouch::Clone { offset } | Retouch::Heal { offset } if offset.iter().any(|value| value.unsigned_abs() > MAXIMUM_SIDE) => return Err(PixelEditError::Invalid("Invalid operation parameter").into()),
                _ => drop(stroke_dabs(stroke)?),
            }
            (width, height)
        }
        Action::StrokePart { operation, original } => {
            if operation.stroke_points().is_none() {
                return Err(MaterializeError::Unsupported);
            }
            paintable(operation, &probe, selected)?;
            if original.extent() != (width, height) {
                return Err(PixelEditError::Invalid("The original image of a stroke has the extent of its input").into());
            }
            (width, height)
        }
        Action::NormaliseMask => {
            if selected {
                return Err(PixelEditError::Invalid("A mask is normalised as a whole").into());
            }
            (width, height)
        }
        Action::MaskGradient(effect) => {
            if !matches!(effect, Effect::Gradient { .. }) {
                return Err(MaterializeError::Unsupported);
            }
            Kernel::new(effect)?;
            (width, height)
        }
        Action::Write(write) => {
            if selected || !writable(write, width, height) {
                return Err(PixelEditError::Invalid("Invalid pixel region").into());
            }
            (width, height)
        }
    };
    if let Some(selection) = &intent.selection {
        check(selection, width, height)?;
    }
    Ok(size)
}

/// 👁️ The witnessed result, when its author saw exactly this input value.
pub(crate) fn adopt(input: ValueId, witness: Option<Witness>, width: u32, height: u32) -> Option<TiledImageRef> {
    witness.filter(|witness| witness.input == input && witness.result.width == width && witness.result.height == height).map(|witness| witness.result)
}

impl LayerImage {
    pub fn extent(&self) -> (u32, u32) {
        match self {
            Self::Stored(image) => (image.width, image.height),
            Self::Derived(node) => (node.width, node.height),
        }
    }

    pub fn id(&self) -> ValueId {
        match self {
            Self::Stored(image) => image.root,
            Self::Derived(node) => node.id,
        }
    }

    pub fn stored(&self) -> Option<TiledImageRef> {
        match self {
            Self::Stored(image) => Some(*image),
            Self::Derived(_) => None,
        }
    }

    /// ✍️ The value after `intent`: the witnessed result when its author saw this value, stored or derived, else a derived one.
    pub fn edit(&self, intent: Intent, witness: Option<Witness>) -> Result<Self, MaterializeError> {
        let (width, height) = self.extent();
        let (width, height) = extent(width, height, &intent)?;
        if width > MAXIMUM_SIDE || height > MAXIMUM_SIDE || u64::from(width) * u64::from(height) > MAXIMUM_PIXELS {
            return Err(PixelEditError::Invalid("Image extent exceeds the pixel budget").into());
        }
        if let Some(result) = adopt(self.id(), witness, width, height) {
            return Ok(Self::Stored(result));
        }
        Ok(Self::Derived(Arc::new(Derived { id: identity(self.id(), &intent), width, height, input: self.clone(), intent, witness })))
    }
}
