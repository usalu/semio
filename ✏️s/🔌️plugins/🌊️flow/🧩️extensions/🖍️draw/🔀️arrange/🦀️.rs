//! 🔀️ Arranging operators: transforms, groups, arrays, alignment, booleans and clipping.

use super::geometry::{self, Flat};
use super::values::*;
use flow_extension_sdk::authoring::{read_boolean, read_items, read_number, read_text};
use flow_extension_sdk::{immediate_operator, Affine2D, DrawingHandle, DrawingKernel, DrawingStore};
use neural_engine::{Dictionary, EvalError};
use std::f64::consts::{FRAC_PI_2, TAU};

const MAX_COPIES: i64 = 1000;

fn moved(input: &Dictionary, matrix: Affine2D) -> Result<Dictionary, EvalError> {
    finite(&matrix.0)?;
    let source = drawing(input, "drawing")?;
    with_kernel(|store| {
        let handle = store.transform(&source.handle, matrix).map_err(kernel)?;
        emit(store, &handle, source.name.as_deref())
    })
}

immediate_operator!(
    /// ↔️ Moves a drawing.
    XformTranslate, |input| {
        let [dx, dy] = numbers(input, ["dx", "dy"])?;
        moved(input, Affine2D::translate(dx, dy))
    }
);

immediate_operator!(
    /// 🔄️ Rotates a drawing around the origin.
    XformRotate, |input| {
        moved(input, Affine2D::rotate(read_number(input, "angle")?))
    }
);

immediate_operator!(
    /// ↕️ Scales a drawing around the origin.
    XformScale, |input| {
        let sx = read_number(input, "sx")?;
        let sy = if optional(input, "sy").is_some() { read_number(input, "sy")? } else { sx };
        moved(input, Affine2D::scale(sx, sy))
    }
);

immediate_operator!(
    /// ▱️ Skews a drawing.
    XformSkew, |input| {
        let [ax, ay] = numbers(input, ["ax", "ay"])?;
        if ax.abs() >= FRAC_PI_2 - 1e-6 || ay.abs() >= FRAC_PI_2 - 1e-6 {
            return Err(refuse("a skew angle must stay below a right angle"));
        }
        moved(input, Affine2D([1.0, ay.tan(), ax.tan(), 1.0, 0.0, 0.0]))
    }
);

immediate_operator!(
    /// 🪞️ Mirrors a drawing at a line through a point.
    XformMirror, |input| {
        let [x, y, angle] = numbers(input, ["x", "y", "angle"])?;
        let flip = Affine2D::rotate(angle).multiply(Affine2D::scale(1.0, -1.0)).multiply(Affine2D::rotate(-angle));
        moved(input, Affine2D::translate(x, y).multiply(flip).multiply(Affine2D::translate(-x, -y)))
    }
);

immediate_operator!(
    /// 🧮️ Applies an affine matrix.
    XformMatrix, |input| {
        moved(input, Affine2D(numbers(input, ["xx", "yx", "xy", "yy", "dx", "dy"])?))
    }
);

fn box_of(store: &DrawingStore, handle: &DrawingHandle) -> Result<[f64; 4], EvalError> {
    let flats: Vec<Flat> = flat_leaves(store, handle)?.into_iter().flat_map(|(flats, _)| flats).collect();
    geometry::bounds(&flats).ok_or_else(|| refuse("the drawing is empty"))
}

immediate_operator!(
    /// 🔲️ Moves and scales a drawing into a box.
    XformFit, |input| {
        let [x, y] = numbers(input, ["x", "y"])?;
        let (width, height) = (size(input, "width")?, size(input, "height")?);
        let proportional = read_boolean(input, "proportional")?;
        let source = drawing(input, "drawing")?;
        with_kernel(|store| {
            let [left, top, w, h] = box_of(store, &source.handle)?;
            if w <= 0.0 && h <= 0.0 {
                return Err(refuse("a drawing without extent cannot be fitted"));
            }
            let mut sx = if w > 0.0 { width / w } else { f64::INFINITY };
            let mut sy = if h > 0.0 { height / h } else { f64::INFINITY };
            if proportional {
                sx = sx.min(sy);
                sy = sx;
            }
            sx = if sx.is_finite() { sx } else { 1.0 };
            sy = if sy.is_finite() { sy } else { 1.0 };
            let matrix = Affine2D::translate(x + width / 2.0, y + height / 2.0).multiply(Affine2D::scale(sx, sy)).multiply(Affine2D::translate(-left - w / 2.0, -top - h / 2.0));
            finite(&matrix.0)?;
            let handle = store.transform(&source.handle, matrix).map_err(kernel)?;
            emit(store, &handle, source.name.as_deref())
        })
    }
);

fn group_of(store: &mut DrawingStore, children: &[DrawingHandle], name: Option<&str>) -> Result<Dictionary, EvalError> {
    let group = store.group(children).map_err(kernel)?;
    emit(store, &group, name)
}

