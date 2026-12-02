//! 📚️ A paid ordinal index borrows the canonical GIS map record from its original snapshot.
use super::{Child, Feature, GisMapSnapshot, Map, MapFeature, Number, Value, ValueError};
use semio_framework_dsl_record::{BorrowedDslRecord, BorrowedRecordSpec};
use semio_framework_dsl_record::native_encoding::{FieldProjectionSource, FieldProjectionView as View, projection_path_error};
use semio_framework_value::{DslValue, NativeEncodeControl, PagedList, PagedListReleaseFailure, PagedListReleaseOutcome, PagedListReservationFailure, PagedListReservationOutcome, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_framework_value::retirement::{arc_custody::ArcLease, controlled::ControlledRetirement};
use std::{mem::size_of, ptr::NonNull, sync::Arc};
use store::os_store::serialization::{OriginalSnapshotPackProjection, OriginalSnapshotPackView};

const MAXIMUM_VALUES: usize = 64_000_000;

const fn ids<const N: usize>(spec: BorrowedRecordSpec) -> [u16; N] {
    assert!(spec.fields.len() == N);
    let mut ids = [0; N];
    let mut index = 0;
    while index < N {
        ids[index] = spec.fields[index].id;
        index += 1;
    }
    ids
}

const MAP: [u16; 7] = ids(Map::RECORD);
const FEATURE: [u16; 2] = ids(Feature::RECORD);
const CHILD: [u16; 5] = ids(Child::RECORD);
const VALUE: [u16; 9] = ids(Value::RECORD);
const MEMBER: [u16; 2] = ids(super::Member::RECORD);

#[derive(Clone, Copy)]
struct Row {
    value: NonNull<DslValue>,
    first_child: usize,
}

pub(super) struct OrdinalMap {
    source: Option<Arc<GisMapSnapshot>>,
    rows: PagedList<Row, MAXIMUM_VALUES>,
    roots: usize,
    parent: usize,
    child: usize,
    retirement: Option<ControlledRetirement<ArcLease<GisMapSnapshot>>>,
    closing: bool,
}

/// 🧷️ Index addresses refer only to immutable values in the retained Arc. They are never exposed or used after its retirement begins.
unsafe impl Send for OrdinalMap {}

const _: fn() = || {
    fn assert_shared<T: Send + Sync>() {}
    assert_shared::<GisMapSnapshot>();
};

fn copy(bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }
}

fn view<'a>(path: &[usize], value: View<'a>) -> Result<View<'a>, ValueError> {
    if path.is_empty() { Ok(value) } else { Err(projection_path_error()) }
}

fn child_view<'a, S>(child: &'a store::os_store::artifact_child::ArtifactChild<S>, path: &[usize]) -> Result<View<'a>, ValueError> {
    let Some((&field, tail)) = path.split_first() else { return Ok(View::Record(&CHILD)); };
    let text = match field {
        0 => &child.child_id,
        1 => &child.target.artifact_id,
        2 => &child.target.dialect.artifact_kind,
        3 => &child.target.dialect.standard,
        4 => &child.target.dialect.subset,
        _ => return Err(projection_path_error()),
    };
    view(tail, View::Text(text))
}

fn features<'a>(items: &'a [MapFeature], offset: usize, path: &[usize]) -> Result<View<'a>, ValueError> {
    let Some((&index, field)) = path.split_first() else { return Ok(View::List(items.len())); };
    let item = items.get(index).ok_or_else(projection_path_error)?;
    match field {
        [] => Ok(View::Record(&FEATURE)),
        [0] => Ok(View::Text(&item.id)),
        [1] => Ok(View::UInt((offset + index) as u64)),
        _ => Err(projection_path_error()),
    }
}

