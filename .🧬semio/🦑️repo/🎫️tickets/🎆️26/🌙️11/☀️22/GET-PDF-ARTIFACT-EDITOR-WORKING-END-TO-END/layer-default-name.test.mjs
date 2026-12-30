import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const paths = {"panel":"../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🗂️panels/🦀️.rs","doc":"../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/📄️document/🦀️.rs","actions":"../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🎬️actions/🦀️.rs","windows":"../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🪟️windows/🦀️.rs"};
const files = Object.fromEntries(Object.entries(paths).map(([name, path]) => [name, readFileSync(new URL(path, import.meta.url), "utf8")]));
test("visibility-only layer controls do not submit the displayed layer name", () => {
  const panel = files.panel.split("\n").find(line => line.includes('"{id}-default"'));
  assert.ok(panel.includes('"set-optional-content"'));
  assert.ok(panel.includes('("object", &group.id)'));
  assert.ok(!panel.includes("group.name"));
  assert.match(files.actions, /"set-optional-content" => \(None, object_id\(\)\?, text_arg\(args, "text"\)/);
  assert.match(files.doc, /if !name\.is_empty\(\) \{ group\.name = name\.to_string\(\); \}/);
  const declaration = files.windows.split("\n").find(line => line.includes('action("set-optional-content"'));
  assert.match(declaration, /ActionArgDef::text\("text", LocalizedLabel::native\("Layer name", "Ebenenname"\)\)\.min_length\(1\)/);
});
