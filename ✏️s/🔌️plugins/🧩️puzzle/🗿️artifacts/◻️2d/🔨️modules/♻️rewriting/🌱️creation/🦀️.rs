//! 🌱️ Shape, size, handles and position of created nodes, taken from the kind catalogue or a placed node of the same kind.
use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_4, TAU};

use semio_s_artifact_puzzle_2d_mutations::Puzzle2dSnapshot;
use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::records::{Puzzle2dCatalogNodeKind, Puzzle2dHandle, Puzzle2dNode};
use semio_s_trinity_port_graph_rewriting::{PatternPort, PortDirection, Rule};

use crate::projection::{extent, port_id};

const GAP: f64 = 8.0;
const RINGS: u32 = 8;

/// 🧩️ One handle a node of a kind carries, addressed by its port id.
#[derive(Clone)]
pub(crate) struct Template {
    pub port: String,
    pub handle: Puzzle2dHandle,
}

impl Template {
    pub(crate) fn kind(&self) -> String {
        self.handle.handle_kind.as_ref().map(|kind| kind.to_string_owner()).unwrap_or_default()
    }
}

pub(crate) fn catalog_kind<'a>(snapshot: &'a Puzzle2dSnapshot, kind: &str) -> Option<&'a Puzzle2dCatalogNodeKind> {
    snapshot.meta.kind_catalogs.as_ref()?.nodes.iter().find(|entry| entry.id.eq_str(kind))
}

pub(crate) fn prototype<'a>(snapshot: &'a Puzzle2dSnapshot, kind: &str) -> Option<&'a Puzzle2dNode> {
    snapshot.nodes.iter().find(|node| node.node_kind.as_ref().is_some_and(|other| other.eq_str(kind)))
}

/// 🪝️ The handles of a kind: the catalogue's templates, else those of the first placed node of that kind.
pub(crate) fn templates(snapshot: &Puzzle2dSnapshot, kind: &str) -> Vec<Template> {
    if kind.is_empty() {
        return Vec::new();
    }
    if let Some(entry) = catalog_kind(snapshot, kind).filter(|entry| !entry.handles.is_empty()) {
        return entry
            .handles
            .iter()
            .enumerate()
            .map(|(index, template)| {
                let own = template.id.to_string_owner();
                Template {
                    port: if own.is_empty() { format!("v{index}") } else { own },
                    handle: Puzzle2dHandle { handle_kind: template.handle_kind.clone(), angle: template.angle, radius: template.radius, ..Puzzle2dHandle::default() },
                }
            })
            .collect();
    }
    prototype(snapshot, kind).map_or_else(Vec::new, |node| {
        let owner = node.id.to_string_owner();
        node.handles.iter().map(|handle| Template { port: port_id(&owner, &handle.id.to_string_owner()).to_string(), handle: Puzzle2dHandle { locked: None, ..handle.clone() } }).collect()
    })
}

/// 🤝️ Pairs declared ports with templates, first by port id and then by handle kind; returns each port's template and the unused ones.
pub(crate) fn pair(ports: &[(String, String)], templates: &[Template]) -> (Vec<Option<usize>>, Vec<usize>) {
    let mut used = vec![false; templates.len()];
    let mut paired = vec![None; ports.len()];
    for by_id in [true, false] {
        for (at, (id, kind)) in ports.iter().enumerate() {
            if paired[at].is_some() {
                continue;
            }
            let found = templates.iter().enumerate().position(|(index, template)| {
                !used[index] && if by_id { template.port == *id && (kind.is_empty() || template.kind() == *kind) } else { !kind.is_empty() && template.kind() == *kind }
            });
            if let Some(index) = found {
                used[index] = true;
                paired[at] = Some(index);
            }
        }
    }
    let unused = (0..templates.len()).filter(|index| !used[*index]).collect();
    (paired, unused)
}

/// 📜️ Declares on every created node the handles its kind carries, so the engine's graph and the document agree across steps.
pub(crate) fn complete_rule(mut rule: Rule, snapshot: &Puzzle2dSnapshot) -> Rule {
    let preserved: BTreeSet<String> = rule.left.nodes.iter().map(|node| node.var.clone()).collect();
    for node in rule.right.nodes.iter_mut().filter(|node| !node.ensure && !preserved.contains(&node.var)) {
        let Some(kind) = node.kind.as_deref() else { continue };
        let templates = templates(snapshot, kind);
        let declared: Vec<(String, String)> = node.ports.iter().map(|port| (port.id.clone(), port.kind.clone().unwrap_or_default())).collect();
        let (_, unused) = pair(&declared, &templates);
        let mut taken: BTreeSet<String> = declared.into_iter().map(|(id, _)| id).collect();
        for index in unused {
            let template = &templates[index];
            let mut id = template.port.clone();
            while !taken.insert(id.clone()) {
                id.push('-');
            }
            let kind = template.kind();
            node.ports.push(PatternPort { id, kind: (!kind.is_empty()).then_some(kind), direction: Some(PortDirection::Undirected), any: false, free: false });
        }
    }
    rule
}

/// 🧭️ An angle no handle of `taken` uses, stepping round the rim in eighths and then finer.
pub(crate) fn free_angle(taken: &[f64]) -> f64 {
    let clear = |angle: f64| taken.iter().all(|other| (angle - other).rem_euclid(TAU).min((other - angle).rem_euclid(TAU)) > 0.05);
    [FRAC_PI_4, FRAC_PI_4 / 2.0, FRAC_PI_4 / 4.0]
        .into_iter()
        .flat_map(|step| (0..(TAU / step).round() as u32).map(move |index| f64::from(index) * step))
        .find(|&angle| clear(angle))
        .unwrap_or_default()
}

fn reach(node: &Puzzle2dNode) -> f64 {
    let (width, height) = extent(node);
    if crate::projection::is_rectangle(node) { width.hypot(height) / 2.0 } else { width / 2.0 }
}

/// 📍️ The nearest spot to `(node.x, node.y)` where the node overlaps no other one: the spot itself, then rings around it.
pub(crate) fn free_position(snapshot: &Puzzle2dSnapshot, node: &Puzzle2dNode) -> (f64, f64) {
    let own = reach(node);
    let clear = |x: f64, y: f64| snapshot.nodes.iter().all(|other| other.id == node.id || (other.x - x).hypot(other.y - y) >= own + reach(other) + GAP);
    if clear(node.x, node.y) {
        return (node.x, node.y);
    }
    let pitch = 2.0 * own + GAP;
    for ring in 1..=RINGS {
        let spots = 8 * ring;
        for spot in 0..spots {
            let angle = TAU * f64::from(spot) / f64::from(spots);
            let (x, y) = (node.x + pitch * f64::from(ring) * angle.cos(), node.y + pitch * f64::from(ring) * angle.sin());
            let (x, y) = ((x * 1000.0).round() / 1000.0, (y * 1000.0).round() / 1000.0);
            if clear(x, y) {
                return (x, y);
            }
        }
    }
    let right = snapshot.nodes.iter().map(|other| other.x + reach(other)).fold(node.x, f64::max);
    (right + own + GAP, node.y)
}
