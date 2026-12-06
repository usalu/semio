//! 🌳️ Language-neutral borrowed-map, lifetime, and worker replay laws.

use semio_os_store_canonical_json::{ARTIFACT_CANONICAL_JSON_DEPTH, ArtifactCanonicalJson, ArtifactCanonicalJsonCursor, value};
use std::sync::Arc;
use semio_os_store_canonical_json::borrowed::{ArtifactCanonicalJsonArray, ArtifactCanonicalJsonObject, ArtifactCanonicalJsonValue};
use semio_framework_pack_json::{ArtifactCanonicalJsonNode, ArtifactCanonicalJsonText, ArtifactCanonicalJsonTree};
use semio_framework_value::{ArtifactOwnedValueRetirementFactory, DslValue, ErasedSnapshotRetirement, FromValue, RetirementDemand, ToValue, ValueError};
use semio_os_store_one_item::{ArtifactStoreOneItemGrant, ArtifactStoreOneItemPreparationStep};
use semio_os_store_one_item_publication::lifted_canonical_edit::ArtifactStoreOneItemSealer;
use semio_os_store_ledger::CursorRevisionAccumulator;
use serde::{Deserialize, Serialize};
use semio_os_spr::Edit;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_framework_value_snapshot_read::artifact_retirement_box_close_step;
use semio_os_store_ledger as ledger;
use semio_os_store_test_support as test_support; use super::canonical_edit_tests as tests;
use std::sync::atomic::{AtomicUsize, Ordering};

//#region 🪪️LifetimeOracle
#[derive(Default, Debug)]
pub(super) struct MapLifetime {
    pub(super) active_iterators: AtomicUsize,
    pub(super) iterator_drops: AtomicUsize,
    pub(super) root_drops: AtomicUsize,
}

#[derive(Debug, Serialize, Deserialize, semio_framework_value::RetireOwned)]
#[serde(untagged)]
pub(super) enum MapValue {
    Text(String),
    Array(Vec<MapValue>),
    Object(MapFields),
}

