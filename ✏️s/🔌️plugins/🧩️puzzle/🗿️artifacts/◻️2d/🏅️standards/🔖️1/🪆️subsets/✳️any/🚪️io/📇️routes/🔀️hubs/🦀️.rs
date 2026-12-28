//! 🔀️ puzzle2d to and from the hub dialects and block2d. Board coordinates are y-down like a `drawing` page; in `kit` and `graph` they are the x and y of a flat piece at z 0.
use super::{Snapshot, NATIVE};
use crate::standards::v1::subsets::any::io::puzzle2d_board_drawing;
use crate::standards::v1::subsets::any::schema::records::{Puzzle2dAttribute, Puzzle2dAuthor, Puzzle2dCatalogHandleKind, Puzzle2dCatalogNodeKind, Puzzle2dCompatSpecificity, Puzzle2dNodeKindPresentation, Puzzle2dEdge, Puzzle2dHandle, Puzzle2dHandleTemplate, Puzzle2dKindCatalogs, Puzzle2dKindCompatibility, Puzzle2dNode, Puzzle2dNodeAnchor};
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry};
use semio_framework_value::{paged::PagedUtf8, ValueError, ValueRefusalKind};
use semio_s_plugin_puzzle_hub_conversions::{self as hubs, hub_export, hub_import, warning, Assembly, HubDiagnostic, Kind, Link, Piece, Port, SemioDrawingSnapshot, SemioGraphSnapshot, SemioKitSnapshot, SemioTableSnapshot};
use semio_s_artifact_block_2d_model::{Block2dHandleKind, Block2dHandleTemplate, Block2dSnapshot};
use semio_s_plugin_block::{BlockAttribute, BlockAuthor, BlockCompatibilityRule};

type Text = PagedUtf8<{ usize::MAX }>;

fn paged(value: &str) -> Text {
    value.into()
}

fn some(value: &str) -> Option<Text> {
    (!value.is_empty()).then(|| paged(value))
}

fn owned(value: &Option<Text>) -> String {
    value.as_ref().map(|value| value.to_string_owner()).unwrap_or_default()
}

/// 🧩️ Every node with its handles, and every edge.
pub fn assembly(snapshot: &Snapshot) -> Assembly {
    let catalogs = snapshot.meta.kind_catalogs.as_ref();
    let kinds = catalogs.map(|catalogs| catalogs.nodes.iter().map(|kind| Kind { id: kind.id.to_string_owner(), name: kind.name.to_string_owner(), category: String::new() }).collect()).unwrap_or_default();
    let pieces = snapshot.nodes.iter().map(|node| {
        let round = !(node.shape.as_ref().is_some_and(|shape| shape.eq_str("rectangle")) || (node.shape.is_none() && node.width.is_some()));
        let radius = node.radius.unwrap_or(24.0);
        let (width, height) = if round { (radius * 2.0, radius * 2.0) } else { (node.width.unwrap_or(48.0), node.height.unwrap_or(48.0)) };
        let scale = node.scale.unwrap_or(1.0);
        Piece {
            id: node.id.to_string_owner(),
            kind: owned(&node.node_kind),
            label: owned(&node.text),
            position: [node.x, node.y, 0.0],
            scale: [scale, scale, 1.0],
            at: [node.x, node.y],
            width,
            height,
            round,
            ports: node.handles.iter().map(|handle| {
                let (sin, cos) = handle.angle.sin_cos();
                Port { id: handle.id.to_string_owner(), kind: owned(&handle.handle_kind), position: [cos * width / 2.0, sin * height / 2.0, 0.0], direction: [cos, sin, 0.0], angle: handle.angle }
            }).collect(),
            ..Piece::default()
        }
    }).collect();
    let mut assembly = Assembly { kinds, pieces, links: Vec::new() };
    assembly.links = snapshot.edges.iter().map(|edge| {
        let (source, target) = (edge.source.to_string_owner(), edge.target.to_string_owner());
        Link { id: edge.id.to_string_owner(), kind: owned(&edge.edge_kind), from: assembly.owner(&source), from_port: source, to: assembly.owner(&target), to_port: target, params: [edge.gap, edge.shift, edge.rise, edge.rotation, edge.turn, edge.tilt, edge.x, edge.y] }
    }).collect();
    assembly
}

