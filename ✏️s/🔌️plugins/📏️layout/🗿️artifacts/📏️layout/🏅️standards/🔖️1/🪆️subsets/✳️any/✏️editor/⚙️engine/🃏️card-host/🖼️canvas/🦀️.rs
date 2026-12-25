//! 🖼️ Canvas host nodes of a card: card-local geometry, the placement as node `transform`, clips in page coordinates.

use crate::encode::{base64, json_string, segments_json};
use crate::paint::image_map;
use crate::{CardFinished, FAULT_NODE, FAULT_PICTURE};
use semio_s_artifact_layout_card::drawing::placement;
use semio_s_artifact_layout_card::*;
use std::cell::Cell;
use std::rc::Rc;

/// 🖼️ Encodes straight RGBA8 pixels as a PNG file.
pub type CardPng = fn(u32, u32, &[u8]) -> Option<Vec<u8>>;

thread_local! {
    static ENCODES: Cell<u64> = const { Cell::new(0) };
}

/// 🔢️ Placements serialised on this thread, the work a render pays.
pub fn encodes() -> u64 {
    ENCODES.get()
}

fn image_urls(finished: &CardFinished, png: CardPng) -> &[Rc<str>] {
    finished.images.get_or_init(|| {
        let urls: Vec<Rc<str>> = flatten(&finished.drawing, &IDENTITY).into_iter().filter_map(|primitive| match primitive {
            CardPrimitive::Image { image, .. } => Some(png(image.columns, image.rows, &image.pixels).map_or_else(|| Rc::from(""), |bytes| Rc::from(format!("data:image/png;base64,{}", base64(&bytes))))),
            _ => None,
        }).collect();
        finished.encoded_bytes.set(finished.encoded_bytes.get() + urls.iter().map(|url| url.len()).sum::<usize>());
        urls
    })
}

fn finite_segments(segments: &[CardSegment]) -> bool {
    segments.iter().flat_map(CardSegment::points).flatten().all(f64::is_finite)
}

fn finite(map: &CardAffine, primitive: &CardPrimitive<'_>) -> bool {
    let mut clip = match primitive {
        CardPrimitive::Path { clip, .. } | CardPrimitive::Image { clip, .. } => clip.as_deref(),
        CardPrimitive::Open { .. } | CardPrimitive::Close => None,
    };
    while let Some(outline) = clip {
        if !finite_segments(&outline.segments) {
            return false;
        }
        clip = outline.parent.as_deref();
    }
    map.iter().all(|value| value.is_finite()) && match primitive {
        CardPrimitive::Path { path, .. } => {
            finite_segments(&path.segments)
                && path.fill.iter().chain(path.stroke.iter().map(|stroke| &stroke.color)).flatten().all(|channel| channel.is_finite())
                && path.stroke.as_ref().is_none_or(|stroke| stroke.dash.iter().chain([&stroke.width, &stroke.miter_limit, &stroke.dash_offset]).all(|value| value.is_finite()))
        }
        CardPrimitive::Image { image, .. } => image.size.iter().all(|value| value.is_finite()),
        CardPrimitive::Open { .. } | CardPrimitive::Close => true,
    }
}

/// 🚧️ The grey cross shown where a part of the card cannot reach the canvas.
fn broken(id: &str, index: usize, map: &CardAffine, size: [f64; 2]) -> String {
    let map = if map.iter().all(|value| value.is_finite()) { *map } else { IDENTITY };
    let [width, height] = size.map(|side| if side.is_finite() { side } else { 0.0 });
    let mut cross = drawing::rectangle(0.0, 0.0, width, height);
    cross.extend([CardSegment::Move { to: [0.0, 0.0] }, CardSegment::Line { to: [width, height] }, CardSegment::Move { to: [width, 0.0] }, CardSegment::Line { to: [0.0, height] }]);
    format!("{{\"id\":{},\"transform\":[{}],\"segments\":{},\"stroke\":{{\"color\":[0.75,0.35,0.2,1],\"width\":1}}}}", json_string(&format!("{id}.card.broken{index}")), map.map(|value| value.to_string()).join(","), segments_json(&cross))
}

/// 🖼️ One JSON node per primitive of `finished` placed into `[x, y, width, height]` turned by `rotation` radians,
/// serialised once per drawing and placement.
pub fn layers(id: &str, finished: &CardFinished, bounds: [f64; 4], rotation: f64, png: CardPng) -> Rc<[String]> {
    let at = [bounds[0], bounds[1], bounds[2], bounds[3], rotation].map(f64::to_bits);
    if let Some((placed, nodes)) = finished.nodes.borrow().get(id) {
        if *placed == at {
            return nodes.clone();
        }
    }
    let nodes: Rc<[String]> = encode(id, finished, bounds, rotation, png).into();
    ENCODES.set(ENCODES.get() + 1);
    let size = |nodes: &[String]| nodes.iter().map(String::len).sum::<usize>();
    let old = finished.nodes.borrow_mut().insert(id.into(), (at, nodes.clone())).map_or(0, |(_, old)| size(&old));
    finished.encoded_bytes.set(finished.encoded_bytes.get() + size(&nodes) - old);
    nodes
}

fn encode(id: &str, finished: &CardFinished, bounds: [f64; 4], rotation: f64, png: CardPng) -> Vec<String> {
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
        let picture = matches!(primitive, CardPrimitive::Image { .. }).then(|| {
            images += 1;
            &urls[images - 1]
        });
        let sound = finite(&map, &primitive);
        if !sound || picture.is_some_and(|url| url.is_empty()) {
            finished.faults.set(finished.faults.get() | if sound { FAULT_PICTURE } else { FAULT_NODE });
            return Some(broken(id, index, &placement(finished.drawing.size, x, y, width, height, rotation), finished.drawing.size));
        }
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
                let window = if image.window == [0.0, 0.0, 1.0, 1.0] { String::new() } else { format!(",\"originalWindow\":[{}]", image.window.map(|value| value.to_string()).join(",")) };
                node.push_str(&format!(",\"image\":{{\"src\":\"{}\",\"width\":{},\"height\":{}{window}}}", picture.map_or("", |url| url), image.size[0], image.size[1]));
            }
        }
        node.push('}');
        Some(node)
    }).collect()
}
