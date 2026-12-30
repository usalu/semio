import fs from "node:fs";
import path from "node:path";

const base = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const edits = [
  {
    "f": "⚛️reactor/🏃️runtime/🧰️ops/🎞️media/🦀️.rs",
    "a": "checkpoint_id:Option<&str>,receiver:",
    "b": "checkpoint_id:Option<&str>,selector:Option<&protocol::MediaExportSelector>,receiver:"
  },
  {
    "f": "⚛️reactor/🏃️runtime/🧰️ops/🎞️media/🦀️.rs",
    "a": "expected_base_revision,checkpoint_id,receiver,cx)",
    "b": "expected_base_revision,checkpoint_id,selector,receiver,cx)"
  },
  {
    "f": "⚛️reactor/🔌️app/🦀️.rs",
    "a": "_checkpoint_id:Option<&str>,_receiver:",
    "b": "_checkpoint_id:Option<&str>,_selector:Option<&protocol::MediaExportSelector>,_receiver:"
  },
  {
    "f": "🧵️instance/🔌️plugin-app-impl/🦀️.rs",
    "a": "checkpoint_id:Option<&str>,receiver:",
    "b": "checkpoint_id:Option<&str>,selector:Option<&protocol::MediaExportSelector>,receiver:"
  },
  {
    "f": "🧵️instance/🔌️plugin-app-impl/🦀️.rs",
    "a": "expected_base_revision, checkpoint_id, receiver, cx)",
    "b": "expected_base_revision, checkpoint_id, selector, receiver, cx)"
  },
  {
    "f": "⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs",
    "a": "(&str,&str,u64,Option<&str>,&mut Option<ArtifactMediaExportHandle>)",
    "b": "(&str,&str,u64,Option<&str>,Option<&protocol::MediaExportSelector>,&mut Option<ArtifactMediaExportHandle>)"
  },
  {
    "f": "⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs",
    "a": "expected_base_revision,checkpoint_id,..})=>Ok((port,expected_parent_document_id,*expected_base_revision,checkpoint_id.as_deref(),&mut self.media_submission))",
    "b": "expected_base_revision,checkpoint_id,selector,..})=>Ok((port,expected_parent_document_id,*expected_base_revision,checkpoint_id.as_deref(),selector.as_ref(),&mut self.media_submission))"
  },
  {
    "f": "⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs",
    "a": "(port,parent,revision,checkpoint,receiver)=owner.media_submission_parts()",
    "b": "(port,parent,revision,checkpoint,selector,receiver)=owner.media_submission_parts()"
  },
  {
    "f": "⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs",
    "a": "instance_id,port,parent,revision,checkpoint,receiver,cx)",
    "b": "instance_id,port,parent,revision,checkpoint,selector,receiver,cx)"
  },
  {
    "f": "🧵️instance/🔌️plugin-app-impl/🎞️media-transfer/🦀️.rs",
    "a": "port, None, app_instance_id, Some(receiver)",
    "b": "port, None, None, app_instance_id, Some(receiver)"
  },
  {
    "f": "🧵️instance/🔌️plugin-app-impl/🎞️media-transfer/🦀️.rs",
    "a": "checkpoint_id:Option<&str>,receiver:",
    "b": "checkpoint_id:Option<&str>,selector:Option<&protocol::MediaExportSelector>,receiver:"
  },
  {
    "f": "🧵️instance/🔌️plugin-app-impl/🎞️media-transfer/🦀️.rs",
    "a": "        if parent_document_id!=expected_parent_document_id||base_revision!=expected_base_revision{",
    "b": "        let selected_revision_is_stale = match selector {\n            Some(protocol::MediaExportSelector::Attachment { canonical_revision, .. }) => *canonical_revision != content_revision,\n            None => false,\n        };\n        if parent_document_id!=expected_parent_document_id||base_revision!=expected_base_revision||selected_revision_is_stale{"
  },
  {
    "f": "🧵️instance/🔌️plugin-app-impl/🎞️media-transfer/🦀️.rs",
    "a": "port, checkpoint_id, app_instance_id, Some(receiver)",
    "b": "port, checkpoint_id, selector, app_instance_id, Some(receiver)"
  },
  {
    "f": "🧵️instance/🪢️members/📥️staging/🎞️media-transfer/🦀️.rs",
    "a": "port, None, instance, None, cx)",
    "b": "port, None, None, instance, None, cx)"
  },
  {
    "f": "🧵️instance/📄️docs/📥️staging/🧵️instance-root/🦀️.rs",
    "a": "pub checkpoint_identity:Option<(usize,usize)>,",
    "b": "pub checkpoint_identity:Option<(usize,usize)>,\n pub selector_identity:Option<(usize,usize,[u8;32])>,"
  },
  {
    "f": "🧵️instance/📄️docs/📥️staging/🧵️instance-root/🦀️.rs",
    "a": "[Vec<u8>;7]>>,pub(crate) metadata_stage:usize,pub metadata_close:ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<[Vec<u8>;7]>>>",
    "b": "[Vec<u8>;8]>>,pub(crate) metadata_stage:usize,pub metadata_close:ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<[Vec<u8>;8]>>>"
  },
  {
    "f": "🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs",
    "a": "checkpoint_id:Option<&str>,app_instance_id:u32,receiver:",
    "b": "checkpoint_id:Option<&str>,selector:Option<&protocol::MediaExportSelector>,app_instance_id:u32,receiver:"
  },
  {
    "f": "🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs",
    "a": "checkpoint_id:Option<&str>,app_instance_id:u32,mut receiver:",
    "b": "checkpoint_id:Option<&str>,selector:Option<&protocol::MediaExportSelector>,app_instance_id:u32,mut receiver:"
  },
  {
    "f": "🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs",
    "a": "port, checkpoint_id, app_instance_id, receiver, cx)",
    "b": "port, checkpoint_id, selector, app_instance_id, receiver, cx)"
  },
  {
    "f": "🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs",
    "a": "        let checkpoint_identity=checkpoint_id.map(|id|(id.as_ptr()as usize,id.len()));",
    "b": "        if selector.is_some() != A::requires_media_export_selection(port) || (selector.is_some() && checkpoint_id.is_some()) {\n            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,\"media export selection does not match the output port\").into());\n        }\n        let attachment = selector.map(|protocol::MediaExportSelector::Attachment { id, canonical_revision }| (id.as_str(), *canonical_revision));\n        let selector_identity = attachment.map(|(id, revision)| (id.as_ptr() as usize, id.len(), revision));\n        let checkpoint_identity=checkpoint_id.map(|id|(id.as_ptr()as usize,id.len()));"
  },
  {
    "f": "🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs",
    "a": "||original.checkpoint_identity!=checkpoint_identity||original.key.app_instance_id",
    "b": "||original.checkpoint_identity!=checkpoint_identity||original.selector_identity!=selector_identity||original.key.app_instance_id"
  },
  {
    "f": "🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs",
    "a": "checkpoint_identity,canonical_revision:revision,metadata:",
    "b": "checkpoint_identity,selector_identity,canonical_revision:revision,metadata:"
  },
  {
    "f": "🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs",
    "a": "            if original.metadata_stage<7{\n                let index=original.metadata_stage;let input=match index{0=>id.as_bytes(),1|3|5|6=>stores.store.envelope().id.as_bytes(),2|4=>port.as_bytes(),_=>unreachable!()};let output=&mut original.metadata.as_mut().unwrap()[index];",
    "b": "            if original.metadata_stage < 7 + usize::from(attachment.is_some()) {\n                let index = original.metadata_stage;\n                let input = match index {\n                    0 => id.as_bytes(),\n                    1 | 3 | 5 | 6 => stores.store.envelope().id.as_bytes(),\n                    2 | 4 => port.as_bytes(),\n                    7 => attachment.expect(\"selected media has an attachment identity\").0.as_bytes(),\n                    _ => unreachable!(),\n                };\n                let output = &mut original.metadata.as_mut().unwrap()[index];"
  },
  {
    "f": "🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs",
    "a": "let operation=semio_framework_job::Operation::new(original.key.operation_id,original.key.base_revision,original.key.generation,original.key.operation_id.0^original.key.base_revision.0);\n            let completion=",
    "b": "let selector = attachment.map(|(_, canonical_revision)| protocol::MediaExportSelector::Attachment { id: text(std::mem::take(&mut fields[7])), canonical_revision });\n            let operation=semio_framework_job::Operation::new(original.key.operation_id,original.key.base_revision,original.key.generation,original.key.operation_id.0^original.key.base_revision.0);\n            let completion="
  },
  {
    "f": "🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs",
    "a": "port:request_port,output_credit,output_chunks,completion}",
    "b": "port:request_port,selector,output_credit,output_chunks,completion}"
  },
  {
    "f": "📜️declaration/🧩️app/🛬️lifted/🎬️media-export/🦀️.rs",
    "a": "    pub port: String,\n    pub output_credit:",
    "b": "    pub port: String,\n    pub selector: Option<protocol::MediaExportSelector>,\n    pub output_credit:"
  },
  {
    "f": "📜️declaration/🧩️app/🛬️lifted/🎬️media-export/🦀️.rs",
    "a": "metadata:std::mem::ManuallyDrop<Option<(String,String,String)>>,metadata_close:std::mem::ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<(String,String,String)>>>,",
    "b": "metadata:std::mem::ManuallyDrop<Option<((String,String,String),Option<String>)>>,metadata_close:std::mem::ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<((String,String,String),Option<String>)>>>,"
  },
  {
    "f": "📜️declaration/🧩️app/🛬️lifted/🎬️media-export/🦀️.rs",
    "a": "Some((source.tool_id,source.parent_document_id,source.port))",
    "b": "Some(((source.tool_id,source.parent_document_id,source.port),source.selector.map(|semio_os_kernel::MediaExportSelector::Attachment { id, .. }| id)))"
  },
  {
    "f": "📜️declaration/🧩️app/🛬️lifted/🎬️media-export/♻️retirement/🦀️.rs",
    "a": "metadata:std::mem::ManuallyDrop<Option<(String,String,String)>>,metadata_close:std::mem::ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<(String,String,String)>>>,",
    "b": "metadata:std::mem::ManuallyDrop<Option<((String,String,String),Option<String>)>>,metadata_close:std::mem::ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<((String,String,String),Option<String>)>>>,"
  },
  {
    "f": "📜️declaration/🧩️app/🛬️lifted/🎬️media-export/♻️retirement/🦀️.rs",
    "a": "Some((source.tool_id,source.parent_document_id,source.port))",
    "b": "Some(((source.tool_id,source.parent_document_id,source.port),source.selector.map(|semio_os_kernel::MediaExportSelector::Attachment { id, .. }| id)))"
  },
  {
    "f": "📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs",
    "a": "    fn build_media_export_job(",
    "b": "    fn requires_media_export_selection(_port: &str) -> bool { false }\n\n    fn build_media_export_job("
  },
  {
    "f": "📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs",
    "a": "    fn build_media_export_job(",
    "b": "    fn requires_media_export_selection(_port: &str) -> bool { false }\n\n    fn build_media_export_job("
  },
  {
    "f": "📜️declaration/🪟️surface/👁️artifact-viewer-trait/🦀️.rs",
    "a": "    fn build_media_export_job(",
    "b": "    fn requires_media_export_selection(_port: &str) -> bool { false }\n\n    fn build_media_export_job("
  },
  {
    "f": "📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs",
    "a": "    fn build_media_export_job(",
    "b": "    fn requires_media_export_selection(port: &str) -> bool { E::requires_media_export_selection(port) }\n\n    fn build_media_export_job("
  },
  {
    "f": "📜️declaration/🪟️surface/📖️viewer-app/🦀️.rs",
    "a": "    fn build_media_export_job(",
    "b": "    fn requires_media_export_selection(port: &str) -> bool { V::requires_media_export_selection(port) }\n\n    fn build_media_export_job("
  }
];
const files = new Map();
const errors = [];
for (const { f, a, b } of edits) {
  const target = path.join(base, f);
  const source = files.get(target) ?? fs.readFileSync(target, "utf8");
  const first = source.indexOf(a);
  if (first < 0 || source.indexOf(a, first + a.length) >= 0) {
    errors.push(f + " " + a.slice(0, 100));
    continue;
  }
  files.set(target, source.slice(0, first) + b + source.slice(first + a.length));
}
if (errors.length) throw Error(errors.join("\n"));
if (process.argv.includes("--apply")) for (const [file, contents] of files) fs.writeFileSync(file, contents);
console.log(`${edits.length} anchors across ${files.size} files`);