/// 🧩️ The smallest puzzle2d holding the assembly: one node per piece at its diagram position, one edge per connection.
pub fn snapshot(assembly: &Assembly) -> Snapshot {
    let mut snapshot = Snapshot::default();
    snapshot.nodes = assembly.pieces.iter().map(|piece| Puzzle2dNode {
        id: paged(&piece.id),
        node_kind: some(&piece.kind),
        shape: some(if piece.round { "circle" } else { "rectangle" }),
        x: piece.at[0],
        y: piece.at[1],
        radius: piece.round.then_some(piece.width / 2.0),
        width: (!piece.round).then_some(piece.width),
        height: (!piece.round).then_some(piece.height),
        text: some(&piece.label),
        icon_kind: None,
        root: None,
        scale: Some(piece.scale[0]).filter(|scale| *scale != 1.0),
        visible: None,
        locked: None,
        anchor: Puzzle2dNodeAnchor::Fixed,
        handles: piece.ports.iter().map(|port| Puzzle2dHandle { id: paged(&port.id), handle_kind: some(&port.kind), angle: port.angle, radius: None, color: None, icon_kind: None, scale: None, visible: None, locked: None }).collect(),
    }).collect();
    snapshot.edges = assembly.links.iter().map(|link| {
        let [gap, shift, rise, rotation, turn, tilt, x, y] = link.params;
        let endpoint = |port: &str, piece: &str| paged(if port.is_empty() { piece } else { port });
        Puzzle2dEdge { id: paged(&link.id), source: endpoint(&link.from_port, &link.from), target: endpoint(&link.to_port, &link.to), edge_kind: some(&link.kind), gap, shift, rise, rotation, turn, tilt, x, y, source_tip: None, target_tip: None, visible: None, locked: None }
    }).collect();
    if !assembly.kinds.is_empty() {
        let nodes = assembly.kinds.iter().map(|kind| Puzzle2dCatalogNodeKind { id: paged(&kind.id), name: paged(&kind.name), label: paged(&kind.name), ..Puzzle2dCatalogNodeKind::default() }).collect();
        snapshot.meta.kind_catalogs = Some(Puzzle2dKindCatalogs { nodes, ..Puzzle2dKindCatalogs::default() });
    }
    snapshot
}

fn dropped(snapshot: &Snapshot) -> Vec<HubDiagnostic> {
    let mut diagnostics = Vec::new();
    if !snapshot.target_regions.is_empty() {
        diagnostics.push(warning("puzzle2d.hub.regions-dropped", "target regions are not pieces and were not exported"));
    }
    if snapshot.meta.kind_catalogs.is_some() || !snapshot.meta.kind_compatibility.is_empty() {
        diagnostics.push(warning("puzzle2d.hub.catalog-dropped", "kind catalog detail and compatibility rules were not exported"));
    }
    diagnostics
}

