import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const cases = JSON.parse(await readFile(new URL("./pdf-page-text-slot-cursor.json", import.meta.url), "utf8"));

test("constant-size page cursor agrees with reference operand boundaries", () => {
  for (const { name, ops, slots } of cases) {
    let count = 0, afterLine = false;
    const captured = [];
    function push(operation, item, value) {
      const length = [...value].length;
      captured.push([operation, item, count, length]);
      count += length;
      if (length) afterLine = value.endsWith("\n");
    }
    for (const [operation, [kind, ...values]] of ops.entries()) {
      if (["line", "next", "unreadable-next", "matrix", "move"].includes(kind) && count && !afterLine) {
        count++;
        afterLine = true;
      }
      if (kind === "array") values.forEach((value, item) => { if (value !== null) push(operation, item, value); });
      else if (kind === "show" || kind === "next") push(operation, null, values[0]);
    }
    assert.deepEqual(captured, slots, name);
  }
});

test("the mounted operand locator does not allocate another page of characters", async () => {
  const authoring = await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📝️page-text/🦀️.rs", import.meta.url), "utf8");
  const route = authoring.slice(authoring.indexOf("fn text_slots("), authoring.indexOf("fn words("));
  assert.doesNotMatch(route, /Vec<char>|out\.extend\(/u);
  assert.match(route, /text\.chars\(\)\.count\(\)/u);
  assert.match(route, /text\.ends_with\('\\n'\)/u);
});
