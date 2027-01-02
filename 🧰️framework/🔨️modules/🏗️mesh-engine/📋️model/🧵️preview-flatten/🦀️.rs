//! 🧵️ Funded numeric flattening of stable native preview parts.

use crate::{ComponentReferenceTable, MeshData, PreviewPartCounts, PreviewPartStage};
use semio_framework_mesh_component_references::PreviewComponentRemap;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::mem::size_of;

/// 🔢️ Numeric preview channels awaiting their funded component reference table.
#[derive(Default)]
pub struct PreviewNumericChannels {
    pub positions: Vec<f32>, pub normals: Vec<f32>, pub indices: Vec<u32>, pub vertex_ids: Vec<u32>,
    pub face_ids: Vec<u32>, pub edge_positions: Vec<f32>, pub edge_ids: Vec<u32>,
}
semio_framework_value::artifact_retire_struct!(PreviewNumericChannels { positions, normals, indices, vertex_ids, face_ids, edge_positions, edge_ids });

#[derive(Clone, Copy)]
enum Turn { Reserve(usize), Begin, Index, Copy(usize), References(usize), Done }
semio_framework_value::artifact_retire_leaf!(Turn);

fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "invalid preview flatten source or local component") }
fn limit() -> ValueError { ValueError::literal(ValueRefusalKind::WorkLimit, "preview flatten extent overflow") }
fn allocation() -> ValueError { ValueError::literal(ValueRefusalKind::AllocationFailed, "preview flatten allocation failed") }
fn bytes<T>(n: usize) -> Result<usize, ValueError> { n.checked_mul(size_of::<T>()).ok_or_else(limit) }
const NUMERIC_BATCH: usize = 64;
const DOMAINS: [&str; 3] = ["edge", "face", "vertex"];
fn decimal(mut value: u64, buffer: &mut [u8; 20]) -> &str {
    let mut at = buffer.len();
    loop {
        at -= 1;
        buffer[at] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 { break; }
    }
    std::str::from_utf8(&buffer[at..]).expect("decimal digits are UTF-8")
}
fn own_text(text: &str) -> Result<String, ValueError> {
    let mut value = String::new();
    value.try_reserve_exact(text.len()).map_err(|_| allocation())?;
    value.push_str(text);
    Ok(value)
}
fn reserve<T>(output: &mut Vec<T>, count: usize) -> Result<usize, ValueError> {
    output.try_reserve_exact(count).map_err(|_| allocation())?;
    bytes::<T>(output.capacity())
}

/// 🧮️ Retains partial numeric output while visiting one allocation, label, bounded slice, or edge segment per turn.
pub struct PreviewChannelFlatten {
    source: usize, revision: u64, length: usize, counts: PreviewPartCounts,
    part: usize, cursor: usize, vertex_base: u32, turn: Turn, published: bool,
    emitted_edges: [u64; 256], emitted_count: usize, prior_edges: usize,
    remap: PreviewComponentRemap, output: PreviewNumericChannels, references: Vec<(String, Vec<String>)>, table: ComponentReferenceTable,
}
semio_framework_value::artifact_retire_struct!(PreviewChannelFlatten { source, revision, length, counts, part, cursor, vertex_base, turn, published, emitted_edges, emitted_count, prior_edges, remap, output, references, table });

impl PreviewChannelFlatten {
    /// 🌱️ Binds a stable, complete stage without taking ownership or allocating.
    pub fn new(stage: &PreviewPartStage, revision: u64) -> Result<Self, ValueError> {
        if stage.revision() != revision || stage.is_empty() { return Err(invalid()); }
        Ok(Self { source: std::ptr::from_ref(stage) as usize, revision, length: stage.len(), counts: stage.counts(),
            part: 0, cursor: 0, vertex_base: 0, turn: Turn::Reserve(0), published: false, emitted_edges: [0; 256], emitted_count: 0, prior_edges: 0, remap: PreviewComponentRemap::default(), output: PreviewNumericChannels::default(), references: Vec::new(), table: ComponentReferenceTable::default() })
    }

    fn check(&self, stage: &PreviewPartStage, revision: u64) -> Result<(), ValueError> {
        if self.source != std::ptr::from_ref(stage) as usize || revision != self.revision || stage.revision() != revision
            || stage.len() != self.length || stage.counts() != self.counts { return Err(invalid()); }
        Ok(())
    }