impl OrdinalMap {
    fn root_count(source: &GisMapSnapshot) -> Result<usize, ValueError> {
        source.positions.len().checked_add(source.routes.len()).and_then(|n| n.checked_add(source.regions.len())).filter(|&n| n <= MAXIMUM_VALUES)
            .ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "GIS flat map exceeds the Pack item limit"))
    }

    fn new(source: &Arc<GisMapSnapshot>, roots: usize) -> Self {
        Self { source: Some(Arc::clone(source)), rows: PagedList::empty(), roots, parent: 0, child: 0, retirement: None, closing: false }
    }

    pub(super) fn birth_demand() -> RetirementDemand {
        RetirementDemand { capacity_bytes: size_of::<Self>(), ..copy(size_of::<Self>()) }
    }

    pub(super) fn admit(source: &Arc<GisMapSnapshot>, grant: RetainedCloneGrant, native: &mut NativeEncodeControl<'_>) -> Result<Option<(Box<dyn OriginalSnapshotPackProjection<GisMapSnapshot>>, RetainedCloneProgress)>, ValueError> {
        let demand = Self::birth_demand();
        if !retained_clone_grant_admits(grant, demand) { return Ok(None); }
        let roots = Self::root_count(source)?;
        native.admit_turn_capacity(grant.maximum_capacity_bytes)?;
        native.charge(demand.capacity_bytes)?;
        Ok(Some((Box::new(Self::new(source, roots)), RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() })))
    }

    fn validate(&self, source: &GisMapSnapshot) -> Result<(), ValueError> {
        if self.closing || !self.source.as_deref().is_some_and(|original| std::ptr::eq(original, source)) {
            return Err(projection_path_error());
        }
        Ok(())
    }

    fn ready(&self) -> bool {
        self.rows.len() >= self.roots && self.parent == self.rows.len()
    }

    /// 📍️ The row address stays live through the exact Arc and is read through the lifetime of this owner.
    fn value_at(&self, index: usize) -> Result<&DslValue, ValueError> {
        let row = self.rows.get(index).filter(|_| self.source.is_some() && !self.closing).ok_or_else(projection_path_error)?;
        Ok(unsafe { row.value.as_ref() })
    }

    fn next_value(&self) -> Result<Option<NonNull<DslValue>>, ValueError> {
        let source = self.source.as_deref().filter(|_| !self.closing).ok_or_else(projection_path_error)?;
        if self.rows.len() < self.roots {
            let index = self.rows.len();
            let item = if index < source.positions.len() {
                &source.positions[index]
            } else if index < source.positions.len() + source.routes.len() {
                &source.routes[index - source.positions.len()]
            } else {
                &source.regions[index - source.positions.len() - source.routes.len()]
            };
            return Ok(Some(NonNull::from(&item.data)));
        }
        if self.ready() { return Ok(None); }
        Ok(match self.value_at(self.parent)? {
            DslValue::Array(items) => items.get(self.child),
            DslValue::Object(items) => items.get(self.child).map(|(_, item)| item),
            _ => None,
        }.map(NonNull::from))
    }

    fn advance_index(&mut self, next: Option<NonNull<DslValue>>) -> Result<(), ValueError> {
        let index = self.rows.len();
        if index >= self.roots && self.child == 0 {
            self.rows.get_mut(self.parent).ok_or_else(projection_path_error)?.first_child = index;
        }
        if let Some(value) = next {
            self.rows.push_reserved(Row { value, first_child: 0 }).map_err(|_| projection_path_error())?;
            if index >= self.roots { self.child += 1; }
        } else {
            self.parent += 1;
            self.child = 0;
        }
        Ok(())
    }

    fn value_view(&self, index: usize, path: &[usize]) -> Result<View<'_>, ValueError> {
        let value = self.value_at(index)?;
        let first = self.rows.get(index).ok_or_else(projection_path_error)?.first_child;
        match path {
            [] => Ok(View::Record(&VALUE)),
            [0] => Ok(View::Enum(match value {
                DslValue::Null => 0, DslValue::Bool(_) => 1,
                DslValue::Number(Number::UInt(_)) => 2, DslValue::Number(Number::Int(_)) => 3,
                DslValue::Number(Number::Float(_)) => 4, DslValue::String(_) => 5,
                DslValue::Bytes(_) => 6, DslValue::Array(_) => 7, DslValue::Object(_) => 8,
            })),
            [1] => Ok(if let DslValue::Bool(v) = value { View::Bool(*v) } else { View::Absent }),
            [2] => Ok(if let DslValue::Number(Number::UInt(v)) = value { View::UInt(*v) } else { View::Absent }),
            [3] => Ok(if let DslValue::Number(Number::Int(v)) = value { View::Int(*v) } else { View::Absent }),
            [4] => Ok(if let DslValue::Number(Number::Float(v)) = value { View::Float(*v) } else { View::Absent }),
            [5] => Ok(if let DslValue::String(v) = value { View::Text(v) } else { View::Absent }),
            [6] => Ok(if let DslValue::Bytes(v) = value { View::Bytes(v) } else { View::Absent }),
            [7] => Ok(View::List(if let DslValue::Array(v) = value { v.len() } else { 0 })),
            [7, at] if matches!(value, DslValue::Array(v) if *at < v.len()) => Ok(View::UInt((first + at) as u64)),
            [8] => Ok(View::List(if let DslValue::Object(v) = value { v.len() } else { 0 })),
            [8, at, rest @ ..] => {
                let DslValue::Object(items) = value else { return Err(projection_path_error()); };
                let (name, _) = items.get(*at).ok_or_else(projection_path_error)?;
                match rest {
                    [] => Ok(View::Record(&MEMBER)),
                    [0] => Ok(View::Text(name)),
                    [1] => Ok(View::UInt((first + at) as u64)),
                    _ => Err(projection_path_error()),
                }
            }
            _ => Err(projection_path_error()),
        }
    }
}

