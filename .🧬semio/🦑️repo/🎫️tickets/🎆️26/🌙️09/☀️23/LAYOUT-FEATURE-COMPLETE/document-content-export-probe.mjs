import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { JSDOM } from "jsdom";

const { documentContentExportV1 } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/📏️document-size/📤️content-export/🟦️.ts"));
const rows = JSON.parse(await readFile(new URL("./document-content-export.json", import.meta.url), "utf8"));
for (const row of rows) {
  let exports = 0;
  let active = true;
  const action = documentContentExportV1(row.locale, () => active, () => exports++);
  const dom = new JSDOM("<button></button>");
  try {
    const button = dom.window.document.querySelector("button");
    button.textContent = action.label;
    button.addEventListener("click", action.run);
    assert.ok(button.textContent.includes(row.label));
    assert.equal(action.available(), true);
    for (const step of row.clicks) {
      active = step.active;
      button.click();
      assert.equal(exports, step.exports);
      assert.equal(action.available(), step.active);
    }
  } finally { dom.window.close(); }
}
console.log("Document export notice verifies locale and refuses a stale action");
