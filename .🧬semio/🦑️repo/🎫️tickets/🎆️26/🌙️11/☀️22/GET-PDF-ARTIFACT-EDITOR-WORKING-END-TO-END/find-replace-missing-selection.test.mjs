import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const source = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧭️view-controls/🦀️.rs", import.meta.url), "utf8");

test("Replace refuses an explicitly selected ordinal missing from the results", () => {
  const match = source.slice(source.indexOf("pub fn select_find_hit"), source.indexOf("enum FindReplacement"));
  assert.match(match, /hits.get\(view.active.unwrap_or\(0\)\)/);
  assert.doesNotMatch(match, /filter\(|or_else\(/);
  assert.match(source, /hit.map\(\|hit\| find_replacement_arguments\(source, view, FindReplacement::Match\(hit\)\)\)/);
  assert.match(source, /"replace-match", admitted\(single\)\)/);
  assert.match(source, /disabled\(args.is_none\(\)\)/);
});
