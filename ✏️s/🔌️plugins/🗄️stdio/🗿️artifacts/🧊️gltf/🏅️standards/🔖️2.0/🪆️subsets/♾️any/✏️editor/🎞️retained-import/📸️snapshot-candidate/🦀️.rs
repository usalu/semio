//! 📸️ Admits one self-contained unpublished glTF snapshot from existing typed owners.
use semio_framework_job::{
    OriginalConstructionAdmission, OriginalConstructionDemand, OriginalSourceBinding,
    OriginalTurnFailure, StepContext, admit_original_construction_settled,
};
use semio_framework_value::{
    RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind,
    retirement::controlled::ControlledRetirement,
};
use semio_framework_value_control_contract::allocation::backing::allocate_exact_string;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::{
    snapshot::{GltfDocument, GltfSourceForm},
    snapshot_root::{GltfSnapshot, STDIO_GLTF_DOCUMENT_SCHEMA},
};
use std::mem::size_of;

/// 🧳️ Holds the accepted resource graph through original construction and later native publication.
pub(super) struct SnapshotCandidate {
    admission: OriginalConstructionAdmission,
    output: ControlledRetirement<GltfSnapshot>,
    binding: Option<OriginalSourceBinding>,
    version_at: usize,
    version_checked: bool,
    ready: bool,
    closing: bool,
}

impl Default for SnapshotCandidate {
    fn default() -> Self {
        Self {
            admission: Default::default(),
            output: ControlledRetirement::empty(),
            binding: None,
            version_at: 0,
            version_checked: false,
            ready: false,
            closing: false,
        }
    }
}

impl SnapshotCandidate {
    pub(super) fn started(&self) -> bool { self.binding.is_some() }

    /// 💳️ Validates asset version presence with bounded original Work before snapshot admission.
    fn validate_version(&mut self, version: &str, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let demand = RetainedCloneProgress {
            copied_items: 1,
            copied_bytes: size_of::<usize>() + size_of::<bool>(),
            ..Default::default()
        };
        if cx.retained_grant().maximum_depth == 0 || !demand.fits(cx.retained_grant()) {
            return Ok(false);
        }
        let suffix = version.get(self.version_at..).ok_or_else(|| ValueError::invariant("glTF asset version source changed"))?;
        let limit = cx.fuel_remaining().min(1024);
        let mut scanned = 0;
        let mut position = self.version_at;
        let mut present = false;
        for character in suffix.chars().take(limit as usize) {
            scanned += 1;
            position += character.len_utf8();
            if !character.is_whitespace() {
                present = true;
                break;
            }
        }
        cx.consume_fuel(scanned);
        cx.consume_retained(demand)?;
        self.version_at = position;
        self.version_checked = present;
        if !present && position == version.len() {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "glTF asset.version is empty").into());
        }
        Ok(present)
    }

    /// 🤝️ Moves the document and exact resource directory into the snapshot only under paid admission.
    pub(super) fn advance(
        &mut self,
        document: &mut Option<GltfDocument>,
        buffers: &mut Option<Vec<Vec<u8>>>,
        form: GltfSourceForm,
        omitted_opaque_glb_chunks: bool,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?;
        if self.closing || self.binding.is_some_and(|binding| !binding.matches(cx)) {
            return Err(ValueError::invariant("glTF snapshot candidate caller changed").into());
        }
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 {
            return Ok(false);
        }
        if self.ready {
            return Ok(true);
        }
        if self.binding.is_none() {
            let demand = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<OriginalSourceBinding>>(), ..Default::default() };
            if cx.retained_grant().maximum_depth == 0 || !demand.fits(cx.retained_grant()) {
                return Ok(false);
            }
            cx.consume_fuel(1);
            cx.consume_retained(demand)?;
            self.binding = Some(OriginalSourceBinding::borrow(cx));
            return Ok(false);
        }
        if !self.version_checked {
            let source = document.as_ref().ok_or_else(|| ValueError::invariant("glTF candidate document is absent"))?;
            self.validate_version(&source.asset.version, cx)?;
            return Ok(false);
        }
        let output = self.output.original_slot_mut().ok_or_else(|| ValueError::invariant("glTF candidate output is closing"))?;
        let copy = size_of::<GltfSnapshot>() + size_of::<Option<GltfDocument>>() + size_of::<Option<Vec<Vec<u8>>>>();
        let capacity = STDIO_GLTF_DOCUMENT_SCHEMA.len();
        self.ready = admit_original_construction_settled(
            cx, &mut self.admission, output,
            OriginalConstructionDemand { items: 1, copy_bytes: copy, capacity_bytes: capacity, release_bytes: 0, depth: 1 },
            1,
            |_, actual| {
                let result = (|| {
                    if document.as_ref().zip(buffers.as_ref()).is_none_or(|(document, buffers)| document.buffers.len() != buffers.len()) {
                        return Err(ValueError::invariant("glTF document and resource directory disagree"));
                    }
                    *actual = Some(0);
                    let mut schema = allocate_exact_string(capacity)?;
                    *actual = Some(capacity);
                    schema.push_str(STDIO_GLTF_DOCUMENT_SCHEMA);
                    let snapshot = GltfSnapshot {
                        schema,
                        document: document.take().expect("confirmed original document"),
                        buffers: buffers.take().expect("confirmed original resources"),
                        source_form: form,
                     omitted_opaque_glb_chunks };
                    Ok((snapshot, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() }))
                })();
                RetainedWorkOutcome { result, work: 1 }
            },
        )?;
        Ok(self.ready)
    }

    pub(super) fn output(&self) -> Option<&GltfSnapshot> {
        if self.closing || !self.ready { None } else { self.output.original() }
    }

    /// 🤝️ Lends the confirmed snapshot to its same-source canonical exporter.
    pub(super) fn publication_slot(&mut self, cx: &StepContext<'_>) -> Option<&mut Option<GltfSnapshot>> {
        if self.closing || !self.ready || !self.binding.is_some_and(|binding| binding.matches(cx)) {
            return None;
        }
        self.output.original_slot_mut()
    }

    pub(super) fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.admission.terminal_is_empty() { Ok(self.admission.close_demand()) } else { self.output.selected_demand(body) }
    }

    pub(super) fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.binding.is_some_and(|binding| !binding.matches(cx)) {
            return Err(ValueError::invariant("glTF candidate retirement caller changed").into());
        }
        self.closing = true;
        if !self.admission.terminal_is_empty() {
            self.admission.close_step(cx)?;
            return Ok(false);
        }
        super::retirement::step(&mut self.output, cx)
    }

    pub(super) fn empty(&self) -> bool { self.admission.terminal_is_empty() && self.output.terminal_is_empty() }
}
