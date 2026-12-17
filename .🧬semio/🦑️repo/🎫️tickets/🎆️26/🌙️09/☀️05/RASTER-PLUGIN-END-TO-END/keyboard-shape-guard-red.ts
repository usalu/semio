import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/";
const source = await readFile(root + "🟦️.tsx", "utf8");
const fixture = JSON.parse(await readFile(root + "🧪️tests/🧫️fixtures/🖱️selection-focus/🔣️.json", "utf8"));
const guard = source.split("\n").find(line => line.includes('event.ctrlKey||event.metaKey||event.altKey') && line.includes('event.code==="Space"'));
assert(guard, "Expected the actual keyboard modifier guard");
const permitted = new Function("event", "tool", `${guard}\nreturn true;`) as (event: object, tool: string) => boolean;
const failures = [];
for (const tool of ["rectangle", "ellipse"]) for (const row of fixture.keyboardShapeModifiers) {
  if (!permitted({ key: "Enter", code: "Enter", ...row.modifiers }, tool)) failures.push({ tool, ...row });
}
console.log(JSON.stringify({ actualGuard: guard.trim(), failures }));
assert.deepEqual(failures, [], "Every declared rectangle and ellipse modifier must reach Enter handling");