impl FieldProjectionSource for OrdinalMap {
    fn projection_view(&self, path: &[usize]) -> Result<View<'_>, ValueError> {
        let source = self.source.as_deref().filter(|_| self.ready() && !self.closing).ok_or_else(projection_path_error)?;
        match path {
            [] => Ok(View::Record(&MAP)),
            [0, path @ ..] => features(&source.positions, 0, path),
            [1, path @ ..] => features(&source.routes, source.positions.len(), path),
            [2, path @ ..] => features(&source.regions, source.positions.len() + source.routes.len(), path),
            [3, path @ ..] => child_view(&source.drawing, path),
            [4, path @ ..] => source.image.as_ref().map_or_else(|| view(path, View::Absent), |image| child_view(image, path)),
            [5, path @ ..] => child_view(&source.value, path),
            [6] => Ok(View::List(self.rows.len())),
            [6, index, path @ ..] => self.value_view(*index, path),
            _ => Err(projection_path_error()),
        }
    }
}

impl OriginalSnapshotPackProjection<GisMapSnapshot> for OrdinalMap {
    fn next_demand(&self, source: &GisMapSnapshot) -> Result<RetirementDemand, ValueError> {
        self.validate(source)?;
        if self.ready() { return Ok(Default::default()); }
        let state = 3 * size_of::<usize>();
        if self.next_value()?.is_some() {
            if !self.rows.has_reserved_slot() {
                return Ok(RetirementDemand { capacity_bytes: self.rows.next_allocation_bytes()?, depth: self.rows.next_reserve_depth_demand()?, copy_bytes: self.rows.next_reserve_copy_byte_demand()?, ..Default::default() });
            }
            let mut demand = self.rows.push_reserved_source_demand()?;
            demand.copy_bytes += state;
            return Ok(demand);
        }
        Ok(copy(state))
    }