#[derive(Debug, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(retire_with = "std::mem::drop")]
pub(super) enum MapMutation { ReplaceMap(MapBody) }
#[derive(Debug, Serialize, Deserialize, ToValue, FromValue)]
#[value(retire_with = "std::mem::drop")]
pub(super) struct MapBody {
    map: MapFields,
    #[serde(skip)]
    #[value(skip)]
    lifetime: Arc<MapLifetime>,
    #[serde(skip)]
    #[value(skip)]
    tracked: bool,
}
#[derive(Debug, semio_framework_value::RetireOwned)]
pub(super) struct MapFields(semio_framework_value_ordered::ordered::OrderedMap<MapValue>);
impl Serialize for MapFields{
 fn serialize<S:serde::Serializer>(&self,serializer:S)->Result<S::Ok,S::Error>{use serde::ser::SerializeMap;let mut map=serializer.serialize_map(Some(self.0.len()))?;for(key,value)in self.0.iter(){map.serialize_entry(key,value)?;}map.end()}
}
impl<'de> Deserialize<'de> for MapFields{
 fn deserialize<D:serde::Deserializer<'de>>(deserializer:D)->Result<Self,D::Error>{
  struct OriginalMapVisitor;
  impl<'de> serde::de::Visitor<'de> for OriginalMapVisitor{type Value=MapFields;fn expecting(&self,formatter:&mut std::fmt::Formatter)->std::fmt::Result{formatter.write_str("original ordered object")}
   fn visit_map<A:serde::de::MapAccess<'de>>(self,mut map:A)->Result<MapFields,A::Error>{let mut entries=Vec::new();while let Some(entry)=map.next_entry::<String,MapValue>()?{entries.push(entry);}Ok(MapFields(entries.into_iter().collect()))}
  }
  deserializer.deserialize_map(OriginalMapVisitor)
 }
}
impl ToValue for MapFields { fn to_value(&self) -> DslValue { self.0.to_value() } }
impl FromValue for MapFields { fn from_value(value: DslValue) -> Result<Self, ValueError> { semio_framework_value_ordered::ordered::OrderedMap::from_value(value).map(Self) } }
impl ArtifactCanonicalJsonTree for MapFields {
    fn canonical_tree_node(&self) -> Result<ArtifactCanonicalJsonNode<'_>, ValueError> { Ok(ArtifactCanonicalJsonNode::Object(self.0.len())) }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> { self.0.entry_at_rank(ordinal).map(|(_, value)| value as &dyn ArtifactCanonicalJsonTree).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "map fixture original child ordinal missing")) }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<ArtifactCanonicalJsonText<'_>, ValueError> { self.0.entry_at_rank(ordinal).map(|(key, _)| key.as_str().into()).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "map fixture original key ordinal missing")) }
}
impl ArtifactCanonicalJsonTree for MapValue {
 fn canonical_tree_node(&self) -> Result<ArtifactCanonicalJsonNode<'_>, ValueError> { match self { Self::Text(value) => value.canonical_tree_node(), Self::Array(value) => value.canonical_tree_node(), Self::Object(value) => value.canonical_tree_node() } }
 fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> { match self { Self::Text(value) => value.canonical_tree_child(ordinal), Self::Array(value) => value.canonical_tree_child(ordinal), Self::Object(value) => value.canonical_tree_child(ordinal) } }
 fn canonical_tree_key(&self, ordinal: usize) -> Result<ArtifactCanonicalJsonText<'_>, ValueError> { match self { Self::Text(value) => value.canonical_tree_key(ordinal), Self::Array(value) => value.canonical_tree_key(ordinal), Self::Object(value) => value.canonical_tree_key(ordinal) } }
}
impl ArtifactCanonicalJsonTree for MapBody {
 fn canonical_tree_node(&self) -> Result<ArtifactCanonicalJsonNode<'_>, ValueError> { Ok(ArtifactCanonicalJsonNode::Object(1)) }
 fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> { if ordinal == 0 { Ok(&self.map) } else { Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "map fixture original ordinal missing")) } }
 fn canonical_tree_key(&self, ordinal: usize) -> Result<ArtifactCanonicalJsonText<'_>, ValueError> { if ordinal == 0 { Ok("map".into()) } else { Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "map fixture original key missing")) } }
}
impl ArtifactCanonicalJsonTree for MapMutation {
 fn canonical_tree_node(&self) -> Result<ArtifactCanonicalJsonNode<'_>, ValueError> { Ok(ArtifactCanonicalJsonNode::Object(1)) }
 fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> { let Self::ReplaceMap(body) = self; if ordinal == 0 { Ok(body) } else { Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "map fixture original ordinal missing")) } }
 fn canonical_tree_key(&self, ordinal: usize) -> Result<ArtifactCanonicalJsonText<'_>, ValueError> { if ordinal == 0 { Ok("ReplaceMap".into()) } else { Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "map fixture original key missing")) } }
}

impl ToValue for MapValue {
    fn to_value(&self) -> DslValue {
        match self {
            Self::Text(value) => value.to_value(),
            Self::Array(value) => value.to_value(),
            Self::Object(value) => value.to_value(),
        }
    }
}

impl FromValue for MapValue {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        match value {
            DslValue::String(value) => Ok(Self::Text(value)),
            DslValue::Array(value) => value.into_iter().map(Self::from_value).collect::<Result<_, _>>().map(Self::Array),
            DslValue::Object(value) => value.into_iter().map(|(key, value)| Ok((key, Self::from_value(value)?))).collect::<Result<semio_framework_value_ordered::ordered::OrderedMap<_>, ValueError>>().map(|map| Self::Object(MapFields(map))),
            _ => Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "map fixture requires text, array, or object")),
        }
    }
}

impl Drop for MapBody {
    fn drop(&mut self) {
        let Self { lifetime, tracked, .. } = self;
        if *tracked {
            assert_eq!(lifetime.active_iterators.load(Ordering::SeqCst), 0);
            lifetime.root_drops.fetch_add(1, Ordering::SeqCst);
        }
    }
}

