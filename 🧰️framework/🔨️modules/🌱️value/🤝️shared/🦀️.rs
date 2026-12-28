//! 🤝️ Values shared between snapshots and copied only when edited.
//!
//! [`Shared`] is one reference-counted value: a clone costs a handle, [`Shared::make_mut`] is the only way to change it and copies first
//! while another handle exists, and dropping it is an ordinary drop. [`SharedList`] is a paged list of them that reads like a list of
//! plain values. Persisted forms are those of the values themselves.
//!
//! Accounting: a row is charged where it is born. A clone is charged for its handles only, and retirement releases a row when it retires
//! the last handle, so a quote over one holder of a shared row releases nothing for that row.

use semio_framework_value_native_owned::{
    list::PagedList,
    native_decoding::{
        owned::{native_output_demand, native_output_take, native_record_pure_take, tree::{fixed, invalid, NativeValueSource}, NativeAdvanceSelection, NativeMappedReceiver, NativeReceiveMap, NativeReceiveSlot},
        NativeReceive, NativeReceiver, NativeReceivingFailure,
    },
    retained_clone::{retained_clone_grant_admits, RetainedCloneClose, RetainedCloneRef},
    retirement::{arc_custody::{admit_shared_allocation_from, shared_allocation_slot_demand, shared_retirement_allocation_bytes, shared_uninitialized_work_demand, ArcLeaseRetirement}, RetireOwned, RetirementSupport},
    DslValue, FromValue, NativeDecodeControl, NativeEncodeControl, OriginalEffectReply, OriginalEffectReplyComplete, OriginalReceivingPrimary, OriginalRetirementCloseLoan, OriginalRetirementFailure, OriginalRetirementPoll,
    RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ToValue, ValueEdit, ValueError, ValueRefusalKind, ValueShape,
};
use semio_framework_value_snapshot_projection::{ImmutableRootCloneCursor, ImmutableRootProjection};
use std::{marker::PhantomData, mem::{size_of, ManuallyDrop}, sync::Arc};

type Rows<T> = PagedList<Shared<T>, { usize::MAX }>;

/// 🫱️ One value shared by every holder until one of them edits it. There is no interior mutability and the reference count stays private.
pub struct Shared<T>(Arc<T>);

impl<T> Shared<T> {
    pub fn new(value: T) -> Self { Self(Arc::new(value)) }

    /// ✏️ The only way to change a shared value: copies it first while another handle holds it.
    pub fn make_mut(&mut self) -> &mut T where T: Clone { Arc::make_mut(&mut self.0) }

    /// 📤️ The value itself when this is its last handle, so a large owner can be dismantled step by step.
    pub fn into_inner(self) -> Option<T> { Arc::into_inner(self.0) }

    /// 🪞️ Whether both handles hold the very same value, without looking at it.
    pub fn same(&self, other: &Self) -> bool { Arc::ptr_eq(&self.0, &other.0) }
}

impl<T> Clone for Shared<T> { fn clone(&self) -> Self { Self(Arc::clone(&self.0)) } }
impl<T> std::ops::Deref for Shared<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
impl<T> AsRef<T> for Shared<T> { fn as_ref(&self) -> &T { &self.0 } }
impl<T: Default> Default for Shared<T> { fn default() -> Self { Self::new(T::default()) } }
impl<T> From<T> for Shared<T> { fn from(value: T) -> Self { Self::new(value) } }
impl<T: PartialEq> PartialEq for Shared<T> { fn eq(&self, other: &Self) -> bool { self.same(other) || *self.0 == *other.0 } }
impl<T: Eq> Eq for Shared<T> {}
impl<T: std::fmt::Debug> std::fmt::Debug for Shared<T> { fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { self.0.fmt(formatter) } }

