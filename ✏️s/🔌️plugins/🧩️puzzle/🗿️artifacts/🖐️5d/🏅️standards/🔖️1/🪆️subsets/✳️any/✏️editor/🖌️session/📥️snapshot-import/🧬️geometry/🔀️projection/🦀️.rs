//! 🔀️ Transfers validated Block geometry into Puzzle's catalog without cloning representation data.

use super::native::{GeometryAttribute, GeometryAuthor, GeometryCompatibilityRule, GeometryGrip, GeometryGripKind, GeometryRepresentation, GeometryWire, GeometryWord};
use crate::standards::v1::subsets::any::schema::document_records::{Puzzle5dAttribute, Puzzle5dAuthor, Puzzle5dBlockRule, Puzzle5dBlockSource, Puzzle5dCatalogGripKind, Puzzle5dCatalogPartKind, Puzzle5dGripTemplate, Puzzle5dKindCatalogs, Puzzle5dKindPresentation2d, Puzzle5dKindPresentation3d, Puzzle5dRepresentation};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::{size_of, take};

/// 🧵️ Holds partial destination rows and the original decoded value until paid retirement.
#[derive(semio_framework_value::RetireOwned)]
pub struct GeometryCatalogProjection {
    wire: GeometryWire,
    catalog: Puzzle5dKindCatalogs,
    validating: usize,
    relation: usize,
    row_validated: bool,
    kind_found: bool,
    cancelled: bool,
    delivered: bool,
}