struct MapIterator<'a> {
    entries: semio_framework_value_ordered::ordered::Iter<'a, MapValue>,
    lifetime: &'a MapLifetime,
}
impl<'a> Iterator for MapIterator<'a> {
    type Item = (&'a str, ArtifactCanonicalJsonValue<'a>);
    fn next(&mut self) -> Option<Self::Item> {
        self.entries.next().map(|(key, value)| (key.as_str(), map_value(value, self.lifetime)))
    }
}
impl Drop for MapIterator<'_> {
    fn drop(&mut self) {
        assert_eq!(self.lifetime.root_drops.load(Ordering::SeqCst), 0);
        self.lifetime.active_iterators.fetch_sub(1, Ordering::SeqCst);
        self.lifetime.iterator_drops.fetch_add(1, Ordering::SeqCst);
    }
}
//#endregion 🪪️LifetimeOracle

//#region 🧬️TypedTraversal
fn map_object<'a>(map: &'a MapFields, lifetime: &'a MapLifetime) -> ArtifactCanonicalJsonValue<'a> {
    lifetime.active_iterators.fetch_add(1, Ordering::SeqCst);
    ArtifactCanonicalJsonValue::Object(ArtifactCanonicalJsonObject::new(MapIterator { entries: map.0.iter(), lifetime }))
}

fn map_value<'a>(value: &'a MapValue, lifetime: &'a MapLifetime) -> ArtifactCanonicalJsonValue<'a> {
    match value {
        MapValue::Text(text) => ArtifactCanonicalJsonValue::Scalar(ArtifactCanonicalJsonNode::String(text)),
        MapValue::Array(values) => ArtifactCanonicalJsonValue::Array(ArtifactCanonicalJsonArray::new(values.iter().map(move |value| map_value(value, lifetime)))),
        MapValue::Object(map) => map_object(map, lifetime),
    }
}

impl ArtifactCanonicalJson for MapMutation {
    fn canonical_json_node(&self, path: &[usize]) -> Result<ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> {
        let mut current: &dyn ArtifactCanonicalJsonTree = self;
        for &ordinal in path { current = current.canonical_tree_child(ordinal)?; }
        current.canonical_tree_node()
    }
    fn canonical_json_key(&self, path: &[usize], index: usize) -> Result<ArtifactCanonicalJsonText<'_>, semio_framework_value::ValueError> {
        let mut current: &dyn ArtifactCanonicalJsonTree = self;
        for &ordinal in path { current = current.canonical_tree_child(ordinal)?; }
        current.canonical_tree_key(index)
    }
    fn canonical_json_borrowed_root(&self) -> Result<Option<ArtifactCanonicalJsonValue<'_>>, semio_framework_value::ValueError> {
        let Self::ReplaceMap(MapBody { map, lifetime, .. }) = self;
        let fields = ArtifactCanonicalJsonValue::Object(ArtifactCanonicalJsonObject::new([("map", map_object(map, lifetime))].into_iter()));
        Ok(Some(ArtifactCanonicalJsonValue::Object(ArtifactCanonicalJsonObject::new([("ReplaceMap", fields)].into_iter()))))
    }
}

struct IndexedDepth(usize);
impl ArtifactCanonicalJson for IndexedDepth {
    fn canonical_json_node(&self, path: &[usize]) -> Result<ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> {
        Ok(if path.len() == self.0 { ArtifactCanonicalJsonNode::Null } else { ArtifactCanonicalJsonNode::Array(1) })
    }
}
//#endregion 🧬️TypedTraversal