fn copies(input: &Dictionary, matrices: Vec<Affine2D>) -> Result<Dictionary, EvalError> {
    for matrix in &matrices {
        finite(&matrix.0)?;
    }
    let source = drawing(input, "drawing")?;
    with_kernel(|store| {
        let children = matrices.into_iter().map(|matrix| store.transform(&source.handle, matrix).map_err(kernel)).collect::<Result<Vec<_>, _>>()?;
        group_of(store, &children, None)
    })
}

immediate_operator!(
    /// 🚃️ Copies in a row with a constant step.
    ArrayLinear, |input| {
        let total = count(input, "count", 1, MAX_COPIES)?;
        let [dx, dy] = numbers(input, ["dx", "dy"])?;
        copies(input, (0..total).map(|index| Affine2D::translate(dx * index as f64, dy * index as f64)).collect())
    }
);

immediate_operator!(
    /// 🎡️ Copies around a center.
    ArrayPolar, |input| {
        let total = count(input, "count", 1, MAX_COPIES)?;
        let [cx, cy, sweep] = numbers(input, ["cx", "cy", "sweep"])?;
        let turn = read_boolean(input, "turn")?;
        let steps = if sweep.abs() >= TAU - 1e-9 { total } else { total.saturating_sub(1).max(1) };
        let source = drawing(input, "drawing")?;
        with_kernel(|store| {
            let [left, top, width, height] = box_of(store, &source.handle)?;
            let middle = [left + width / 2.0, top + height / 2.0];
            let children = (0..total)
                .map(|index| {
                    let around = Affine2D::translate(cx, cy).multiply(Affine2D::rotate(sweep * index as f64 / steps as f64)).multiply(Affine2D::translate(-cx, -cy));
                    let matrix = if turn {
                        around
                    } else {
                        let at = around.transform_point(middle);
                        Affine2D::translate(at[0] - middle[0], at[1] - middle[1])
                    };
                    finite(&matrix.0)?;
                    store.transform(&source.handle, matrix).map_err(kernel)
                })
                .collect::<Result<Vec<_>, _>>()?;
            group_of(store, &children, None)
        })
    }
);

immediate_operator!(
    /// 🔢️ Copies in columns and rows.
    ArrayGrid, |input| {
        let (columns, rows) = (count(input, "columns", 1, MAX_COPIES)?, count(input, "rows", 1, MAX_COPIES)?);
        if columns * rows > MAX_COPIES as usize {
            return Err(refuse(format!("columns times rows must not exceed {MAX_COPIES}")));
        }
        let [dx, dy] = numbers(input, ["dx", "dy"])?;
        copies(input, (0..columns * rows).map(|index| Affine2D::translate(dx * (index % columns) as f64, dy * (index / columns) as f64)).collect())
    }
);

#[derive(Clone, Copy)]
enum Anchor {
    Keep,
    Low,
    Middle,
    High,
}

impl Anchor {
    fn shift(self, own: (f64, f64), all: (f64, f64)) -> f64 {
        match self {
            Self::Keep => 0.0,
            Self::Low => all.0 - own.0,
            Self::Middle => (all.0 + all.1 - own.0 - own.1) / 2.0,
            Self::High => all.1 - own.1,
        }
    }
}

fn boxes(store: &DrawingStore, sources: &[Drawing]) -> Result<Vec<[f64; 4]>, EvalError> {
    sources.iter().map(|source| box_of(store, &source.handle)).collect()
}

immediate_operator!(
    /// 📌️ Aligns drawings to their common box.
    ArrangeAlign, |input| {
        let horizontal = choice(input, "horizontal", &[("none", Anchor::Keep), ("left", Anchor::Low), ("center", Anchor::Middle), ("right", Anchor::High)])?;
        let vertical = choice(input, "vertical", &[("none", Anchor::Keep), ("top", Anchor::Low), ("middle", Anchor::Middle), ("bottom", Anchor::High)])?;
        let sources = drawings(input, "drawings")?;
        with_kernel(|store| {
            let boxes = boxes(store, &sources)?;
            let span = |axis: usize| boxes.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |all, own| (all.0.min(own[axis]), all.1.max(own[axis] + own[axis + 2])));
            let (across, down) = (span(0), span(1));
            let children = sources
                .iter()
                .zip(&boxes)
                .map(|(source, own)| store.transform(&source.handle, Affine2D::translate(horizontal.shift((own[0], own[0] + own[2]), across), vertical.shift((own[1], own[1] + own[3]), down))).map_err(kernel))
                .collect::<Result<Vec<_>, _>>()?;
            group_of(store, &children, None)
        })
    }
);