    fn advance(&mut self, source: &GisMapSnapshot, grant: RetainedCloneGrant, native: &mut NativeEncodeControl<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let demand = self.next_demand(source)?;
        if self.ready() || !retained_clone_grant_admits(grant, demand) { return Ok(Default::default()); }
        let next = self.next_value()?;
        if next.is_some() && !self.rows.has_reserved_slot() {
            let Some(turn) = native.with_effect(grant, self.rows.reserve_one_work_demand()?, |_, effect| self.rows.reserve_one(effect))? else { return Ok(Default::default()); };
            return match turn.result {
                Ok(PagedListReservationOutcome::Denied) => Ok(Default::default()),
                Ok(PagedListReservationOutcome::Ready(page)) => Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: page.placed_bytes, retained_capacity_bytes: page.allocated_bytes, released_bytes: page.released_allocation_bytes, ..Default::default() }),
                Err(PagedListReservationFailure::Work(error)) => Err(error),
                Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress { copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() })),
            };
        }
        let work = if next.is_some() { self.rows.push_reserved_source_work_demand()? + 2 } else { 2 };
        native.with_effect(grant, work, |_, effect| {
            if !effect.performed(work)? { return Ok(Default::default()); }
            self.advance_index(next)?;
            Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
        })?.unwrap_or_else(|| Ok(Default::default()))
    }

    fn view(&self, source: &GisMapSnapshot) -> Result<Option<OriginalSnapshotPackView<'_>>, ValueError> {
        self.validate(source)?;
        Ok(self.ready().then_some(OriginalSnapshotPackView { source: self, spec: Map::RECORD, envelope: <GisMapSnapshot as pack::snapshot::ArtifactDsl>::envelope_id() }))
    }

    fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if !self.rows.is_empty() { return Ok(self.rows.pop_source_demand()?); }
        if !self.rows.terminal_is_empty() { return Ok(self.rows.next_release_demand()?); }
        if let Some(retirement) = &self.retirement { return retirement.next_demand(1); }
        Ok(if self.source.is_some() { copy(size_of::<Option<Arc<GisMapSnapshot>>>() + size_of::<Option<ControlledRetirement<ArcLease<GisMapSnapshot>>>>()) } else { Default::default() })
    }

    fn close_work(&self) -> Result<u64, ValueError> {
        if !self.rows.is_empty() { return Ok(self.rows.pop_source_work_demand()?); }
        if let Some(retirement) = &self.retirement { return retirement.next_computational_work(1); }
        Ok(u64::from(!self.terminal_is_empty()))
    }

    fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let demand = self.close_demand()?;
        if self.terminal_is_empty() || !retained_clone_grant_admits(effect.grant(), demand) { return Ok(Default::default()); }
        self.closing = true;
        if !self.rows.is_empty() {
            return self.rows.pop_source_step(&mut None, effect).result.map(|step| step.progress());
        }
        if !self.rows.terminal_is_empty() {
            return match self.rows.release_empty_page(effect).result {
                Ok(PagedListReleaseOutcome::Denied) => Ok(Default::default()),
                Ok(PagedListReleaseOutcome::Ready(page)) => Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: page.placed_bytes, released_bytes: page.released_allocation_bytes, ..Default::default() }),
                Err(PagedListReleaseFailure::Work(error)) => Err(error),
                Err(PagedListReleaseFailure::Release(error)) => Err(error.into()),
            };
        }
        if let Some(retirement) = self.retirement.as_mut() {
            let step = store::os_store::snapshot_read::settle_close_poll(retirement.step(1, effect))?;
            let progress = step.progress();
            if retirement.terminal_is_empty() { self.retirement = None; }
            return Ok(progress);
        }
        if !effect.performed(1)? { return Ok(Default::default()); }
        if let Some(source) = self.source.take() {
            match ControlledRetirement::new(ArcLease::new(source)) {
                Ok(retirement) => self.retirement = Some(retirement),
                Err((error, lease)) => {
                    self.source = lease.0;
                    return Err(error);
                }
            }
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    fn terminal_is_empty(&self) -> bool {
        self.rows.terminal_is_empty() && self.source.is_none() && self.retirement.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value as Json, json};

    fn intrinsic(value: &Json) -> DslValue {
        match value {
            Json::Null => DslValue::Null,
            Json::Bool(value) => DslValue::Bool(*value),
            Json::Number(value) => DslValue::Number(
                value.as_u64().map(Number::UInt)
                    .or_else(|| value.as_i64().map(Number::Int))
                    .unwrap_or_else(|| Number::Float(value.as_f64().unwrap()))
            ),
            Json::String(text) => DslValue::String(text.clone()),
            Json::Array(items) => DslValue::Array(items.iter().map(intrinsic).collect()),
            Json::Object(items) => DslValue::Object(items.iter().map(|(key, item)| (key.clone(), intrinsic(item))).collect()),
        }
    }

    fn record(source: &dyn FieldProjectionSource, path: &mut Vec<usize>) -> Json {
        let value = source.projection_view(path).unwrap();
        let mut children = |count| (0..count).map(|child| {
            path.push(child);
            let value = record(source, path);
            path.pop();
            value
        }).collect::<Vec<_>>();
        match value {
            View::Record(ids) => json!([ids, children(ids.len())]),
            View::List(count) => json!(children(count)),
            View::UInt(value) => json!(value),
            View::Int(value) => json!(value),
            View::Enum(value) => json!(value),
            View::Float(value) => json!(value),
            View::Bool(value) => json!(value),
            View::Text(value) => json!(value),
            View::Absent => Json::Null,
            _ => panic!("unexpected field in ordinal GIS law"),
        }
    }

    fn scalar(source: &dyn FieldProjectionSource, path: &[usize]) -> u64 {
        match source.projection_view(path).unwrap() {
            View::Enum(value) => u64::from(value),
            View::UInt(value) => value,
            _ => panic!("expected an ordinal"),
        }
    }

    #[test]
    fn flat_ordinals_match_the_authored_map() {
        let fixture: Json = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let features = |key: &str| fixture[key].as_array().unwrap().iter().map(|row| MapFeature { id: row["id"].as_str().unwrap().to_owned(), data: intrinsic(&row["data"]) }).collect();
        let source = Arc::new(GisMapSnapshot { positions: features("positions"), routes: features("routes"), regions: features("regions"), ..Default::default() });
        let mut indexed = OrdinalMap::new(&source, OrdinalMap::root_count(&source).unwrap());
        assert!(indexed.view(&source).unwrap().is_none());
        while !indexed.ready() {
            let next = indexed.next_value().unwrap();
            while next.is_some() && !indexed.rows.has_reserved_slot() {
                assert!(indexed.rows.reserve_one_cold(4096).unwrap().progressed);
            }
            indexed.advance_index(next).unwrap();
        }
        let projection = indexed.view(&source).unwrap().unwrap().source;
        let authored = super::super::map_from_snapshot(&source);
        assert_eq!(record(projection, &mut Vec::new()), record(&authored, &mut Vec::new()));
        assert_eq!(json!((0..3).map(|index| scalar(projection, &[index, 0, 1])).collect::<Vec<_>>()), fixture["featureValues"]);
        assert_eq!(json!((0..7).map(|index| scalar(projection, &[6, index, 0])).collect::<Vec<_>>()), fixture["valueKinds"]);
        assert_eq!(json!((0..2).map(|index| scalar(projection, &[6, 0, 8, index, 1])).collect::<Vec<_>>()), fixture["objectChildren"]);
        assert_eq!(json!((0..2).map(|index| scalar(projection, &[6, 3, 7, index])).collect::<Vec<_>>()), fixture["arrayChildren"]);
    }
}