/// 🧱️ The one node kind a block2d holds: the first catalog kind, else the kind of the first node.
pub fn block(snapshot: &Snapshot) -> Result<(Block2dSnapshot, Vec<HubDiagnostic>), ValueError> {
    let catalogs = snapshot.meta.kind_catalogs.as_ref();
    let catalog_kind = catalogs.and_then(|catalogs| catalogs.nodes.iter().next());
    let id = catalog_kind.map(|kind| kind.id.to_string_owner()).or_else(|| snapshot.nodes.iter().find_map(|node| node.node_kind.as_ref().map(|kind| kind.to_string_owner())));
    let Some(id) = id else { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "puzzle2d holds no node kind to export as a block2d")) };
    let node = snapshot.nodes.iter().find(|node| node.node_kind.as_ref().is_some_and(|kind| kind.eq_str(&id)));
    let mut block = Block2dSnapshot::default();
    block.node_kind.id = id.clone();
    block.node_kind.name = catalog_kind.map_or_else(|| id.clone(), |kind| kind.name.to_string_owner());
    block.node_kind.label = catalog_kind.map_or_else(|| id.clone(), |kind| kind.label.to_string_owner());
    block.node_kind.description = catalog_kind.map_or_else(String::new, |kind| kind.description.to_string_owner());
    block.node_kind.icon = catalog_kind.and_then(|kind| kind.icon.as_ref()).map(Text::to_string_owner);
    block.node_kind.unit = catalog_kind.and_then(|kind| kind.unit.as_ref()).map(Text::to_string_owner);
    if let Some(kind) = catalog_kind {
        block.node_kind.variant = kind.variant.as_ref().map(Text::to_string_owner);
        block.attributes = kind.attributes.iter().map(|row| BlockAttribute {
            key: row.key.to_string_owner(),
            value: row.value.to_string_owner(),
            definition: row.definition.as_ref().map(Text::to_string_owner),
        }).collect();
        block.authors = kind.authors.iter().map(|row| BlockAuthor {
            id: row.id.to_string_owner(),
            name: row.name.to_string_owner(),
            email: row.email.as_ref().map(Text::to_string_owner),
        }).collect();
    }
    if let Some(presentation) = catalog_kind.and_then(|kind| kind.presentation.as_ref()) {
        block.presentation.shape = presentation.shape.as_ref().map(Text::to_string_owner);
        block.presentation.radius = presentation.radius;
        block.presentation.width = presentation.width;
        block.presentation.height = presentation.height;
        block.presentation.color = presentation.color.as_ref().map(Text::to_string_owner);
        block.presentation.icon_kind = presentation.icon_kind.as_ref().map(Text::to_string_owner);
    } else if let Some(node) = node.filter(|_| catalog_kind.is_none()) {
        block.presentation.shape = node.shape.as_ref().map(|shape| shape.to_string_owner());
        block.presentation.radius = node.radius;
        block.presentation.width = node.width;
        block.presentation.height = node.height;
        block.presentation.icon_kind = node.icon_kind.as_ref().map(|icon| icon.to_string_owner());
    }
    block.handles = catalog_kind.map(|kind| kind.handles.iter().map(|handle| Block2dHandleTemplate { id: handle.id.to_string_owner(), handle_kind: owned(&handle.handle_kind), angle: handle.angle, radius: handle.radius.unwrap_or_default() }).collect()).unwrap_or_default();
    if catalog_kind.is_none() {
        block.handles = node.map(|node| node.handles.iter().map(|handle| Block2dHandleTemplate { id: handle.id.to_string_owner(), handle_kind: owned(&handle.handle_kind), angle: handle.angle, radius: handle.radius.unwrap_or_default() }).collect()).unwrap_or_default();
    }
    block.handle_kinds = catalogs.map(|catalogs| {
        let owned_ids: std::collections::BTreeSet<_> = catalogs.handles.iter().filter(|row| row.catalog_id.as_ref().is_some_and(|owner| owner.eq_str(&id))).map(|row| row.id.to_string_owner()).collect();
        catalogs.handles.iter().filter(|row| match &row.catalog_id {
            Some(owner) => owner.eq_str(&id),
            None => !owned_ids.contains(&row.id.to_string_owner()) && block.handles.iter().any(|handle| row.id.eq_str(&handle.handle_kind)),
        }).map(|row| {
            let name = row.name.as_ref().or(row.label.as_ref()).map_or_else(|| row.id.to_string_owner(), Text::to_string_owner);
            let label = row.label.as_ref().map_or_else(|| name.clone(), Text::to_string_owner);
            Block2dHandleKind { id: row.id.to_string_owner(), name, label, color: row.color.to_string_owner(), default_wire_kind: row.default_wire_kind.to_string_owner() }
        }).collect()
    }).unwrap_or_default();
    let handle_kinds: std::collections::BTreeSet<&str> = block.handle_kinds.iter().map(|kind| kind.id.as_str()).collect();
    let rules: Vec<_> = snapshot.meta.kind_compatibility.iter()
        .filter(|rule| rule.catalog_id.as_ref().is_none_or(|owner| owner.eq_str(&id)))
        .filter(|rule| matches!(rule.specificity, Puzzle2dCompatSpecificity::General | Puzzle2dCompatSpecificity::Handle))
        .filter_map(|rule| {
            let source = rule.source.to_string_owner();
            let target = rule.target.to_string_owner();
            (handle_kinds.contains(source.as_str()) && handle_kinds.contains(target.as_str())).then_some((rule.id.as_ref().map(Text::to_string_owner), source, target, rule.bidirectional))
        }).collect();
    let mut reserved: std::collections::BTreeSet<_> = rules.iter().filter_map(|(id, ..)| id.clone()).collect();
    let mut emitted = std::collections::BTreeSet::new();
    let mut next = 0;
    block.compatibility = rules.into_iter().map(|(id, source, target, bidirectional)| {
        let id = id.filter(|id| emitted.insert(id.clone())).unwrap_or_else(|| loop {
            let id = format!("compatibility-{next}");
            next += 1;
            if reserved.insert(id.clone()) {
                break id;
            }
        });
        BlockCompatibilityRule { id, source, target, bidirectional }
    }).collect();
    let others = snapshot.nodes.len() > usize::from(node.is_some()) || !snapshot.edges.is_empty() || !snapshot.target_regions.is_empty() || catalogs.is_some_and(|catalogs| catalogs.nodes.len() > 1);
    let diagnostics = others.then(|| warning("puzzle2d.block2d.single-kind", format!("a block2d holds one node kind; only {id:?} was exported, without placed nodes or other kinds"))).into_iter().collect();
    Ok((block, diagnostics))
}

