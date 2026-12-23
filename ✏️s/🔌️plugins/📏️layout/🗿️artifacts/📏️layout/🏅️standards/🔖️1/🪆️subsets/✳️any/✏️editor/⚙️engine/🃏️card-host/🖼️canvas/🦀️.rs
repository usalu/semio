//! 🖼️ Canvas host nodes of a card: card-local geometry, the placement as node `transform`, clips in page coordinates.

use crate::encode::{base64, json_string, segments_json};
use crate::paint::image_map;
use crate::CardFinished;
use semio_s_artifact_layout_card::drawing::placement;
use semio_s_artifact_layout_card::*;
use std::rc::Rc;

/// 🖼️ Encodes straight RGBA8 pixels as a PNG file.
pub type CardPng = fn(u32, u32, &[u8]) -> Option<Vec<u8>>;

fn image_urls(finished: &CardFinished, png: CardPng) -> &[Rc<str>] {
    finished.images.get_or_init(|| {
        flatten(&finished.drawing, &IDENTITY).into_iter().filter_map(|primitive| match primitive {
            CardPrimitive::Image { image, .. } => Some(png(image.columns, image.rows, &image.pixels).map_or_else(|| Rc::from(""), |bytes| Rc::from(format!("data:image/png;base64,{}", base64(&bytes))))),
            _ => None,
        }).collect()
    })
}

/// 🖼️ One JSON node per primitive of `finished` placed into `[x, y, width, height]` turned by `rotation` radians.
pub fn layers(id: &str, finished: &CardFinished, bounds: [f64; 4], rotation: f64, png: CardPng) -> Vec<String> {
    let [x, y, width, height] = bounds;
    let map = placement(finished.drawing.size, x, y, width, height, rotation);
    let urls = image_urls(finished, png);
    let mut images = 0;
    let (mut groups, mut opened): (Vec<String>, usize) = (Vec::new(), 0);
    flatten(&finished.drawing, &map).into_iter().enumerate().filter_map(|(index, primitive)| {
        let (map, clip) = match &primitive {
            CardPrimitive::Path { map, clip, .. } => (*map, clip.clone()),
            CardPrimitive::Image { image, map, clip } => (image_map(map, image), clip.clone()),
            CardPrimitive::Open { alpha } => {
                groups.push(format!("{{\"id\":{},\"opacity\":{alpha},\"blendMode\":\"normal\"}}", json_string(&format!("{id}.card.g{opened}"))));
                opened += 1;
                return None;
            }
            CardPrimitive::Close => {
                groups.pop();
                return None;
            }
        };
        let matrix = map.map(|value| value.to_string()).join(",");
        let mut node = format!("{{\"id\":{},\"transform\":[{matrix}]", json_string(&format!("{id}.card.{index}")));
        let mut clips = Vec::new();
        let mut next = clip.as_deref();
        while let Some(clip) = next {
            let rule = if clip.rule == CardRule::EvenOdd { "evenodd" } else { "nonzero" };
            clips.push(format!("{{\"segments\":{},\"fillRule\":\"{rule}\"}}", segments_json(&clip.segments)));
            next = clip.parent.as_deref();
        }
        if !clips.is_empty() {
            clips.reverse();
            node.push_str(&format!(",\"clipPaths\":[{}]", clips.join(",")));
        }
        if !groups.is_empty() {
            node.push_str(&format!(",\"groups\":[{}]", groups.join(",")));
        }
        match primitive {
            CardPrimitive::Open { .. } | CardPrimitive::Close => {}
            CardPrimitive::Path { path, .. } => {
                let rule = if path.rule == CardRule::EvenOdd { "evenodd" } else { "nonzero" };
                node.push_str(&format!(",\"segments\":{},\"fillRule\":\"{rule}\"", segments_json(&path.segments)));
                let color = |color: CardColor| color.map(|value| value.to_string()).join(",");
                if let Some(fill) = path.fill {
                    node.push_str(&format!(",\"fill\":{{\"color\":[{}]}}", color(fill)));
                }
                if let Some(stroke) = &path.stroke {
                    let cap = ["butt", "round", "square"][stroke.cap as usize];
                    let join = ["miter", "round", "bevel"][stroke.join as usize];
                    let dash = stroke.dash.iter().map(f64::to_string).collect::<Vec<_>>().join(",");
                    node.push_str(&format!(",\"stroke\":{{\"color\":[{}],\"width\":{},\"cap\":\"{cap}\",\"join\":\"{join}\",\"miterLimit\":{},\"dash\":[{dash}],\"dashOffset\":{}}}", color(stroke.color), stroke.width, stroke.miter_limit, stroke.dash_offset));
                }
            }
            CardPrimitive::Image { image, .. } => {
                node.push_str(&format!(",\"image\":{{\"src\":\"{}\",\"width\":{},\"height\":{}}}", urls[images], image.size[0], image.size[1]));
                images += 1;
            }
        }
        node.push('}');
        Some(node)
    }).collect()
}
