// 🪪️ Stages exact native media-export receipt validation independently.
import { readFile, writeFile } from 'node:fs/promises';
const file = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🎛️handle-doors/🦀️.rs";
const changes = [
  [
    "    frames.into_iter().next().ok_or_else(|| ProgramFault::from(format!(\"plugin sent no media export answer for seq {seq}\")))",
    "    let mut replies = frames.into_iter().filter(|frame| match frame {\n        AppFrame::MediaExportSubmitted { in_reply_to, .. } | AppFrame::MediaExportStatus { in_reply_to, .. } | AppFrame::MediaExportChunk { in_reply_to, .. } | AppFrame::Done { in_reply_to } => *in_reply_to == seq,\n        _ => false,\n    });\n    match (replies.next(), replies.next()) {\n        (Some(frame), None) => Ok(frame),\n        _ => Err(format!(\"plugin sent an invalid media export reply count for seq {seq}\").into()),\n    }"
  ],
  [
    "        AppFrame::MediaExportSubmitted { handle, .. } => Ok(handle),",
    "        AppFrame::MediaExportSubmitted { in_reply_to, handle } if in_reply_to == seq && handle.app_instance_id == instance && handle.parent_document_id == parent_document_id && handle.base_revision == revision => Ok(handle),"
  ],
  [
    "        AppFrame::MediaExportStatus { handle, state, applied_progress, checkpoint_available, mime_type, total_bytes, detail, descriptor, .. } => {",
    "        AppFrame::MediaExportStatus { in_reply_to, handle: returned, state, applied_progress, checkpoint_available, mime_type, total_bytes, detail, descriptor } if in_reply_to == seq && returned == *handle && handle.app_instance_id == instance => {\n            let handle = returned;"
  ],
  [
    "    export_frame(exchange(client, instance, vec![AppCommand::CancelMediaExport { seq, handle: handle.clone() }]).await?.frames, seq).map(|_| ())",
    "    if handle.app_instance_id != instance { return Err(\"invalid media export cancellation owner\".into()); }\n    match export_frame(exchange(client, instance, vec![AppCommand::CancelMediaExport { seq, handle: handle.clone() }]).await?.frames, seq)? {\n        AppFrame::Done { in_reply_to } if in_reply_to == seq => Ok(()),\n        _ => Err(\"invalid media export cancellation result\".into()),\n    }"
  ],
  [
    "        AppFrame::MediaExportChunk { handle, data, terminal, .. } => Ok(ProgramMediaExportChunk { handle, data, terminal }),",
    "        AppFrame::MediaExportChunk { in_reply_to, handle: returned, data, terminal } if in_reply_to == seq && returned == *handle && handle.app_instance_id == instance => Ok(ProgramMediaExportChunk { handle: returned, data, terminal }),"
  ],
  [
    "    let seq = next_seq();\n    match export_frame(exchange(client, instance, vec![AppCommand::PollMediaExport",
    "    if handle.app_instance_id != instance { return Err(\"invalid media export poll owner\".into()); }\n    let seq = next_seq();\n    match export_frame(exchange(client, instance, vec![AppCommand::PollMediaExport"
  ],
  [
    "    let seq = next_seq();\n    match export_frame(exchange(client, instance, vec![AppCommand::TakeMediaExportChunk",
    "    if handle.app_instance_id != instance { return Err(\"invalid media export page owner\".into()); }\n    let seq = next_seq();\n    match export_frame(exchange(client, instance, vec![AppCommand::TakeMediaExportChunk"
  ]
];
let source = await readFile(file, 'utf8');
for (const [before, after] of changes) {
  if (source.split(before).length !== 2) throw Error('receipt anchor is not unique: ' + before.slice(0, 80));
  source = source.replace(before, after);
}
if (process.argv.includes('--apply')) await writeFile(file, source);
else console.log('validated ' + changes.length + ' native receipt anchors; no source changed');