impl<T: RetireOwned + Send + Sync> RetireOwned for Shared<T> {
    type RetirementCursor = ArcLeaseRetirement<T>;
    fn retirement_seed(self) -> Self::RetirementCursor { ArcLeaseRetirement::lease(self.0) }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<Self::RetirementCursor>()) }
    fn retirement_cold_bytes(&self) -> Option<usize> {
        if Arc::strong_count(&self.0) > 1 { return Some(0); }
        T::retirement_cold_bytes(&self.0)?.checked_add(shared_retirement_allocation_bytes::<T>())
    }
    fn retirement_cold_release(self) -> Result<usize, Self> {
        if self.retirement_cold_bytes().is_none() { return Err(self); }
        match Arc::into_inner(self.0) {
            None => Ok(0),
            Some(value) => match value.retirement_cold_release() {
                Ok(bytes) => Ok(bytes.saturating_add(shared_retirement_allocation_bytes::<T>())),
                Err(value) => Err(Self::new(value)),
            },
        }
    }
    fn controlled_retirement_supported() -> bool { T::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &RetirementSupport<'_>) -> bool { path.supports::<T>() }
}

/// 🪞️ A retained clone of a shared value shares it, in one bounded step whatever it holds.
unsafe impl<T: RetireOwned + Send + Sync> ImmutableRootProjection for Shared<T> {
    fn root_projection_demand(_: RetainedCloneRef<'_, Self>) -> Result<RetirementDemand, ValueError> { Ok(RetirementDemand { copy_bytes: 2 * size_of::<Self>(), depth: 1, ..Default::default() }) }
    fn root_projection_work_demand(_: RetainedCloneRef<'_, Self>) -> Result<u64, ValueError> { Ok(1) }
    fn project_root_into<'r>(original: RetainedCloneRef<'_, Self>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("shared projection output occupied")); }
        let demand = Self::root_projection_demand(original)?;
        if effect.remaining_work_units()? < 1 || !retained_clone_grant_admits(effect.grant(), demand) { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
        if !effect.performed(1)? { return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit, "shared projection exceeded original Work").into()))); }
        *output = Some(original.get().clone());
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))))
    }
    fn recover_project_root_into<'r>(_: RetainedCloneRef<'_, Self>, _: &mut Option<Self>, _: &mut RetainedAllocationEffect<'_>, _: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        Err(ValueError::invariant("shared projection has no unrecorded callback"))
    }
}
impl<T: RetireOwned + Send + Sync> semio_framework_value_native_owned::retained_clone::RetainedClone for Shared<T> {
    type Cursor = ImmutableRootCloneCursor<Self>;
    fn retained_clone_cursor() -> Self::Cursor { Default::default() }
}

