//! 🔀️ puzzle3d to and from the hub dialects and block3d. puzzle3d space is right-handed and Z-up; hub coordinates and quaternions are passed through verbatim.
use super::{Snapshot, NATIVE};
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry};
use semio_framework_value::ValueError;
use semio_s_plugin_puzzle_hub_conversions::{self as hubs, hub_export, hub_import, warning, Assembly, HubDiagnostic, Kind, Link, Piece, Port, SemioGraphSnapshot, SemioKitSnapshot, SemioMeshSnapshot, SemioTableSnapshot, MESH_DATA_PREFIX, MESH_MIME};
use semio_s_artifact_puzzle_3d_inferences::flatten::{flatten_snapshot_checkpointed, plane_to_orientation};
use semio_s_artifact_puzzle_3d_model::{Puzzle3dAttraction, Puzzle3dCatalogObjectKind, Puzzle3dCatalogVortexTemplate, Puzzle3dKindCatalogs, Puzzle3dObject, Puzzle3dObjectAnchor, Puzzle3dRepresentation, Puzzle3dScale, Puzzle3dVortex};
use semio_s_artifact_block_3d_model::{set_vortex_kinds, vortex_kinds_of, Block3dSnapshot, Block3dVortexKind, Block3dVortexTemplate};
use semio_s_plugin_block::{BlockAttribute, BlockAuthor, BlockCompatibilityRule, BlockRepresentation};

type Checkpoint<'a> = dyn FnMut() -> Result<(), ValueError> + 'a;

fn representation_url(snapshot: &Snapshot, object: &Puzzle3dObject) -> String {
    let own = object.mesh_url.clone().filter(|url| !url.trim().is_empty());
    let kind = || snapshot.meta.kind_catalogs.as_ref()?.objects.iter().find(|kind| Some(&kind.id) == object.object_kind.as_ref())?.representations.iter().find(|representation| !representation.url.trim().is_empty()).map(|representation| representation.url.clone());
    own.or_else(kind).unwrap_or_default()
}

/// 🧩️ Every object at its solved pose with its vortices, and every attraction.
pub fn assembly(snapshot: &Snapshot, checkpoint: &mut Checkpoint<'_>) -> Result<Assembly, ValueError> {
    let poses = flatten_snapshot_checkpointed(snapshot, checkpoint)?;
    let kinds = snapshot.meta.kind_catalogs.iter().flat_map(|catalogs| &catalogs.objects).map(|kind| Kind { id: kind.id.clone(), name: kind.name.clone(), category: String::new() }).collect();
    let pieces = snapshot.objects.iter().map(|object| {
        let pose = poses.get(&object.id);
        Piece {
            id: object.id.clone(),
            kind: object.object_kind.clone().unwrap_or_default(),
            label: object.label.clone().unwrap_or_default(),
            position: pose.map_or(object.origin, |pose| pose.plane.origin),
            rotation: pose.map_or_else(|| object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]), |pose| plane_to_orientation(pose.plane)),
            scale: match object.scale {
                Some(Puzzle3dScale::Uniform(value)) => [value; 3],
                Some(Puzzle3dScale::Vec3(value)) => value,
                None => [1.0; 3],
            },
            at: pose.map_or([object.origin[0], object.origin[1]], |pose| pose.center),
            ports: object.vortices.iter().map(|vortex| Port { id: vortex.id.clone(), kind: vortex.vortex_kind.clone().unwrap_or_default(), position: vortex.position, direction: vortex.direction.unwrap_or([0.0, 0.0, 1.0]), angle: 0.0 }).collect(),
            mesh: representation_url(snapshot, object),
            ..Piece::default()
        }
    }).collect();
    let mut assembly = Assembly { kinds, pieces, links: Vec::new() };
    assembly.links = snapshot.attractions.iter().map(|a| Link { id: a.id.clone(), kind: String::new(), from: assembly.owner(&a.attracting), from_port: a.attracting.clone(), to: assembly.owner(&a.attracted), to_port: a.attracted.clone(), params: [a.gap, a.shift, a.rise, a.rotation, a.turn, a.tilt, a.x, a.y] }).collect();
    Ok(assembly)
}

fn representation(kind: &str, url: &str) -> Puzzle3dRepresentation {
    Puzzle3dRepresentation { id: format!("{kind}:rep0"), name: "default".into(), url: url.into(), mime: if url.starts_with(MESH_DATA_PREFIX) { MESH_MIME.into() } else { String::new() }, ..Puzzle3dRepresentation::default() }
}

