//! 🧩️ The one compilation of a `Grid2dSnapshot` into the engine's problem, shared by the inference job, the fill run and the editor's candidate views.

use crate::schema::inferences::relation_slot;
use crate::schema::snapshot::{blocks_derived_rule, unique_symmetry_direction, Grid2dSnapshot};
use semio_s_plugin_wfc_engine as wfc;
use std::collections::BTreeMap;

/// ⚖️ The sampling weight a tile enters the model with; a non-finite or non-positive weight counts as one.
pub fn tile_weight(weight: f64) -> f64 {
    if weight.is_finite() && weight > 0.0 {
        weight
    } else {
        1.0
    }
}

/// 📜️ One bounded unit of rule compilation. Answers `false` once every authored rule and its symmetric variants are declared.
pub fn compile_rule_step(snapshot: &Grid2dSnapshot, builder: &mut wfc::tiled::TiledModelBuilder, tiles: &[wfc::ids::TileId], relations: &[wfc::ids::RelationId], tile_of: &BTreeMap<String, usize>, cursor: &mut usize, rule_scan: &mut usize) -> bool {
    let transforms = wfc::symmetry::Transform2d::ALL;
    let Some(rule) = snapshot.rules.get(*cursor / transforms.len()) else { return false };
    if rule.allowed {
        if let (Some(&a), Some(&b)) = (tile_of.get(&rule.tile_a_id), tile_of.get(&rule.tile_b_id)) {
            let (symmetry_a, symmetry_b) = (snapshot.tiles[a].symmetry, snapshot.tiles[b].symmetry);
            if let Some(direction) = unique_symmetry_direction(symmetry_a, symmetry_b, rule.direction, *cursor % transforms.len()) {
                if direction != rule.direction {
                    if let Some(explicit) = snapshot.rules.get(*rule_scan) {
                        if blocks_derived_rule(rule, direction, *cursor / transforms.len(), explicit, *rule_scan, symmetry_a, symmetry_b) {
                            *rule_scan = 0;
                            *cursor += 1;
                        } else {
                            *rule_scan += 1;
                        }
                        return true;
                    }
                }
                builder.allow_mirrored(relations[relation_slot(direction)], tiles[a], tiles[b]);
            }
        }
    }
    *rule_scan = 0;
    *cursor += 1;
    true
}

/// ✂️ The engine's per-node starting domains: every pattern, narrowed where a cell is restricted. A pin or a mask outranks a restriction, and a restriction naming no existing tile is ignored. `None` when nothing is restricted.
pub fn initial_domains(snapshot: &Grid2dSnapshot, tile_of: &BTreeMap<String, usize>) -> Option<Vec<wfc::bitset::PatternSet>> {
    if snapshot.restricted.is_empty() || snapshot.tiles.is_empty() {
        return None;
    }
    let width = snapshot.width as usize;
    let mut domains = vec![wfc::bitset::PatternSet::new_full(snapshot.tiles.len()); width * snapshot.height as usize];
    let taken: std::collections::HashSet<(u32, u32)> = snapshot.pinned.iter().map(|cell| (cell.x, cell.y)).chain(snapshot.masked.iter().map(|cell| (cell.x, cell.y))).collect();
    for cell in &snapshot.restricted {
        if cell.x >= snapshot.width || cell.y >= snapshot.height || taken.contains(&(cell.x, cell.y)) {
            continue;
        }
        let mut allowed = wfc::bitset::PatternSet::new_empty(snapshot.tiles.len());
        for &tile in cell.tile_ids.iter().filter_map(|id| tile_of.get(id)) {
            allowed.set(wfc::ids::PatternId::from_index(tile), true);
        }
        if !allowed.is_all_zero() {
            domains[cell.y as usize * width + cell.x as usize] = allowed;
        }
    }
    Some(domains)
}

