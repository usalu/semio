//! 🌳️ Safe typed borrowed nodes and Store-private rooted iterator lifetime authority.

use super::*;

//#region 🧾️BoxedHeapLedger
thread_local! { static BOXED_HEAP: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) }; }

/// 🧾️ Records the exact heap one boxed iterator or cursor takes or gives back; the encoder reads the difference around each of its turns.
fn note_boxed(acquired: usize, released: usize) {
    let _ = BOXED_HEAP.try_with(|ledger| { let (a, r) = ledger.get(); ledger.set((a.wrapping_add(acquired), r.wrapping_add(released))) });
}

fn boxed_mark() -> (usize, usize) {
    BOXED_HEAP.try_with(std::cell::Cell::get).unwrap_or_default()
}

/// 📦️ An indexed cursor box that reports its own allocation and release.
struct CursorBox(Box<ArtifactCanonicalJsonCursor>);

impl CursorBox {
    fn new(cursor: ArtifactCanonicalJsonCursor) -> Self {
        note_boxed(size_of::<ArtifactCanonicalJsonCursor>(), 0);
        Self(Box::new(cursor))
    }
}

impl std::ops::Deref for CursorBox {
    type Target = ArtifactCanonicalJsonCursor;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl std::ops::DerefMut for CursorBox {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}

impl Drop for CursorBox {
    fn drop(&mut self) {
        note_boxed(0, size_of::<ArtifactCanonicalJsonCursor>());
    }
}
//#endregion 🧾️BoxedHeapLedger

//#region 🧬️BorrowedValues
/// 🌿️ Borrowed JSON structure; no encoded bytes, caller digest, raw pointer, or unsafe contract.
pub enum ArtifactCanonicalJsonValue<'a> {
    Scalar(ArtifactCanonicalJsonNode<'a>),
    Source(&'a dyn ArtifactCanonicalJson),
    Array(ArtifactCanonicalJsonArray<'a>),
    Object(ArtifactCanonicalJsonObject<'a>),
}

/// 📚️ A retained typed sequence. Construction, next, and drop must stay bounded and borrow payloads.
pub struct ArtifactCanonicalJsonArray<'a> {
    pub values: Box<dyn Iterator<Item = ArtifactCanonicalJsonValue<'a>> + Send + 'a>,
}

impl<'a> ArtifactCanonicalJsonArray<'a> {
    pub fn new(values: impl Iterator<Item = ArtifactCanonicalJsonValue<'a>> + Send + 'a) -> Self {
        note_boxed(size_of_val(&values), 0);
        Self { values: Box::new(values) }
    }
}

impl Drop for ArtifactCanonicalJsonArray<'_> {
    fn drop(&mut self) {
        note_boxed(0, size_of_val(&*self.values));
    }
}

impl<'a> Iterator for ArtifactCanonicalJsonArray<'a> {
    type Item = ArtifactCanonicalJsonValue<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        self.values.next()
    }
}

/// 🗂️ A retained ordered map/field iterator. Native borrowed iterators preserve exact serde order.
pub struct ArtifactCanonicalJsonObject<'a> {
    pub values: Box<dyn Iterator<Item = (ArtifactCanonicalJsonText<'a>, ArtifactCanonicalJsonValue<'a>)> + Send + 'a>,
}

impl<'a> ArtifactCanonicalJsonObject<'a> {
    pub fn new<K: Into<ArtifactCanonicalJsonText<'a>> + 'a>(values: impl Iterator<Item = (K, ArtifactCanonicalJsonValue<'a>)> + Send + 'a) -> Self {
        let values = values.map(|(key, value)| (key.into(), value));
        note_boxed(size_of_val(&values), 0);
        Self { values: Box::new(values) }
    }
}

impl Drop for ArtifactCanonicalJsonObject<'_> {
    fn drop(&mut self) {
        note_boxed(0, size_of_val(&*self.values));
    }
}

impl<'a> Iterator for ArtifactCanonicalJsonObject<'a> {
    type Item = (ArtifactCanonicalJsonText<'a>, ArtifactCanonicalJsonValue<'a>);
    fn next(&mut self) -> Option<Self::Item> {
        self.values.next()
    }
}
//#endregion 🧬️BorrowedValues

//#region 🔒️RootedEncoding
struct BorrowedString<'a> {
    pub text: ArtifactCanonicalJsonText<'a>,
    pub offset: usize,
    chunk: usize,
    pub phase: u8,
    escape: [u8; 6],
    escape_length: usize,
    escape_offset: usize,
}