//#region 🧹️OwnedRetirement
#[derive(semio_framework_value::FactoryPayloadRetirement)]
pub(super) struct MapRetirementFactory;
/// 🎟️ The grant that funds exactly the one quoted retirement turn: one item, the quoted currencies and at least one level.
pub(super) fn quoted_close_grant(demand: semio_framework_value::RetirementDemand, _body: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) }
}
impl ArtifactOwnedValueRetirementFactory<MapMutation> for MapRetirementFactory {
    fn retirement_birth_bytes(&self, value: &MapMutation) -> usize { semio_framework_value::OwnedValueRetirementFactory::<MapMutation>::default().retirement_birth_bytes(value) }
    fn retire_owned_work_demand(&self, value: &MapMutation) -> Result<u64, ValueError> { semio_framework_value::OwnedValueRetirementFactory::<MapMutation>::default().retire_owned_work_demand(value) }
    fn retire_owned_demands(&self, value: &MapMutation) -> Result<RetirementDemand, ValueError> { semio_framework_value::OwnedValueRetirementFactory::<MapMutation>::default().retire_owned_demands(value) }
    fn retire_owned<'reply>(&self, value: &mut Option<MapMutation>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> {
        if let Some(MapMutation::ReplaceMap(MapBody { lifetime, .. })) = value.as_ref() { assert_eq!(lifetime.active_iterators.load(Ordering::SeqCst), 0); }
        semio_framework_value::OwnedValueRetirementFactory::<MapMutation>::default().retire_owned(value, effect, reply)
    }
    fn recover_retire_owned<'reply>(&self, _: &mut Option<MapMutation>, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> { reply.pending() }
}
impl semio_framework_value::retirement::RetireOwned for MapLifetime {
    type RetirementCursor = <[usize; 3] as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor {
        use semio_framework_value::retirement::RetireOwned;
        [self.active_iterators.into_inner(), self.iterator_drops.into_inner(), self.root_drops.into_inner()].retirement_seed()
    }
    fn controlled_retirement_supported() -> bool { true }
}
pub(super) struct MapTerminalLifetime { lifetime: Arc<MapLifetime>, tracked: bool }
impl semio_framework_value::retirement::RetireOwned for MapTerminalLifetime {
    type RetirementCursor = semio_framework_value::retirement::arc_custody::ArcLeaseRetirement<MapLifetime>;
    fn retirement_seed(self) -> Self::RetirementCursor {
        if self.tracked {
            assert_eq!(self.lifetime.active_iterators.load(Ordering::SeqCst), 0);
            self.lifetime.root_drops.fetch_add(1, Ordering::SeqCst);
        }
        semio_framework_value::retirement::arc_custody::ArcLeaseRetirement::lease(self.lifetime)
    }
    fn controlled_retirement_supported() -> bool { true }
}
impl semio_framework_value::retirement::RetireOwned for MapBody {
    type RetirementCursor = <(MapFields, MapTerminalLifetime) as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor {
        use semio_framework_value::retirement::RetireOwned;
        let original = std::mem::ManuallyDrop::new(self);
        let Self { map, lifetime, tracked } = &*original;
        let (map, lifetime) = unsafe { (std::ptr::read(map), std::ptr::read(lifetime)) };
        (map, MapTerminalLifetime { lifetime, tracked: *tracked }).retirement_seed()
    }
    fn controlled_retirement_supported() -> bool { true }
}
pub(super) fn fixture_retirement_grant() -> RetainedCloneGrant {
    let input: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📖️canonical-reader.json")).unwrap();let row=&input["retirementGrant"];
    RetainedCloneGrant { maximum_items: row["maximumItems"].as_u64().unwrap() as usize, maximum_copy_bytes: row["maximumCopyBytes"].as_u64().unwrap() as usize, maximum_capacity_bytes: row["maximumCapacityBytes"].as_u64().unwrap() as usize, maximum_release_bytes: row["maximumReleaseBytes"].as_u64().unwrap() as usize, maximum_depth: row["maximumDepth"].as_u64().unwrap() as usize }
}
fn fixture_encoding_grant(items: usize, copy: usize) -> ArtifactStoreOneItemGrant {
    let policy=fixture_retirement_grant();
    ArtifactStoreOneItemGrant { maximum_items:items,maximum_copy_bytes:copy,maximum_capacity_bytes:policy.maximum_capacity_bytes,maximum_release_bytes:policy.maximum_release_bytes,maximum_depth:policy.maximum_depth }
}
fn retire_fixture_owned<T: semio_framework_value::retirement::RetireOwned>(original: T) {
    let grant = fixture_retirement_grant();
    let mut bank = tests::fixture_bank();
    let mut original = Some(original);
    let factory = semio_framework_value::OwnedValueRetirementFactory::<T>::default();
    let (owner, progress) = tests::fixture_pump(&mut bank, grant, |effect| semio_framework_value::factory_retire_owned(&factory, &mut original, effect), |(_, progress)| *progress);
    assert!(original.is_none());assert!(progress.fits(grant));
    let mut owner = Some(owner);
    for _ in 0..100_000 {
        let demand = semio_framework_value_snapshot_read::artifact_retirement_box_demands(owner.as_ref().unwrap(), grant.maximum_copy_bytes).unwrap();
        let current = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes.max(demand.copy_bytes), maximum_capacity_bytes: grant.maximum_capacity_bytes.max(demand.capacity_bytes), maximum_release_bytes: grant.maximum_release_bytes.max(demand.release_bytes), maximum_depth: grant.maximum_depth.max(demand.depth), ..grant };
        let step = tests::fixture_turn(&mut bank, current, |effect| semio_framework_value_snapshot_read::artifact_retirement_box_close_step(&mut owner, grant.maximum_copy_bytes, effect));
        assert!(step.progress().fits(current));
        if owner.is_none() { return; }
    }
    panic!("fixture original map did not retire");
}
//#endregion 🧹️OwnedRetirement

