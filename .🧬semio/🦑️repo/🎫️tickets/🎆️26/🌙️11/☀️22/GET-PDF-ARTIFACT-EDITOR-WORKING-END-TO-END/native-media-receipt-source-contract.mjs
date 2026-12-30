// 🧪️ Source contract for detached WGPU media receipt staging.
import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
const script = await readFile(new URL('./NATIVE-MEDIA-RECEIPT-ANCHORS.mjs', import.meta.url), 'utf8');
const changes = JSON.parse(script.match(/const changes = ([\s\S]*?);\nlet source/)[1]);
const file = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🎛️handle-doors/🦀️.rs";
let source = await readFile(file, 'utf8');
for (const [before, after] of changes) {
  assert.equal(source.split(before).length, 2);
  source = source.replace(before, after);
}
const selector = source.slice(source.indexOf('fn export_frame('), source.indexOf('/// 🚀️ `submitMediaExport`'));
for (const variant of ['MediaExportSubmitted', 'MediaExportStatus', 'MediaExportChunk', 'Done']) assert.match(selector, new RegExp('AppFrame::' + variant));
assert.match(selector, /\*in_reply_to == seq/);
assert.match(selector, /\(Some\(frame\), None\)/);
assert.match(selector, /_ => false/);
assert.match(selector, /refused\(&frames, seq\)/);
const submit = source.slice(source.indexOf('pub async fn submit_media_export('), source.indexOf('/// ⏱️ `pollMediaExport`'));
for (const predicate of ['in_reply_to == seq', 'handle.app_instance_id == instance', 'handle.parent_document_id == parent_document_id', 'handle.base_revision == revision']) assert.ok(submit.includes(predicate), predicate);
for (const [start, end] of [['pub async fn poll_media_export(', '/// 🛑️'], ['pub async fn take_media_export_chunk(', '/// 🎬️']]) {
  const body = source.slice(source.indexOf(start), source.indexOf(end, source.indexOf(start)));
  for (const predicate of ['handle.app_instance_id != instance', 'in_reply_to == seq', 'returned == *handle']) assert.ok(body.includes(predicate), start + predicate);
}
const cancel = source.slice(source.indexOf('pub async fn cancel_media_export('), source.indexOf('/// 📥️ `takeMediaExportChunk`'));
for (const predicate of ['handle.app_instance_id != instance', 'AppFrame::Done { in_reply_to } if in_reply_to == seq']) assert.ok(cancel.includes(predicate), predicate);
console.log('PASS: detached native receipt source contract');
