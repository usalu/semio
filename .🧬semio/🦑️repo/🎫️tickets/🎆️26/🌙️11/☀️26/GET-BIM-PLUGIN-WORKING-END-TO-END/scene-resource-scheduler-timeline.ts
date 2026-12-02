import { readFile } from "node:fs/promises";
import { strict as assert } from "node:assert";
import { createTreeWindowSchedulerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx";
const data = JSON.parse(await readFile(new URL("./scene-resource-scheduler-timeline.json", import.meta.url), "utf8"));
const keys = { A: data.resourceA, B: data.resourceB };
const actual = [];
const scheduler = createTreeWindowSchedulerV1({ refresh: () => actual.push((scheduler.viewStateFields().treeWindows ?? []).map(({ nodeKey, offset }) => [Object.keys(keys).find(key => keys[key] === nodeKey), offset])) });
for (const step of data.timeline) {
  const before = actual.length;
  for (const [key, page] of step.events) scheduler.setFormPage("body", keys[key], page);
  assert.equal(actual.length, before);
  await Promise.resolve();
  assert.deepEqual(actual.at(-1), step.expected);
  assert.equal(actual.length, before + 1);
  scheduler.settled("body");
}
console.log(`verified ${data.timeline.length} scheduler turns`);
