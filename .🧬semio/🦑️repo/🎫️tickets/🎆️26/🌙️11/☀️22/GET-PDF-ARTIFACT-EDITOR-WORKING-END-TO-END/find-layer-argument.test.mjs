import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const editor = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/";
const fixture = JSON.parse(readFileSync(new URL("./find-layer-argument-vectors.json", import.meta.url), "utf8"));

for (const { name, layers, expected } of fixture) {
  test(name, () => {
    const encoded = Array.isArray(layers) && layers.every(layer => typeof layer === "string" && layer.length && !/[\r\n]/.test(layer))
      ? layers.join("\n") : null;
    assert.equal(encoded, expected);
  });
}

test("Replace All uses a typed list and scopes binding failures to the affected controls", () => {
  const commands = readFileSync(editor + "🪟️windows/🦀️.rs", "utf8");
  const actions = readFileSync(editor + "🎬️actions/🦀️.rs", "utf8");
  const controls = readFileSync(editor + "🧭️view-controls/🦀️.rs", "utf8");
  assert.match(commands, /ActionArgDef::text_list\("layers",/);
  assert.match(actions, /Some\(DslValue::Array\(layers\)\)/);
  assert.match(controls, /insert\("layers", UiValue::List\(layers.finish\(\)\)\)/);
  assert.match(controls, /replacement_binding_refused/);
  assert.match(controls, /args.and_then\(Result::ok\)/);
});
