import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

test("PDF render and retained command expose the same instance-owner type", () => {
  for (const file of ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🦀️.rs","✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧰️kit/🧾️pdf14/🦀️.rs","✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧰️kit/🧾️pdf17/🦀️.rs","✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/👁️viewer/🦀️.rs"]) {
    const source = readFileSync(file, "utf8");
    assert.match(source, /fn render_with_(?:peers|request_context)\([\s\S]*?_owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle/);
  }
  const work = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs", "utf8");
  assert.match(work, /fn step_with_instance_owner\([\s\S]*?ArtifactInstanceOperationOwnerHandle/);
});

test("typed actor sessions require original caller and controlled retirement", () => {
  const source = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/🦀️.rs", "utf8");
  assert.match(source, /pub fn with_inference_session<T:semio_framework_value::retirement::RetireOwned/);
  assert.match(source, /cx\.original_source_parent\(\)\?/);
  assert.match(source, /T::controlled_retirement_supported\(\)/);
  assert.match(source, /ArtifactInferenceSessionAccess<T>/);
  assert.match(source, /sessions\.closed\|\|sessions\.closing/);
});

test("the staged source mirrors the real index ownership identity", () => {
  const actual = readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🗂️index/🦀️.rs", "utf8");
  const control = readFileSync(new URL("./find-index-owner.rs", import.meta.url), "utf8");
  const expected = /struct DocumentIndexSource<'a>\s*\{\s*(?:pub )?instance: u32,\s*(?:pub )?document: &'a str,\s*(?:pub )?revision: \[u8; 32\],\s*\}/;
  assert.match(actual, expected);
  assert.match(control, expected);
});

test("the staged retirement interface uses real controlled ownership types", () => {
  const staged = readFileSync(new URL("./find-controlled-index-interface.rs", import.meta.url), "utf8");
  const interaction = readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖐️manipulation/📦️packages/🦀️rust/🦀️.rs", "utf8");
  const controlled = readFileSync("🧰️framework/🔨️modules/🌱️value/♻️retirement/🎮️controlled/🦀️.rs", "utf8");
  assert.match(interaction, /mod document_index;\s*pub use self::document_index::\*;/);
  assert.match(staged, /ControlledRetirement<T>/);
  assert.match(staged, /BorrowMut<DocumentIndex>/);
  assert.match(staged, /owner\.original_slot_mut\(\)/);
  assert.match(controlled, /pub fn original_slot_mut\(&mut self\)/);
  assert.match(controlled, /pub fn selected_demand\(&self,body:usize\)/);
  assert.match(controlled, /pub fn step\(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect/);
});

test("the staged needle adapter owns the actual FindPattern vector type", () => {
  const pattern = readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/🔍️search/🦀️.rs", "utf8");
  const adapter = readFileSync(new URL("./find-needle-retirement.rs", import.meta.url), "utf8");
  const retirement = readFileSync("🧰️framework/🔨️modules/🌱️value/♻️retirement/🦀️.rs", "utf8");
  const collection = readFileSync("🧰️framework/🔨️modules/🌱️value/♻️retirement/📋️collection/🦀️.rs", "utf8");
  assert.match(pattern, /pub struct FindPattern\s*\{\s*needle: Vec<char>/);
  assert.match(adapter, /ControlledRetirement<Vec<char>>/);
  assert.match(adapter, /ControlledRetirement::new\(needle\)/);
  assert.match(adapter, /owner\.selected_demand\(body\)/);
  assert.match(adapter, /owner\.step\(body, effect\)/);
  assert.match(retirement, /artifact_retire_leaf!\([^\n]*char/);
  assert.match(collection, /impl<T:RetireOwned> RetireOwned for Vec<T>/);
});
