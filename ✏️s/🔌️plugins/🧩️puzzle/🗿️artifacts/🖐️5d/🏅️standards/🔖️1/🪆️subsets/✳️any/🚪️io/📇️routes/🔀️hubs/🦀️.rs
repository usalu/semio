//! 🔀️ puzzle5d to and from the hub dialects and block5d. Part space is right-handed and Z-up and passed through verbatim; board coordinates are y-down like a `drawing` page.
use super::{Snapshot, NATIVE};
use crate::standards::v1::subsets::any::io::{assembly::part_mesh_url, puzzle5d_board_drawing};
use semio_s_artifact_puzzle_5d_document_records::standards::v1::subsets::any::schema::document_records::{Puzzle5dAttribute, Puzzle5dAuthor, Puzzle5dBlockRule, Puzzle5dBlockSource, Puzzle5dCatalogGripKind, Puzzle5dCatalogPartKind, Puzzle5dFastener, Puzzle5dGrip, Puzzle5dGrip2d, Puzzle5dGrip3d, Puzzle5dGripTemplate, Puzzle5dKindCatalogs, Puzzle5dKindCompatibility, Puzzle5dKindPresentation2d, Puzzle5dKindPresentation3d, Puzzle5dPart, Puzzle5dPart2d, Puzzle5dPart3d, Puzzle5dPartAnchor, Puzzle5dRepresentation, Puzzle5dScale};
use semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::kind_catalogs::{kind_catalogs_of, split_and_seed_kind_catalogs};
use semio_s_artifact_puzzle_5d_diff::standards::v1::subsets::any::schema::inferences::flat_position::flatten_snapshot_checkpointed;
use semio_s_artifact_puzzle_3d_inferences::flatten::plane_to_orientation;
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_s_plugin_puzzle_hub_conversions::{self as hubs, hub_export, hub_import, warning, Assembly, HubDiagnostic, Kind, Link, Piece, Port, SemioDrawingSnapshot, SemioGraphSnapshot, SemioKitSnapshot, SemioMeshSnapshot, SemioTableSnapshot, MESH_DATA_PREFIX, MESH_MIME};
use semio_s_artifact_block_5d_model::{Block5dGripKind, Block5dGripTemplate, Block5dSnapshot};
use semio_s_plugin_block::{BlockAttribute, BlockAuthor, BlockCompatibilityRule, BlockRepresentation};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

type Checkpoint<'a> = dyn FnMut() -> Result<(), ValueError> + 'a;

fn catalogs(snapshot: &Snapshot) -> Puzzle5dKindCatalogs {
    kind_catalogs_of(&snapshot.kind_catalogs, &snapshot.kind_catalogs_extra).unwrap_or_default()
}

/// 🧩️ Every part at its solved pose with its grips, and every fastener.
pub fn assembly(snapshot: &Snapshot, checkpoint: &mut Checkpoint<'_>) -> Result<Assembly, ValueError> {
    let poses = flatten_snapshot_checkpointed(snapshot, checkpoint)?;
    let catalogs = catalogs(snapshot);
    let kinds = catalogs.parts.iter().map(|kind| Kind { id: kind.id.clone(), name: kind.name.clone(), category: String::new() }).collect();
    let pieces = snapshot.parts.iter().map(|part| {
        let (board, solid) = (&part.part_2d, &part.part_3d);
        let pose = poses.get(&part.id);
        let radius = board.radius.unwrap_or(24.0);
        let round = !(board.shape.as_deref() == Some("rectangle") || (board.shape.is_none() && board.width.is_some()));
        let (width, height) = if round { (radius * 2.0, radius * 2.0) } else { (board.width.unwrap_or(radius * 2.0), board.height.unwrap_or(radius * 2.0)) };
        Piece {
            id: part.id.clone(),
            kind: part.part_kind.clone().unwrap_or_default(),
            label: solid.label.clone().or_else(|| board.text.clone()).unwrap_or_default(),
            position: pose.map_or(solid.origin, |pose| pose.plane.origin),
            rotation: pose.map_or_else(|| solid.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]), |pose| plane_to_orientation(pose.plane)),
            scale: match solid.scale {
                Some(Puzzle5dScale::Uniform(value)) => [value; 3],
                Some(Puzzle5dScale::Vec3(value)) => value,
                None => [1.0; 3],
            },
            at: [board.x, board.y],
            width,
            height,
            round,
            ports: part.grips.iter().map(|grip| Port { id: grip.id.clone(), kind: grip.grip_kind.clone().unwrap_or_default(), position: grip.grip_3d.position, direction: grip.grip_3d.direction.unwrap_or([0.0, 0.0, 1.0]), angle: grip.grip_2d.angle }).collect(),
            mesh: part_mesh_url(snapshot, part).unwrap_or_default().into(),
        }
    }).collect();
    let mut assembly = Assembly { kinds, pieces, links: Vec::new() };
    assembly.links = snapshot.fasteners.iter().map(|f| Link { id: f.id.clone(), kind: f.fastener_kind.clone().unwrap_or_default(), from: assembly.owner(&f.source), from_port: f.source.clone(), to: assembly.owner(&f.target), to_port: f.target.clone(), params: [f.gap, f.shift, f.rise, f.rotation, f.turn, f.tilt, f.x, f.y] }).collect();
    Ok(assembly)
}

