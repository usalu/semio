//! 👆️ Which layer the move tool picks under a point: the topmost visible, unlocked layer whose composited alpha there is
//! not zero, sampled like the compositor (nearest source pixel; transform, mask, clipping run and group inherited).
//! The TypeScript twin is `🟦️.ts`, both run `🧪️tests/🧫️fixtures/👆️auto-pick`.

use semio_framework_pixels::compositing::layers::{mask_coverage, pixel_at, RasterStackContent, RasterStackLayer, RasterStackMask, RasterStackTransform};

/// 🎚️ The smallest composited alpha that shows in an 8-bit picture.
const VISIBLE_ALPHA: f64 = 0.5 / 255.0;
const DEPTH_LIMIT: usize = 32;
/// 📏️ The extent of a layer that declares none and has no pixels.
const DEFAULT_EXTENT: u32 = 512;

type Matrix = [f64; 6];
const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// 🖼️ Borrowed straight RGBA8 pixels of one image.
#[derive(Clone, Copy, Debug)]
pub struct PickImage<'a> {
    pub width: u32,
    pub height: u32,
    pub pixels: &'a [u8],
}

/// 🎯️ The picked pixel layer and the groups around it, outermost first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PickHit {
    pub id: String,
    pub groups: Vec<String>,
}

struct Query<'a, 'b> {
    point: [f64; 2],
    image: &'b dyn Fn(&str) -> Option<PickImage<'a>>,
    locked: &'b dyn Fn(&str) -> bool,
}

fn multiply(a: Matrix, b: Matrix) -> Matrix {
    [a[0] * b[0] + a[2] * b[1], a[1] * b[0] + a[3] * b[1], a[0] * b[2] + a[2] * b[3], a[1] * b[2] + a[3] * b[3], a[0] * b[4] + a[2] * b[5] + a[4], a[1] * b[4] + a[3] * b[5] + a[5]]
}

fn matrix(value: RasterStackTransform) -> Matrix {
    [value.a, value.b, value.c, value.d, value.x, value.y]
}

fn centered(width: u32, height: u32, source: (u32, u32)) -> Matrix {
    [f64::from(width) / f64::from(source.0.max(1)), 0.0, 0.0, f64::from(height) / f64::from(source.1.max(1)), -f64::from(width) / 2.0, -f64::from(height) / 2.0]
}

/// 🔢️ The image pixel a placement puts under `point`, `None` off the grid or for a degenerate placement.
fn sample(placement: Matrix, point: [f64; 2], image: PickImage<'_>) -> Option<[u8; 4]> {
    let [a, b, c, d, e, f] = placement;
    let determinant = a * d - b * c;
    if !determinant.is_finite() || determinant.abs() < 1e-12 {
        return None;
    }
    let (dx, dy) = (point[0] - e, point[1] - f);
    let [x, y] = pixel_at([(d * dx - c * dy) / determinant, (a * dy - b * dx) / determinant]);
    if !(x >= 0.0 && y >= 0.0 && x < f64::from(image.width) && y < f64::from(image.height)) {
        return None;
    }
    let at = (y as usize * image.width as usize + x as usize) * 4;
    image.pixels.get(at..at + 4).map(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]])
}

fn coverage(mask: Option<&RasterStackMask>, parent: Matrix, owner: Matrix, query: &Query<'_, '_>) -> f64 {
    let Some(mask) = mask.filter(|mask| mask.enabled) else { return 1.0 };
    let Some(key) = mask.image_key.as_deref() else { return if mask.invert { 0.0 } else { 1.0 } };
    let Some(image) = (query.image)(key) else { return 1.0 };
    let world = multiply(multiply(parent, if mask.linked { owner } else { IDENTITY }), matrix(mask.transform));
    let placement = multiply(world, centered(mask.width.unwrap_or(image.width), mask.height.unwrap_or(image.height), (image.width, image.height)));
    let value = sample(placement, query.point, image).map_or(0.0, |pixel| f64::from(mask_coverage(pixel)) / 255.0);
    if mask.invert { 1.0 - value } else { value }
}