/// 🧩️ The smallest puzzle3d holding the assembly: fixed objects, attractions and one catalog row per type that carries a representation or a name.
pub fn snapshot(assembly: &Assembly) -> Snapshot {
    let mut snapshot = Snapshot::default();
    snapshot.objects = assembly.pieces.iter().map(|piece| Puzzle3dObject { representation_id: None,
        id: piece.id.clone(),
        label: Some(piece.label.clone()).filter(|label| !label.is_empty()),
        object_kind: Some(piece.kind.clone()).filter(|kind| !kind.is_empty()),
        anchor: Puzzle3dObjectAnchor::Fixed,
        origin: piece.position,
        orientation: Some(piece.rotation).filter(|rotation| *rotation != [0.0, 0.0, 0.0, 1.0]),
        scale: Some(piece.scale).filter(|scale| *scale != [1.0; 3]).map(|scale| if scale[0] == scale[1] && scale[1] == scale[2] { Puzzle3dScale::Uniform(scale[0]) } else { Puzzle3dScale::Vec3(scale) }),
        mesh_url: Some(piece.mesh.clone()).filter(|url| !url.is_empty()),
        vortices: piece.ports.iter().map(|port| Puzzle3dVortex { id: port.id.clone(), vortex_kind: Some(port.kind.clone()).filter(|kind| !kind.is_empty()), label: None, position: port.position, direction: Some(port.direction).filter(|direction| *direction != [0.0; 3]), radius: None, hidden: false, locked: false }).collect(),
        hidden: false,
        locked: false,
    }).collect();
    snapshot.attractions = assembly.links.iter().map(|link| {
        let [gap, shift, rise, rotation, turn, tilt, x, y] = link.params;
        let endpoint = |port: &str, piece: &str| if port.is_empty() { piece.to_string() } else { port.to_string() };
        Puzzle3dAttraction { id: link.id.clone(), attracting: endpoint(&link.from_port, &link.from), attracted: endpoint(&link.to_port, &link.to), gap, shift, rise, rotation, turn, tilt, x, y }
    }).collect();
    let mut kinds = assembly.kinds.clone();
    for piece in &assembly.pieces {
        if !piece.kind.is_empty() && !piece.mesh.is_empty() && !kinds.iter().any(|kind| kind.id == piece.kind) {
            kinds.push(Kind { id: piece.kind.clone(), name: piece.kind.clone(), category: String::new() });
        }
    }
    if !kinds.is_empty() {
        let objects = kinds.into_iter().map(|kind| {
            let representations = assembly.pieces.iter().find(|piece| piece.kind == kind.id && !piece.mesh.is_empty()).map(|piece| representation(&kind.id, &piece.mesh)).into_iter().collect();
            object_kind(kind.id, kind.name, representations, Vec::new())
        }).collect();
        snapshot.meta.kind_catalogs = Some(Puzzle3dKindCatalogs { objects, ..Puzzle3dKindCatalogs::default() });
    }
    snapshot
}

fn object_kind(id: String, name: String, representations: Vec<Puzzle3dRepresentation>, vortices: Vec<Puzzle3dCatalogVortexTemplate>) -> Puzzle3dCatalogObjectKind {
    Puzzle3dCatalogObjectKind { label: name.clone(), id, name, description: String::new(), icon: String::new(), image: String::new(), unit: String::new(), variant: None, is_abstract: false, base_kinds: Vec::new(), representations, vortices, attributes: Vec::new(), authors: Vec::new() }
}

/// ⚠️ puzzle3d content no hub can hold.
fn dropped(snapshot: &Snapshot) -> Vec<HubDiagnostic> {
    let mut diagnostics = Vec::new();
    if !snapshot.target_volumes.is_empty() || !snapshot.references.is_empty() {
        diagnostics.push(warning("puzzle3d.hub.scene-aids-dropped", "target volumes and reference images are not pieces and were not exported"));
    }
    if snapshot.meta.kind_catalogs.is_some() || !snapshot.meta.kind_compatibility.is_empty() {
        diagnostics.push(warning("puzzle3d.hub.catalog-dropped", "kind catalog detail and compatibility rules were not exported"));
    }
    diagnostics
}