impl<'a> BorrowedString<'a> {
    fn new(text: ArtifactCanonicalJsonText<'a>) -> Self {
        Self { text, offset: 0, chunk: 0, phase: 0, escape: [0; 6], escape_length: 0, escape_offset: 0 }
    }

    fn next_byte(&mut self) -> Result<Option<u8>, ValueError> {
        if self.phase == 0 {
            self.phase = 1;
            return Ok(Some(b'"'));
        }
        if self.phase == 2 {
            return Ok(None);
        }
        if self.escape_offset < self.escape_length {
            let byte = self.escape[self.escape_offset];
            self.escape_offset += 1;
            return Ok(Some(byte));
        }
        let Some(byte) = self.text.next_byte(&mut self.chunk, &mut self.offset).map_err(|message|ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,message))? else {
            self.phase = 2;
            return Ok(Some(b'"'));
        };
        self.escape_length = canonical_escape(byte, &mut self.escape);
        self.escape_offset = 1;
        Ok(Some(self.escape[0]))
    }
}

enum BorrowedFrame<'a> {
    Pending(ArtifactCanonicalJsonValue<'a>),
    String(BorrowedString<'a>),
    Scalar { bytes: ScalarBytes, offset: usize },
    Array { values: ArtifactCanonicalJsonArray<'a>, started: bool, emitted: bool },
    Object { values: ArtifactCanonicalJsonObject<'a>, phase: u8, emitted: bool, current: Option<ArtifactCanonicalJsonValue<'a>> },
    Indexed { source: &'a dyn ArtifactCanonicalJson, cursor: CursorBox },
}

/// 🔒️ Private lifetime projection anchored exclusively to a frozen Store-owned Box or Arc root.
/// Both sealer and reader declare this field before their root, so unwind retires frames first.
/// No frame or projected reference can leave this module; public checkpoints carry only replay data.
#[doc(hidden)]
pub struct ArtifactCanonicalEditEncoder {
    pub frames: Vec<Option<BorrowedFrame<'static>>>,
    pub depth: usize,
    root_address: usize,
    pub started: bool,
    mark: (usize, usize),
    live_bytes: usize,
}

impl Default for ArtifactCanonicalEditEncoder {
    fn default() -> Self {
        Self { frames: Vec::with_capacity(ARTIFACT_CANONICAL_JSON_DEPTH), depth: 0, root_address: 0, started: false, mark: (0, 0), live_bytes: 0 }
    }
}

impl ArtifactCanonicalEditEncoder {
    /// 📏️ Measures the current concrete frontier backing before canonical ownership is admitted.
    pub(super) const fn constructor_capacity_bytes() -> usize {
        ARTIFACT_CANONICAL_JSON_DEPTH * size_of::<Option<BorrowedFrame<'static>>>()
    }

    /// 🪪️ Extends only references obtained from the exact privately owned immutable root.
    /// Private callers retain its Box or Arc until every frame is empty, including unwind.
    pub fn bind<T: ArtifactCanonicalJson>(&mut self, root: &T) -> Result<(), ValueError> {
        let address = root as *const T as usize;
        if self.started {
            if self.root_address != address {
                return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"canonical-edit.borrowed-root-rebound"));
            }
            return Ok(());
        }
        let value = root.canonical_json_borrowed_root()?.unwrap_or(ArtifactCanonicalJsonValue::Source(root));
        let value: ArtifactCanonicalJsonValue<'static> = unsafe { std::mem::transmute(value) };
        if self.frames.is_empty() {
            self.frames.push(Some(BorrowedFrame::Pending(value)));
        } else {
            self.frames[0] = Some(BorrowedFrame::Pending(value));
        }
        self.depth = 1;
        self.root_address = address;
        self.started = true;
        Ok(())
    }

    pub fn push(&mut self, value: BorrowedFrame<'static>) -> Result<(), ValueError> {
        if self.depth == ARTIFACT_CANONICAL_JSON_DEPTH {
            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"canonical-edit.depth-limit"));
        }
        if self.depth == self.frames.len() {
            self.frames.push(Some(value));
        } else {
            self.frames[self.depth] = Some(value);
        }
        self.depth += 1;
        Ok(())
    }

    fn next_byte(&mut self) -> Result<Option<u8>, ValueError> {
        for _ in 0..1 {
            if self.depth == 0 {
                return Ok(None);
            }
            let top = self.depth - 1;
            let frame = self.frames[top].take().ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"canonical-edit.borrowed-frame-missing"))?;
            match frame {
                BorrowedFrame::Pending(value) => {
                    self.frames[top] = Some(match value {
                        ArtifactCanonicalJsonValue::Scalar(ArtifactCanonicalJsonNode::String(text)) => BorrowedFrame::String(BorrowedString::new(text.into())),
                        ArtifactCanonicalJsonValue::Scalar(ArtifactCanonicalJsonNode::Text(text)) => BorrowedFrame::String(BorrowedString::new(text)),
                        ArtifactCanonicalJsonValue::Scalar(node) => BorrowedFrame::Scalar { bytes: ScalarBytes::from_node(node)?, offset: 0 },
                        ArtifactCanonicalJsonValue::Source(source) => match source.canonical_json_borrowed_root()? {
                            Some(value) => BorrowedFrame::Pending(value),
                            None => BorrowedFrame::Indexed { source, cursor: CursorBox::new(ArtifactCanonicalJsonCursor { maximum_depth: ARTIFACT_CANONICAL_JSON_DEPTH - top, ..ArtifactCanonicalJsonCursor::default() }) },
                        },
                        ArtifactCanonicalJsonValue::Array(values) => BorrowedFrame::Array { values, started: false, emitted: false },
                        ArtifactCanonicalJsonValue::Object(values) => BorrowedFrame::Object { values, phase: 0, emitted: false, current: None },
                    });
                }
                BorrowedFrame::String(mut value) => {
                    if let Some(byte) = value.next_byte()? {
                        self.frames[top] = Some(BorrowedFrame::String(value));
                        return Ok(Some(byte));
                    }
                    self.depth -= 1;
                }
                BorrowedFrame::Scalar { bytes, offset } => {
                    if offset == bytes.length {
                        self.depth -= 1;
                        continue;
                    }
                    let byte = bytes.bytes[offset];
                    self.frames[top] = Some(BorrowedFrame::Scalar { bytes, offset: offset + 1 });
                    return Ok(Some(byte));
                }
                BorrowedFrame::Indexed { source, cursor } => {
                    self.frames[top] = Some(BorrowedFrame::Indexed { source, cursor });
                    return Ok(None);
                }
                BorrowedFrame::Array { mut values, started, emitted } => {
                    if !started {
                        self.frames[top] = Some(BorrowedFrame::Array { values, started: true, emitted });
                        return Ok(Some(b'['));
                    }
                    let Some(value) = values.values.next() else {
                        self.depth -= 1;
                        return Ok(Some(b']'));
                    };
                    self.frames[top] = Some(BorrowedFrame::Array { values, started, emitted: true });
                    self.push(BorrowedFrame::Pending(value))?;
                    if emitted {
                        return Ok(Some(b','));
                    }
                }
                BorrowedFrame::Object { mut values, phase, emitted, mut current } => match phase {
                    0 => {
                        self.frames[top] = Some(BorrowedFrame::Object { values, phase: 1, emitted, current });
                        return Ok(Some(b'{'));
                    }
                    1 => {
                        let Some((key, value)) = values.values.next() else {
                            self.depth -= 1;
                            return Ok(Some(b'}'));
                        };
                        self.frames[top] = Some(BorrowedFrame::Object { values, phase: 2, emitted: true, current: Some(value) });
                        self.push(BorrowedFrame::String(BorrowedString::new(key)))?;
                        if emitted {
                            return Ok(Some(b','));
                        }
                    }
                    2 => {
                        self.frames[top] = Some(BorrowedFrame::Object { values, phase: 3, emitted, current });
                        return Ok(Some(b':'));
                    }
                    3 => {
                        let value = current.take().ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"canonical-edit.borrowed-value-missing"))?;
                        self.frames[top] = Some(BorrowedFrame::Object { values, phase: 1, emitted, current });
                        self.push(BorrowedFrame::Pending(value))?;
                    }
                    _ => return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"canonical-edit.borrowed-object-phase")),
                },
            }
        }
        Ok(None)
    }

    pub fn encode_chunk<T: ArtifactCanonicalJson>(&mut self, root: &T, output: &mut [u8], grant: RetainedCloneGrant) -> Result<ArtifactCanonicalJsonTreeStep, ArtifactCanonicalJsonEncodeError> {
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes == 0 || output.is_empty() {
            return Ok(ArtifactCanonicalJsonTreeStep { ownership: RetainedCloneStep::Progress(Default::default()), written_bytes: 0 });
        }
        self.open_receipt();
        if let Err(reason) = self.bind(root) { let progress = self.settle_receipt(Default::default()); return Err(ArtifactCanonicalJsonEncodeError { written_bytes: 0, reason: reason.with_retained_progress(progress) }); }
        if self.depth != 0 {
            let top = self.depth - 1;
            if let Some(BorrowedFrame::Indexed { source, cursor }) = self.frames[top].as_mut() {
                let child = RetainedCloneGrant { maximum_depth: grant.maximum_depth.saturating_sub(top), ..grant };
                let step = cursor.encode_chunk_admitted(*source, output, child)?;
                if cursor.is_complete() { self.frames[top] = None; self.depth -= 1; }
                let progress = self.settle_receipt(step.ownership.progress());
                return Ok(ArtifactCanonicalJsonTreeStep { ownership: if self.is_complete() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) }, written_bytes: step.written_bytes });
            }
        }
        let limit = output.len().min(grant.maximum_copy_bytes);
        let mut written = 0;
        while written < limit {
            match self.next_byte() {
                Ok(Some(byte)) => { output[written] = byte; written += 1; }
                Ok(None) => break,
                Err(reason) => { let progress = self.settle_receipt(RetainedCloneProgress { copied_items: 1, copied_bytes: written, ..Default::default() }); return Err(ArtifactCanonicalJsonEncodeError { written_bytes: written, reason: reason.with_retained_progress(progress) }) }
            }
        }
        let progress = self.settle_receipt(RetainedCloneProgress { copied_items: 1, copied_bytes: written, ..Default::default() });
        Ok(ArtifactCanonicalJsonTreeStep { ownership: if self.is_complete() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) }, written_bytes: written })
    }

    pub fn is_complete(&self) -> bool {
        self.started && self.depth == 0
    }

    /// 🧾️ Opens one receipt window: the boxed iterators and cursors created or dropped from here on belong to the chunk or close turn that follows.
    fn open_receipt(&mut self) { self.mark = boxed_mark(); }

    /// 🧾️ Closes the window: the receipt carries exactly the boxed heap this turn allocated and released, whichever nested value created or dropped it, once, in the turn that did it; `live_bytes` follows what the encoder still owns.
    fn settle_receipt(&mut self, progress: RetainedCloneProgress) -> RetainedCloneProgress {
        let now = boxed_mark();
        let (acquired, released) = (now.0.wrapping_sub(self.mark.0), now.1.wrapping_sub(self.mark.1));
        self.mark = now;
        self.live_bytes = (self.live_bytes + acquired).saturating_sub(released);
        RetainedCloneProgress { retained_capacity_bytes: progress.retained_capacity_bytes + acquired, released_bytes: progress.released_bytes + released, ..progress }
    }

    pub fn reset(&mut self) -> Result<(), ValueError> {
        if self.depth != 0 {
            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "canonical-edit.borrowed-reset-before-retirement"));
        }
        self.root_address = 0;
        self.started = false;
        Ok(())
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.depth == 0 && self.root_address == 0 && !self.started && self.frames.capacity() == 0
    }

    /// 🎟️ Quotes the retained traversal heap while a frame is active and the exact frame buffer once the traversal is empty.
    pub fn next_close_release_byte_demand(&self) -> usize {
        if self.depth == 0 {
            self.frames.capacity() * size_of::<Option<BorrowedFrame<'static>>>()
        } else {
            self.live_bytes
        }
    }

    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, ValueError> {
        use semio_framework_value::retained_clone::{RetainedCloneStep, RetainedCloneProgress};
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if grant.maximum_depth == 0 { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "canonical encoder retirement requires admitted depth")); }
        let release_bytes = self.next_close_release_byte_demand();
        if grant.maximum_release_bytes < release_bytes {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        if self.depth == 0 {
            self.reset()?;
            drop(std::mem::take(&mut self.frames));
            return Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                copied_items: 1, released_bytes: release_bytes, ..Default::default()
            }));
        }
        self.open_receipt();
        self.depth -= 1;
        drop(self.frames[self.depth].take());
        let progress = self.settle_receipt(RetainedCloneProgress { copied_items: 1, ..Default::default() });
        Ok(RetainedCloneStep::Progress(progress))
    }
}
//#endregion 🔒️RootedEncoding
