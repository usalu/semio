//! 📂️ Controlled natural-file reader for a fully editable Photoshop document.
#[path = "🖼️bitmap.rs"]
mod bitmap;
use bitmap::BitmapWork;
use super::{PsdFileSnapshotWork, PsdFileTransaction, PsdFileTransactionStep};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{
    retained_clone::{retained_clone_grant_admits, RetainedCloneClose}, RetainedAllocationEffect,
    RetainedCloneProgress, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind,
};
use semio_plugin::{NaturalFileDecodeCursor, NaturalFileDecodeFailure, NaturalFileDecodeOwner, NaturalFileDecodeProgress, NaturalFileDecodeStep, NaturalFilePagedRead, NaturalFilePagedSource, PluginLifecycleStep};
use semio_s_artifact_raster_raster_model::{
    create_raster_id, raster_id_bytes, snapshot::RasterSnapshot, RasterCanvas, RasterOwnedMap,
    RASTER_DOCUMENT_SCHEMA, RASTER_OWNED_MAP_CAPACITY,
};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use std::mem::size_of;

const OPEN_PREFIX: &str = "psd-open";
const PAGE: usize = 4096;
const SOURCE_CHUNK: usize = 256;

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }

/// 🛬️ Owns the incoming source, private edit, and candidate until Open can adopt it.
pub struct PsdNaturalFileWork {
    bytes: Option<Vec<u8>>,
    paged: Option<NaturalFilePagedSource>,
    reader: Option<NaturalFilePagedRead>,
    fragment: [u8; SOURCE_CHUNK],
    fragment_range: std::ops::Range<usize>,
    gathering: bool,
    transaction: PsdFileTransaction,
    bitmap: Option<BitmapWork>,
    bitmap_pending: bool,
    rows: Option<Vec<RasterMutation>>,
    canvas: Option<RasterCanvas>,
    snapshot: Option<PsdFileSnapshotWork>,
    close: RetainedCloneClose,
    source_length: usize,
    work: u64,
    closing: bool,
    completed: bool,
}