    fn current<'a>(&self, stage: &'a PreviewPartStage) -> Result<&'a MeshData, ValueError> { stage.part(self.part).ok_or_else(invalid) }

    fn reserve_count(&self, slot: usize) -> usize {
        match slot { 0 => self.counts.positions, 1 => self.counts.normals, 2 => self.counts.indices,
            3 => self.counts.vertex_ids, 4 => self.counts.face_ids, 5 => self.counts.edge_positions,
            6 => self.counts.edge_ids, _ => 0 }
    }

    /// 📏️ Quotes the next allocation, label visit, or bounded numeric copy.
    pub fn demand(&self, stage: &PreviewPartStage, revision: u64) -> Result<RetirementDemand, ValueError> {
        self.check(stage, revision)?;
        let mut demand = RetirementDemand { depth: 1, ..Default::default() };
        match self.turn {
            Turn::Reserve(slot) => demand.capacity_bytes = bytes::<u32>(self.reserve_count(slot))?,
            Turn::Index => return Ok(self.remap.demand()),
            Turn::Copy(slot) => demand.copy_bytes = match slot {
                0 | 1 => {
                    let part = self.current(stage)?;
                    let length = if slot == 0 { part.positions.len() } else { part.normals.len() };
                    bytes::<f32>(length.checked_sub(self.cursor).ok_or_else(invalid)?.min(NUMERIC_BATCH))?
                }
                5 => 6 * size_of::<f32>() + size_of::<u32>() + size_of::<u64>(),
                _ => size_of::<u32>(),
            },
            Turn::References(slot) => match slot {
                0 => demand.capacity_bytes = bytes::<(String, Vec<String>)>(3)?,
                1..=3 => { demand.copy_bytes = DOMAINS[slot - 1].len(); demand.capacity_bytes = demand.copy_bytes; }
                4..=6 => demand.capacity_bytes = bytes::<String>(self.remap.labels(DOMAINS[slot - 4]).ok_or_else(invalid)?.len())?,
                7..=9 => {
                    if let Some(label) = self.remap.labels(DOMAINS[slot - 7]).ok_or_else(invalid)?.get(self.cursor) {
                        demand.copy_bytes = decimal(*label, &mut [0; 20]).len();
                        demand.capacity_bytes = demand.copy_bytes;
                    }
                }
                10 => demand.copy_bytes = bytes::<(String, Vec<String>)>(3)?,
                _ => return Err(invalid()),
            },
            Turn::Begin | Turn::Done => {}
        }
        Ok(demand)
    }

    fn mapped(&self, part: &MeshData, domain: &str, local: u32) -> Result<u32, ValueError> {
        if domain == "vertex" && local == u32::MAX { return Ok(local); }
        let text = part.component_references.get(domain).and_then(|rows| rows.get(local as usize)).ok_or_else(invalid)?;
        let label = text.parse::<u64>().map_err(|_| invalid())?;
        self.remap.ordinal(domain, label).ok_or_else(invalid)
    }

    fn edge_label(&self, part: &MeshData, local: u32) -> Result<u64, ValueError> {
        part.component_references.get("edge").and_then(|rows| rows.get(local as usize)).ok_or_else(invalid)?
            .parse::<u64>().map_err(|_| invalid())
    }

    /// ⏱️ Advances at most one quoted event against the unchanged source stage.
    pub fn step(&mut self, stage: &PreviewPartStage, revision: u64, grant: RetainedCloneGrant) -> Result<RetainedCloneProgress, ValueError> {
        let demand = self.demand(stage, revision)?;
        if matches!(self.turn, Turn::Done) || !retained_clone_grant_admits(grant, demand) { return Ok(Default::default()); }
        let mut receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        match self.turn {
            Turn::Reserve(slot) => {
                let count = self.reserve_count(slot);
                receipt.retained_capacity_bytes = match slot {
                    0 => reserve(&mut self.output.positions, count)?, 1 => reserve(&mut self.output.normals, count)?,
                    2 => reserve(&mut self.output.indices, count)?, 3 => reserve(&mut self.output.vertex_ids, count)?,
                    4 => reserve(&mut self.output.face_ids, count)?, 5 => reserve(&mut self.output.edge_positions, count)?,
                    6 => reserve(&mut self.output.edge_ids, count)?, _ => return Err(invalid()),
                };
                self.turn = if slot == 6 { Turn::Begin } else { Turn::Reserve(slot + 1) };
            }
            Turn::Begin => {
                self.prior_edges = self.emitted_count;
                let table = &stage.part(self.part).ok_or_else(invalid)?.component_references;
                self.remap.begin(table, revision)?;
                self.turn = Turn::Index;
            }
            Turn::Index => {
                let table = &stage.part(self.part).ok_or_else(invalid)?.component_references;
                receipt = self.remap.step(table, revision, grant)?;
                if self.remap.part_complete() { self.turn = Turn::Copy(0); self.cursor = 0; }
            }
            Turn::Copy(slot) => {
                let part = self.current(stage)?;
                let length = match slot { 0 => part.positions.len(), 1 => part.normals.len(), 2 => part.indices.len(),
                    3 => part.vertex_ids.len(), 4 => part.face_ids.len(), 5 => part.edge_ids.len(), _ => return Err(invalid()) };
                if self.cursor == length {
                    receipt.copied_bytes = 0;
                    self.cursor = 0;
                    if slot < 5 { self.turn = Turn::Copy(slot + 1); }
                    else {
                        self.vertex_base = self.vertex_base.checked_add(u32::try_from(part.positions.len() / 3).map_err(|_| limit())?).ok_or_else(limit)?;
                        self.part += 1;
                        self.turn = if self.part == self.length { Turn::References(0) } else { Turn::Begin };
                    }
                } else {
                    let i = self.cursor;
                    match slot {
                        0 | 1 => {
                            let end = i + (length - i).min(NUMERIC_BATCH);
                            if slot == 0 { self.output.positions.extend_from_slice(&part.positions[i..end]); }
                            else { self.output.normals.extend_from_slice(&part.normals[i..end]); }
                            self.cursor = end - 1;
                        }
                        2 => {
                            let index = part.indices[i];
                            if index as usize >= part.positions.len() / 3 { return Err(invalid()); }
                            self.output.indices.push(self.vertex_base.checked_add(index).ok_or_else(limit)?);
                        }
                        3 => { let value = self.mapped(part, "vertex", part.vertex_ids[i])?; self.output.vertex_ids.push(value); }
                        4 => { let value = self.mapped(part, "face", part.face_ids[i])?; self.output.face_ids.push(value); }
                        5 => {
                            let local = part.edge_ids[i];
                            let label = self.edge_label(part, local)?;
                            if self.emitted_edges[..self.prior_edges].contains(&label) { receipt.copied_bytes = 0; }
                            else {
                                let mapped = self.mapped(part, "edge", local)?;
                                receipt.copied_bytes = 6 * size_of::<f32>() + size_of::<u32>();
                                if !self.emitted_edges[..self.emitted_count].contains(&label) {
                                    if self.emitted_count == self.emitted_edges.len() { return Err(limit()); }
                                    self.emitted_edges[self.emitted_count] = label;
                                    self.emitted_count += 1;
                                    receipt.copied_bytes += size_of::<u64>();
                                }
                                self.output.edge_positions.extend_from_slice(&part.edge_positions[i * 6..i * 6 + 6]);
                                self.output.edge_ids.push(mapped);
                            }
                        }
                        _ => return Err(invalid()),
                    }
                    self.cursor += 1;
                }
            }
            Turn::References(slot) => match slot {
                0 => { receipt.retained_capacity_bytes = reserve(&mut self.references, 3)?; self.turn = Turn::References(1); }
                1..=3 => {
                    let key = own_text(DOMAINS[slot - 1])?;
                    receipt.retained_capacity_bytes = key.capacity();
                    self.references.push((key, Vec::new()));
                    self.turn = Turn::References(slot + 1);
                }
                4..=6 => {
                    let domain = slot - 4;
                    let count = self.remap.labels(DOMAINS[domain]).ok_or_else(invalid)?.len();
                    receipt.retained_capacity_bytes = reserve(&mut self.references[domain].1, count)?;
                    self.turn = Turn::References(slot + 1);
                }
                7..=9 => {
                    let domain = slot - 7;
                    let labels = self.remap.labels(DOMAINS[domain]).ok_or_else(invalid)?;
                    if let Some(label) = labels.get(self.cursor) {
                        let value = own_text(decimal(*label, &mut [0; 20]))?;
                        receipt.retained_capacity_bytes = value.capacity();
                        self.references[domain].1.push(value);
                        self.cursor += 1;
                    } else { self.cursor = 0; self.turn = Turn::References(slot + 1); }
                }
                10 => {
                    self.table = ComponentReferenceTable::from_entries(std::mem::take(&mut self.references));
                    self.turn = Turn::Done;
                }
                _ => return Err(invalid()),
            },
            Turn::Done => unreachable!(),
        }
        if !receipt.fits(grant) { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "preview flatten exceeded its grant").with_retained_progress(receipt)); }
        Ok(receipt)
    }

    /// ✅️ Reports that all numeric channels and component references are complete.
    pub fn complete(&self) -> bool { matches!(self.turn, Turn::Done) }

    /// 📏️ Quotes the fixed transfer of completed channel and table owners.
    pub fn output_demand(&self) -> Result<RetirementDemand, ValueError> {
        if !self.complete() || self.published { return Err(invalid()); }
        Ok(RetirementDemand { copy_bytes: size_of::<PreviewNumericChannels>() + size_of::<ComponentReferenceTable>(), depth: 1, ..Default::default() })
    }

    /// 📤️ Transfers completed channels and references while retaining this owner for funded retirement.
    pub fn take_output(&mut self, grant: RetainedCloneGrant) -> Result<(Option<(PreviewNumericChannels, ComponentReferenceTable)>, RetainedCloneProgress), ValueError> {
        let demand = self.output_demand()?;
        if !retained_clone_grant_admits(grant, demand) { return Ok((None, Default::default())); }
        self.published = true;
        let output = (std::mem::take(&mut self.output), std::mem::take(&mut self.table));
        Ok((Some(output), RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