/// 🧱️ The one object kind a block3d holds: the first catalog kind, else the kind of the first object.
pub fn block(snapshot: &Snapshot) -> Result<(Block3dSnapshot, Vec<HubDiagnostic>), ValueError> {
    let empty_catalog = Puzzle3dKindCatalogs::default();
    let catalogs = snapshot.meta.kind_catalogs.as_ref().unwrap_or(&empty_catalog);
    let id = catalogs.objects.first().map(|kind| kind.id.clone()).or_else(|| snapshot.objects.iter().find_map(|object| object.object_kind.clone()));
    let Some(id) = id else { return Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "puzzle3d holds no object kind to export as a block3d")) };
    let kind = catalogs.objects.iter().find(|kind| kind.id == id);
    let object = snapshot.objects.iter().find(|object| object.object_kind.as_deref() == Some(&id));
    let mut block = Block3dSnapshot::default();
    block.object_kind.id = id.clone();
    block.object_kind.name = kind.map_or_else(|| id.clone(), |kind| kind.name.clone());
    block.object_kind.label = kind.map_or_else(|| id.clone(), |kind| kind.label.clone());
    block.object_kind.description = kind.map_or_else(String::new, |kind| kind.description.clone());
    block.object_kind.icon = kind.map(|kind| kind.icon.clone()).filter(|icon| !icon.is_empty());
    block.object_kind.unit = kind.map(|kind| kind.unit.clone()).filter(|unit| !unit.is_empty());
    if let Some(kind) = kind {
        block.object_kind.variant = kind.variant.clone();
        block.attributes = kind.attributes.iter().map(|row| BlockAttribute { key: row.key.clone(), value: row.value.clone(), definition: row.definition.clone() }).collect();
        block.authors = kind.authors.iter().map(|row| BlockAuthor { id: row.id.clone(), name: row.name.clone(), email: Some(row.email.clone()).filter(|email| !email.is_empty()) }).collect();
    }
    block.representations = kind.into_iter().flat_map(|kind| &kind.representations).map(|row| BlockRepresentation {
        id: row.id.clone(),
        name: row.name.clone(),
        mesh_url: Some(row.url.clone()).filter(|url| !url.is_empty()),
        tags: row.tags.clone(),
        lod: row.lod.clone(),
        description: row.description.clone(),
        attributes: row.attributes.iter().map(|attribute| BlockAttribute {
            key: attribute.key.clone(), value: attribute.value.clone(), definition: attribute.definition.clone(),
        }).collect(),
    }).collect();
    if block.representations.is_empty() {
        block.representations = object.and_then(|object| object.mesh_url.clone()).map(|url| BlockRepresentation { id: format!("{id}:rep0"), name: "default".into(), mesh_url: Some(url), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() }).into_iter().collect();
    }
    block.vortices = kind.into_iter().flat_map(|kind| &kind.vortices).map(|v| Block3dVortexTemplate { id: v.id.clone(), vortex_kind: v.vortex_kind.clone().unwrap_or_default(), position: v.point, direction: v.direction, radius: v.radius.unwrap_or_default(), label: Some(v.label.clone()).filter(|label| !label.is_empty()) }).collect();
    if block.vortices.is_empty() {
        block.vortices = object.into_iter().flat_map(|object| &object.vortices).map(|v| Block3dVortexTemplate { id: v.id.clone(), vortex_kind: v.vortex_kind.clone().unwrap_or_default(), position: v.position, direction: v.direction.unwrap_or([0.0, 0.0, 1.0]), radius: v.radius.unwrap_or_default(), label: v.label.clone() }).collect();
    }
    let kinds: Vec<Block3dVortexKind> = catalogs.vortices.iter().map(|row| Block3dVortexKind { id: row.id.clone(), name: row.name.as_ref().or(row.label.as_ref()).unwrap_or(&row.id).clone(), label: row.label.clone().unwrap_or_else(|| row.id.clone()), color: row.color.clone(), default_cable_kind: row.default_cable_kind.clone() }).collect();
    set_vortex_kinds(&mut block, &kinds);
    let authored_ids = snapshot.meta.kind_compatibility.iter().filter_map(|rule| rule.id.as_deref()).collect::<std::collections::HashSet<_>>();
    block.compatibility = snapshot.meta.kind_compatibility.iter().enumerate().map(|(index, rule)| {
        let id = rule.id.clone().unwrap_or_else(|| {
            let base = format!("compatibility-{index}");
            if !authored_ids.contains(base.as_str()) { return base; }
            for suffix in 1..=authored_ids.len() {
                let candidate = format!("{base}-{suffix}");
                if !authored_ids.contains(candidate.as_str()) { return candidate; }
            }
            unreachable!("the distinct candidates outnumber the authored IDs")
        });
        BlockCompatibilityRule { id, source: rule.source.clone(), target: rule.target.clone(), bidirectional: rule.bidirectional }
    }).collect();
    let others = !snapshot.objects.is_empty() || !snapshot.attractions.is_empty() || !snapshot.target_volumes.is_empty() || !snapshot.references.is_empty() || catalogs.objects.len() > 1;
    let diagnostics = others.then(|| warning("puzzle3d.block3d.single-kind", format!("a block3d holds one object kind; only {id:?} was exported, without placed objects or other kinds"))).into_iter().collect();
    Ok((block, diagnostics))
}

