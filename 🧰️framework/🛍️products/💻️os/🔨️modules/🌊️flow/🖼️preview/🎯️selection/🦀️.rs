//! 🎯️ Which nodes a preview shows and which surface their shapes need: the selected nodes, otherwise every node with preview on.

use crate::{preview_shape_items_for_widget, PreviewChannelItem, PreviewInlineGeometry};
use std::collections::{BTreeSet, HashSet};

/// 🪟️ The surface the shown shapes need: a mix of drawings and geometry needs the 3D one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PreviewSurface {
    #[default]
    Empty,
    Drawing,
    Geometry,
}

impl PreviewSurface {
    /// 🏷️ The name the language-neutral cases use.
    pub fn name(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Drawing => "drawing",
            Self::Geometry => "geometry",
        }
    }
}

/// 🧩️ One shown item of one node.
pub struct PreviewShape<'widget, 'eval> {
    pub widget: &'widget str,
    pub item: PreviewChannelItem<'eval>,
}

impl PreviewShape<'_, '_> {
    /// 🏷️ What the item is: a drawing, a kernel handle or one inline geometry.
    pub fn kind(&self) -> &'static str {
        match &self.item.inline {
            Some(PreviewInlineGeometry::Point { .. }) => "point",
            Some(PreviewInlineGeometry::Vector { .. }) => "vector",
            Some(PreviewInlineGeometry::Plane { .. }) => "plane",
            Some(PreviewInlineGeometry::Mesh { .. }) => "mesh",
            None if self.item.drawing => "drawing",
            None => "handle",
        }
    }
}

/// 👁️ The nodes a preview shows, in widget order: the selected ones whatever their toggle, otherwise every node with preview on.
pub fn preview_shown_widgets<'widget>(widgets: &[&'widget str], preview_off: &[String], selected: &[String]) -> Vec<&'widget str> {
    if !selected.is_empty() {
        let selected: HashSet<_> = selected.iter().map(String::as_str).collect();
        let chosen: Vec<_> = widgets.iter().copied().filter(|widget| selected.contains(*widget)).collect();
        if !chosen.is_empty() {
            return chosen;
        }
    }
    let preview_off: HashSet<_> = preview_off.iter().map(String::as_str).collect();
    widgets.iter().copied().filter(|widget| !preview_off.contains(*widget)).collect()
}

/// 🖼️ The shapes of the `shown` nodes item by item, each kernel or drawing object once, and the surface they need.
pub fn preview_shapes<'widget, 'eval>(eval: &'eval semio_framework_pack_json::Value, shown: &[&'widget str]) -> (PreviewSurface, Vec<PreviewShape<'widget, 'eval>>) {
    let mut surface = PreviewSurface::Empty;
    let mut seen = BTreeSet::new();
    let mut shapes = Vec::new();
    for &widget in shown {
        for item in preview_shape_items_for_widget(eval, widget) {
            if !item.handle.is_empty() && !seen.insert(item.handle.clone()) {
                continue;
            }
            surface = match (surface, item.drawing) {
                (PreviewSurface::Geometry, _) | (_, false) => PreviewSurface::Geometry,
                _ => PreviewSurface::Drawing,
            };
            shapes.push(PreviewShape { widget, item });
        }
    }
    (surface, shapes)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
