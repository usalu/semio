import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const file = new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📤️export/🦀️.rs", import.meta.url);

test("SVG renders escaped source text without copying unescaped image URLs repeatedly", () => {
  const source = readFileSync(file, "utf8");
  const block = source.split("impl std::fmt::Display for EscapedSvgText<'_>")[1]?.split("fn number(")[0];
  assert.ok(block?.includes("self.0.char_indices()"));
  assert.match(block, /out.write_str\(&self.0\[start\.\.at\]\)\?/);
  assert.match(block, /out.write_str\(&self.0\[start\.\.\]\)/);
  assert.match(source, /escaped\(source\)/);
  assert.doesNotMatch(block, /\.replace\(|collect::<String>/);
});