impl PsdNaturalFileWork {
    /// 📦️ Receives the complete original input from a funded caller.
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        let source_length = bytes.len();
        Self {
            bytes: Some(bytes), paged: None, reader: None, fragment: [0; SOURCE_CHUNK],
            fragment_range: 0..0, gathering: false,
            transaction: PsdFileTransaction::default(), bitmap: None, bitmap_pending: false, rows: None,
            canvas: None, snapshot: None, close: RetainedCloneClose::default(),
            source_length, work: 0, closing: false, completed: false,
        }
    }

    /// 🧳️ Receives the complete, unchanged page owner after the original picker transaction.
    pub fn from_paged(source: NaturalFilePagedSource) -> Result<Self, (ValueError, NaturalFilePagedSource)> {
        let Some(length) = source.original().map(|bytes| bytes.len()) else {
            return Err((invalid("Photoshop picker source is absent"), source));
        };
        if length == 0 || length > semio_s_artifact_raster_raster_import_ingress::MAXIMUM_ENCODED_BYTES {
            return Err((ValueError::literal(ValueRefusalKind::OwnershipLimit, "Photoshop picker source is outside the file limit"), source));
        }
        let mut work = Self::from_bytes(Vec::new());
        work.bytes = None;
        work.paged = Some(source);
        work.source_length = length;
        work.gathering = true;
        Ok(work)
    }

    /// 🎟️ Moves the original contiguous file into a fully paid natural decode owner.
    pub fn admit_bytes(bytes: &mut Option<Vec<u8>>, output: &mut Option<NaturalFileDecodeOwner<RasterSnapshot>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        Self::admit(bytes, output, cx, |input| Ok::<_, (ValueError, Vec<u8>)>(Self::from_bytes(input)))
    }

    /// 📥️ Moves the exact picker page tree into a fully paid natural decode owner.
    pub fn admit_paged(source: &mut Option<NaturalFilePagedSource>, output: &mut Option<NaturalFileDecodeOwner<RasterSnapshot>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        Self::admit(source, output, cx, Self::from_paged)
    }

    fn admit<T>(
        input: &mut Option<T>, output: &mut Option<NaturalFileDecodeOwner<RasterSnapshot>>,
        cx: &mut StepContext<'_>, receive: impl FnOnce(T) -> Result<Self, (ValueError, T)>,
    ) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() && input.is_none() { return Ok(true); }
        if input.is_none() || output.is_some() { return Err(invalid("Photoshop original decode slots are inconsistent").into()); }
        let need = RetirementDemand {
            copy_bytes: size_of::<Option<T>>() + size_of::<Self>() + size_of::<Option<NaturalFileDecodeOwner<RasterSnapshot>>>(),
            capacity_bytes: size_of::<Self>(), depth: 2, ..Default::default()
        };
        let ceiling = cx.original_turn_ceiling().0;
        if ceiling.maximum_items == 0 || !retained_clone_grant_admits(ceiling, need) {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "Photoshop natural decode owner exceeds the original grant").into());
        }
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || !retained_clone_grant_admits(grant, need) {
            return Ok(false);
        }
        let Some((result, spent)) = cx.with_original_source_effect(grant, |_, effect| {
            if effect.actual().is_some() || !effect.performed(1)? { return Ok::<_, ValueError>(RetainedCloneProgress::default()); }
            match receive(input.take().unwrap()) {
                Ok(work) => {
                    *output = Some(NaturalFileDecodeOwner::Controlled(Box::new(work)));
                    *effect.actual() = Some(need.capacity_bytes);
                    Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: need.copy_bytes, retained_capacity_bytes: need.capacity_bytes, ..Default::default() })
                }
                Err((error, source)) => {
                    *input = Some(source);
                    Err(error)
                }
            }
        })? else { return Ok(false) };
        cx.consume_work(spent);
        match result {
            Ok(progress) => cx.consume_retained(progress)?,
            Err(error) => {
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: need.copy_bytes, ..Default::default() })?;
                return Err(error.into());
            }
        }
        Ok(output.is_some())
    }

    fn source_demand(&self) -> Result<RetirementDemand, ValueError> {
        let Some(reader) = self.reader.as_ref() else {
            return Ok(RetirementDemand {
                copy_bytes: size_of::<Option<NaturalFilePagedSource>>() + size_of::<Option<NaturalFilePagedRead>>(),
                depth: 1, ..Default::default()
            });
        };
        if self.bytes.is_none() {
            return Ok(RetirementDemand {
                copy_bytes: size_of::<Vec<u8>>(), capacity_bytes: self.source_length, depth: 2, ..Default::default()
            });
        }
        if !self.fragment_range.is_empty() {
            return Ok(RetirementDemand { copy_bytes: 1, depth: 2, ..Default::default() });
        }
        Ok(reader.demand(1)?.0)
    }

    fn gather(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let Some(reader) = self.reader.as_mut() else {
            NaturalFilePagedRead::admit(&mut self.paged, &mut self.reader, cx)?;
            return Ok(());
        };
        reader.validate(cx)?;
        if let Some(bytes) = self.bytes.as_ref() {
            if self.fragment_range.is_empty() && reader.position() < self.source_length {
                let ceiling = cx.retained_grant().maximum_copy_bytes.saturating_sub(2 * size_of::<usize>());
                let count = self.fragment.len().min(ceiling);
                if count != 0 {
                    if let Some(actual) = reader.advance(&mut self.fragment[..count], cx)? {
                        self.fragment_range = 0..actual;
                    }
                }
                return Ok(());
            }
            if bytes.len() == self.source_length {
                self.gathering = false;
                return Ok(());
            }
        }
        let need = self.source_demand()?;
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, need) { return Ok(()) }
        let Some((result, spent)) = cx.with_original_source_effect(grant, |_, effect| {
            if let Some(bytes) = &mut self.bytes {
                let count = self.fragment_range.len().min(grant.maximum_copy_bytes)
                    .min(usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX));
                if count == 0 || !effect.performed(count as u64)? {
                    return Ok::<_, ValueError>(RetainedCloneProgress::default());
                }
                let end = self.fragment_range.start + count;
                bytes.extend_from_slice(&self.fragment[self.fragment_range.start..end]);
                self.fragment_range.start = end;
                Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() })
            } else {
                if effect.actual().is_some() || !effect.performed(1)? {
                    return Ok(RetainedCloneProgress::default());
                }
                let mut bytes = Vec::new();
                bytes.try_reserve_exact(self.source_length)
                    .map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "Photoshop file backing could not be allocated"))?;
                let capacity = bytes.capacity();
                *effect.actual() = Some(capacity);
                self.bytes = Some(bytes);
                Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: need.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })
            }
        })? else { return Ok(()) };
        cx.consume_work(spent);
        cx.consume_retained(result?)?;
        Ok(())
    }

    fn bitmap_birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<BitmapWork>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }

    fn birth_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<PsdFileSnapshotWork>() + size_of::<Option<Vec<RasterMutation>>>(),
            capacity_bytes: RASTER_DOCUMENT_SCHEMA.len() + raster_id_bytes(OPEN_PREFIX).unwrap(),
            depth: 2, ..Default::default()
        }
    }

    fn progress(&self) -> NaturalFileDecodeProgress {
        NaturalFileDecodeProgress {
            consumed_input_bytes: if self.gathering { self.bytes.as_ref().map_or(0, Vec::len) }
                else if self.bytes.is_none() { self.source_length } else { 0 },
            decoded_items: usize::from(self.completed),
            owned_output_bytes: 0,
            completed_work_units: self.work,
        }
    }

    fn birth(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if effect.actual().is_some() || !effect.performed(2)? {
            return Ok(RetainedCloneProgress::default());
        }
        let canvas = self.canvas.ok_or_else(|| invalid("Photoshop canvas dimensions are absent"))?;
        let rows = self.rows.take().ok_or_else(|| invalid("Photoshop snapshot has no prepared rows"))?;
        let schema = RASTER_DOCUMENT_SCHEMA.to_owned();
        let id = create_raster_id(OPEN_PREFIX);
        let capacity = schema.capacity() + id.capacity();
        let draft = RasterSnapshot { schema, id, canvas, title: None, guides: Vec::new(), layers: Vec::new(), assets: RasterOwnedMap::new() };
        self.snapshot = Some(PsdFileSnapshotWork::new(draft, rows));
        *effect.actual() = Some(capacity);
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: Self::birth_demand().copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })
    }

    fn step(&mut self, cx: &mut StepContext<'_>) -> Result<NaturalFileDecodeStep<RasterSnapshot>, OriginalTurnFailure> {
        if self.closing || self.completed {
            return Err(invalid("Photoshop natural file reader is closed").into());
        }
        if cx.should_yield() || cx.is_cancelled() { return Ok(NaturalFileDecodeStep::Yield); }
        let before = cx.original_work_units_spent();
        if self.gathering {
            for _ in 0..64 {
                let spent = cx.original_work_units_spent();
                self.gather(cx)?;
                if !self.gathering || cx.is_cancelled() || cx.should_yield() || spent == cx.original_work_units_spent() { break; }
            }
        } else if self.bitmap_pending {
            let need = Self::bitmap_birth_demand();
            let grant = cx.retained_grant();
            if grant.maximum_items != 0 && retained_clone_grant_admits(grant, need) {
                if let Some((result, spent)) = cx.with_original_source_effect(grant, |_, effect| {
                    if !effect.performed(1)? { return Ok::<_, ValueError>(RetainedCloneProgress::default()); }
                    self.bitmap = Some(BitmapWork::default()); self.bitmap_pending = false;
                    Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: need.copy_bytes, ..Default::default() })
                })? { cx.consume_work(spent); cx.consume_retained(result?)?; }
            }
        } else if self.snapshot.is_none() && self.rows.is_none() && self.bitmap.is_some() {
            self.bitmap.as_mut().unwrap().advance(&mut self.bytes, &mut self.canvas, &mut self.rows, cx)?;
        } else if self.snapshot.is_none() && self.rows.is_none() {
            match self.transaction.advance(&mut self.bytes, cx)? {
                PsdFileTransactionStep::Bitmap => { self.bitmap_pending = true; }
                PsdFileTransactionStep::Pending => {}
                PsdFileTransactionStep::Prepared(width, height) => {
                    let canvas = RasterCanvas::centered(width, height);
                    if self.transaction.begin(canvas, 0, RASTER_OWNED_MAP_CAPACITY, None, cx)? { self.canvas = Some(canvas); }
                }
                PsdFileTransactionStep::Complete => { self.transaction.transfer_mutations(&mut self.rows, cx)?; }
            }
        } else {
            let demand = self.next_work_demand()?.ok_or_else(|| invalid("Photoshop snapshot turn demand is absent"))?;
            let grant = cx.retained_grant();
            if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) {
                return Ok(NaturalFileDecodeStep::Yield);
            }
            let Some((result, spent)) = cx.with_original_source_effect(grant, |_, effect| {
                let Some(snapshot) = &mut self.snapshot else { return self.birth(effect).map(|progress| (None, progress)); };
                if snapshot.is_ready() {
                    return snapshot.take_result(effect).map(|result| result.map_or((None, Default::default()), |(value, receipt)| (Some(value), receipt)));
                }
                snapshot.advance(PAGE, effect).map(|progress| (None, progress))
            })? else { return Ok(NaturalFileDecodeStep::Yield) };
            cx.consume_work(spent);
            let (snapshot, receipt) = result?;
            cx.consume_retained(receipt)?;
            if let Some(snapshot) = snapshot {
                self.completed = true;
                self.work = self.work.saturating_add(u64::try_from(cx.original_work_units_spent().saturating_sub(before)).unwrap_or(u64::MAX));
                return Ok(NaturalFileDecodeStep::Complete { snapshot, progress: self.progress() });
            }
        }
        let spent = cx.original_work_units_spent().saturating_sub(before);
        self.work = self.work.saturating_add(u64::try_from(spent).unwrap_or(u64::MAX));
        Ok(if spent == 0 { NaturalFileDecodeStep::Yield } else { NaturalFileDecodeStep::Progress(self.progress()) })
    }
}

