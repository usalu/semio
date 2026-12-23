//! ✂️ Non-destructive image cropping: the crop is in asset pixels, the frame in the layer's local units.
use crate::handles::handle_points;

/// 🖼️ An image after an edit: the crop (`None` shows the whole asset), where the new frame starts in the old local
/// space, and its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageFrame {
    pub crop: Option<[f64; 4]>,
    pub offset: [f64; 2],
    pub size: [f64; 2],
}

fn usable(values: &[f64]) -> bool {
    values.iter().all(|value| value.is_finite() && *value > 0.0)
}

fn shown(crop: Option<[f64; 4]>, [width, height]: [f64; 2]) -> [f64; 4] {
    crop.unwrap_or([0.0, 0.0, width, height])
}

fn framed(asset: [f64; 2], crop: [f64; 4], offset: [f64; 2], size: [f64; 2]) -> ImageFrame {
    ImageFrame { crop: (crop != [0.0, 0.0, asset[0], asset[1]]).then_some(crop), offset, size }
}

/// 🪣️ Fill: the largest centred crop with the frame's aspect.
pub fn image_fill(asset: [f64; 2], frame: [f64; 2]) -> Option<ImageFrame> {
    if !usable(&asset) || !usable(&frame) {
        return None;
    }
    let scale = (frame[0] / asset[0]).max(frame[1] / asset[1]);
    let size = [(frame[0] / scale).min(asset[0]), (frame[1] / scale).min(asset[1])];
    Some(framed(asset, [(asset[0] - size[0]) / 2.0, (asset[1] - size[1]) / 2.0, size[0], size[1]], [0.0, 0.0], frame))
}

/// 📦️ Fit: the whole picture inside the frame, the frame shrinking around its centre.
pub fn image_fit(asset: [f64; 2], frame: [f64; 2]) -> Option<ImageFrame> {
    if !usable(&asset) || !usable(&frame) {
        return None;
    }
    let scale = (frame[0] / asset[0]).min(frame[1] / asset[1]);
    let size = [asset[0] * scale, asset[1] * scale];
    Some(ImageFrame { crop: None, offset: [(frame[0] - size[0]) / 2.0, (frame[1] - size[1]) / 2.0], size })
}

/// ↩️ Reset: the whole picture at one local unit per pixel, the top left corner kept.
pub fn image_reset(asset: [f64; 2]) -> Option<ImageFrame> {
    usable(&asset).then_some(ImageFrame { crop: None, offset: [0.0, 0.0], size: asset })
}

/// 🎛️ Drags one of the eight crop handles by `delta` local units: pixels stay where they are, the edges stop at the
/// picture and at one source pixel.
pub fn image_crop_resize(asset: [f64; 2], crop: Option<[f64; 4]>, frame: [f64; 2], handle: usize, delta: [f64; 2]) -> Option<ImageFrame> {
    let [x, y, width, height] = shown(crop, asset);
    if handle > 7 || !usable(&asset) || !usable(&frame) || !usable(&[width, height]) || !delta.iter().all(|value| value.is_finite()) {
        return None;
    }
    let at = handle_points([0.0, 0.0, 1.0, 1.0], 1.0)[handle];
    let axis = |index: usize, start: f64, length: f64| {
        let scale = frame[index] / length;
        let (mut low, mut high) = (0.0, frame[index]);
        if at[index] == 0.0 {
            low = delta[index].clamp(-start * scale, frame[index] - scale);
        }
        if at[index] == 1.0 {
            high = (frame[index] + delta[index]).clamp(scale, (asset[index] - start) * scale);
        }
        (start + low / scale, (high - low) / scale, low, high - low)
    };
    let (left, across) = (axis(0, x, width), axis(1, y, height));
    Some(framed(asset, [left.0, across.0, left.1, across.1], [left.2, across.2], [left.3, across.3]))
}

/// ✋️ Pans the picture inside an unchanged frame.
pub fn image_crop_pan(asset: [f64; 2], crop: Option<[f64; 4]>, frame: [f64; 2], delta: [f64; 2]) -> Option<ImageFrame> {
    let [x, y, width, height] = shown(crop, asset);
    if !usable(&asset) || !usable(&frame) || !usable(&[width, height]) || !delta.iter().all(|value| value.is_finite()) {
        return None;
    }
    let left = (x - delta[0] * width / frame[0]).clamp(0.0, (asset[0] - width).max(0.0));
    let top = (y - delta[1] * height / frame[1]).clamp(0.0, (asset[1] - height).max(0.0));
    Some(framed(asset, [left, top, width, height], [0.0, 0.0], frame))
}

/// 👻️ Where the whole picture lies in local units, shown dimmed behind the frame while cropping.
pub fn image_source_rectangle(asset: [f64; 2], crop: Option<[f64; 4]>, frame: [f64; 2]) -> Option<[f64; 4]> {
    let [x, y, width, height] = shown(crop, asset);
    if !usable(&asset) || !usable(&frame) || !usable(&[width, height]) {
        return None;
    }
    let scale = [frame[0] / width, frame[1] / height];
    Some([0.0 - x * scale[0], 0.0 - y * scale[1], asset[0] * scale[0], asset[1] * scale[1]])
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
