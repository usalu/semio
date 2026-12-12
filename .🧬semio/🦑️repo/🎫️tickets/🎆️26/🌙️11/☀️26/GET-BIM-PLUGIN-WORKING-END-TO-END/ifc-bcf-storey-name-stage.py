from pathlib import Path
import difflib,hashlib,json
p=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🎟️original-storeys/🦀️.rs")
before=p.read_text()
addition='''
/// 🪪️ Owns one stable planner name under its admitted original storey source.
pub struct OriginalStoreyName {
    source: usize,
    ordinal: usize,
    text: (usize, usize),
    identity: (u64, u64, usize, usize, Option<u64>, u64, usize),
    buffer: semio_framework_value::retained_utf8::RetainedUtf8Buffer,
    phase: u8,
    offset: usize,
}

impl OriginalStoreyName {
    /// 🎟️ Admits inline state without allocating the future contiguous name.
    pub fn new(snapshot: &ModelSnapshot, ordinal: usize, cx: &mut StepContext<'_>) -> Result<Option<Self>, InferenceWorkFailure> {
        if cx.is_cancelled() { return Err(InferenceError::Cancelled.into()); }
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let (id, _) = snapshot.storeys.get_index(ordinal).ok_or_else(|| ValueError::invariant("original storey name ordinal missing"))?;
        let capacity = 7usize.checked_add(id.len()).ok_or_else(|| ValueError::invariant("original storey name extent overflow"))?;
        let identity = (cx.operation().0, cx.generation().0, cx.original_source_parent()?.source_identity()?, cx.original_recipient_identity(), cx.original_clock_binding(), cx.original_absolute_deadline_us(), cx.clock_source() as usize);
        if !cx.charge_retained_item(std::mem::size_of::<Self>(), 0, 0)? { return Ok(None); }
        Ok(Some(Self { source: std::ptr::from_ref(snapshot) as usize, ordinal, text: (id.as_ptr() as usize, id.len()), identity, buffer: semio_framework_value::retained_utf8::RetainedUtf8Buffer::new(capacity), phase: 0, offset: 0 }))
    }

    /// ⏩️ Reserves once and appends the prefix or authored UTF-8 in funded spans.
    pub fn step(&mut self, snapshot: &ModelSnapshot, cx: &mut StepContext<'_>) -> Result<bool, InferenceWorkFailure> {
        if cx.is_cancelled() { return Err(InferenceError::Cancelled.into()); }
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let (id, _) = snapshot.storeys.get_index(self.ordinal).ok_or_else(|| ValueError::invariant("original storey name ordinal missing"))?;
        let identity = (cx.operation().0, cx.generation().0, cx.original_source_parent()?.source_identity()?, cx.original_recipient_identity(), cx.original_clock_binding(), cx.original_absolute_deadline_us(), cx.clock_source() as usize);
        if self.source != std::ptr::from_ref(snapshot) as usize || self.text != (id.as_ptr() as usize, id.len()) || self.identity != identity { return Err(ValueError::invariant("original storey name source changed").into()); }
        if self.phase == 3 { return Ok(true); }
        if cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
        if self.phase == 0 {
            let progress = self.buffer.reserve(cx.retained_grant()).map_err(|error| semio_framework_job::OriginalTurnFailure::debit_original(error, cx))?;
            if progress.copied_items == 0 { return Ok(false); }
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            self.phase = 1;
            return Ok(false);
        }
        let text = if self.phase == 1 { "storey:" } else { id.as_str() };
        let mut grant = cx.retained_grant();
        grant.maximum_copy_bytes = grant.maximum_copy_bytes.min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX));
        let next = self.buffer.append(text, self.offset, grant).map_err(|error| semio_framework_job::OriginalTurnFailure::debit_original(error, cx))?;
        if next.progress.copied_items == 0 { return Ok(false); }
        cx.consume_retained(next.progress)?;
        cx.consume_fuel(u64::try_from(next.progress.copied_bytes).unwrap_or(u64::MAX));
        self.offset = next.end_byte;
        if self.offset == text.len() { self.phase += 1; self.offset = 0; }
        Ok(self.phase == 3)
    }

    /// 📖️ Borrows the completed contiguous name while this owner retains it.
    pub fn name(&self) -> Option<&str> { if self.phase == 3 { self.buffer.original() } else { None } }

    /// ♻️ Returns the owned allocation through the original caller's retirement effect.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, InferenceWorkFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let identity = (cx.operation().0, cx.generation().0, cx.original_source_parent()?.source_identity()?, cx.original_recipient_identity(), cx.original_clock_binding(), cx.original_absolute_deadline_us(), cx.clock_source() as usize);
        if self.identity != identity { return Err(ValueError::invariant("original storey name retirement caller changed").into()); }
        self.buffer.begin_close();
        if self.buffer.terminal_is_empty() { return Ok(true); }
        let demand = self.buffer.close_demand(cx.retained_grant().maximum_copy_bytes)?;
        semio_framework_job::close_original_effect_step(cx, demand, |effect| self.buffer.close_step(effect))?;
        Ok(self.buffer.terminal_is_empty())
    }
}
'''
after=before+addition
patch=''.join(difflib.unified_diff(before.splitlines(True),after.splitlines(True),fromfile='a/'+str(p),tofile='b/'+str(p)))
out=Path(__file__).parent/'🗑️generated'/'ifc-bcf-storey-name-draft.patch'
out.write_text(patch)
changes={p:after}
new={}
manifest={str(p):{"pre":hashlib.sha256(before.encode()).hexdigest(),"post":hashlib.sha256(after.encode()).hexdigest()}}
(Path(__file__).parent/"🗑️generated"/"ifc-bcf-storey-name-hashes.json").write_text(json.dumps(manifest,ensure_ascii=False))
print('pre',manifest[str(p)]['pre'],'post',manifest[str(p)]['post'],'patch',hashlib.sha256(patch.encode()).hexdigest())