/// 🧅️ The alpha one layer paints at the point, and the pickable layer that shows there; `inherited` is the alpha factor of
/// everything around it.
fn layer_at(layer: &RasterStackLayer, parent: Matrix, inherited: f64, groups: &mut Vec<String>, query: &Query<'_, '_>) -> (f64, Option<PickHit>) {
    if !layer.visible || layer.opacity <= 0.0 {
        return (0.0, None);
    }
    let owner = matrix(layer.transform);
    match &layer.content {
        RasterStackContent::Pixel { width, height, image_key } => {
            let fallback = format!("layer:{}", layer.id);
            let Some(image) = (query.image)(image_key.as_deref().unwrap_or(&fallback)) else { return (0.0, None) };
            let placement = multiply(multiply(parent, owner), centered(width.unwrap_or(image.width), height.unwrap_or(image.height), (image.width, image.height)));
            let Some(pixel) = sample(placement, query.point, image) else { return (0.0, None) };
            let alpha = f64::from(pixel[3]) / 255.0 * layer.opacity * coverage(layer.mask.as_ref(), parent, owner, query);
            let hit = (alpha * inherited >= VISIBLE_ALPHA && !(query.locked)(&layer.id)).then(|| PickHit { id: layer.id.clone(), groups: groups.clone() });
            (alpha, hit)
        }
        RasterStackContent::Group(children) => {
            let factor = layer.opacity * coverage(layer.mask.as_ref(), parent, owner, query);
            if factor <= 0.0 || groups.len() >= DEPTH_LIMIT {
                return (0.0, None);
            }
            groups.push(layer.id.clone());
            let (alpha, hit) = siblings_at(children, multiply(parent, owner), inherited * factor, groups, query);
            groups.pop();
            (alpha * factor, hit.filter(|_| !(query.locked)(&layer.id)))
        }
        RasterStackContent::BrightnessContrast { .. } | RasterStackContent::Effect(_) => (0.0, None),
    }
}

/// 📚️ One sibling list from the bottom up, a clipping run drawn atop its base as the compositor does.
fn siblings_at(layers: &[RasterStackLayer], parent: Matrix, inherited: f64, groups: &mut Vec<String>, query: &Query<'_, '_>) -> (f64, Option<PickHit>) {
    let (mut alpha, mut top, mut at) = (0.0, None, 0);
    while at < layers.len() {
        let base = &layers[at];
        let mut end = at + 1;
        if !base.clipping && (!base.visible || matches!(base.content, RasterStackContent::Pixel { .. } | RasterStackContent::Group(_))) {
            while layers.get(end).is_some_and(|layer| layer.clipping) {
                end += 1;
            }
        }
        let (own, hit) = layer_at(base, parent, inherited, groups, query);
        top = hit.or(top);
        if own > 0.0 {
            for clipped in &layers[at + 1..end] {
                top = layer_at(clipped, parent, inherited * own, groups, query).1.or(top);
            }
        }
        alpha += own * (1.0 - alpha);
        at = end;
    }
    (alpha, top)
}

/// 🎯️ The topmost visible, unlocked pixel layer with non-zero alpha at `point` (document pixels). `image` answers the
/// pixels of an image key, `layer:{id}` for a layer without one; a locked layer or group is picked through. The whole
/// document pixel under `point` answers as the picture shows it: by its centre, where the compositor samples.
pub fn pick_layer<'a>(layers: &[RasterStackLayer], point: [f64; 2], image: &dyn Fn(&str) -> Option<PickImage<'a>>, locked: &dyn Fn(&str) -> bool) -> Option<PickHit> {
    let point = pixel_at(point).map(|value| value + 0.5);
    siblings_at(layers, IDENTITY, 1.0, &mut Vec::new(), &Query { point, image, locked }).1
}

/// 🔀️ Auto-select is the view option, inverted while Control or Command is held.
pub fn auto_select_armed(option: bool, ctrl_or_meta: bool) -> bool {
    option != ctrl_or_meta
}

/// 🖱️ The selection after a press picked `hit`, `None` when it stays: nothing picked, or the layer or a group around it
/// already selected. `extend` (Shift) toggles the picked layer in the selection and never empties it.
pub fn picked_selection(current: &[String], hit: Option<&PickHit>, extend: bool) -> Option<Vec<String>> {
    let hit = hit?;
    if extend {
        if current.contains(&hit.id) {
            return (current.len() > 1).then(|| current.iter().filter(|id| **id != hit.id).cloned().collect());
        }
        return Some(current.iter().cloned().chain([hit.id.clone()]).collect());
    }
    let held = current.iter().any(|id| *id == hit.id || hit.groups.contains(id));
    (!held).then(|| vec![hit.id.clone()])
}

/// ⏳️ A selection the host applied before the framework acknowledged it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingSelection {
    pub previous: Vec<String>,
    pub ids: Vec<String>,
}

/// 🔁️ What a host works with when the framework reports `incoming`: the pending ids while the report is still the one from
/// before the pick, otherwise the report, which ends the wait.
pub fn resolve_selection(pending: &mut Option<PendingSelection>, incoming: &[String]) -> Vec<String> {
    match pending {
        Some(wait) if wait.previous == incoming => wait.ids.clone(),
        _ => {
            *pending = None;
            incoming.to_vec()
        }
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/👆️auto-pick/🦀️.rs"]
mod tests;
