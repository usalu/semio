import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const source = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🧵️work/🦀️.rs", import.meta.url), "utf8");

test("canvas scrolling dirties page-relative lists only when the current page changes", () => {
  const block = source.slice(source.indexOf("let reported = matches!(intent, ViewIntent::ShowPageRange"), source.indexOf("} else if page::only_navigates"));
  assert.ok(block.includes("if reported") && block.includes("match (page_changed, turned)"));
  const [page, zoom, range] = ["(true, _)", "(false, true)", "(false, false)"].map(key => block.split("\n").find(line => line.includes(key)));
  assert.ok(page?.includes("page::OUTLINE_BODY_KEY") && page.includes("page::COMMENTS_BODY_KEY"));
  assert.ok(zoom?.includes("page::TEXT_LAYER_BODY_KEY") && !zoom.includes("page::COMMENTS_BODY_KEY"));
  assert.ok(range?.includes("&[page::BODY_KEY]"));
});