/// 📐️ The masked grid topology over the declared von Neumann relations, wrapping on the periodic axes.
pub fn topology(snapshot: &Grid2dSnapshot, relations: Vec<wfc::ids::RelationId>) -> Result<wfc::grid2d::Grid2dTopology, String> {
    let width = snapshot.width as usize;
    let height = snapshot.height as usize;
    let mask = (!snapshot.masked.is_empty()).then(|| {
        let mut mask = vec![true; width * height];
        for cell in &snapshot.masked {
            if (cell.x as usize) < width && (cell.y as usize) < height {
                mask[cell.y as usize * width + cell.x as usize] = false;
            }
        }
        mask
    });
    let boundary = |periodic: bool| if periodic { wfc::grid2d::Boundary::Wrap } else { wfc::grid2d::Boundary::Open };
    wfc::grid2d::Grid2dTopology::new(width, height, &wfc::grid2d::Stencil2d::VonNeumann, relations, boundary(snapshot.periodic_x), boundary(snapshot.periodic_y), mask).map_err(|error| format!("{error:?}"))
}

/// 📌️ The `(node, pattern)` of every pinned cell that exists, is not masked and names an existing tile; masked cells are fixed to the placeholder pattern `0`.
pub fn fixed_patterns(snapshot: &Grid2dSnapshot, topology: &wfc::grid2d::Grid2dTopology, tile_of: &BTreeMap<String, usize>) -> Vec<(wfc::ids::NodeId, wfc::ids::PatternId)> {
    let pinned = snapshot.pinned.iter().filter_map(|cell| {
        let (node, &tile) = (topology.node_at(cell.x as usize, cell.y as usize)?, tile_of.get(&cell.tile_id)?);
        topology.is_active(cell.x as usize, cell.y as usize).then(|| (node, wfc::ids::PatternId::from_index(tile)))
    });
    let masked = snapshot.masked.iter().filter_map(|cell| Some((topology.node_at(cell.x as usize, cell.y as usize)?, wfc::ids::PatternId::from_index(0))));
    pinned.chain(masked).collect()
}

/// 🧱️ The compiled tile model of a snapshot, its relations in `relation_slot` order and each tile's index by id. `None` without tiles or when the model does not compile.
pub fn model(snapshot: &Grid2dSnapshot) -> Option<(wfc::model::CompiledModel, Vec<wfc::ids::RelationId>, BTreeMap<String, usize>)> {
    if snapshot.tiles.is_empty() {
        return None;
    }
    let mut builder = wfc::tiled::TiledModelBuilder::new();
    let tiles: Vec<_> = snapshot.tiles.iter().map(|tile| builder.tile(tile_weight(tile.weight))).collect();
    let tile_of: BTreeMap<String, usize> = snapshot.tiles.iter().enumerate().map(|(index, tile)| (tile.id.clone(), index)).collect();
    let relations = wfc::grid2d::declare_stencil_relations_tiled(&mut builder, &wfc::grid2d::Stencil2d::VonNeumann).ok()?;
    let (mut cursor, mut rule_scan) = (0, 0);
    while compile_rule_step(snapshot, &mut builder, &tiles, &relations, &tile_of, &mut cursor, &mut rule_scan) {}
    Some((builder.compile().ok()?, relations, tile_of))
}

/// 🌐️ A job over the whole compiled problem that only propagates: its domains are the candidates consistent with every pin, restriction, mask and rule. `None` without tiles or cells or when the model does not compile.
pub fn propagated(snapshot: &Grid2dSnapshot) -> Option<(wfc::job::WfcJob<wfc::grid2d::Grid2dTopology>, wfc::job::SearchPulse)> {
    if snapshot.width == 0 || snapshot.height == 0 {
        return None;
    }
    let (model, relations, tile_of) = model(snapshot)?;
    let topology = topology(snapshot, relations).ok()?;
    let fixed = fixed_patterns(snapshot, &topology, &tile_of);
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(0), snapshot.seed);
    let mut job = wfc::job::WfcJob::new(operation, model, topology, snapshot.solver.job_config(), initial_domains(snapshot, &tile_of), fixed).with_scope(Some(Vec::new()));
    loop {
        match job.advance_one() {
            pulse @ (wfc::job::SearchPulse::Solved | wfc::job::SearchPulse::Unsatisfiable) => return Some((job, pulse)),
            _ => {}
        }
    }
}
