//! 🧮️ What every output pixel can still become: propagated pattern domains read as palette-colour candidates, their weighted blend, and the sample pixels those patterns come from.

use super::*;

/// 🎨️ One palette colour a pixel can still take: its share of the pixel's weighted remaining patterns and how many patterns give it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BitmapColorShare {
    pub color: u32,
    pub share: f64,
    pub patterns: u32,
}

/// 🎨️ The colours of one domain, ascending by palette index.
pub fn bitmap_color_shares(model: &engine::model::CompiledModel, decoder: &engine::extract::PatternDecoder2d, domain: &engine::bitset::PatternSet) -> Vec<BitmapColorShare> {
    let weights = model.weights();
    let mut rows: std::collections::BTreeMap<u32, (f64, u32)> = std::collections::BTreeMap::new();
    let mut total = 0.0;
    for pattern in domain.iter_ones() {
        let weight = weights.w(pattern);
        let row = rows.entry(decoder.anchor_tile(pattern).get()).or_insert((0.0, 0));
        row.0 += weight;
        row.1 += 1;
        total += weight;
    }
    rows.into_iter().map(|(color, (weight, patterns))| BitmapColorShare { color, share: if total > 0.0 { weight / total } else { 0.0 }, patterns }).collect()
}

/// 🌈️ The share-weighted mean of the remaining colours, per channel, rounded half up; transparent black without candidates.
pub fn bitmap_blend(palette: &[crate::schema::snapshot::BitmapColor], shares: &[BitmapColorShare]) -> [u8; 4] {
    let mut mean = [0.0f64; 4];
    for share in shares {
        let Some(color) = palette.get(share.color as usize) else { continue };
        for (channel, value) in [color.r, color.g, color.b, color.a].into_iter().enumerate() {
            mean[channel] += f64::from(value) * share.share;
        }
    }
    mean.map(|channel| (channel + 0.5).floor().clamp(0.0, 255.0) as u8)
}

/// 🌊️ Every output pixel's domain after propagating the document's constraints and, when given, the already shown assignment.
pub struct BitmapPropagation {
    pub model: engine::model::CompiledModel,
    pub decoder: engine::extract::PatternDecoder2d,
    pub domains: Vec<engine::bitset::PatternSet>,
    pub contradiction: Option<usize>,
}

/// 🌊️ Propagates without deciding anything: `assigned` pixels (row-major) are narrowed to their colour first.
pub fn bitmap_propagation(snapshot: &BitmapSnapshot, assigned: Option<&[Option<u32>]>) -> Result<BitmapPropagation, String> {
    let parts = compile_bitmap_collapse(snapshot)?;
    let cells = (snapshot.output.width as usize) * (snapshot.output.height as usize);
    let mut domains = parts.domains.unwrap_or_else(|| vec![engine::bitset::PatternSet::new_full(parts.model.pattern_count()); cells]);
    if let Some(assigned) = assigned {
        let masks = bitmap_anchor_masks(&parts.model, &parts.decoder, snapshot.input.palette.len());
        for (cell, color) in assigned.iter().enumerate().take(cells) {
            let Some(color) = color else { continue };
            apply_bitmap_constraint(&mut domains, &masks, &BitmapCellConstraint { cell, source: BitmapConstraintSource::Pin, colors: vec![*color] })?;
        }
    }
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(0), snapshot.seed);
    let mut job = engine::job::WfcJob::new(operation, parts.model.clone(), parts.topology, snapshot.solver.job_config(), Some(domains), Vec::new()).with_scope(Some(Vec::new()));
    let contradiction = loop {
        match job.advance_one() {
            engine::job::SearchPulse::Solved => break None,
            engine::job::SearchPulse::Unsatisfiable => break Some(job.activity().contradiction.map_or(0, |node| node.index())),
            _ => {}
        }
    };
    let domains: Vec<engine::bitset::PatternSet> = (0..cells).map(|cell| job.domain(engine::ids::NodeId::from_index(cell)).cloned().unwrap_or_else(|| engine::bitset::PatternSet::new_empty(parts.model.pattern_count()))).collect();
    let contradiction = contradiction.or_else(|| domains.iter().position(engine::bitset::PatternSet::is_all_zero));
    Ok(BitmapPropagation { model: parts.model, decoder: parts.decoder, domains, contradiction })
}

/// 📍️ Where one pattern occurs in the sample: the sample pixel that supplies the pattern's anchor colour, per window origin and symmetry.
pub fn bitmap_pattern_sources(snapshot: &BitmapSnapshot, model: &engine::model::CompiledModel, decoder: &engine::extract::PatternDecoder2d) -> Vec<std::collections::BTreeSet<(u32, u32)>> {
    let patterns = model.pattern_count();
    let mut sources = vec![std::collections::BTreeSet::new(); patterns];
    let (Some(indices), width, height, n) = (snapshot.input.indices(), snapshot.input.width as usize, snapshot.input.height as usize, decoder.window()) else { return sources };
    let periodic = snapshot.model.periodic_input;
    let (columns, rows) = if periodic { (width, height) } else { (width.saturating_sub(n - 1), height.saturating_sub(n - 1)) };
    let positions: Vec<engine::ids::TileId> = (0..n * n).map(|position| engine::ids::TileId(position as u32)).collect();
    let anchors: Vec<(engine::symmetry::Transform2d, usize)> = symmetry_group(snapshot.model.symmetry).elements().into_iter().map(|transform| (transform, transform.apply_window(n, n, &positions).2[0].get() as usize)).collect();
    let mut base = vec![engine::ids::TileId(0); n * n];
    for y in 0..rows {
        for x in 0..columns {
            for (position, tile) in base.iter_mut().enumerate() {
                let (sx, sy) = ((x + position % n) % width, (y + position / n) % height);
                *tile = engine::ids::TileId(u32::from(indices[sy * width + sx]));
            }
            for (transform, anchor) in &anchors {
                let window = transform.apply_window(n, n, &base).2;
                let (mut low, mut high) = (0, patterns);
                while low < high {
                    let middle = (low + high) / 2;
                    match decoder.window_of(engine::ids::PatternId::from_index(middle)).cmp(window.as_slice()) {
                        std::cmp::Ordering::Less => low = middle + 1,
                        std::cmp::Ordering::Greater => high = middle,
                        std::cmp::Ordering::Equal => {
                            sources[middle].insert((((x + anchor % n) % width) as u32, ((y + anchor / n) % height) as u32));
                            break;
                        }
                    }
                }
            }
        }
    }
    sources
}