impl<T: ToValue> ToValue for Shared<T> {
    fn to_value_controlled(&self, control: &mut NativeEncodeControl<'_>) -> Result<DslValue, ValueError> { control.scoped_depth(64, |control| (**self).to_value_controlled(control)) }
    fn to_value(&self) -> DslValue { (**self).to_value() }
    fn value_at_path(&self, path: &[&str]) -> Result<DslValue, ValueError> { (**self).value_at_path(path) }
    fn value_shape_at_path(&self, path: &[&str]) -> Result<ValueShape, ValueError> { (**self).value_shape_at_path(path) }
    fn value_key_at_path(&self, path: &[&str], index: usize) -> Result<String, ValueError> { (**self).value_key_at_path(path, index) }
}

impl<T: FromValue + Clone> FromValue for Shared<T> {
    fn from_value(value: DslValue) -> Result<Self, ValueError> { T::from_value(value).map(Self::new) }
    fn from_value_controlled(value: &DslValue, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> {
        control.charge(size_of::<T>())?;
        T::from_value_controlled(value, control).map(Self::new)
    }
    fn retire_decoded(self) { if let Some(value) = self.into_inner() { value.retire_decoded(); } }
    fn edit_value_at_path(&mut self, path: &[&str], edit: ValueEdit) -> Result<(), ValueError> {
        if path.is_empty() {
            return match edit {
                ValueEdit::Set(value) => { *self = Self::new(T::from_value(value)?); Ok(()) }
                _ => Err(ValueError::new(ValueRefusalKind::InvalidValue, "a shared value root is only replaced")),
            };
        }
        self.make_mut().edit_value_at_path(path, edit)
    }
}

#[cfg(feature = "serde")]
impl<T: serde::Serialize> serde::Serialize for Shared<T> { fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { (**self).serialize(serializer) } }
#[cfg(feature = "serde")]
impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for Shared<T> { fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { T::deserialize(deserializer).map(Self::new) } }

/// ⛽️ One uninitialized acquisition and the three writes that publish the value into it.
const fn birth_work() -> u64 { shared_uninitialized_work_demand() + 3 }
fn nested(mut demand: RetirementDemand) -> Result<RetirementDemand, ValueError> { demand.depth = demand.depth.checked_add(1).ok_or_else(invalid)?; Ok(demand) }
fn child(grant: RetainedCloneGrant) -> RetainedCloneGrant { RetainedCloneGrant { maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant } }

/// 📥️ Receives `T` through its own receiver, then acquires the shared allocation under the grant.
pub struct NativeSharedValueReceiver<I: NativeValueSource + ?Sized, T: NativeReceive<I> + Send + Sync> {
    inner: NativeReceiveSlot<I, T>,
    pending: ManuallyDrop<Option<T>>,
    output: ManuallyDrop<Option<Shared<T>>>,
    retirement: RetainedCloneClose,
    closing: bool,
    marker: PhantomData<fn(&I)>,
}

impl<I: NativeValueSource + ?Sized, T: NativeReceive<I> + Send + Sync> NativeSharedValueReceiver<I, T> {
    pub fn new() -> Self { Self { inner: Default::default(), pending: ManuallyDrop::new(None), output: ManuallyDrop::new(None), retirement: Default::default(), closing: false, marker: PhantomData } }

    fn close_dispatch<'reply>(&mut self, original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, RetainedCloneStep, OriginalRetirementFailure>, recover: bool) -> Result<OriginalEffectReplyComplete<'reply, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        if self.terminal_is_empty() { return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default())))); }
        let demand = self.close_demands(body)?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
        if !self.inner.terminal_is_empty() {
            if !self.inner.is_closing() { return if recover { self.inner.recover_begin_close_into(effect, reply) } else { self.inner.begin_close_into(effect, reply) }; }
            return match (original, recover) {
                (Some(loan), false) => self.inner.close_original_into(loan, body, effect, reply),
                (Some(loan), true) => self.inner.recover_close_original_into(loan, body, effect, reply),
                (None, false) => self.inner.close_into(body, effect, reply),
                (None, true) => self.inner.recover_close_into(body, effect, reply),
            };
        }
        if !self.retirement.is_empty() {
            return match (original, recover) {
                (Some(loan), false) => self.retirement.step_original_into(loan, body, effect, reply),
                (Some(loan), true) => self.retirement.recover_step_original_into(loan, body, effect, reply),
                (None, false) => self.retirement.step_into(body, effect, reply),
                (None, true) => self.retirement.recover_step_into(body, effect, reply),
            };
        }
        if recover { return Err(invalid()); }
        let turn = if self.pending.is_some() { self.retirement.begin_granted(&mut self.pending, effect) } else { self.retirement.begin_granted(&mut self.output, effect) };
        Ok(reply.complete(turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into)))
    }
}

