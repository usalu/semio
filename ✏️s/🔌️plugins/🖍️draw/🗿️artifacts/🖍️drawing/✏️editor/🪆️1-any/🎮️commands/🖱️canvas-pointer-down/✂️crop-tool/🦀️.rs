//! ✂️ Cropping on the canvas: the draft of the image being cropped, its handle and pan drags, the one edit it commits and
//! the preview the canvas paints. Nothing is written until the commit, so the whole session is one undo step.

use super::*;
use semio_s_artifact_draw_drawing_geometry::crop::{image_crop_pan, image_crop_resize, image_source_rectangle};
use semio_s_artifact_draw_drawing_geometry::handles::handle_points;
use semio_s_artifact_draw_drawing_model::image_crop::DrawingImageCrop;
use semio_s_artifact_draw_drawing_model::DrawingTransform;

/// ✋️ One handle drag (`handle` 0–7) or pan of the picture, with what the image showed at the press.
#[derive(Clone, Copy, Debug, PartialEq)]
struct DrawingCropDrag {
    handle: Option<usize>,
    start: [f64; 2],
    crop: Option<[f64; 4]>,
    offset: [f64; 2],
    size: [f64; 2],
}

/// 🖼️ The image being cropped. `offset` and `size` place the frame in the local space the layer had when entered.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingCropDraft {
    pub layer_id: String,
    image_key: String,
    asset: [f64; 2],
    transform: DrawingTransform,
    world: [f64; 6],
    entered: (Option<[f64; 4]>, [f64; 2]),
    crop: Option<[f64; 4]>,
    offset: [f64; 2],
    size: [f64; 2],
    drag: Option<DrawingCropDrag>,
}

/// 👻️ What the canvas paints of a crop in progress: the frame as a matrix, its size and visible asset rectangle, and where
/// the whole picture lies in the frame's local units.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingCropPreview {
    pub layer_id: String,
    pub transform: [f64; 6],
    pub size: [f64; 2],
    pub crop: Option<[f64; 4]>,
    pub source: [f64; 4],
}

/// 🖱️ A press while cropping: the world point and the handle reach in world units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawingCropPress {
    pub world: [f64; 2],
    pub tolerance: f64,
}

fn apply([a, b, c, d, e, f]: [f64; 6], [x, y]: [f64; 2]) -> [f64; 2] {
    [a * x + c * y + e, b * x + d * y + f]
}