/// 🧱️ A puzzle2d whose catalog holds the block's node kind, handle kinds and compatibility rules, with nothing placed.
pub fn from_block(block: &Block2dSnapshot) -> (Snapshot, Vec<HubDiagnostic>) {
    let mut snapshot = Snapshot::default();
    let identity = &block.node_kind;
    let presentation = &block.presentation;
    let kind = Puzzle2dCatalogNodeKind {
        id: paged(&identity.id),
        name: paged(&identity.name),
        label: paged(&identity.label),
        description: paged(&identity.description),
        variant: identity.variant.as_deref().map(paged),
        attributes: block.attributes.iter().enumerate().map(|(index, row)| Puzzle2dAttribute {
            id: paged(&format!("attribute-{index}")),
            key: paged(&row.key),
            value: paged(&row.value),
            definition: row.definition.as_deref().map(paged),
        }).collect(),
        authors: block.authors.iter().map(|row| Puzzle2dAuthor {
            id: paged(&row.id),
            name: paged(&row.name),
            email: row.email.as_deref().map(paged),
            ..Default::default()
        }).collect(),
        icon: identity.icon.as_deref().map(paged),
        unit: identity.unit.as_deref().map(paged),
        presentation: (presentation != &Default::default()).then(|| Puzzle2dNodeKindPresentation {
            shape: presentation.shape.as_deref().map(paged),
            radius: presentation.radius,
            width: presentation.width,
            height: presentation.height,
            color: presentation.color.as_deref().map(paged),
            icon_kind: presentation.icon_kind.as_deref().map(paged),
        }),
        handles: block.handles.iter().map(|handle| Puzzle2dHandleTemplate { id: paged(&handle.id), name: paged(&handle.id), label: paged(""), description: paged(""), icon: paged(""), handle_kind: some(&handle.handle_kind), angle: handle.angle, t: None, mandatory: None, radius: Some(handle.radius) }).collect(),
        ..Puzzle2dCatalogNodeKind::default()
    };
    let handles = block.handle_kinds.iter().map(|row| Puzzle2dCatalogHandleKind { id: paged(&row.id), catalog_id: Some(paged(&identity.id)), label: Some(paged(&row.label)), name: Some(paged(&row.name)), color: paged(&row.color), default_wire_kind: paged(&row.default_wire_kind), ..Puzzle2dCatalogHandleKind::default() }).collect();
    snapshot.meta.kind_catalogs = Some(Puzzle2dKindCatalogs { nodes: std::iter::once(kind).collect(), handles, ..Puzzle2dKindCatalogs::default() });
    snapshot.meta.kind_compatibility = block.compatibility.iter().map(|rule| Puzzle2dKindCompatibility { source: paged(&rule.source), target: paged(&rule.target), bidirectional: rule.bidirectional, important: false, specificity: Puzzle2dCompatSpecificity::Handle, id: Some(paged(&rule.id)), catalog_id: Some(paged(&identity.id)) }).collect();
    (snapshot, Vec::new())
}