fn representation(kind: &str, url: &str) -> Puzzle5dRepresentation {
    Puzzle5dRepresentation { id: format!("{kind}:rep0"), name: "default".into(), url: url.into(), mime: if url.starts_with(MESH_DATA_PREFIX) { MESH_MIME.into() } else { String::new() }, ..Puzzle5dRepresentation::default() }
}

/// 🧩️ The smallest puzzle5d holding the assembly: fixed parts, fasteners and one catalog row per type that carries a representation or a name.
pub fn snapshot(assembly: &Assembly) -> Snapshot {
    let mut snapshot = Snapshot::default();
    for piece in &assembly.pieces {
        snapshot.parts.push(Puzzle5dPart {
            id: piece.id.clone(),
            part_kind: Some(piece.kind.clone()).filter(|kind| !kind.is_empty()),
            anchor: Puzzle5dPartAnchor::Fixed,
            part_2d: Puzzle5dPart2d { x: piece.at[0], y: piece.at[1], shape: Some(if piece.round { "circle" } else { "rectangle" }.into()), radius: piece.round.then_some(piece.width / 2.0), width: (!piece.round).then_some(piece.width), height: (!piece.round).then_some(piece.height), text: Some(piece.label.clone()).filter(|label| !label.is_empty()), ..Puzzle5dPart2d::default() },
            part_3d: Puzzle5dPart3d {
                origin: piece.position,
                mesh_url: Some(piece.mesh.clone()).filter(|url| !url.is_empty()),
                representation_id: None,
                orientation: Some(piece.rotation).filter(|rotation| *rotation != [0.0, 0.0, 0.0, 1.0]),
                scale: Some(piece.scale).filter(|scale| *scale != [1.0; 3]).map(|scale| if scale[0] == scale[1] && scale[1] == scale[2] { Puzzle5dScale::Uniform(scale[0]) } else { Puzzle5dScale::Vec3(scale) }),
                label: Some(piece.label.clone()).filter(|label| !label.is_empty()),
            },
            grips: piece.ports.iter().map(|port| Puzzle5dGrip { id: port.id.clone(), grip_kind: Some(port.kind.clone()).filter(|kind| !kind.is_empty()), grip_2d: Puzzle5dGrip2d { angle: port.angle, ..Puzzle5dGrip2d::default() }, grip_3d: Puzzle5dGrip3d { position: port.position, direction: Some(port.direction).filter(|direction| *direction != [0.0; 3]), ..Puzzle5dGrip3d::default() } }).collect(),
        });
    }
    snapshot.fasteners = assembly.links.iter().map(|link| {
        let [gap, shift, rise, rotation, turn, tilt, x, y] = link.params;
        let endpoint = |port: &str, piece: &str| if port.is_empty() { piece.to_string() } else { port.to_string() };
        Puzzle5dFastener { id: link.id.clone(), source: endpoint(&link.from_port, &link.from), target: endpoint(&link.to_port, &link.to), fastener_kind: Some(link.kind.clone()).filter(|kind| !kind.is_empty()), gap, shift, rise, rotation, turn, tilt, x, y }
    }).collect();
    let mut kinds = assembly.kinds.clone();
    for piece in &assembly.pieces {
        if !piece.kind.is_empty() && !piece.mesh.is_empty() && !kinds.iter().any(|kind| kind.id == piece.kind) {
            kinds.push(Kind { id: piece.kind.clone(), name: piece.kind.clone(), category: String::new() });
        }
    }
    if !kinds.is_empty() {
        let parts = kinds.into_iter().map(|kind| {
            let representations = assembly.pieces.iter().find(|piece| piece.kind == kind.id && !piece.mesh.is_empty()).map(|piece| representation(&kind.id, &piece.mesh)).into_iter().collect();
            Puzzle5dCatalogPartKind { label: kind.name.clone(), id: kind.id, name: kind.name, representations, ..Puzzle5dCatalogPartKind::default() }
        }).collect();
        (snapshot.kind_catalogs, snapshot.kind_catalogs_extra) = split_and_seed_kind_catalogs(Some(Puzzle5dKindCatalogs { parts, ..Puzzle5dKindCatalogs::default() }));
    }
    snapshot
}