impl<I: NativeValueSource + ?Sized, T: NativeReceive<I> + Send + Sync> NativeReceiver<I, Shared<T>> for NativeSharedValueReceiver<I, T> {
    fn demands(&self, input: RetainedCloneRef<'_, I>, body: usize, maximum_work_units: u64) -> Result<RetirementDemand, ValueError> {
        if self.closing || self.output.is_some() { return Err(invalid()); }
        if self.pending.is_some() { return shared_allocation_slot_demand::<T>(); }
        nested(if self.inner.ready() { self.inner.take_demand()? } else { self.inner.demands(input, body, maximum_work_units)? })
    }
    fn select_advance(&self, _input: RetainedCloneRef<'_, I>, _body: usize, _maximum_work_units: u64) -> Result<NativeAdvanceSelection, ValueError> {
        if self.closing || self.output.is_some() { return Err(invalid()); }
        if self.pending.is_some() { return Ok(NativeAdvanceSelection::Local { work: birth_work() }); }
        if self.inner.ready() { return Ok(NativeAdvanceSelection::Local { work: self.inner.take_work_demand()? }); }
        Ok(NativeAdvanceSelection::Nested)
    }
    fn advance_nested(&mut self, input: RetainedCloneRef<'_, I>, control: &mut NativeDecodeControl<'_>, witness: semio_framework_value_native_owned::native_decoding::owned::OriginalSourceTurnWitness<'_>, body: usize, maximum_work_units: u64, grant: RetainedCloneGrant) -> RetainedWorkPoll<RetainedCloneStep, NativeReceivingFailure> {
        if self.closing || self.output.is_some() || self.pending.is_some() || self.inner.ready() { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }); }
        self.inner.advance(input, control, witness, body, maximum_work_units, child(grant)).map(|step| RetainedCloneStep::Progress(step.progress()))
    }
    fn advance_local<'reply>(&mut self, input: RetainedCloneRef<'_, I>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, RetainedCloneStep, OriginalReceivingPrimary>) -> Result<OriginalEffectReplyComplete<'reply, RetainedCloneStep, OriginalReceivingPrimary>, ValueError> {
        let result: Result<Option<RetainedCloneStep>, OriginalReceivingPrimary> = (|| {
            let demand = self.demands(input, body, effect.maximum_work_units())?;
            if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(Some(RetainedCloneStep::Progress(Default::default()))); }
            if self.pending.is_some() {
                if effect.actual().is_some() { return Err(ValueError::invariant("shared birth marker is occupied").into()); }
                if effect.remaining_work_units()? < birth_work() { return Ok(Some(RetainedCloneStep::Progress(Default::default()))); }
                let grant = effect.grant();
                let mut born = None;
                let turn = admit_shared_allocation_from(&mut self.pending, &mut born, grant, effect.actual());
                effect.performed(birth_work())?;
                let step = turn.result?;
                if let Some(value) = born { *self.output = Some(Shared(value)); }
                return Ok(Some(RetainedCloneStep::Complete(step.progress())));
            }
            if self.inner.ready() {
                return match self.inner.take(&mut *self.pending, effect) {
                    RetainedWorkPoll::Pending { .. } => Ok(None),
                    RetainedWorkPoll::Complete(turn) => Ok(Some(RetainedCloneStep::Progress(turn.result?.progress()))),
                };
            }
            Err(invalid().into())
        })();
        Ok(match result {
            Ok(Some(step)) => reply.complete(Ok(step)),
            Ok(None) => reply.pending(),
            Err(error) => reply.complete(Err(error)),
        })
    }
    fn output_ready(&self) -> bool { !self.closing && self.output.is_some() }
    fn take_demand(&self) -> Result<RetirementDemand, ValueError> { if !self.output_ready() { return Err(invalid()); } native_output_demand::<Shared<T>>(0) }
    fn take_work_demand(&self) -> Result<u64, ValueError> { self.take_demand().map(|_| 1) }
    fn take<'reply>(&mut self, output: &mut Option<Shared<T>>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, RetainedCloneStep, OriginalReceivingPrimary>) -> Result<OriginalEffectReplyComplete<'reply, RetainedCloneStep, OriginalReceivingPrimary>, ValueError> {
        if !self.output_ready() { return Ok(reply.complete(Err(invalid().into()))); }
        native_record_pure_take(native_output_take(&mut self.output, output, 0, effect), reply)
    }
    semio_framework_value_native_owned::native_decoding::owned::native_receiver_close_start!(closing);
    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.inner.terminal_is_empty() { return nested(if self.inner.is_closing() { self.inner.close_demands(body)? } else { self.inner.begin_close_demand()? }); }
        if !self.retirement.is_empty() { return self.retirement.next_owner_demands::<T>(false, &None, body); }
        if self.pending.is_some() { return self.retirement.next_owner_demands::<T>(true, &None, body); }
        if self.output.is_some() { return self.retirement.next_owner_demands::<Shared<T>>(true, &None, body); }
        Ok(fixed(0))
    }
    fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if self.terminal_is_empty() { return Ok(0); }
        if !self.inner.terminal_is_empty() { return if self.inner.is_closing() { self.inner.close_work_demand(body) } else { self.inner.begin_close_work_demand() }; }
        if !self.retirement.is_empty() { return self.retirement.next_owner_work::<T>(false, &None, body); }
        if self.pending.is_some() { return self.retirement.next_owner_work::<T>(true, &None, body); }
        self.retirement.next_owner_work::<Shared<T>>(true, &None, body)
    }
    fn advance_pending(&self) -> bool { self.inner.advance_pending() }
    fn close_step<'reply>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'reply, RetainedCloneStep, OriginalRetirementFailure>, ValueError> { self.close_dispatch(None, body, effect, reply, false) }
    fn recover_close_step<'reply>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'reply, RetainedCloneStep, OriginalRetirementFailure>, ValueError> { self.close_dispatch(None, body, effect, reply, true) }
    fn close_original_step<'reply>(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'reply, RetainedCloneStep, OriginalRetirementFailure>, ValueError> { self.close_dispatch(Some(original), body, effect, reply, false) }
    fn recover_close_original_step<'reply>(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'reply, RetainedCloneStep, OriginalRetirementFailure>, ValueError> { self.close_dispatch(Some(original), body, effect, reply, true) }
    fn requires_original_birth(&self) -> bool { if !self.inner.terminal_is_empty() { self.inner.requires_original_birth() } else { self.retirement.requires_original_birth() } }
    fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        if self.inner.terminal_is_empty() { return self.retirement.step_original_birth(original, grant); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 }); }
        self.inner.close_original_birth_step(original, child(grant))
    }
    fn requires_original_control(&self) -> bool { if !self.inner.terminal_is_empty() { self.inner.requires_original_control() } else { self.retirement.requires_original_control() } }
    fn native_terminal_release(&self) -> Option<semio_framework_value_native_owned::native_decoding::owned::RetainedCursorRelease<Self>> {
        self.terminal_is_empty().then(|| unsafe { semio_framework_value_native_owned::native_decoding::owned::RetainedCursorRelease::native(|value: &Self| value.terminal_is_empty()) })
    }
    fn terminal_is_empty(&self) -> bool { self.inner.terminal_is_empty() && self.pending.is_none() && self.output.is_none() && self.retirement.is_empty() }
}