impl DrawingCropDraft {
    /// 🚪️ Enters `layer_id` when it is an editable image with its asset present and a regular placement.
    pub fn enter(document: &DrawingSnapshot, layer_id: &str) -> Option<Self> {
        let entry = semio_s_artifact_draw_drawing_geometry::drawing_placed_layers(document, &[layer_id]).into_iter().next()?;
        let DrawingLayerNode::Image(image) = entry.layer else { return None };
        if !entry.editable {
            return None;
        }
        let image_key = image.image_key.to_string_owner();
        let asset = document.assets.get(&image_key)?;
        let world = multiply(entry.parent, semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&image.base.transform));
        semio_s_artifact_draw_drawing_geometry::inverse(world)?;
        let crop = image.crop.map(|crop| crop.rectangle());
        let size = [image.width, image.height];
        Some(Self { layer_id: layer_id.to_string(), image_key, asset: [f64::from(asset.width), f64::from(asset.height)], transform: image.base.transform.clone(), world, entered: (crop, size), crop, offset: [0.0, 0.0], size, drag: None })
    }

    /// 🔀️ Whether `document` still holds the image exactly as it was entered.
    pub fn holds(&self, document: &DrawingSnapshot) -> bool {
        Self::enter(document, &self.layer_id).is_some_and(|now| now.image_key == self.image_key && now.world == self.world && now.entered == self.entered)
    }

    fn local(&self, world: [f64; 2]) -> Option<[f64; 2]> {
        semio_s_artifact_draw_drawing_geometry::inverse(self.world).map(|inverse| apply(inverse, world))
    }

    fn matrix(&self) -> [f64; 6] {
        multiply(self.world, [1.0, 0.0, 0.0, 1.0, self.offset[0], self.offset[1]])
    }

    fn handle_at(&self, press: DrawingCropPress) -> Option<usize> {
        let points = handle_points([0.0, 0.0, self.size[0], self.size[1]], 1.0);
        let matrix = self.matrix();
        points.into_iter().take(8).enumerate().map(|(index, point)| {
            let [x, y] = apply(matrix, point);
            (index, (x - press.world[0]).hypot(y - press.world[1]))
        }).filter(|(_, distance)| *distance <= press.tolerance).min_by(|left, right| left.1.total_cmp(&right.1)).map(|(index, _)| index)
    }

    fn inside(&self, world: [f64; 2]) -> bool {
        self.local(world).is_some_and(|[x, y]| (0.0..=self.size[0]).contains(&(x - self.offset[0])) && (0.0..=self.size[1]).contains(&(y - self.offset[1])))
    }

    /// 🎯️ Whether a press reaches the frame or one of its handles; a press elsewhere finishes the crop.
    pub fn reaches(&self, press: DrawingCropPress) -> bool {
        self.handle_at(press).is_some() || self.inside(press.world)
    }

    /// ✊️ Grabs the handle under the press, else the picture itself.
    pub fn press(&mut self, press: DrawingCropPress) {
        let handle = self.handle_at(press);
        self.drag = self.local(press.world).map(|start| DrawingCropDrag { handle, start, crop: self.crop, offset: self.offset, size: self.size });
    }

    /// ↔️ Moves the grabbed handle or the picture to the pointer, measured from the press.
    pub fn drag(&mut self, world: [f64; 2]) {
        let Some(drag) = self.drag else { return };
        let Some(point) = self.local(world) else { return };
        let delta = [point[0] - drag.start[0], point[1] - drag.start[1]];
        let next = match drag.handle {
            Some(handle) => image_crop_resize(self.asset, drag.crop, drag.size, handle, delta),
            None => image_crop_pan(self.asset, drag.crop, drag.size, delta),
        };
        if let Some(next) = next {
            self.crop = next.crop;
            self.size = next.size;
            self.offset = [drag.offset[0] + next.offset[0], drag.offset[1] + next.offset[1]];
        }
    }

    pub fn release(&mut self) {
        self.drag = None;
    }

    /// 🧯️ Restores the frame and picture to the start of the current drag.
    pub fn cancel(&mut self) {
        if let Some(drag) = self.drag.take() {
            self.crop = drag.crop;
            self.offset = drag.offset;
            self.size = drag.size;
        }
    }

    /// 📝️ The mutations of the finished crop, none when nothing changed: the image and, when its corner moved, its place.
    pub fn leaves(&self) -> Vec<DrawingMutation> {
        let mut leaves = Vec::new();
        if (self.crop, self.size) != self.entered {
            leaves.push(semio_s_artifact_draw_drawing_style::update_image::mutation::update_image(self.layer_id.as_str().into(), self.image_key.as_str().into(), self.size[0], self.size[1], self.crop.map(DrawingImageCrop::from_rectangle)));
        }
        if self.offset != [0.0, 0.0] {
            let matrix = semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&self.transform);
            let [x, y] = apply(matrix, self.offset);
            let mut next = self.transform.clone();
            next.x = x;
            next.y = y;
            leaves.push(semio_s_artifact_draw_drawing_transform::update_layer_transform::mutation::update_layer_transform(self.layer_id.as_str().into(), next));
        }
        leaves
    }

    pub fn preview(&self) -> Option<DrawingCropPreview> {
        let source = image_source_rectangle(self.asset, self.crop, self.size)?;
        Some(DrawingCropPreview { layer_id: self.layer_id.clone(), transform: self.matrix(), size: self.size, crop: self.crop, source })
    }
}
