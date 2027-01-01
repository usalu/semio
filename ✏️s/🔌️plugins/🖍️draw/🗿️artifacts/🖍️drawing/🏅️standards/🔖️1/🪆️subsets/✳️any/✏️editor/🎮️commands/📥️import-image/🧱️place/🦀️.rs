//! 🧱️ The one way an admitted picture becomes drawing mutations, shared by every `importImage` route: its asset is named by
//! its content, and a new image layer shows it or a given image layer takes it.

use semio_s_artifact_draw_drawing_model::image_crop::DrawingImageCrop;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{default_drawing_transform, layer_base, layer_id, DrawingImageAsset, DrawingImageBody, DrawingLayerBase, DrawingLayerNode};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;

fn hexadecimal(digest: &[u8]) -> String {
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// 🧾️ The content identity of a source, accumulated as its bytes arrive.
#[derive(Default)]
pub struct ContentHasher(semio_framework_hash::Sha256);
impl ContentHasher {
    /// ➕️ Consumes the next source slice in order.
    pub fn update(&mut self, bytes: &[u8]) { self.0.update(bytes); }
    /// 🔑️ Returns the lowercase SHA-256 content identity.
    pub fn finish(self) -> String { hexadecimal(&self.0.finalize()) }
}

/// 🆔️ The id of the layer of the file at `index` of the import that `seed` names.
pub fn layer_identity(seed: &[u8], index: usize) -> String {
    let mut hash = semio_framework_hash::Sha256::new();
    hash.update(b"semio.draw.image-batch/v1");
    hash.update(b"layer");
    hash.update(&(seed.len() as u64).to_be_bytes());
    hash.update(seed);
    hash.update(&(index as u64).to_be_bytes());
    format!("layer-{}", hexadecimal(&hash.finalize()))
}

/// 🔁️ The image layer whose asset the picked file replaces.
#[derive(Clone, Debug)]
pub struct Replacement {
    pub layer: String,
    pub size: [f64; 2],
    pub old_pixels: Option<[f64; 2]>,
    pub crop: Option<DrawingImageCrop>,
}

/// 📍️ Where the pictures of one import go, as it was when the import began.
#[derive(Clone, Debug)]
pub struct Destination {
    pub parent: Option<String>,
    pub index: Option<usize>,
    pub replacement: Option<Replacement>,
}

fn find<'a>(node: &'a DrawingLayerNode, id: &str, locked: bool) -> Option<(&'a DrawingLayerNode, bool)> {
    let locked = locked || layer_base(node).locked;
    if layer_id(node).eq_str(id) {
        return Some((node, locked));
    }
    let DrawingLayerNode::Group(group) = node else { return None };
    (0..group.children.len()).filter_map(|index| group.children.get(index)).find_map(|child| find(child, id, locked))
}

fn locate<'a>(snapshot: &'a DrawingSnapshot, id: &str) -> Option<(&'a DrawingLayerNode, bool)> {
    (0..snapshot.layers.len()).filter_map(|index| snapshot.layers.get(index)).find_map(|node| find(node, id, false))
}

/// 🧭️ Checks the asked parent and replaced layer against the drawing and clamps the asked position. The error is a notice code.
pub fn resolve(snapshot: &DrawingSnapshot, parent: Option<String>, index: Option<usize>, replace: Option<&str>) -> Result<Destination, &'static str> {
    let extent = match parent.as_deref() {
        None => snapshot.layers.len(),
        Some(id) => match locate(snapshot, id) {
            Some((DrawingLayerNode::Group(group), false)) => group.children.len(),
            Some((DrawingLayerNode::Group(_), true)) => return Err("drawing.layer.destination-locked"),
            _ => return Err("drawing.layer.drop-target-gone"),
        },
    };
    let replacement = match replace {
        None => None,
        Some(layer) => {
            let Some((DrawingLayerNode::Image(image), false)) = locate(snapshot, layer) else { return Err("drawing.import.replace-target") };
            let old_pixels = snapshot.assets.get(&image.image_key).map(|asset| [f64::from(asset.width), f64::from(asset.height)]);
            Some(Replacement { layer: layer.to_string(), size: [image.width, image.height], old_pixels, crop: image.crop })
        }
    };
    Ok(Destination { parent, index: index.map(|index| index.min(extent)), replacement })
}

/// 🖼️ One picture to place. `point` is the world point it is centred on; `left` overrides its left edge; `shift` counts
/// the layers this import already put before it.
pub struct Placement<'a> {
    pub layer: String,
    pub name: &'a str,
    pub asset: String,
    pub size: [u32; 2],
    pub point: Option<[f64; 2]>,
    pub left: Option<f64>,
    pub shift: usize,
}

/// 📤️ The mutations of one picture, the layer to select and, for a new layer, its right edge.
pub struct Placed {
    pub mutations: Vec<DrawingMutation>,
    pub selected: String,
    pub right: Option<f64>,
}

/// 🫳️ `pixels` is the picture to add, `None` when this import already carries it.
pub fn place(destination: &Destination, pixels: Option<DrawingImageAsset>, placement: Placement<'_>) -> Placed {
    let [width, height] = placement.size.map(f64::from);
    let mut mutations = Vec::with_capacity(2);
    if let Some(asset) = pixels {
        mutations.push(DrawingMutation::ImportImageAsset(semio_s_artifact_draw_drawing_structure::import_image_asset::mutation::ImportImageAsset { asset_id: placement.asset.clone().into(), asset }));
    }
    if let Some(replacement) = &destination.replacement {
        let crop = replacement.crop.and_then(|crop| replacement.old_pixels.and_then(|old| crop.rescaled(old, [width, height])));
        mutations.push(DrawingMutation::UpdateImage(semio_s_artifact_draw_drawing_style::update_image::mutation::UpdateImage { layer_id: replacement.layer.clone().into(), image_key: placement.asset.into(), width: replacement.size[0], height: replacement.size[1], crop }));
        return Placed { mutations, selected: replacement.layer.clone(), right: None };
    }
    let mut transform = default_drawing_transform();
    transform.x = placement.left.unwrap_or_else(|| placement.point.map_or(0.0, |[x, _]| x - width / 2.0));
    transform.y = placement.point.map_or(0.0, |[_, y]| y - height / 2.0);
    let right = transform.x + width;
    let name = if placement.name.is_empty() { "Image" } else { placement.name };
    let base = DrawingLayerBase { id: placement.layer.clone().into(), name: name.to_string().into(), visible: true, locked: false, opacity: 1.0, blend_mode: "normal".to_string().into(), transform, attributes: Default::default() };
    let layer = DrawingLayerNode::Image(DrawingImageBody { base, image_key: placement.asset.into(), width, height, crop: None });
    let index = destination.index.map(|index| index + placement.shift);
    mutations.push(DrawingMutation::CreateLayer(semio_s_artifact_draw_drawing_structure::create_layer::mutation::CreateLayer { parent_id: destination.parent.clone().map(Into::into), index, layer: Box::new(layer) }));
    Placed { mutations, selected: placement.layer, right: Some(right) }
}