//#region 📦️FixtureOwners
pub(super) fn fixture() -> (Edit<MapMutation>, serde_json::Value, Arc<MapLifetime>) {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🗺️canonical-borrowed-map.json")).unwrap();
    let mut edit = Edit::<MapMutation>::from_value(fixture["edit"].clone().into()).unwrap();
    let MapMutation::ReplaceMap(MapBody { lifetime, tracked, .. }) = &mut edit.forwards[0];
    *tracked = true;
    let lifetime = Arc::clone(lifetime);
    (edit, fixture, lifetime)
}

fn owner() -> (ArtifactStoreOneItemSealer<u64, MapMutation>, serde_json::Value, Arc<MapLifetime>) {
    let (edit, fixture, lifetime) = fixture();
    (tests::admit_sealer(tests::authority(), edit, Arc::new(17), Arc::new(MapRetirementFactory), Arc::new(tests::FixtureSnapshotRetirement)), fixture, lifetime)
}

fn close(owner: &mut ArtifactStoreOneItemSealer<u64, MapMutation>, lifetime: &MapLifetime) {
    close_under(owner, lifetime, fixture_retirement_grant());
}

fn close_under(owner: &mut ArtifactStoreOneItemSealer<u64, MapMutation>, lifetime: &MapLifetime, grant: RetainedCloneGrant) {
    let mut bank = tests::fixture_bank();
    owner.begin_close();
    assert_eq!(tests::fixture_turn(&mut bank, RetainedCloneGrant { maximum_items: 0, ..grant }, |effect| owner.close_step(effect)).progress(), RetainedCloneProgress::default());
    for _ in 0..100_000 {
        let demand = owner.retirement_demands(grant.maximum_copy_bytes).unwrap();
        let current = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes.max(demand.copy_bytes), maximum_capacity_bytes: grant.maximum_capacity_bytes.max(demand.capacity_bytes), maximum_release_bytes: grant.maximum_release_bytes.max(demand.release_bytes), maximum_depth: grant.maximum_depth.max(demand.depth), ..grant };
        let step = tests::fixture_turn(&mut bank, current, |effect| owner.close_step(effect));let receipt=step.progress();assert!(receipt.fits(current));
        if matches!(step, RetainedCloneStep::Complete(_)) { assert!(owner.terminal_is_empty());assert_eq!(lifetime.active_iterators.load(Ordering::SeqCst),0);assert_eq!(lifetime.root_drops.load(Ordering::SeqCst),1);return; }
    }
    panic!("borrowed root retirement did not finish");
}
//#endregion 📦️FixtureOwners

//#region 🧪️BorrowedMapLaws