fn dropped(snapshot: &Snapshot) -> Vec<HubDiagnostic> {
    let mut diagnostics = Vec::new();
    if !snapshot.target_volumes.is_empty() {
        diagnostics.push(warning("puzzle5d.hub.volumes-dropped", "target volumes are not pieces and were not exported"));
    }
    if snapshot.kind_catalogs.is_some() || snapshot.kind_catalogs_extra.is_some() || !snapshot.kind_compatibility.is_empty() {
        diagnostics.push(warning("puzzle5d.hub.catalog-dropped", "kind catalog detail and compatibility rules were not exported"));
    }
    diagnostics
}

fn exported(snapshot: &Snapshot, checkpoint: &mut Checkpoint<'_>) -> Result<(Assembly, Vec<HubDiagnostic>), ValueError> {
    Ok((assembly(snapshot, checkpoint)?, dropped(snapshot)))
}

/// 🧱️ The one part kind a block5d holds: the first catalog kind, else the kind of the first part.
pub fn block(snapshot: &Snapshot) -> Result<(Block5dSnapshot, Vec<HubDiagnostic>), ValueError> {
    let catalogs = catalogs(snapshot);
    let id = catalogs.parts.first().map(|kind| kind.id.clone()).or_else(|| snapshot.parts.iter().find_map(|part| part.part_kind.clone()));
    let Some(id) = id else { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "puzzle5d holds no part kind to export as a block5d")) };
    let kind = catalogs.parts.iter().find(|kind| kind.id == id);
    let part = snapshot.parts.iter().find(|part| part.part_kind.as_deref() == Some(&id));
    let mut block = Block5dSnapshot::default();
    block.part_kind.id = id.clone();
    block.part_kind.name = kind.map_or_else(|| id.clone(), |kind| kind.name.clone());
    block.part_kind.label = kind.map_or_else(|| id.clone(), |kind| kind.label.clone());
    block.part_kind.description = kind.map_or_else(String::new, |kind| kind.description.clone());
    block.part_kind.icon = kind.map(|kind| kind.icon.clone()).filter(|icon| !icon.is_empty());
    block.part_kind.unit = kind.map(|kind| kind.unit.clone()).filter(|unit| !unit.is_empty());
    if let Some(kind) = kind {
        block.attributes = kind.attributes.iter().map(|row| BlockAttribute {
            key: row.key.clone(), value: row.value.clone(), definition: row.definition.clone(),
        }).collect();
        block.authors = kind.authors.iter().map(|row| BlockAuthor {
            id: row.id.clone(), name: row.name.clone(), email: row.email.clone(),
        }).collect();
    }
    if let Some(source) = kind.and_then(|kind| kind.block_source.as_ref()) {
        [block.camera2d.x, block.camera2d.y, block.camera2d.zoom] = source.camera2d;
        let [x, y, z, tx, ty, tz, zoom] = source.camera3d;
        block.camera3d.position = [x, y, z];
        block.camera3d.target = [tx, ty, tz];
        block.camera3d.zoom = zoom;
        block.meta.description.clone_from(&source.description);
        block.part_kind.variant.clone_from(&source.variant);
    }
    if let Some(planar) = kind.and_then(|kind| kind.presentation_2d.as_ref()) {
        block.part_2d.shape.clone_from(&planar.shape);
        block.part_2d.radius = planar.radius;
        block.part_2d.width = planar.width;
        block.part_2d.height = planar.height;
        block.part_2d.color.clone_from(&planar.color);
        block.part_2d.icon_kind.clone_from(&planar.icon_kind);
    } else if let Some(part) = part {
        block.part_2d.shape = part.part_2d.shape.clone();
        block.part_2d.radius = part.part_2d.radius;
        block.part_2d.width = part.part_2d.width;
        block.part_2d.height = part.part_2d.height;
        block.part_2d.icon_kind = part.part_2d.icon_kind.clone();
    }
    if let Some(spatial) = kind.and_then(|kind| kind.presentation_3d.as_ref()) {
        block.part_3d.orientation = spatial.orientation;
        block.part_3d.scale = spatial.scale;
    } else if let Some(part) = part {
        block.part_3d.orientation = part.part_3d.orientation;
        block.part_3d.scale = part.part_3d.scale.map(|scale| match scale {
            Puzzle5dScale::Uniform(value) => [value; 3],
            Puzzle5dScale::Vec3(value) => value,
        });
    }
    block.representations = kind.into_iter().flat_map(|kind| &kind.representations).map(|r| BlockRepresentation { id: r.id.clone(), name: r.name.clone(), mesh_url: Some(r.url.clone()).filter(|url| !url.is_empty()), tags: r.tags.clone(), lod: r.lod.clone(), description: r.description.clone(), attributes: r.attributes.iter().map(|attribute| BlockAttribute {
        key: attribute.key.clone(), value: attribute.value.clone(), definition: attribute.definition.clone(),
    }).collect() }).collect();
    if block.representations.is_empty() {
        block.representations = part.and_then(|part| part.part_3d.mesh_url.clone()).map(|url| BlockRepresentation { id: format!("{id}:rep0"), name: "default".into(), mesh_url: Some(url), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() }).into_iter().collect();
    }
    block.grips = if let Some(kind) = kind.filter(|kind| !kind.grips.is_empty()) {
        kind.grips.iter().map(|grip| Block5dGripTemplate {
            id: grip.id.clone(),
            grip_kind: grip.grip_kind.clone().unwrap_or_default(),
            angle: grip.angle_2d.unwrap_or_default(),
            radius_2d: grip.radius_2d.unwrap_or_default(),
            position: grip.point,
            direction: grip.direction,
            radius_3d: grip.radius.unwrap_or_default(),
        }).collect()
    } else {
        part.into_iter().flat_map(|part| &part.grips).map(|grip| Block5dGripTemplate {
            id: grip.id.clone(),
            grip_kind: grip.grip_kind.clone().unwrap_or_default(),
            angle: grip.grip_2d.angle,
            radius_2d: grip.grip_2d.radius.unwrap_or_default(),
            position: grip.grip_3d.position,
            direction: grip.grip_3d.direction.unwrap_or([0.0, 0.0, 1.0]),
            radius_3d: grip.grip_3d.radius.unwrap_or_default(),
        }).collect()
    };
    block.grip_kinds = catalogs.grips.iter()
        .filter(|row| catalogs.parts.len() == 1 || block.grips.iter().any(|grip| grip.grip_kind == row.id))
        .map(|row| Block5dGripKind {
            id: row.id.clone(),
            name: row.name.clone(),
            label: row.label.clone().unwrap_or_else(|| row.id.clone()),
            color: row.color.clone(),
            default_rope_kind: row.default_rope_kind.clone(),
        }).collect();
    let mut original_ids = BTreeMap::<(&str, &str, bool), VecDeque<&str>>::new();
    let mut reserved_ids = BTreeSet::<String>::new();
    for rule in kind.and_then(|kind| kind.block_source.as_ref()).into_iter().flat_map(|source| &source.compatibility) {
        original_ids.entry((&rule.source, &rule.target, rule.bidirectional)).or_default().push_back(&rule.id);
        reserved_ids.insert(rule.id.clone());
    }
    let mut next_id = 0;
    block.compatibility = snapshot.kind_compatibility.iter().map(|rule| {
        let authored = original_ids.get_mut(&(rule.source.as_str(), rule.target.as_str(), rule.bidirectional)).and_then(VecDeque::pop_front);
        let id = authored.map(str::to_owned).unwrap_or_else(|| loop {
            let id = format!("compatibility-{next_id}");
            next_id += 1;
            if reserved_ids.insert(id.clone()) { break id; }
        });
        BlockCompatibilityRule { id, source: rule.source.clone(), target: rule.target.clone(), bidirectional: rule.bidirectional }
    }).collect();
    let others = snapshot.parts.len() > usize::from(part.is_some()) || !snapshot.fasteners.is_empty() || !snapshot.target_volumes.is_empty() || catalogs.parts.len() > 1;
    let diagnostics = others.then(|| warning("puzzle5d.block5d.single-kind", format!("a block5d holds one part kind; only {id:?} was exported, without placed parts or other kinds"))).into_iter().collect();
    Ok((block, diagnostics))
}