impl GeometryCatalogProjection {
    /// 🎟️ Admits the bounded typed wire while preserving its owned strings and vectors.
    pub fn admit(
        input: &mut Option<GeometryWire>, encoded_bytes: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(Option<Self>, RetainedCloneProgress), ValueError> {
        let wire = input.as_ref().ok_or_else(|| ValueError::invariant("geometry projection has no original wire"))?;
        let copy = size_of::<Option<Self>>() + size_of::<Option<GeometryWire>>();
        if !pay(effect, copy, 512)? { return Ok((None, Default::default())); }
        wire.validate_header(encoded_bytes).map_err(invalid)?;
        let projection = Self {
            wire: input.take().expect("geometry input was quoted"), catalog: Default::default(),
            validating: 0, relation: 0, row_validated: false, kind_found: false, cancelled: false, delivered: false,
        };
        Ok((Some(projection), receipt(copy, 0)))
    }

    /// ⏭️ Checks one relationship or moves one funded destination row per turn.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.cancelled || self.delivered { return Err(ValueError::invariant("geometry projection is closed")); }
        if self.validating < self.row_count() { return self.validate_step(effect); }

        if self.catalog.parts.capacity() == 0 { return reserve(&mut self.catalog.parts, 1, effect); }
        if self.catalog.parts.is_empty() {
            let copy = size_of::<Puzzle5dCatalogPartKind>() + size_of::<usize>()
                + size_of::<super::native::GeometryPart>() + size_of::<super::native::Geometry2d>();
            if !pay(effect, copy, 512)? { return Ok(Default::default()); }
            self.catalog.parts.push(move_part(&mut self.wire).map_err(invalid)?);
            return Ok(receipt(copy, 0));
        }

        let part = &mut self.catalog.parts[0];
        if let (Some(stored), Some(original)) = (part.block_source.as_mut(), self.wire.block_source.as_mut()) {
            if stored.compatibility.capacity() < original.compatibility.len() {
                return reserve(&mut stored.compatibility, original.compatibility.len(), effect);
            }
            if let Some(rule) = original.compatibility.get_mut(stored.compatibility.len()) {
                let copy = move_cost::<GeometryCompatibilityRule, Puzzle5dBlockRule>();
                if !pay(effect, copy, 1)? { return Ok(Default::default()); }
                stored.compatibility.push(Puzzle5dBlockRule {
                    id: take(&mut rule.id), source: take(&mut rule.source), target: take(&mut rule.target), bidirectional: rule.bidirectional,
                });
                return Ok(receipt(copy, 0));
            }
        }
        if part.attributes.capacity() < self.wire.attributes.len() {
            return reserve(&mut part.attributes, self.wire.attributes.len(), effect);
        }
        if part.authors.capacity() < self.wire.authors.len() {
            return reserve(&mut part.authors, self.wire.authors.len(), effect);
        }
        if let Some(row) = self.wire.attributes.get_mut(part.attributes.len()) {
            let copy = move_cost::<GeometryAttribute, Puzzle5dAttribute>();
            if !pay(effect, copy, 1)? { return Ok(Default::default()); }
            part.attributes.push(move_attribute(row));
            return Ok(receipt(copy, 0));
        }
        if let Some(row) = self.wire.authors.get_mut(part.authors.len()) {
            let copy = move_cost::<GeometryAuthor, Puzzle5dAuthor>();
            if !pay(effect, copy, 1)? { return Ok(Default::default()); }
            part.authors.push(Puzzle5dAuthor {
                id: take(&mut row.id), name: take(&mut row.name), email: row.email.take(), ..Default::default()
            });
            return Ok(receipt(copy, 0));
        }
        if part.representations.capacity() < self.wire.representations.len() {
            return reserve(&mut part.representations, self.wire.representations.len(), effect);
        }
        if part.grips.capacity() < self.wire.grips.len() {
            return reserve(&mut part.grips, self.wire.grips.len(), effect);
        }
        if self.catalog.grips.capacity() < self.wire.grip_kinds.len() {
            return reserve(&mut self.catalog.grips, self.wire.grip_kinds.len(), effect);
        }
        if let Some(index) = part.representations.len().checked_sub(1) {
            let attributes = &mut part.representations[index].attributes;
            let source = &mut self.wire.representations[index].attributes;
            if attributes.capacity() < source.len() { return reserve(attributes, source.len(), effect); }
            if let Some(row) = source.get_mut(attributes.len()) {
                let copy = move_cost::<GeometryAttribute, Puzzle5dAttribute>();
                if !pay(effect, copy, 1)? { return Ok(Default::default()); }
                attributes.push(move_attribute(row));
                return Ok(receipt(copy, 0));
            }
        }
        if let Some(row) = self.wire.representations.get_mut(part.representations.len()) {
            let copy = move_cost::<GeometryRepresentation, Puzzle5dRepresentation>();
            if !pay(effect, copy, 1)? { return Ok(Default::default()); }
            part.representations.push(move_representation(row));
            return Ok(receipt(copy, 0));
        }
        if let Some(row) = self.wire.grips.get_mut(part.grips.len()) {
            let copy = move_cost::<GeometryGrip, Puzzle5dGripTemplate>();
            if !pay(effect, copy, 512)? { return Ok(Default::default()); }
            part.grips.push(move_grip(row).map_err(invalid)?);
            return Ok(receipt(copy, 0));
        }
        if let Some(row) = self.wire.grip_kinds.get_mut(self.catalog.grips.len()) {
            let copy = move_cost::<GeometryGripKind, Puzzle5dCatalogGripKind>();
            if !pay(effect, copy, 1)? { return Ok(Default::default()); }
            self.catalog.grips.push(move_kind(row));
            return Ok(receipt(copy, 0));
        }
        Ok(Default::default())
    }

    /// ✅️ Whether the complete catalog passed all validation and can be moved to its caller.
    pub fn ready(&self) -> bool {
        !self.cancelled && !self.delivered && self.validating == self.row_count()
            && self.catalog.parts.first().is_some_and(|part| {
                part.grips.len() == self.wire.grips.len() && part.representations.len() == self.wire.representations.len()
                    && part.attributes.len() == self.wire.attributes.len() && part.authors.len() == self.wire.authors.len()
                    && part.block_source.as_ref().zip(self.wire.block_source.as_ref())
                        .is_none_or(|(stored, source)| stored.compatibility.len() == source.compatibility.len())
                    && part.representations.iter().zip(&self.wire.representations)
                        .all(|(stored, source)| stored.attributes.len() == source.attributes.len())
            })
            && self.catalog.grips.len() == self.wire.grip_kinds.len()
    }

    /// 📤️ Transfers all destination rows together after successful projection.
    pub fn take(
        &mut self, output: &mut Option<Puzzle5dKindCatalogs>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        if output.is_some() || !self.ready() { return Err(ValueError::invariant("geometry transfer is not ready")); }
        let copy = move_cost::<Puzzle5dKindCatalogs, Option<Puzzle5dKindCatalogs>>() + size_of::<bool>();
        if !pay(effect, copy, 1)? { return Ok(Default::default()); }
        *output = Some(take(&mut self.catalog));
        self.delivered = true;
        Ok(receipt(copy, 0))
    }

