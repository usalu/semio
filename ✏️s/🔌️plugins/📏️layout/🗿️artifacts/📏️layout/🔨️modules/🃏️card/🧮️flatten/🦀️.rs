//! 🧮️ Turns the node tree into the ordered list an encoder writes: every primitive carries its full map and clips.

use crate::drawing::{apply, compose, CardAffine, CardDrawing, CardImage, CardNode, CardPath, CardRule, CardSegment};
use std::rc::Rc;

/// ✂️ One clip outline in the target space; nested clips intersect.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedClip {
    pub segments: Vec<CardSegment>,
    pub rule: CardRule,
    pub parent: Option<Rc<PlacedClip>>,
}

/// 🧱️ One primitive in paint order. `map` takes its local coordinates to the target space; a stroke is widened before `map`.
#[derive(Clone, Debug, PartialEq)]
pub enum CardPrimitive<'a> {
    Path { path: &'a CardPath, map: CardAffine, clip: Option<Rc<PlacedClip>> },
    Image { image: &'a CardImage, map: CardAffine, clip: Option<Rc<PlacedClip>> },
    /// 🫧️ Starts a translucent group: what follows until the matching [`CardPrimitive::Close`] fades by `alpha` as one unit.
    Open { alpha: f32 },
    Close,
}

/// 🧮️ Lists the primitives of `drawing` placed by `map`.
pub fn flatten<'a>(drawing: &'a CardDrawing, map: &CardAffine) -> Vec<CardPrimitive<'a>> {
    let mut out = Vec::new();
    collect(&drawing.nodes, map, None, &mut out);
    out
}

fn collect<'a>(nodes: &'a [CardNode], map: &CardAffine, clip: Option<&Rc<PlacedClip>>, out: &mut Vec<CardPrimitive<'a>>) {
    for node in nodes {
        match node {
            CardNode::Path(path) => out.push(CardPrimitive::Path { path, map: *map, clip: clip.cloned() }),
            CardNode::Image(image) => out.push(CardPrimitive::Image { image, map: *map, clip: clip.cloned() }),
            CardNode::Group { transform, clip: own, alpha, children } => {
                let map = compose(map, transform);
                let own = own.as_ref().map(|own| {
                    let segments = own.segments.iter().map(|segment| segment.map(|point| apply(&map, point))).collect();
                    Rc::new(PlacedClip { segments, rule: own.rule, parent: clip.cloned() })
                });
                let faded = *alpha < 1.0;
                if faded {
                    out.push(CardPrimitive::Open { alpha: alpha.max(0.0) });
                }
                collect(children, &map, own.as_ref().or(clip), out);
                if faded {
                    out.push(CardPrimitive::Close);
                }
            }
        }
    }
}