/// 🧱️ A puzzle3d whose catalog holds the block's object kind, vortex kinds and compatibility rules, with nothing placed.
pub fn from_block(block: &Block3dSnapshot) -> (Snapshot, Vec<HubDiagnostic>) {
    let mut snapshot = Snapshot::default();
    let representations = block.representations.iter().map(|row| Puzzle3dRepresentation {
        id: row.id.clone(),
        name: row.name.clone(),
        tags: row.tags.clone(),
        lod: row.lod.clone(),
        description: row.description.clone(),
        attributes: row.attributes.iter().map(|attribute| semio_s_artifact_puzzle_3d_model::Puzzle3dAttribute {
            key: attribute.key.clone(), value: attribute.value.clone(), definition: attribute.definition.clone(),
            ..Default::default()
        }).collect(),
        ..representation(&block.object_kind.id, row.mesh_url.as_deref().unwrap_or_default())
    }).collect();
    let vortices = block.vortices.iter().map(|v| Puzzle3dCatalogVortexTemplate { id: v.id.clone(), name: v.id.clone(), label: v.label.clone().unwrap_or_default(), description: String::new(), icon: String::new(), vortex_kind: Some(v.vortex_kind.clone()).filter(|kind| !kind.is_empty()), point: v.position, direction: v.direction, t: None, mandatory: None, radius: Some(v.radius) }).collect();
    let mut kind = object_kind(block.object_kind.id.clone(), block.object_kind.name.clone(), representations, vortices);
    kind.label = block.object_kind.label.clone();
    kind.description = block.object_kind.description.clone();
    kind.icon = block.object_kind.icon.clone().unwrap_or_default();
    kind.unit = block.object_kind.unit.clone().unwrap_or_default();
    kind.variant = block.object_kind.variant.clone();
    kind.attributes = block.attributes.iter().map(|row| semio_s_artifact_puzzle_3d_model::Puzzle3dAttribute { key: row.key.clone(), value: row.value.clone(), definition: row.definition.clone(), ..Default::default() }).collect();
    kind.authors = block.authors.iter().map(|row| semio_s_artifact_puzzle_3d_model::Puzzle3dAuthor { id: row.id.clone(), name: row.name.clone(), email: row.email.clone().unwrap_or_default(), ..Default::default() }).collect();
    let vortex_rows = vortex_kinds_of(block).into_iter().map(|row| semio_s_artifact_puzzle_3d_model::Puzzle3dCatalogVortexKind { id: row.id, name: Some(row.name), code: None, label: Some(row.label), order: None, compatible_with: Vec::new(), description: String::new(), icon: String::new(), color: row.color, default_cable_kind: row.default_cable_kind }).collect();
    snapshot.meta.kind_catalogs = Some(Puzzle3dKindCatalogs { objects: vec![kind], vortices: vortex_rows, ..Puzzle3dKindCatalogs::default() });
    snapshot.meta.kind_compatibility = block.compatibility.iter().map(|rule| semio_s_artifact_puzzle_3d_model::Puzzle3dKindCompatibility { source: rule.source.clone(), target: rule.target.clone(), bidirectional: rule.bidirectional, important: false, specificity: Default::default(), id: Some(rule.id.clone()) }).collect();
    (snapshot, Vec::new())
}

fn exported(snapshot: &Snapshot, control_checkpoint: &mut Checkpoint<'_>) -> Result<(Assembly, Vec<HubDiagnostic>), ValueError> {
    Ok((assembly(snapshot, control_checkpoint)?, dropped(snapshot)))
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
hub_export!(BlockHub, Snapshot => Block3dSnapshot, ("s.block.block3d", "1", "*"), |from, _| block(from));
hub_import!(BlockHub, Block3dSnapshot => Snapshot, ("s.block.block3d", "1", "*"), |source, _| Ok(from_block(&source)));

/// 🧾️ The hub and block3d routes of puzzle3d.
pub fn rows() -> Vec<IoEntry> {
    vec![
        deserializer_entry::<Snapshot, BlockHub>(NATIVE),
        deserializer_entry::<Snapshot, GraphHub>(NATIVE),
        deserializer_entry::<Snapshot, KitHub>(NATIVE),
        deserializer_entry::<Snapshot, MeshHub>(NATIVE),
        serializer_entry::<Snapshot, BlockHub>(NATIVE),
        serializer_entry::<Snapshot, GraphHub>(NATIVE),
        serializer_entry::<Snapshot, KitHub>(NATIVE),
        serializer_entry::<Snapshot, MeshHub>(NATIVE),
        serializer_entry::<Snapshot, TableHub>(NATIVE),
    ]
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
