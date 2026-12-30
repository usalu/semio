/** 🧭️ Checks the Layout editor's page-navigation scope against the builder contract. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const [root, path] = process.argv.slice(2);
const body = readFileSync(new URL("./layout-app-action-ownership.json", import.meta.url), "utf8");
const { pageNavigation } = JSON.parse(body);
const source = readFileSync(root + "/" + path, "utf8");
const refs = [...source.matchAll(/\.window_kind_action_refs\([^,]+,\s*vec!\[([\s\S]*?)\]\)/gu)]
  .flatMap(match => [...match[1].matchAll(/"([^"]+)"/gu)].map(row => row[1]));
assert.ok(refs.includes("setActivePage") && refs.includes("canvasPointerDown"), "Expected the actual Layout window action lists");
for (const { id, key } of pageNavigation) {
  const declaration = source.split("\n").find(line => line.includes('.command(') && line.includes(JSON.stringify(id)));
  assert.ok(declaration?.includes(".with_keys(" + JSON.stringify(key) + ")"), id + " stays an app command with its keybinding");
  assert.ok(!refs.includes(id), id + " is not a window action");
}
console.log("Layout page navigation command and window action owners are distinct.");