impl<I: NativeValueSource + ?Sized, T: NativeReceive<I> + Send + Sync> Drop for NativeSharedValueReceiver<I, T> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "shared receiver retains its actual typed owners"); }
}

impl<I: NativeValueSource + ?Sized, T: NativeReceive<I> + Send + Sync> NativeReceive<I> for Shared<T> {
    type Receiver = NativeSharedValueReceiver<I, T>;
    fn receiver() -> Self::Receiver { NativeSharedValueReceiver::new() }
}

/// 📚️ A list whose rows are shared: cloning it copies one handle per row, reading it is reading a list of values.
#[derive(semio_framework_value::RetainedClone, semio_framework_value::RetireOwned)]
pub struct SharedList<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync> {
    rows: Rows<T>,
}

impl<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync> SharedList<T> {
    pub fn new() -> Self { Self { rows: PagedList::new() } }
    pub fn len(&self) -> usize { self.rows.len() }
    pub fn is_empty(&self) -> bool { self.rows.is_empty() }
    pub fn get(&self, index: usize) -> Option<&T> { self.rows.get(index).map(|row| &**row) }
    pub fn first(&self) -> Option<&T> { self.get(0) }
    pub fn last(&self) -> Option<&T> { self.rows.last().map(|row| &**row) }
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> + ExactSizeIterator { self.rows.iter().map(|row| &**row) }
    /// 🪞️ The handle of one row, to share it or to tell unchanged rows apart without reading them.
    pub fn row(&self, index: usize) -> Option<&Shared<T>> { self.rows.get(index) }
    /// ✏️ Edits one row, copying it first while another list holds it; every other row stays shared.
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> where T: Clone { self.rows.get_mut(index).map(Shared::make_mut) }
    pub fn push(&mut self, value: T) { self.rows.push(Shared::new(value)); }
    pub fn push_row(&mut self, row: Shared<T>) { self.rows.push(row); }
    pub fn insert(&mut self, index: usize, value: T) { self.rows.insert(index, Shared::new(value)); }
    pub fn insert_row(&mut self, index: usize, row: Shared<T>) { self.rows.insert(index, row); }
    pub fn remove_row(&mut self, index: usize) -> Shared<T> { self.rows.remove(index) }
    pub fn pop_row(&mut self) -> Option<Shared<T>> { self.rows.pop() }
    /// 📤️ Removes one row and returns its value, copying it only while another list holds it.
    pub fn remove(&mut self, index: usize) -> T where T: Clone { owned(self.rows.remove(index)) }
    pub fn pop(&mut self) -> Option<T> where T: Clone { self.rows.pop().map(owned) }
}