/// 🧱️ A puzzle5d whose catalog holds the block's part kind, grip kinds and compatibility rules, with nothing placed.
pub fn from_block(block: &Block5dSnapshot) -> (Snapshot, Vec<HubDiagnostic>) {
    let mut snapshot = Snapshot::default();
    let identity = &block.part_kind;
    let kind = Puzzle5dCatalogPartKind {
        id: identity.id.clone(),
        name: identity.name.clone(),
        label: identity.label.clone(),
        description: identity.description.clone(),
        icon: identity.icon.clone().unwrap_or_default(),
        unit: identity.unit.clone().unwrap_or_default(),
        attributes: block.attributes.iter().map(|row| Puzzle5dAttribute {
            key: row.key.clone(), value: row.value.clone(), definition: row.definition.clone(), ..Default::default()
        }).collect(),
        authors: block.authors.iter().map(|row| Puzzle5dAuthor {
            id: row.id.clone(), name: row.name.clone(), email: row.email.clone(), ..Default::default()
        }).collect(),
        block_source: block.source_preview().map(|(camera2d, camera3d)| Puzzle5dBlockSource {
            camera2d,
            camera3d,
            description: block.meta.description.clone(),
            variant: identity.variant.clone(),
            compatibility: block.compatibility.iter().map(|rule| Puzzle5dBlockRule {
                id: rule.id.clone(), source: rule.source.clone(), target: rule.target.clone(), bidirectional: rule.bidirectional,
            }).collect(),
        }),
        presentation_2d: (&block.part_2d != &Default::default()).then(|| Puzzle5dKindPresentation2d {
            shape: block.part_2d.shape.clone(),
            radius: block.part_2d.radius,
            width: block.part_2d.width,
            height: block.part_2d.height,
            color: block.part_2d.color.clone(),
            icon_kind: block.part_2d.icon_kind.clone(),
        }),
        presentation_3d: (&block.part_3d != &Default::default()).then_some(Puzzle5dKindPresentation3d {
            orientation: block.part_3d.orientation,
            scale: block.part_3d.scale,
        }),
        representations: block.representations.iter().map(|r| Puzzle5dRepresentation { id: r.id.clone(), name: r.name.clone(), tags: r.tags.clone(), lod: r.lod.clone(), description: r.description.clone(), attributes: r.attributes.iter().map(|attribute| Puzzle5dAttribute {
            key: attribute.key.clone(), value: attribute.value.clone(), definition: attribute.definition.clone(), ..Default::default()
        }).collect(), ..representation(&identity.id, r.mesh_url.as_deref().unwrap_or_default()) }).collect(),
        grips: block.grips.iter().map(|g| Puzzle5dGripTemplate { id: g.id.clone(), name: g.id.clone(), label: String::new(), description: String::new(), icon: String::new(), grip_kind: Some(g.grip_kind.clone()).filter(|kind| !kind.is_empty()), point: g.position, direction: g.direction, t: None, angle_2d: Some(g.angle), radius_2d: Some(g.radius_2d), mandatory: None, radius: Some(g.radius_3d) }).collect(),
        ..Puzzle5dCatalogPartKind::default()
    };
    let grips = block.grip_kinds.iter().map(|row| Puzzle5dCatalogGripKind { id: row.id.clone(), name: row.name.clone(), label: Some(row.label.clone()), color: row.color.clone(), default_rope_kind: row.default_rope_kind.clone(), ..Puzzle5dCatalogGripKind::default() }).collect();
    (snapshot.kind_catalogs, snapshot.kind_catalogs_extra) = split_and_seed_kind_catalogs(Some(Puzzle5dKindCatalogs { parts: vec![kind], grips, ..Puzzle5dKindCatalogs::default() }));
    snapshot.kind_compatibility = block.compatibility.iter().map(|rule| Puzzle5dKindCompatibility { source: rule.source.clone(), target: rule.target.clone(), bidirectional: rule.bidirectional, important: false, specificity: Default::default() }).collect();
    (snapshot, Vec::new())
}

