/** 📂️ Checks funded Original picker destinations against independent order and validity rules. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const { findIndex, get } = require("lodash");
const Ajv = require("ajv").default;
const root = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const framework = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const read = (root, path) => readFile(join(root, path), "utf8");
const [law, issue, receive, worker, mode, staging, asyncProducer] = await Promise.all([
  read(root, "📂️image-picker/📍️destinations.json").then(JSON.parse),
  read(root, "📂️image-picker/🦀️.rs"),
  read(root, "🎞️reserved-import-job/📎️committed-image.rs"),
  read(root, "🎞️reserved-import-job/⚙️work/🦀️.rs"),
  read(root, "🎞️reserved-import-job/🦀️.rs"),
  read(framework, "🧵️instance/🖼️render/📥️staging/🏷️reserved-jobs/🦀️.rs"),
  read(framework, "🧵️instance/📨️dispatch/📥️staging/🎟️producers/🦀️.rs"),
]);
const ajv = new Ajv();
const validForm = ajv.compile({
  type: "array", minItems: 8, maxItems: 8,
  items: [{ type: "integer", minimum: 1 }, { type: "integer", minimum: 0 }, ...Array.from({ length: 6 }, () => ({ const: 0 }))],
  additionalItems: false,
});
const editable = { visible: true, locked: false };
function readTarget(pages, target) {
  if (!validForm(target)) return null;
  const [pageOrdinal, layerOrdinal] = target;
  const page = get(pages, pageOrdinal - 1);
  if (!page) return null;
  if (!layerOrdinal) return page.layers.length ? null : { page: page.id, layer: "layer-1", create: true };
  const layer = get(page.layers, layerOrdinal - 1);
  return layer?.visible && !layer.locked ? { page: page.id, layer: layer.id, create: false } : null;
}
for (const row of law.captures) {
  const page = law.pages[row.page];
  const [preferredPage, id] = row.preference ?? [];
  const explicit = preferredPage === page.id ? findIndex(page.layers, {id, ...editable}) : -1;
  const first = findIndex(page.layers, editable);
  const layerOrdinal = (explicit >= 0 ? explicit : first) + 1;
  const accepted = layerOrdinal > 0 || !page.layers.length;
  assert.deepEqual(accepted ? [row.page + 1, layerOrdinal, 0, 0, 0, 0, 0, 0] : null, row.target, row.name);
}
for (const row of law.returns) {
  const actual = readTarget(law.pages, row.target);
  const expected = row.page === null ? null : { page: row.page, layer: row.layer, create: Boolean(row.create) };
  assert.deepEqual(actual, expected, row.name);
}
const saved = law.captures.find(row => row.name === "explicit eligible destination").target;
const issued = { revision: 1, target: saved };
const complete = (snapshotRevision, loan, pages) => snapshotRevision === loan.revision ? readTarget(pages, loan.target) : null;
const changedWindow = { page: "page-1", layer: "automatic" };
assert.notEqual(complete(1, issued, law.pages).layer, changedWindow.layer);
assert.equal(complete(2, issued, law.pages), null);

for (const [file, fragment] of [
  [issue, 'crate::canvas::window_authoring_layer(Some(window))'],
  [issue, 'if cx.retained_grant().maximum_depth == 0 || !progress.fits(cx.retained_grant())'],
  [issue, 'let destination = self.layers.step(page, preference);'],
  [issue, 'cx.consume_retained(progress)?;'],
  [issue, 'self.target = Some(picker_target(self.page_index, layer)?)'],
  [issue, 'RawMediaIntent::issue(loan,target,ORIGINAL_MEDIA_COMMAND_KIND,RAW_MEDIA_BYTES'],
  [staging, 'origin.base_revision==&self.stores.store.content_revision()'],
  [asyncProducer, 'loan.document_id != request.parent_document_id || loan.base_revision != &revision'],
  [worker, 'B::validate_picker_target(request.snapshot.as_ref(), target)'],
  [worker, 'if cx.is_cancelled(){return self.cancel_upload(request,cx)}'],
  [worker, 'R::Committed{hash,..}'],
  [mode, 'committed_image::picker_destination(snapshot, target).map(drop)'],
  [receive, 'loan.base_revision != &request.canonical_base_revision'],
  [receive, 'picker_destination(request.snapshot.as_ref(), target)?'],
  [receive, '0 if page.layers.is_empty() => FramePlacementLayer::CreateDefault'],
  [receive, 'page.layers.get(layer_index).ok_or("layout picker layer target is absent")'],
  [receive, 'if !layer_accepts_frame(layer)'],
  [receive, 'layer.materialize(page, &mut mutations)'],
]) assert.ok(file.includes(fragment), fragment);
assert.ok(worker.indexOf("B::validate_picker_target(") < worker.indexOf("UploadRequest::Open{document:"));
console.log(law.captures.length + " Original capture cases, " + law.returns.length + " range/eligibility cases and two revision laws passed");