fn owned<T: Clone>(row: Shared<T>) -> T { Arc::try_unwrap(row.0).unwrap_or_else(|shared| (*shared).clone()) }

impl<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync> Default for SharedList<T> { fn default() -> Self { Self::new() } }
impl<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync> Clone for SharedList<T> { fn clone(&self) -> Self { Self { rows: self.rows.clone() } } }
impl<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync + PartialEq> PartialEq for SharedList<T> { fn eq(&self, other: &Self) -> bool { self.rows == other.rows } }
impl<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync + Eq> Eq for SharedList<T> {}
impl<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync + std::fmt::Debug> std::fmt::Debug for SharedList<T> { fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.debug_list().entries(self.iter()).finish() } }
impl<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync> FromIterator<T> for SharedList<T> { fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self { Self { rows: values.into_iter().map(Shared::new).collect() } } }
impl<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync> From<Vec<T>> for SharedList<T> { fn from(values: Vec<T>) -> Self { values.into_iter().collect() } }
impl<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync> Extend<T> for SharedList<T> { fn extend<I: IntoIterator<Item = T>>(&mut self, values: I) { for value in values { self.push(value); } } }
impl<'a, T: semio_framework_value::retained_clone::RetainedClone + Send + Sync> IntoIterator for &'a SharedList<T> {
    type Item = &'a T;
    type IntoIter = Box<dyn DoubleEndedIterator<Item = &'a T> + 'a>;
    fn into_iter(self) -> Self::IntoIter { Box::new(self.rows.iter().map(|row| &**row)) }
}
impl<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync + Clone> IntoIterator for SharedList<T> {
    type Item = T;
    type IntoIter = std::iter::Map<<Rows<T> as IntoIterator>::IntoIter, fn(Shared<T>) -> T>;
    fn into_iter(self) -> Self::IntoIter { self.rows.into_iter().map(owned) }
}