hub_export!(MeshHub, Snapshot => SemioMeshSnapshot, ("s.stdio.semio", "v1", "mesh"), |from, control| {
    let (assembly, mut diagnostics) = exported(from, &mut || control.checkpoint())?;
    let (mesh, more) = hubs::to_mesh(&assembly, &mut || control.checkpoint())?;
    diagnostics.extend(more);
    Ok((mesh, diagnostics))
});
hub_import!(MeshHub, SemioMeshSnapshot => Snapshot, ("s.stdio.semio", "v1", "mesh"), |mesh, _| {
    let (assembly, diagnostics) = hubs::from_mesh(&mesh);
    Ok((snapshot(&assembly), diagnostics))
});
hub_export!(DrawingHub, Snapshot => SemioDrawingSnapshot, ("s.stdio.semio", "v1", "drawing"), |from, _| {
    let mut diagnostics = vec![warning("puzzle5d.drawing.picture-only", "a drawing keeps the board outlines, labels and lines; ids, kinds, grips, connection detail and every 3D pose are dropped and positions are shifted onto the page")];
    if from.parts.iter().any(|part| part.part_2d.hidden == Some(true)) {
        diagnostics.push(warning("puzzle5d.drawing.hidden-dropped", "hidden parts were not drawn"));
    }
    Ok((puzzle5d_board_drawing(from), diagnostics))
});
hub_import!(DrawingHub, SemioDrawingSnapshot => Snapshot, ("s.stdio.semio", "v1", "drawing"), |drawing, control| {
    let (assembly, diagnostics) = hubs::from_drawing(&drawing, &mut || control.checkpoint())?;
    Ok((snapshot(&assembly), diagnostics))
});
hub_export!(KitHub, Snapshot => SemioKitSnapshot, ("s.stdio.semio", "v1", "kit"), |from, control| {
    let (assembly, mut diagnostics) = exported(from, &mut || control.checkpoint())?;
    let (kit, more) = hubs::to_kit(&assembly);
    diagnostics.extend(more);
    Ok((kit, diagnostics))
});
hub_import!(KitHub, SemioKitSnapshot => Snapshot, ("s.stdio.semio", "v1", "kit"), |kit, _| {
    let (assembly, diagnostics) = hubs::from_kit(&kit);
    Ok((snapshot(&assembly), diagnostics))
});
hub_export!(GraphHub, Snapshot => SemioGraphSnapshot, ("s.stdio.semio", "v1", "graph"), |from, control| {
    let (assembly, diagnostics) = exported(from, &mut || control.checkpoint())?;
    Ok((hubs::to_graph(&assembly), diagnostics))
});
hub_import!(GraphHub, SemioGraphSnapshot => Snapshot, ("s.stdio.semio", "v1", "graph"), |graph, _| {
    let (assembly, diagnostics) = hubs::from_graph(&graph);
    Ok((snapshot(&assembly), diagnostics))
});
hub_export!(TableHub, Snapshot => SemioTableSnapshot, ("s.stdio.semio", "v1", "table"), |from, control| {
    let (assembly, mut diagnostics) = exported(from, &mut || control.checkpoint())?;
    let (table, more) = hubs::to_table(&assembly);
    diagnostics.extend(more);
    Ok((table, diagnostics))
});
hub_export!(BlockHub, Snapshot => Block5dSnapshot, ("s.block.block5d", "1", "*"), |from, _| block(from));
hub_import!(BlockHub, Block5dSnapshot => Snapshot, ("s.block.block5d", "1", "*"), |source, _| Ok(from_block(&source)));

/// 🧾️ The hub and block5d routes of puzzle5d.
pub fn rows() -> Vec<IoEntry> {
    vec![
        deserializer_entry::<Snapshot, BlockHub>(NATIVE),
        deserializer_entry::<Snapshot, DrawingHub>(NATIVE),
        deserializer_entry::<Snapshot, GraphHub>(NATIVE),
        deserializer_entry::<Snapshot, KitHub>(NATIVE),
        deserializer_entry::<Snapshot, MeshHub>(NATIVE),
        serializer_entry::<Snapshot, BlockHub>(NATIVE),
        serializer_entry::<Snapshot, DrawingHub>(NATIVE),
        serializer_entry::<Snapshot, GraphHub>(NATIVE),
        serializer_entry::<Snapshot, KitHub>(NATIVE),
        serializer_entry::<Snapshot, MeshHub>(NATIVE),
        serializer_entry::<Snapshot, TableHub>(NATIVE),
    ]
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