immediate_operator!(
    /// ↹️ Equal gaps between drawings along one axis; the outermost two stay.
    ArrangeDistribute, |input| {
        let axis = choice(input, "axis", &[("x", 0usize), ("y", 1usize)])?;
        let sources = drawings(input, "drawings")?;
        with_kernel(|store| {
            let boxes = boxes(store, &sources)?;
            let mut order: Vec<usize> = (0..boxes.len()).collect();
            order.sort_by(|&a, &b| (boxes[a][axis] * 2.0 + boxes[a][axis + 2]).total_cmp(&(boxes[b][axis] * 2.0 + boxes[b][axis + 2])));
            let mut shifts = vec![0.0; boxes.len()];
            if order.len() > 2 {
                let (first, last) = (boxes[order[0]], boxes[order[order.len() - 1]]);
                let used: f64 = boxes.iter().map(|own| own[axis + 2]).sum();
                let gap = (last[axis] + last[axis + 2] - first[axis] - used) / (order.len() - 1) as f64;
                let mut at = first[axis];
                for &index in &order {
                    shifts[index] = at - boxes[index][axis];
                    at += boxes[index][axis + 2] + gap;
                }
            }
            let children = sources
                .iter()
                .zip(shifts)
                .map(|(source, shift)| {
                    let (dx, dy) = if axis == 0 { (shift, 0.0) } else { (0.0, shift) };
                    store.transform(&source.handle, Affine2D::translate(dx, dy)).map_err(kernel)
                })
                .collect::<Result<Vec<_>, _>>()?;
            group_of(store, &children, None)
        })
    }
);

immediate_operator!(
    /// 🗂️ Groups two drawings.
    GroupMerge, |input| {
        let (a, b) = (drawing(input, "a")?, drawing(input, "b")?);
        with_kernel(|store| group_of(store, &[a.handle, b.handle], None))
    }
);

immediate_operator!(
    /// 🏷️ Groups drawings under a name.
    GroupNamed, |input| {
        let name = read_text(input, "name")?.to_string();
        let sources = drawings(input, "drawings")?;
        with_kernel(|store| group_of(store, &sources.into_iter().map(|source| source.handle).collect::<Vec<_>>(), Some(&name)))
    }
);

immediate_operator!(
    /// 📚️ Groups drawings in the paint order of their layer numbers.
    GroupLayers, |input| {
        let sources = drawings(input, "drawings")?;
        let layers = if optional(input, "layers").is_some() { read_items(input, "layers")? } else { Vec::new() };
        if layers.len() > sources.len() {
            return Err(refuse("there are more layer numbers than drawings"));
        }
        let mut ranked = Vec::with_capacity(sources.len());
        for (index, source) in sources.into_iter().enumerate() {
            let layer = match layers.get(index) {
                Some(value) => flow_extension_sdk::authoring::atom_of(value).and_then(neural_engine::Atom::as_f64).filter(|layer| layer.is_finite()).ok_or_else(|| refuse(format!("layers[{index}] must be a number")))?,
                None => 0.0,
            };
            ranked.push((layer, source.handle));
        }
        ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
        with_kernel(|store| group_of(store, &ranked.into_iter().map(|(_, handle)| handle).collect::<Vec<_>>(), None))
    }
);

type Combine = fn(&mut DrawingStore, &DrawingHandle, &DrawingHandle) -> Result<DrawingHandle, semio_framework_2d::DrawingError>;

fn boolean(input: &Dictionary, combine: Combine) -> Result<Dictionary, EvalError> {
    let (a, b) = (drawing(input, "a")?, drawing(input, "b")?);
    with_kernel(|store| {
        let handle = combine(store, &a.handle, &b.handle).map_err(kernel)?;
        if leaves(store, &handle)?.iter().all(|leaf| leaf.segments.len() < 2) {
            return Err(refuse("the result is empty"));
        }
        emit(store, &handle, None)
    })
}

immediate_operator!(
    /// ∪️ Area covered by either drawing.
    BoolUnion, |input| { boolean(input, DrawingStore::bool_union) }
);

immediate_operator!(
    /// ➖️ Area of the first drawing without the second.
    BoolDifference, |input| { boolean(input, DrawingStore::bool_difference) }
);

immediate_operator!(
    /// ∩️ Area covered by both drawings.
    BoolIntersection, |input| { boolean(input, DrawingStore::bool_intersection) }
);

immediate_operator!(
    /// ⊕️ Area covered by exactly one drawing.
    BoolXor, |input| { boolean(input, DrawingStore::bool_xor) }
);

immediate_operator!(
    /// ✂️ Shows only what lies inside the clip drawing.
    ClipApply, |input| {
        let (target, clip) = (drawing(input, "target")?, drawing(input, "clip")?);
        with_kernel(|store| {
            let handle = store.apply_clip(&target.handle, &clip.handle).map_err(kernel)?;
            emit(store, &handle, target.name.as_deref())
        })
    }
);