impl<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync + ToValue> ToValue for SharedList<T> {
    fn to_value(&self) -> DslValue { self.rows.to_value() }
    fn to_value_controlled(&self, control: &mut NativeEncodeControl<'_>) -> Result<DslValue, ValueError> { self.rows.to_value_controlled(control) }
    fn value_at_path(&self, path: &[&str]) -> Result<DslValue, ValueError> { self.rows.value_at_path(path) }
    fn value_shape_at_path(&self, path: &[&str]) -> Result<ValueShape, ValueError> { self.rows.value_shape_at_path(path) }
    fn value_key_at_path(&self, path: &[&str], index: usize) -> Result<String, ValueError> { self.rows.value_key_at_path(path, index) }
}
impl<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync + FromValue + Clone> FromValue for SharedList<T> {
    fn from_value(value: DslValue) -> Result<Self, ValueError> { FromValue::from_value(value).map(|rows| Self { rows }) }
    fn from_value_controlled(value: &DslValue, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> { FromValue::from_value_controlled(value, control).map(|rows| Self { rows }) }
    fn default_value_controlled(control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> { control.checkpoint()?; Ok(Self::new()) }
    fn retire_decoded(self) { FromValue::retire_decoded(self.rows); }
    fn edit_value_at_path(&mut self, path: &[&str], edit: ValueEdit) -> Result<(), ValueError> { self.rows.edit_value_at_path(path, edit) }
}
#[cfg(feature = "serde")]
impl<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync + serde::Serialize> serde::Serialize for SharedList<T> { fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { self.rows.serialize(serializer) } }
#[cfg(feature = "serde")]
impl<'de, T: semio_framework_value::retained_clone::RetainedClone + Send + Sync + serde::Deserialize<'de>> serde::Deserialize<'de> for SharedList<T> { fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { serde::Deserialize::deserialize(deserializer).map(|rows| Self { rows }) } }

impl<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync> NativeReceiveMap<Rows<T>> for SharedList<T> {
    fn from_native(rows: Rows<T>) -> Self { Self { rows } }
}
impl<I: NativeValueSource + ?Sized, T: semio_framework_value::retained_clone::RetainedClone + Send + Sync + NativeReceive<dyn NativeValueSource>> NativeReceive<I> for SharedList<T> {
    type Receiver = NativeMappedReceiver<I, Rows<T>, SharedList<T>>;
    fn receiver() -> Self::Receiver { NativeMappedReceiver::new() }
}

impl<T: semio_framework_value::retained_clone::RetainedClone + Send + Sync> SharedList<T> {
    /// 🗂️ The row handles, for codecs that already speak paged lists.
    pub fn rows(&self) -> &Rows<T> { &self.rows }
    /// 🗂️ Adopts row handles a paged codec produced.
    pub fn from_rows(rows: Rows<T>) -> Self { Self { rows } }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

impl<T> Shared<T> {
    /// 👀️ A witness that tells whether the value is still held, without holding it.
    pub fn watch(&self) -> Watch<T> { Watch(Arc::downgrade(&self.0)) }
    /// 🪪️ Names this value while any handle or witness of it lives.
    pub fn identity(&self) -> usize { Arc::as_ptr(&self.0) as *const u8 as usize }
}

/// 👀️ Sees a shared value without keeping it alive; its bare allocation stays until the witness is dropped.
pub struct Watch<T>(std::sync::Weak<T>);
impl<T> Watch<T> { pub fn held(&self) -> bool { self.0.strong_count() > 0 } }

/// 🧾️ Bytes of the shared values alive: entered once when first seen, subtracted once after the last holder dropped it, so a value two snapshots
/// share counts once however many hold it.
pub struct Ledger<T> {
    rows: std::collections::BTreeMap<usize, (Watch<T>, usize)>,
    bytes: usize,
    settled_to: usize,
}

impl<T> Ledger<T> {
    pub const fn new() -> Self { Self { rows: std::collections::BTreeMap::new(), bytes: 0, settled_to: 0 } }
    pub fn bytes(&self) -> usize { self.bytes }
    /// 📥️ `false` when the value is already entered, so a caller can skip what it holds.
    pub fn enter(&mut self, row: &Shared<T>, weigh: impl FnOnce(&T) -> usize) -> bool {
        if self.rows.contains_key(&row.identity()) { return false; }
        let weight = weigh(row);
        self.bytes = self.bytes.saturating_add(weight);
        self.rows.insert(row.identity(), (row.watch(), weight));
        true
    }
    /// ♻️ Looks at no more than `limit` entries, continuing where the last call stopped, and subtracts the released ones.
    pub fn settle(&mut self, limit: usize) {
        let seen: Vec<usize> = self.rows.range(self.settled_to..).take(limit).map(|(at, _)| *at).collect();
        self.settled_to = seen.last().map_or(0, |at| at + 1);
        for at in seen {
            if !self.rows[&at].0.held() {
                if let Some((_, weight)) = self.rows.remove(&at) { self.bytes = self.bytes.saturating_sub(weight); }
            }
        }
    }
}
