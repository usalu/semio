//! 🗂️ Source layers resolved through the request's mappings into the drawing's target layers.

use super::paint::{parse_color, parse_linear};
use crate::request::IconRenderLayerMappingFields;

/// 🎯️ One drawing layer with the line style its sources ask for.
pub(super) struct Target {
    pub name: String,
    pub color: Option<[f32; 4]>,
    pub width: Option<f32>,
}

/// 🚏️ Where one source layer goes and how its faces are painted.
#[derive(Clone, Copy)]
pub(super) struct Route {
    pub target: u32,
    pub fill: Option<[f32; 3]>,
    pub opacity: f32,
}

/// 🗺️ Targets in the order their first source appears; a hidden source has no route.
pub(super) struct LayerTable {
    pub targets: Vec<Target>,
    routes: Vec<Option<Route>>,
}

impl LayerTable {
    pub(super) fn new(sources: &[String], mappings: &[IconRenderLayerMappingFields], line_scale: f32) -> Self {
        let find = |source: &str| mappings.iter().find(|mapping| mapping.source == source);
        let mut table = Self { targets: Vec::new(), routes: Vec::with_capacity(sources.len()) };
        for source in sources {
            let mapping = find(source);
            if mapping.is_some_and(|mapping| !mapping.visible) {
                table.routes.push(None);
                continue;
            }
            let name = mapping.and_then(|mapping| mapping.target.as_ref()).unwrap_or(source);
            let target = table.targets.iter().position(|target| &target.name == name).unwrap_or_else(|| {
                table.targets.push(Target { name: name.clone(), color: None, width: None });
                table.targets.len() - 1
            });
            table.routes.push(Some(Route { target: target as u32, fill: mapping.and_then(|mapping| mapping.fill_color.as_deref()).map(parse_linear), opacity: mapping.and_then(|mapping| mapping.opacity).unwrap_or(1.0) as f32 }));
        }
        for mapping in mappings {
            let Some(route) = sources.iter().position(|source| source == &mapping.source).and_then(|source| table.routes[source]) else { continue };
            let target = &mut table.targets[route.target as usize];
            target.color = target.color.or_else(|| mapping.color.as_deref().map(parse_color));
            target.width = target.width.or(mapping.width.map(|width| width * line_scale));
        }
        table
    }

    pub(super) fn route(&self, source: u16) -> Option<Route> {
        self.routes.get(usize::from(source)).copied().flatten()
    }

    /// 🏷️ Whether any target is named and therefore gets its own group.
    pub(super) fn grouped(&self) -> bool {
        self.targets.iter().any(|target| !target.name.is_empty())
    }
}