fn map_payload_capacity(map: &MapFields) -> usize {
    fn capacity(value: &MapValue) -> usize {
        match value { MapValue::Text(text) => text.capacity(), MapValue::Array(values) => values.iter().map(capacity).sum(), MapValue::Object(map) => map_payload_capacity(map) }
    }
    map.0.iter().map(|(key,value)|key.capacity()+capacity(value)).sum()
}
#[test]
fn member_canonical_reader_map_retirement_preserves_refused_original_and_paid_cancel_frontiers() {
    use semio_framework_trace::observe_heap_allocations_on_this_thread;
    let plain: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🗺️canonical-borrowed-map.json")).unwrap();
    let policy=fixture_retirement_grant();
    for cancel_cut in [0,1,3] {
        let mut original: Option<MapMutation>=Some(serde_json::from_value(plain["edit"]["forwards"][0].clone()).unwrap());
        let MapMutation::ReplaceMap(body)=original.as_mut().unwrap();body.tracked=true;
        let lifetime=Arc::clone(&body.lifetime);let key_pointer=body.map.0.entry_at_rank(0).unwrap().0.as_ptr();let payload=map_payload_capacity(&body.map);
        let mut bank = tests::fixture_bank();
        for denied in [RetainedCloneGrant{maximum_items:0,..policy},RetainedCloneGrant{maximum_capacity_bytes:0,..policy},RetainedCloneGrant{maximum_depth:0,..policy}] {
            let (result,heap)=observe_heap_allocations_on_this_thread(||tests::fixture_try_pump(&mut bank,denied,|effect|semio_framework_value::factory_retire_owned(&MapRetirementFactory,&mut original,effect), |_| RetainedCloneProgress::default()));
            assert!(result.is_err());
            assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
            let MapMutation::ReplaceMap(body)=original.as_ref().unwrap();assert!(Arc::ptr_eq(&body.lifetime,&lifetime));assert_eq!(body.map.0.entry_at_rank(0).unwrap().0.as_ptr(),key_pointer);assert_eq!(lifetime.root_drops.load(Ordering::SeqCst),0);
            assert_eq!(serde_json::to_value(original.as_ref().unwrap()).unwrap(),plain["edit"]["forwards"][0]);
        }
        let (owner,birth)=tests::fixture_pump(&mut bank,policy,|effect|semio_framework_value::factory_retire_owned(&MapRetirementFactory,&mut original,effect),|(_,progress)|*progress);
        assert!(original.is_none());assert!(birth.fits(policy));
        let mut owner=Some(owner);let mut released=birth.released_bytes;
        for turn in 0..100_000 {
            if turn==cancel_cut {
                let step=tests::fixture_turn(&mut bank,RetainedCloneGrant{maximum_items:0,..policy},|effect|semio_framework_value_snapshot_read::artifact_retirement_box_close_step(&mut owner,policy.maximum_copy_bytes,effect));
                assert_eq!(step.progress(),RetainedCloneProgress::default());assert!(owner.is_some());
            }
            let demand=semio_framework_value_snapshot_read::artifact_retirement_box_demands(owner.as_ref().unwrap(),policy.maximum_copy_bytes).unwrap();
            let current=RetainedCloneGrant{maximum_copy_bytes:policy.maximum_copy_bytes.max(demand.copy_bytes),maximum_capacity_bytes:policy.maximum_capacity_bytes.max(demand.capacity_bytes),maximum_release_bytes:policy.maximum_release_bytes.max(demand.release_bytes),maximum_depth:policy.maximum_depth.max(demand.depth),..policy};
            let step=tests::fixture_turn(&mut bank,current,|effect|semio_framework_value_snapshot_read::artifact_retirement_box_close_step(&mut owner,policy.maximum_copy_bytes,effect));
            let progress=step.progress();assert!(progress.fits(current));released+=progress.released_bytes;
            if lifetime.root_drops.load(Ordering::SeqCst)==1 {assert!(released>=payload);}
            if owner.is_none(){break;}assert!(turn+1<100_000);
        }
        assert!(owner.is_none());assert_eq!(lifetime.root_drops.load(Ordering::SeqCst),1);assert_eq!(lifetime.active_iterators.load(Ordering::SeqCst),0);
        let (_,heap)=observe_heap_allocations_on_this_thread(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
    }
}
/// 📏️ The canonical bytes the original edit must seal to, projected independently through serde.
fn expected_json(edit: &Edit<MapMutation>) -> Vec<u8> {
    serde_json::to_vec(&test_support::SerdeValue(&semio_os_store_ledger::CursorRevisionAccumulator::revision_value(edit))).unwrap()
}

/// 🎟️ Funds exactly the next quoted preparation turn: one item and the sealer's own five quoted currencies.
fn quoted_preparation_grant(owner: &ArtifactStoreOneItemSealer<u64, MapMutation>) -> ArtifactStoreOneItemGrant {
    let demand = owner.preparation_demands().unwrap();
    ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth }
}