    /// 🛑️ Withholds partial rows for caller-controlled retirement.
    pub fn cancel(&mut self) { self.cancelled = true; }

    fn row_count(&self) -> usize {
        self.wire.representations.len() + self.wire.grip_kinds.len() + self.wire.grips.len()
            + self.wire.attributes.len() + self.wire.authors.len()
            + self.wire.block_source.as_ref().map_or(0, |source| source.compatibility.len())
    }

    fn validate_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let copy = 2 * size_of::<usize>() + 2 * size_of::<bool>();
        if !pay(effect, copy, 1024)? { return Ok(Default::default()); }

        let previous = self.relation;
        let representations = self.wire.representations.len();
        let kind_end = representations + self.wire.grip_kinds.len();
        let grip_end = kind_end + self.wire.grips.len();
        let attribute_end = grip_end + self.wire.attributes.len();
        let author_end = attribute_end + self.wire.authors.len();
        if self.validating >= author_end {
            let context = self.wire.block_source.as_ref().ok_or_else(|| invalid("missing compatibility source"))?;
            let index = self.validating - author_end;
            let row = &context.compatibility[index];
            if !self.row_validated {
                row.validate().map_err(invalid)?;
                self.row_validated = true;
            } else if let Some(previous) = context.compatibility.get(self.relation).filter(|_| self.relation < index) {
                if previous.id == row.id { return Err(invalid("duplicate-compatibility-id")); }
                if previous.source == row.source && previous.target == row.target { return Err(invalid("duplicate-compatibility-pair")); }
                self.relation += 1;
            } else {
                self.validating += 1;
                self.relation = 0;
                self.row_validated = false;
            }
            return Ok(receipt(copy, 0));
        }
        if self.validating >= grip_end {
            if self.validating < attribute_end {
                self.wire.attributes[self.validating - grip_end].validate().map_err(invalid)?;
            } else {
                self.wire.authors[self.validating - attribute_end].validate().map_err(invalid)?;
            }
            self.validating += 1;
            return Ok(receipt(copy, 0));
        }
        let was_validated = self.row_validated;
        let advanced = if !was_validated {
            if self.validating < representations { self.wire.representations[self.validating].validate().map_err(invalid)?; }
            else if self.validating < kind_end { self.wire.grip_kinds[self.validating - representations].validate().map_err(invalid)?; }
            else { self.wire.grips[self.validating - kind_end].validate().map_err(invalid)?; }
            self.row_validated = true;
            false
        } else if self.validating < representations {
            let index = self.validating;
            if previous < index && self.wire.representations[previous].id == self.wire.representations[index].id {
                return Err(invalid("duplicate-representation-id"));
            }
            previous >= index
        } else if self.validating < kind_end {
            let index = self.validating - representations;
            if previous < index && self.wire.grip_kinds[previous].id == self.wire.grip_kinds[index].id {
                return Err(invalid("duplicate-grip-kind-id"));
            }
            previous >= index
        } else {
            let index = self.validating - kind_end;
            let grip = &self.wire.grips[index];
            if previous < index {
                if self.wire.grips[previous].id == grip.id { return Err(invalid("duplicate-grip-id")); }
                false
            } else if let Some(kind) = self.wire.grip_kinds.get(previous - index) {
                self.kind_found |= kind.id == grip.grip_kind;
                false
            } else {
                if !self.kind_found { return Err(invalid("unresolved-grip-kind")); }
                true
            }
        };
        if advanced {
            self.validating += 1;
            self.relation = 0;
            self.row_validated = false;
            self.kind_found = false;
        } else if was_validated {
            self.relation += 1;
        }
        Ok(receipt(copy, 0))
    }
}

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }

pub(super) fn pay(effect: &mut RetainedAllocationEffect<'_>, copy: usize, work: u64) -> Result<bool, ValueError> {
    let demand = RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() };
    Ok(effect.funds(demand, 1)? && effect.remaining_work_units()? >= work && effect.performed(work)?)
}

pub(super) fn receipt(copy: usize, capacity: usize) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() }
}

const fn move_cost<A, B>() -> usize { size_of::<A>() + size_of::<B>() + size_of::<usize>() }

