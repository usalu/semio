//! 📚️ Drives one archive from original-source admission through its exact selected JSON member.
use super::{Files, root_wire::ResourceSlot, PackageIntakeStage as Stage, SourcePackage, StableSource, invalid};
use super::super::PackageCollection;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind, retirement::controlled::ControlledRetirement};
use std::ops::Range;
use crate::standards::v2_0::subsets::any::{io::import::GlbChunkRanges, schema::snapshot::{GltfDocument, GltfSourceForm}};

/// 🧳️ Holds a ZIP archive package while the consumer borrows its stable selected wire.
pub struct SourceArchive {
    original: Option<PackageCollection>,
    package: SourcePackage,
}
impl Default for SourceArchive {
    fn default() -> Self {
        Self { original: Some(PackageCollection::default()), package: SourcePackage::default() }
    }
}

impl SourceArchive {
    /// ⏭️ Advances one original archive action and returns the selected member only once its snapshot is usable.
    pub fn select(
        &mut self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<Option<usize>, OriginalTurnFailure> {
        if cx.is_cancelled() || cx.should_yield() { return Ok(None); }
        let package = &mut self.package;
        if package.collection.is_none() || !package.admission.terminal_is_empty() {
            package.admit(source, archive, &mut self.original, cx)?;
        } else if package.handed_off {
            return match package.select_root(source, archive, cx)? {
                Some(Some(member)) => Ok(Some(member)),
                Some(None) => Err(no_document().into()),
                None => Ok(None),
            };
        } else if package.archive_finished {
            package.handoff_snapshot(source, archive, cx)?;
        } else {
            self.advance_collection(source, archive, cx)?;
        }
        Ok(None)
    }

    fn advance_collection(
        &mut self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<(), OriginalTurnFailure> {
        let package = &mut self.package;
        if !package.envelope.confirmed() {
            package.preflight(source, archive, cx)?;
            return Ok(());
        }
        let stage = package.envelope.cursor.as_ref().ok_or_else(|| invalid("archive cursor is absent"))?.intake.stage();
        if package.committed || stage == Stage::Done && package.continuing {
            package.next_archive(source, archive, cx)?;
            return Ok(());
        }
        match stage {
            Stage::Local | Stage::DecoderAdmission => { package.local(source, archive, cx)?; }
            Stage::Decode | Stage::CloseEntry => { package.verify_member(source, archive, cx)?; }
            Stage::MemberReady => { package.commit_verified(source, archive, cx)?; }
            Stage::Done => { package.complete_archive(source, archive, cx)?; }
            _ => { package.candidate(source, archive, cx)?; }
        }
        Ok(())
    }

    /// 📐️ Reads the selected member's exact extent before scanning its JSON or GLB layout.
    pub fn member_len(
        &self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<Option<usize>, OriginalTurnFailure> {
        self.package.root_member_len(source, archive, cx)
    }

    /// 🧪️ Classifies the selected original member by its binary magic prefix.
    pub fn root_format(
        &mut self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<Option<GltfSourceForm>, OriginalTurnFailure> {
        self.package.selected_root_format(source, archive, cx)
    }

    /// 🧭️ Scans the exact selected GLB and records the validated ranges before JSON copying.
    pub fn glb_layout(
        &mut self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<Option<GlbChunkRanges>, OriginalTurnFailure> {
        self.package.root_glb_layout(source, archive, cx)
    }

    /// 🧾️ Starts one stable wire for the selected member's validated JSON extent.
    pub fn begin_wire(
        &mut self, source: &StableSource<Files>, archive: usize, json: Range<usize>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.package.begin_root_wire(source, archive, json, cx)
    }

    /// ⏩️ Receives the complete wire by bounded page turns.
    pub fn advance_wire(
        &mut self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.package.advance_root_wire(source, archive, cx)
    }

    /// 📁️ Reads the selected root's original directory through the package index.
    pub fn prepare_directory(
        &mut self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.package.prepare_root_directory(source, archive, cx)
    }

    /// 🗺️ Lends the normalized directory without its trailing slash. Root-level documents lend an empty slice.
    pub fn directory<'a>(
        &'a self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<Option<&'a [u8]>, OriginalTurnFailure> {
        self.package.root_directory(source, archive, cx)
    }

    /// 🧭️ Resolves one immutable normalized package path to its member ordinal.
    pub fn find_path(
        &mut self, source: &StableSource<Files>, archive: usize, key: &[u8], cx: &mut StepContext<'_>,
    ) -> Result<Option<Option<usize>>, OriginalTurnFailure> {
        self.package.find_resource(source, archive, key, cx)
    }

    /// 🗝️ Resolves a typed buffer's external URI relative to the selected original archive directory.
    pub fn find_buffer(
        &mut self, source: &StableSource<Files>, archive: usize, document: &GltfDocument, ordinal: usize,
        cx: &mut StepContext<'_>,
    ) -> Result<Option<Option<usize>>, OriginalTurnFailure> {
        self.package.find_original_resource(source, archive, document, ResourceSlot::Buffer(ordinal), cx)
    }

    /// 🖼️ Resolves the external address of one image relative to the selected archive document.
    pub fn find_image(
        &mut self, source: &StableSource<Files>, archive: usize, document: &GltfDocument, ordinal: usize,
        cx: &mut StepContext<'_>,
    ) -> Result<Option<Option<usize>>, OriginalTurnFailure> {
        self.package.find_original_resource(source, archive, document, ResourceSlot::Image(ordinal), cx)
    }

    /// 🪣️ Delivers one confirmed external member through bounded copying into its controlled receiver.
    pub fn advance_buffer(
        &mut self, source: &StableSource<Files>, archive: usize, document: &GltfDocument, ordinal: usize,
        maximum_capacity_bytes: usize, output: &mut ControlledRetirement<Vec<u8>>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.package.advance_original_buffer(source, archive, document, ordinal, maximum_capacity_bytes, output, cx)
    }

    /// 📭️ Returns the consumed typed lookup so another external buffer can obtain its own key.
    pub fn finish_buffer(
        &mut self, source: &StableSource<Files>, archive: usize, document: &GltfDocument, ordinal: usize,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.package.finish_original_resource(source, archive, document, ResourceSlot::Buffer(ordinal), cx)
    }

    /// 🎨️ Encodes the confirmed original image directly from its archive pages into an owned data URI.
    pub fn advance_image(
        &mut self, source: &StableSource<Files>, archive: usize, document: &GltfDocument, ordinal: usize,
        maximum_encoded_bytes: usize, output: &mut ControlledRetirement<String>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.package.advance_original_image(source, archive, document, ordinal, maximum_encoded_bytes, output, cx)
    }

    /// 📭️ Returns the consumed typed image lookup before another resource is admitted.
    pub fn finish_image(
        &mut self, source: &StableSource<Files>, archive: usize, document: &GltfDocument, ordinal: usize,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.package.finish_original_resource(source, archive, document, ResourceSlot::Image(ordinal), cx)
    }

    /// 🧱️ Starts copying the typed document's declared original BIN byte length.
    pub fn begin_bin(
        &mut self, source: &StableSource<Files>, archive: usize, byte_length: usize, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.package.begin_root_bin(source, archive, byte_length, cx)
    }

    /// 🫴️ Transfers the copied BIN allocation to its controlled receiver once every span is paid.
    pub fn advance_bin(
        &mut self, source: &StableSource<Files>, archive: usize, output: &mut ControlledRetirement<Vec<u8>>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.package.advance_root_bin(source, archive, output, cx)
    }

    /// 📖️ Borrows the same completed byte extent while the caller owns the archive and its wire.
    pub fn wire<'a>(
        &'a self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<Option<&'a [u8]>, OriginalTurnFailure> {
        self.package.root_wire(source, archive, cx)
    }

    /// 📏️ Quotes the next selected archive retirement action for the host's original grant.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.package.close_demands(body)
    }

    /// ♻️ Returns the owned archive, after the consumer has finished with the stable wire.
    pub fn close(
        &mut self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.package.close(source, archive, cx)
    }

    pub fn empty(&self) -> bool { self.package.empty() }
}

fn no_document() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "the archive has no glTF document")
}

#[path = "source-set.rs"]
mod source_set;
pub use source_set::SourceArchiveSet;
