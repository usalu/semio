import fs from "node:fs";
const edits = [
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs",
    "a": "pub use semio_os_kernel::io;",
    "b": "pub use semio_os_kernel::{io, MediaExportSelector};"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs",
    "a": "    ArtifactMediaExportCompletion,\n    ArtifactMediaExportCredit,",
    "b": "    ArtifactMediaAttachmentMetadata,\n    ArtifactMediaExportCompletion,\n    ArtifactMediaExportCredit,"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🦀️.rs",
    "a": "/// 🎞️ Segmented structured media returned by an interactive export without a terminal String.",
    "b": "/// 📎️ Identifies the selected source and download name of one segmented attachment.\n#[derive(Clone, Debug, semio_framework_value::RetireOwned)]\npub struct ArtifactMediaAttachmentMetadata {\n    pub id: String,\n    pub canonical_revision: [u8; 32],\n    pub filename: String,\n}\n\nimpl ArtifactMediaAttachmentMetadata {\n    /// 🔗️ Identifies the retained selector and name across paid publication turns.\n    pub fn original_identity(&self) -> ((usize, usize), (usize, usize), [u8; 32]) {\n        ((self.id.as_ptr() as usize, self.id.len()), (self.filename.as_ptr() as usize, self.filename.len()), self.canonical_revision)\n    }\n\n    /// 📦️ Prepares the selected descriptor within the same retained budget as its download metadata.\n    pub fn advance_descriptor(&self, output: &mut Vec<u8>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {\n        use semio_framework_value::{ValueError, ValueRefusalKind};\n        if !self.is_valid() {\n            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, \"selected attachment descriptor exceeds its metadata bounds\").into());\n        }\n        let length = |n: usize| {\n            let low = (n & 127) as u8;\n            let high = (n >> 7) as u8;\n            ([low | if high == 0 { 0 } else { 128 }, high], if high == 0 { 1 } else { 2 })\n        };\n        let (id_prefix, id_prefix_len) = length(self.id.len());\n        let (name_prefix, name_prefix_len) = length(self.filename.len());\n        let parts: [&[u8]; 6] = [\n            &[1], &id_prefix[..id_prefix_len], self.id.as_bytes(), &self.canonical_revision,\n            &name_prefix[..name_prefix_len], self.filename.as_bytes(),\n        ];\n        let total: usize = parts.iter().map(|part| part.len()).sum();\n        if output.len() == total { return Ok(true); }\n        if output.len() > total {\n            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, \"selected attachment descriptor exceeded its original extent\").into());\n        }\n        let grant = cx.retained_grant();\n        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(false); }\n        if output.capacity() == 0 {\n            if grant.maximum_capacity_bytes < total { return Ok(false); }\n            output.try_reserve_exact(total).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, \"selected attachment descriptor allocation refused\"))?;\n            cx.consume_retained(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: output.capacity(), ..Default::default() })?;\n            cx.consume_fuel(1);\n            return Ok(false);\n        }\n        let mut offset = output.len();\n        for part in parts {\n            if offset >= part.len() {\n                offset -= part.len();\n                continue;\n            }\n            let count = (part.len() - offset).min(grant.maximum_copy_bytes / 2);\n            if count == 0 { return Ok(false); }\n            output.extend_from_slice(&part[offset..offset + count]);\n            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: count * 2, ..Default::default() })?;\n            cx.consume_fuel(1);\n            break;\n        }\n        Ok(false)\n    }\n\n    fn is_valid(&self) -> bool {\n        !self.id.is_empty() && self.id.len() <= ARTIFACT_OUTPUT_METADATA_BYTES\n            && !self.filename.is_empty() && self.filename.len() <= ARTIFACT_OUTPUT_METADATA_BYTES\n    }\n}\n\n/// 🎞️ Segmented media returned by an interactive export."
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🦀️.rs",
    "a": "    pub chunks: ArtifactOutputChunks,\n}\n\nimpl ArtifactMediaExportResult {",
    "b": "    pub chunks: ArtifactOutputChunks,\n    pub attachment: Option<ArtifactMediaAttachmentMetadata>,\n}\n\nimpl ArtifactMediaExportResult {"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🦀️.rs",
    "a": "        Ok(Self { media_type, schema, mime_type, chunks })",
    "b": "        Ok(Self { media_type, schema, mime_type, chunks, attachment: None })"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🦀️.rs",
    "a": "    pub fn into_batch_media(self) -> Result<Media, MediaError> {\n        let mut bytes",
    "b": "    /// 📎️ Publishes sealed attachment bytes with the original selected metadata.\n    pub fn attachment(metadata: ArtifactMediaAttachmentMetadata, mime_type: String, chunks: ArtifactOutputChunks) -> Self {\n        Self { media_type: MediaType { class: semio_framework::MediaClass::Data, form: semio_framework::MediaForm::Value }, schema: String::new(), mime_type, chunks, attachment: Some(metadata) }\n    }\n\n    pub fn into_batch_media(self) -> Result<Media, MediaError> {\n        if self.attachment.is_some() { return Err(MediaError::NotImplemented); }\n        let mut bytes"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🦀️.rs",
    "a": "pub struct ArtifactMediaExportPublishedStatus{pub mime_type:String,pub total_bytes:u64,pub port:String,pub schema:String,pub media_type:MediaType}",
    "b": "pub struct ArtifactMediaExportPublishedStatus{pub mime_type:String,pub total_bytes:u64,pub port:String,pub schema:String,pub media_type:MediaType,pub selected_descriptor:Option<Vec<u8>>}"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🦀️.rs",
    "a": "pub fn validate_media_export_structure(result: &ArtifactMediaExportResult, operation_chunks: &ArtifactOutputChunks, credited_bytes: usize, maximum: usize) -> Result<(), Fault> {\n    let actual_bytes",
    "b": "pub fn validate_media_export_structure(result: &ArtifactMediaExportResult, operation_chunks: &ArtifactOutputChunks, credited_bytes: usize, maximum: usize) -> Result<(), Fault> {\n    if let Some(attachment) = result.attachment.as_ref() {\n        if !attachment.is_valid() || !result.schema.is_empty() || result.mime_type.is_empty() || result.mime_type.len() > 128 {\n            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new(\"interactive-job.segmented-attachment-metadata\"), \"attachment metadata is invalid\"));\n        }\n    }\n    let actual_bytes"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎞️media/🦀️.rs",
    "a": " pub operation:semio_framework_job::Operation,pub contract:semio_framework::ToolExecutionContract,",
    "b": " pub operation:semio_framework_job::Operation,pub contract:semio_framework::ToolExecutionContract,\n pub selected_revision:Option<[u8;32]>,"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs",
    "a": "operation,contract,session:None,session_rejected:Some(worker)",
    "b": "operation,contract,selected_revision:selector_identity.map(|(_, _, revision)| revision),session:None,session_rejected:Some(worker)"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs",
    "a": "                if !matches!(semio_framework_job::validate_commit(&active.operation, live_revision, live_generation), semio_framework_job::CommitValidation::Accepted) {",
    "b": "                if !matches!(semio_framework_job::validate_commit(&active.operation, live_revision, live_generation), semio_framework_job::CommitValidation::Accepted)\n                    || active.selected_revision.is_some_and(|revision| revision != live_revision_bytes)\n                {"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs",
    "a": "                let output_bytes = match active.output_credit.validate_terminal() {",
    "b": "                if result.attachment.as_ref().map(|metadata| metadata.canonical_revision) != active.selected_revision {\n                    return self.finish_media_poll(operation_id, active, ArtifactMediaExportPoll::Failed(\"media export result lost its exact selection\".into()));\n                }\n                let output_bytes = match active.output_credit.validate_terminal() {"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/📥️media-download/🦀️.rs",
    "a": "let Some(ArtifactMediaExportPoll::Complete(result))=source.as_ref()else{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,\"download metadata donation lost its original result\").into())};",
    "b": "let Some(ArtifactMediaExportPoll::Complete(result))=source.as_ref()else{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,\"download metadata donation lost its original result\").into())};\n            let buffers=original.buffers.as_mut().ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,\"download descriptor lost its copy buffer\"))?;\n            if let Some(attachment) = result.attachment.as_ref() {\n                if !attachment.advance_descriptor(&mut buffers[4], cx)? { return Ok(false); }\n            }"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/📥️media-download/🦀️.rs",
    "a": "port,schema,media_type:result.media_type.clone()});",
    "b": "port,schema,media_type:result.media_type.clone(),selected_descriptor});"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🎞️media-commands/🦀️.rs",
    "a": "        let descriptor=semio_plugin_decl_app::MediaArtifactDescriptor{edge_id:None,port_id:Some(status.port),kind_id:None,media_type:Some(status.media_type),wire:semio_framework::MediaWireFormat::Binary{format_kind:status.schema},blob_hash:None};",
    "b": "        let descriptor = match status.selected_descriptor {\n            Some(descriptor) => descriptor,\n            None => encode_wire_serialized(&semio_plugin_decl_app::MediaArtifactDescriptor {\n                edge_id: None, port_id: Some(status.port), kind_id: None, media_type: Some(status.media_type),\n                wire: semio_framework::MediaWireFormat::Binary { format_kind: status.schema }, blob_hash: None,\n            }),\n        };"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🎞️media-commands/🦀️.rs",
    "a": "total_bytes:status.total_bytes,detail:String::new(),descriptor:encode_wire_serialized(&descriptor)",
    "b": "total_bytes:status.total_bytes,detail:String::new(),descriptor"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎞️media/⚠️turn/🧪️tests/🦀️.rs",
    "a": "into(),chunks:chunks.clone()}",
    "b": "into(),chunks:chunks.clone(),attachment:None}"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎞️media/📤️snapshot/🦀️.rs",
    "a": "mime_type:mime.into(),chunks};",
    "b": "mime_type:mime.into(),chunks,attachment:None};"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs",
    "a": "mime_type:mime,chunks}",
    "b": "mime_type:mime,chunks,attachment:None}"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎞️media/⚠️turn/🧬️schema/🔣️.json",
    "a": "          \"instance_operation_owner\",\n          \"port\",",
    "b": "          \"port\",\n          \"selector\","
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎞️media/⚠️turn/🧪️tests/🧫️fixtures/🔣️.json",
    "a": "    \"instance_operation_owner\",\n    \"port\",",
    "b": "    \"port\",\n    \"selector\","
  },
  {
    "f": "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎥️media-export-job-and-factories/🦀️.rs",
    "a": "schema,mime_type,chunks}",
    "b": "schema,mime_type,chunks,attachment:None}"
  },
  {
    "f": "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️mesh-export/🦀️.rs",
    "a": "mime_type: MIME.into(), chunks })",
    "b": "mime_type: MIME.into(), chunks, attachment: None })"
  },
  {
    "f": "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export/🦀️.rs",
    "a": "schema:first,mime_type:mime,chunks}",
    "b": "schema:first,mime_type:mime,chunks,attachment:None}"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🦀️.rs",
    "a": "    pub media_export_metadata: Option<(MediaType,String)>,",
    "b": "    pub media_export_metadata: Option<(MediaType,String)>,\n    pub selected_attachment: Option<ArtifactMediaAttachmentMetadata>,"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🦀️.rs",
    "a": "media_export_handle: None,media_export_metadata:None, notice:None",
    "b": "media_export_handle: None,media_export_metadata:None, selected_attachment:None, notice:None"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🦀️.rs",
    "a": "media_export_metadata:Some((result.media_type,result.schema)),notice:None",
    "b": "media_export_metadata:Some((result.media_type,result.schema)),selected_attachment:result.attachment,notice:None"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎞️media/🦀️.rs",
    "a": "pub schema_identity:(usize,usize),pub port_identity:(usize,usize),pub chunks_identity:usize,",
    "b": "pub schema_identity:(usize,usize),pub port_identity:(usize,usize),pub chunks_identity:usize,\n pub attachment_identity:Option<((usize,usize),(usize,usize),[u8;32])>,"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎞️media/🦀️.rs",
    "a": "[Vec<u8>;4]>>,pub buffers_close:std::mem::ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<[Vec<u8>;4]>>>",
    "b": "[Vec<u8>;5]>>,pub buffers_close:std::mem::ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<[Vec<u8>;5]>>>"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/📥️media-download/🦀️.rs",
    "a": "chunks_identity:result.chunks.original_identity(),coordinates:",
    "b": "chunks_identity:result.chunks.original_identity(),attachment_identity:result.attachment.as_ref().map(|metadata| metadata.original_identity()),coordinates:"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/📥️media-download/🦀️.rs",
    "a": "if original.chunks_identity!=result.chunks.original_identity(){",
    "b": "if original.chunks_identity!=result.chunks.original_identity() || original.attachment_identity != result.attachment.as_ref().map(|metadata| metadata.original_identity()) {"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/📥️media-download/🦀️.rs",
    "a": "*status=Some(semio_plugin_decl_media::ArtifactMediaExportPublishedStatus{mime_type,total_bytes,port,schema,media_type:result.media_type.clone(),selected_descriptor})",
    "b": "let selected_descriptor = result.attachment.as_ref().map(|_| std::mem::take(&mut buffers[4]));*status=Some(semio_plugin_decl_media::ArtifactMediaExportPublishedStatus{mime_type,total_bytes,port,schema,media_type:result.media_type.clone(),selected_descriptor})"
  },
  {
    "f": "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export-tool-job/🧵️retained/🦀️.rs",
    "a": "media_export_metadata:None, notice:None",
    "b": "media_export_metadata:None, selected_attachment:None, notice:None"
  },
  {
    "f": "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️step-output/🦀️.rs",
    "a": "media_export_metadata: None , notice:None",
    "b": "media_export_metadata: None, selected_attachment: None, notice: None"
  },
  {
    "f": "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export/🦀️.rs",
    "a": "media_export_metadata:None, notice:None",
    "b": "media_export_metadata:None, selected_attachment:None, notice:None"
  },
  {
    "f": "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export/🧪️tests/🦀️.rs",
    "a": "media_export_metadata:None, notice:None",
    "b": "media_export_metadata:None, selected_attachment:None, notice:None"
  }
];
const files = new Map();
const errors = [];
for (const { f, a, b } of edits) {
  const source = files.get(f) ?? fs.readFileSync(f, "utf8");
  const first = source.indexOf(a);
  if (first < 0 || source.indexOf(a, first + a.length) >= 0) {
    errors.push(f + " " + a.slice(0, 100));
    continue;
  }
  files.set(f, source.slice(0, first) + b + source.slice(first + a.length));
}
if (errors.length) throw Error(errors.join("\n"));
if (process.argv.includes("--apply")) for (const [file, contents] of files) fs.writeFileSync(file, contents);
console.log(`${edits.length} anchors across ${files.size} files`);