pub(super) fn reserve<T>(rows: &mut Vec<T>, count: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
    let copy = size_of::<Vec<T>>();
    let capacity = count.checked_mul(size_of::<T>()).ok_or_else(|| invalid("geometry catalog allocation size overflow"))?;
    let demand = RetirementDemand { copy_bytes: copy, capacity_bytes: capacity, depth: 1, ..Default::default() };
    if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(Default::default()); }
    *effect.actual() = Some(0);
    rows.try_reserve_exact(count).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "geometry catalog allocation failed"))?;
    let actual = rows.capacity() * size_of::<T>();
    *effect.actual() = Some(actual);
    let progress = receipt(copy, actual);
    if actual > effect.grant().maximum_capacity_bytes {
        return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "geometry catalog exceeded its allocation grant").with_retained_progress(progress));
    }
    Ok(progress)
}

fn numbers<const N: usize>(words: &[GeometryWord; N]) -> Result<[f64; N], &'static str> {
    let mut result = [0.0; N];
    for (number, word) in result.iter_mut().zip(words) { *number = word.number()?; }
    Ok(result)
}

fn move_part(wire: &mut GeometryWire) -> Result<Puzzle5dCatalogPartKind, &'static str> {
    let planar = &mut wire.presentation2d;
    let spatial = &wire.presentation3d;
    let radius = planar.radius.as_ref().map(GeometryWord::number).transpose()?;
    let width = planar.width.as_ref().map(GeometryWord::number).transpose()?;
    let height = planar.height.as_ref().map(GeometryWord::number).transpose()?;
    let orientation = spatial.orientation.as_ref().map(numbers).transpose()?;
    let scale = spatial.scale.as_ref().map(numbers).transpose()?;
    let block_source = if let Some(context) = wire.block_source.as_mut() {
        Some(Puzzle5dBlockSource {
            camera2d: numbers(&context.camera2d)?,
            camera3d: numbers(&context.camera3d)?,
            description: take(&mut context.description),
            variant: context.variant.take(),
            compatibility: Vec::new(),
        })
    } else { None };
    let part = &mut wire.part_kind;
    Ok(Puzzle5dCatalogPartKind {
        id: take(&mut part.id), name: take(&mut part.name), label: take(&mut part.label),
        description: take(&mut part.description), icon: part.icon.take().unwrap_or_default(), unit: part.unit.take().unwrap_or_default(),
        presentation_2d: Some(Puzzle5dKindPresentation2d {
            shape: planar.shape.take(), radius, width, height, color: planar.color.take(), icon_kind: planar.icon_kind.take(),
        }),
        presentation_3d: Some(Puzzle5dKindPresentation3d { orientation, scale }),
        block_source,
        ..Default::default()
    })
}

fn move_attribute(row: &mut GeometryAttribute) -> Puzzle5dAttribute {
    Puzzle5dAttribute {
        key: take(&mut row.key), value: take(&mut row.value), definition: row.definition.take(), ..Default::default()
    }
}

fn move_representation(row: &mut GeometryRepresentation) -> Puzzle5dRepresentation {
    Puzzle5dRepresentation {
        id: take(&mut row.id), name: take(&mut row.name), url: row.url.take().unwrap_or_default(),
        tags: take(&mut row.tags), lod: row.lod.take(), description: take(&mut row.description), ..Default::default()
    }
}

fn move_grip(row: &mut GeometryGrip) -> Result<Puzzle5dGripTemplate, &'static str> {
    let angle_2d = Some(row.angle.number()?);
    let radius_2d = Some(row.radius2d.number()?);
    let radius = Some(row.radius3d.number()?);
    let point = numbers(&row.position)?;
    let direction = numbers(&row.direction)?;
    Ok(Puzzle5dGripTemplate {
        id: take(&mut row.id), grip_kind: Some(take(&mut row.grip_kind)), angle_2d, radius_2d, radius, point, direction, ..Default::default()
    })
}

fn move_kind(row: &mut GeometryGripKind) -> Puzzle5dCatalogGripKind {
    Puzzle5dCatalogGripKind {
        id: take(&mut row.id), name: take(&mut row.name), label: Some(take(&mut row.label)),
        color: take(&mut row.color), default_rope_kind: take(&mut row.default_rope_kind), ..Default::default()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
