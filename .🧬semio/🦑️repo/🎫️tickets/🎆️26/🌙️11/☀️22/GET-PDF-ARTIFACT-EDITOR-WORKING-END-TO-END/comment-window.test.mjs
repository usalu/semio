import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const source = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/💬️comments/🦀️.rs", import.meta.url), "utf8");

test("comment panel streams real annotation slots into a bounded borrowed window", () => {
  const renderer = source.slice(source.indexOf("pub fn render_comments("));
  assert.match(renderer, /comment_window\(comment_annotations\(snapshot\), current, offset\)/);
  assert.match(renderer, /id": comment\.id\(\)/);
  assert.match(renderer, /UiText::clipped_parts/);
  assert.doesNotMatch(renderer, /comments\(snapshot\)|find_object/);
  assert.match(source, /annotations\.iter\(\)\.enumerate\(\)/);
});

test("comment window retains the trailing rows when the current page is past the last comment", () => {
  assert.match(source, /VecDeque::with_capacity\(COMMENT_ROWS\)/);
  assert.match(source, /row\.saturating_sub\(start\) >= COMMENT_ROWS/);
  assert.match(source, /rows\.pop_front\(\)/);
});
