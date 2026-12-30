import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const editor = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/";
const read = file => readFileSync(editor + file, "utf8");
const vectors = JSON.parse(readFileSync(new URL("./find-captured-button-vectors.json", import.meta.url), "utf8"));

for (const vector of vectors) {
  test(vector.title, () => {
    const { admitted, editing, payload, render } = vector;
    const matches = render && admitted && render.instance === admitted.instance
      && render.document === admitted.document && render.revision === admitted.revision;
    assert.deepEqual(editing && matches ? payload : null, vector.expected);
  });
}

test("Find controls bind captured data straight to the durable commands", () => {
  const controls = read("🖼️page/🧭️view-controls/🦀️.rs");
  const work = read("🫧️transient/🧵️work/🦀️.rs");
  const viewActions = read("🖼️page/🔭️view/🎬️actions/🦀️.rs");
  const commands = read("🖼️page/🪟️windows/🦀️.rs");
  assert.match(controls, /"pdf-view-replace"[^\n]*"replace-match"/);
  assert.match(controls, /"pdf-view-replace-all"[^\n]*"replace-all"/);
  assert.match(controls, /"pdf-view-replace-all-hidden"[^\n]*"replace-all"/);
  assert.match(controls, /try_on_with\(ui::Trigger::Activate, inspector_action\(controller_id, action\)\?, args\)/);
  assert.match(controls, /Ok\(UiValue::Map\(arguments.finish\(\)\)\)/);
  for (const name of ["sourceInstance", "sourceDocument", "sourceRevision", "layers", "hidden"]) {
    assert.ok(controls.includes('"' + name + '"'), name);
  }
  assert.match(work, /select_find_hit\(&view, hits\)/);
  assert.match(work, /FindEditing::Committed \{ source, hit: hit\.as_ref\(\) \}/);
  assert.doesNotMatch(viewActions, /"replace-(current-hit|every-hit(?:-hidden)?|match|all)"/);
  assert.doesNotMatch(work, /forward_find_edit|ReplaceCurrentHit|ReplaceEveryHit/);
  assert.match(commands, /CommandDefinition::bounded_catalog/);
  assert.match(commands, /action\("replace-match"[\s\S]+action\("replace-all"/);
});
