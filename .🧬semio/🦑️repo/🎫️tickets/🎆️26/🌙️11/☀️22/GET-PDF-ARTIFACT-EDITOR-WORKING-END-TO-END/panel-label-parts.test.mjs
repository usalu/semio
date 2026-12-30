import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { createRequire } from "node:module";

const paths = {"panel":"../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🗂️panels/🦀️.rs","ui":"../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🔤️text/🦀️.rs"};
const files = Object.fromEntries(Object.entries(paths).map(([name, path]) => [name, readFileSync(new URL(path, import.meta.url), "utf8")]));
const vectors = JSON.parse(readFileSync(new URL("./panel-label-parts-vectors.json", import.meta.url)));
const bytes = value => Buffer.byteLength(value, "utf8");
const iconv = createRequire(import.meta.url)("iconv-lite");

function codecLabel(parts) {
  const full = iconv.encode(parts.join(""), "utf8");
  if (full.length <= 512) return iconv.decode(full, "utf8");
  for (let end = 509; end >= 506; end--) {
    const prefix = full.subarray(0, end);
    const decoded = iconv.decode(prefix, "utf8");
    if (iconv.encode(decoded, "utf8").equals(prefix)) return decoded + "…";
  }
  throw Error("No UTF-8 clipping boundary");
}

function oldLabel(parts) {
  const full = Buffer.from(parts.join(""));
  if (full.length <= 512) return full.toString();
  let end = 509;
  while ((full[end] & 192) === 128) end--;
  return full.subarray(0, end).toString() + "…";
}

function boundedLabel(parts) {
  const overflow = parts.reduce((length, part) => length + bytes(part), 0) > 512;
  const budget = overflow ? 509 : 512;
  let result = "";
  let used = 0;
  outer: for (const part of parts) {
    for (const character of part) {
      const length = bytes(character);
      if (used + length > budget) break outer;
      result += character;
      used += length;
    }
  }
  return result + (overflow ? "…" : "");
}

for (const [label, raw, overflow] of vectors) {
  test(label, () => {
    const parts = raw.map(([piece, count]) => piece.repeat(count));
    const actual = boundedLabel(parts);
    assert.equal(actual, oldLabel(parts));
    assert.equal(actual, codecLabel(parts));
    assert.equal(actual.endsWith("…"), overflow);
  });
}
test("PDF panel uses bounded label composition for bookmark, layer and attachment content", () => {
  assert.match(files.ui, /pub fn clipped_parts\(parts: &\[&str\]\) -> Self/);
  assert.match(files.panel, /UiText::clipped_parts\(&\[&indent, &entry.title\]\)/);
  assert.match(files.panel, /UiText::clipped_parts\(&\[&group.name, &visibility\]\)/);
  assert.match(files.panel, /UiText::clipped_parts\(&\[&file.file_name, &size\]\)/);
});
test("accessible text rows compose data-derived labels through the bounded UI text owner", () => {
  const layer = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/♿️text-layer/🦀️.rs", import.meta.url), "utf8");
  assert.match(layer, /UiText::clipped_parts\(&\[kind, ": ", &object.text\]\)/);
  assert.match(layer, /let title = snapshot\.info\.title\.as_deref\(\)/);
  assert.match(layer, /let language = snapshot\.language\.as_deref\(\)/);
});