hub_export!(DrawingHub, Snapshot => SemioDrawingSnapshot, ("s.stdio.semio", "v1", "drawing"), |from, _| {
    let mut diagnostics = vec![warning("puzzle2d.drawing.picture-only", "a drawing keeps outlines, labels and lines; ids, kinds, handles and connection detail are dropped and positions are shifted onto the page")];
    if from.nodes.iter().any(|node| node.visible == Some(false)) || from.edges.iter().any(|edge| edge.visible == Some(false)) {
        diagnostics.push(warning("puzzle2d.drawing.hidden-dropped", "hidden nodes and edges were not drawn"));
    }
    Ok((puzzle2d_board_drawing(from), diagnostics))
});
hub_import!(DrawingHub, SemioDrawingSnapshot => Snapshot, ("s.stdio.semio", "v1", "drawing"), |drawing, control| {
    let (assembly, diagnostics) = hubs::from_drawing(&drawing, &mut || control.checkpoint())?;
    Ok((snapshot(&assembly), diagnostics))
});
hub_export!(KitHub, Snapshot => SemioKitSnapshot, ("s.stdio.semio", "v1", "kit"), |from, _| {
    let mut diagnostics = dropped(from);
    let (kit, more) = hubs::to_kit(&assembly(from));
    diagnostics.extend(more);
    Ok((kit, diagnostics))
});
hub_import!(KitHub, SemioKitSnapshot => Snapshot, ("s.stdio.semio", "v1", "kit"), |kit, _| {
    let (assembly, diagnostics) = hubs::from_kit(&kit);
    Ok((snapshot(&assembly), diagnostics))
});
hub_export!(GraphHub, Snapshot => SemioGraphSnapshot, ("s.stdio.semio", "v1", "graph"), |from, _| Ok((hubs::to_graph(&assembly(from)), dropped(from))));
hub_import!(GraphHub, SemioGraphSnapshot => Snapshot, ("s.stdio.semio", "v1", "graph"), |graph, _| {
    let (assembly, diagnostics) = hubs::from_graph(&graph);
    Ok((snapshot(&assembly), diagnostics))
});
hub_export!(TableHub, Snapshot => SemioTableSnapshot, ("s.stdio.semio", "v1", "table"), |from, _| {
    let mut diagnostics = dropped(from);
    let (table, more) = hubs::to_table(&assembly(from));
    diagnostics.extend(more);
    Ok((table, diagnostics))
});
hub_export!(BlockHub, Snapshot => Block2dSnapshot, ("s.block.block2d", "1", "*"), |from, _| block(from));
hub_import!(BlockHub, Block2dSnapshot => Snapshot, ("s.block.block2d", "1", "*"), |source, _| Ok(from_block(&source)));

/// 🧾️ The hub and block2d routes of puzzle2d.
pub fn rows() -> Vec<IoEntry> {
    vec![
        deserializer_entry::<Snapshot, BlockHub>(NATIVE),
        deserializer_entry::<Snapshot, DrawingHub>(NATIVE),
        deserializer_entry::<Snapshot, GraphHub>(NATIVE),
        deserializer_entry::<Snapshot, KitHub>(NATIVE),
        serializer_entry::<Snapshot, BlockHub>(NATIVE),
        serializer_entry::<Snapshot, DrawingHub>(NATIVE),
        serializer_entry::<Snapshot, GraphHub>(NATIVE),
        serializer_entry::<Snapshot, KitHub>(NATIVE),
        serializer_entry::<Snapshot, TableHub>(NATIVE),
    ]
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
