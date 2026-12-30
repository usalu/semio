import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
const pdf = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/";
const read = path => readFileSync(path, "utf8");
const once = (source, anchor, label) => {
  const count = source.split(anchor).length - 1;
  assert.equal(count, 1, `${label}: expected exactly one anchor, found ${count}`);
};
const contract = read(plugin + "🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs");
const job = read(plugin + "🧵️retained-command/🧵️retained-command-job/🦀️.rs");
const producer = read(plugin + "🧵️retained-command/🏭️producer/🦀️.rs");
const view = read(plugin + "📜️declaration/👁️view/🔭️artifact-view/🦀️.rs");
const render = read(plugin + "🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs");
const work = read(pdf + "✏️editor/🫧️transient/🧵️work/🦀️.rs");
const reader = read(pdf + "✏️editor/🫧️transient/🔭️reader/🦀️.rs");
once(contract, "pub operation: &'a AppOperationContext,", "input owner insertion");
once(job, "context: self.context.as_deref(), operation };", "work input initializer");
once(producer, "payload.producer_instance_operation_owner=Some(instance_operation_owner);", "producer owner custody");
assert.ok(render.includes(".with_instance(self.tools.instance_operation_owner.clone())"));
assert.ok(view.includes("pub fn instance(&self) -> Option<&ArtifactInstanceOperationOwnerHandle>"));
assert.ok(view.includes("pub fn parent_document_id(&self) -> Option<&str>"));
assert.ok(view.includes("pub fn render_operation(&self) -> Option<AppRenderOperationContext>"));
assert.ok(work.includes("pub(crate) fn retained_view_step("));
assert.ok(work.includes("pub fn render_page_body_peers("));
assert.ok(reader.includes("pub fn render_reader_body("));
assert.ok(reader.includes("let (next, effects) = read_step(input.snapshot, &current, revision, input.command)?;"));
console.log("12 retained-work, producer, render and PDF anchors verified; no product files changed.");