impl NaturalFileDecodeCursor<RasterSnapshot> for PsdNaturalFileWork {
    fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<NaturalFileDecodeStep<RasterSnapshot>, NaturalFileDecodeFailure> {
        self.step(cx).map_err(Into::into)
    }

    fn next_work_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        Ok(Some(if self.gathering { self.source_demand()? }
        else if let Some(snapshot) = self.snapshot.as_ref() { snapshot.next_demand(PAGE)? }
        else if self.rows.is_some() { Self::birth_demand() }
        else if self.bitmap_pending { Self::bitmap_birth_demand() }
        else if self.bitmap.is_some() { RetirementDemand { depth: 1, ..Default::default() } }
        else { self.transaction.next_demand(self.bytes.as_deref())? }))
    }

    fn begin_close(&mut self) {
        self.closing = true;
        self.transaction.cancel();
        if let Some(snapshot) = &mut self.snapshot { snapshot.cancel(); }
    }

    fn original_close_demand(&self) -> Option<RetirementDemand> {
        if let Some(demand) = self.bitmap.as_ref().and_then(BitmapWork::original_demand) { return Some(demand); }
        self.reader.as_ref().map(|_| RetirementDemand {
            copy_bytes: 2 * size_of::<Option<NaturalFilePagedSource>>(), depth: 1, ..Default::default()
        })
    }

    fn close_original_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.bitmap.as_ref().and_then(BitmapWork::original_demand).is_some() { return self.bitmap.as_mut().unwrap().close_original(cx); }
        let before = cx.retained_progress();
        if let Some(reader) = self.reader.as_mut() {
            let returned = reader.return_source(&mut self.paged, cx)?;
            if returned { self.reader = None; }
        }
        let after = cx.retained_progress();
        Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress {
            copied_items: after.copied_items.saturating_sub(before.copied_items),
            copied_bytes: after.copied_bytes.saturating_sub(before.copied_bytes),
            ..Default::default()
        } })
    }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, ValueError> {
        let body = effect.grant().maximum_copy_bytes.min(PAGE);
        let progress = if let Some(snapshot) = self.snapshot.as_mut().filter(|snapshot| !snapshot.terminal_is_empty()) {
            match snapshot.close_step(body, effect) {
                RetainedWorkPoll::Pending { .. } => Default::default(),
                RetainedWorkPoll::Complete(turn) => turn.result.map_err(|error| error.into_value_error())?.progress(),
            }
        } else if !self.transaction.terminal_is_empty() {
            let need = self.transaction.close_demands(body)?;
            match self.transaction.close_turn(body, need, effect) {
                RetainedWorkPoll::Pending { .. } => Default::default(),
                RetainedWorkPoll::Complete(turn) => turn.result.map_err(|error| error.into_value_error())?.progress(),
            }
        } else if let Some(bitmap) = self.bitmap.as_mut().filter(|bitmap| !bitmap.empty()) {
            match bitmap.close(body, effect) {
                RetainedWorkPoll::Pending { .. } => Default::default(),
                RetainedWorkPoll::Complete(turn) => turn.result.map_err(|error| error.into_value_error())?.progress(),
            }
        } else if let Some(source) = self.paged.as_mut() {
            let progress = match source.step(body, effect) {
                RetainedWorkPoll::Pending { .. } => Default::default(),
                RetainedWorkPoll::Complete(turn) => turn.result.map_err(|error| error.into_value_error())?.progress(),
            };
            if source.terminal_is_empty() { self.paged = None; }
            progress
        } else if !self.close.is_empty() {
            match self.close.step_granted(body, effect) {
                RetainedWorkPoll::Pending { .. } => Default::default(),
                RetainedWorkPoll::Complete(turn) => turn.result.map_err(|error| error.into_value_error())?.progress(),
            }
        } else {
            let turn = if self.rows.is_some() { self.close.begin_granted(&mut self.rows, effect) }
                else { self.close.begin_granted(&mut self.bytes, effect) };
            turn.result?.map_or_else(RetainedCloneProgress::default, |value| value.progress())
        };
        Ok(if self.terminal_is_empty() { PluginLifecycleStep::Complete(progress) } else { PluginLifecycleStep::Progress(progress) })
    }

    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let body = body.min(PAGE);
        if let Some(snapshot) = self.snapshot.as_ref().filter(|snapshot| !snapshot.terminal_is_empty()) {
            return snapshot.close_demands(body);
        }
        if !self.transaction.terminal_is_empty() { return self.transaction.close_demands(body); }
        if let Some(bitmap) = self.bitmap.as_ref().filter(|bitmap| !bitmap.empty()) { return bitmap.demands(body); }
        if let Some(source) = self.paged.as_ref() { return source.next_demand(body); }
        if !self.close.is_empty() { return self.close.demands(body); }
        if self.rows.is_some() { return self.close.next_owner_demands::<Vec<RasterMutation>>(true, &None, body); }
        self.close.next_owner_demands::<Vec<u8>>(self.bytes.is_some(), &None, body)
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.reader.is_none() && self.paged.is_none() && self.transaction.terminal_is_empty() && self.rows.is_none() && self.bytes.is_none()
            && self.bitmap.as_ref().is_none_or(BitmapWork::empty) && self.snapshot.as_ref().is_none_or(PsdFileSnapshotWork::terminal_is_empty) && self.close.is_empty()
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