/// ▶️ Drives the sealer under quoted grants until it is prepared, a refusal surfaces, or the turn bound is hit.
fn drive_to_prepared(owner: &mut ArtifactStoreOneItemSealer<u64, MapMutation>, turns: usize) -> Result<usize, semio_framework_value::ValueError> {
    for turn in 0..turns {
        let grant = quoted_preparation_grant(owner);
        if matches!(with_receiving(|receiving| owner.advance(grant, receiving))?, ArtifactStoreOneItemPreparationStep::Prepared(..)) {
            return Ok(turn);
        }
    }
    panic!("the native sealer did not reach Prepared within {turns} quoted turns");
}

fn digest_hex(owner: &ArtifactStoreOneItemSealer<u64, MapMutation>) -> String {
    owner.prepared().unwrap().edit_digest().iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn borrowed_map_long_unicode_keys_nested_and_empty_maps_match_serde_under_quoted_grants() {
    let (edit, fixture, lifetime) = fixture();
    let expected = expected_json(&edit);
    assert_eq!(expected, fixture["expectedJson"].as_str().unwrap().as_bytes());
    let mut owner = tests::admit_sealer(tests::authority(), edit, Arc::new(17), Arc::new(MapRetirementFactory), Arc::new(tests::FixtureSnapshotRetirement));
    let before = owner.checkpoint();
    let quoted = quoted_preparation_grant(&owner);
    let mut denied_grants = vec![ArtifactStoreOneItemGrant { maximum_items: 0, ..quoted }];
    for (demand, denied) in [(quoted.maximum_copy_bytes, ArtifactStoreOneItemGrant { maximum_copy_bytes: quoted.maximum_copy_bytes.saturating_sub(1), ..quoted }), (quoted.maximum_capacity_bytes, ArtifactStoreOneItemGrant { maximum_capacity_bytes: quoted.maximum_capacity_bytes.saturating_sub(1), ..quoted }), (quoted.maximum_release_bytes, ArtifactStoreOneItemGrant { maximum_release_bytes: quoted.maximum_release_bytes.saturating_sub(1), ..quoted }), (quoted.maximum_depth, ArtifactStoreOneItemGrant { maximum_depth: quoted.maximum_depth.saturating_sub(1), ..quoted })] {
        if demand > 0 { denied_grants.push(denied); }
    }
    for denied in denied_grants {
        assert!(matches!(with_receiving(|receiving| owner.advance(denied, receiving)).unwrap(), ArtifactStoreOneItemPreparationStep::Blocked));
        assert_eq!(owner.checkpoint(), before);
        assert_eq!(lifetime.active_iterators.load(Ordering::SeqCst), 0);
    }
    let turns = drive_to_prepared(&mut owner, 1_000_000).unwrap();
    assert!(turns > 1, "the seal spreads over several quoted turns ({turns})");
    assert_eq!(digest_hex(&owner), fixture["expectedDigest"].as_str().unwrap());
    assert_eq!(lifetime.active_iterators.load(Ordering::SeqCst), 0);
    close(&mut owner, &lifetime);
}

#[test]
fn borrowed_map_cancel_at_every_frontier_retires_the_original_root_exactly_once() {
    for cut in [0usize, 1, 2, 3, 17, 257, 1_000_000] {
        let (mut owner, _, lifetime) = owner();
        for _ in 0..cut {
            let grant = quoted_preparation_grant(&owner);
            if matches!(with_receiving(|receiving| owner.advance(grant, receiving)).unwrap(), ArtifactStoreOneItemPreparationStep::Prepared(..)) {
                break;
            }
        }
        owner.cancel();
        assert!(matches!(with_receiving(|receiving| owner.advance(fixture_encoding_grant(1, 4096), receiving)).unwrap(), ArtifactStoreOneItemPreparationStep::Blocked));
        close(&mut owner, &lifetime);
    }
}

#[test]
fn borrowed_map_native_checkpoint_is_refused_and_a_live_owner_moves_workers() {
    let (mut first, fixture, lifetime) = owner();
    for _ in 0..100 {
        let grant = quoted_preparation_grant(&first);
        with_receiving(|receiving| first.advance(grant, receiving)).unwrap();
    }
    let checkpoint = first.checkpoint();
    let (mut replay, _, replay_lifetime) = owner();
    replay.restore_checkpoint(checkpoint).unwrap();
    let grant = quoted_preparation_grant(&replay);
    let refusal = with_receiving(|receiving| replay.advance(grant, receiving)).unwrap_err();
    assert_eq!(refusal.message.as_ref(), "canonical-edit.native-checkpoint-unsupported");
    close(&mut replay, &replay_lifetime);
    let mut first = std::thread::spawn(move || {
        drive_to_prepared(&mut first, 1_000_000).unwrap();
        first
    })
    .join()
    .unwrap();
    assert_eq!(digest_hex(&first), fixture["expectedDigest"].as_str().unwrap());
    close(&mut first, &lifetime);
}

#[test]
fn borrowed_map_indexed_depth_refusal_and_deep_originals_seal_under_the_depth_grant() {
    let mut indexed = ArtifactCanonicalJsonCursor::with_maximum_depth(2).expect("depth two is admitted");
    let original_grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64};
    let mut initialized=0;let mut failure=None;
    for _ in 0..32{match indexed.encode_chunk_admitted(&IndexedDepth(2),&mut[0;256],original_grant){Ok(step)=>initialized+=step.written_bytes,Err(error)=>{failure=Some(error);break}}}
    let error=failure.expect("original depth producer must refuse its exact crossing");assert_eq!(initialized+error.written_bytes,2);assert_eq!(error.reason.kind,semio_framework_value::ValueRefusalKind::DepthLimit);

    let (mut edit, _, lifetime) = fixture();
    let MapMutation::ReplaceMap(MapBody { map, .. }) = &mut edit.forwards[0];
    let mut value = MapValue::Text("leaf".into());
    for _ in 0..ARTIFACT_CANONICAL_JSON_DEPTH + 1 {
        value = MapValue::Object(MapFields(semio_framework_value_ordered::ordered::OrderedMap::from([("nested".into(), value)])));
    }
    let original = std::mem::replace(map, MapFields(semio_framework_value_ordered::ordered::OrderedMap::from([("root".into(), value)])));
    retire_fixture_owned(original);
    let mut owner = tests::admit_sealer(tests::authority(), edit, Arc::new(17), Arc::new(MapRetirementFactory), Arc::new(tests::FixtureSnapshotRetirement));
    drive_to_prepared(&mut owner, 1_000_000).expect("the native paged walk is bounded by its depth grant, not by the legacy fixed frame stack");
    close_under(&mut owner, &lifetime, RetainedCloneGrant { maximum_depth: 4096, ..fixture_retirement_grant() });
}
//#endregion 🧪️BorrowedMapLaws

fn with_receiving<R>(operation: impl FnOnce(&mut semio_framework_value::NativeDecodeControl<'_>) -> R) -> R { let grant=semio_framework_value::testing::physical_test_close_grant(); semio_os_store_testing_prelude::FixtureStoreReceiving::new(grant).receive_with_work(|receiving| { receiving.admit_turn_capacity(grant.maximum_capacity_bytes).expect("fixture decoder capacity"); operation(receiving) }) }
