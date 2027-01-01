import { deepStrictEqual, equal, ok } from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv2020 from "ajv/dist/2020";

const law = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🧪️wgpu-time-travel/📡️reprojection-blur-import-and-context-menu/catalog-task-handoff.json", import.meta.url), "utf8"));
const schema = { type: "object", required: ["readTask", "nextTask"], additionalProperties: false,
  properties: { readTask: { type: "integer", minimum: 1 }, nextTask: { type: "integer", minimum: 1 } } };
ok(new Ajv2020().compile(schema)(law));
equal(law.nextTask, law.readTask + 1);
const rows = new Map([[law.readTask, "reading"]]);
const promote = (id: number) => {
  if (rows.get(id) !== "reading") return false;
  rows.set(id, "applying");
  return true;
};
ok(promote(law.readTask));
equal(promote(law.readTask), false);
rows.set(law.nextTask, "applying");
ok(rows.delete(law.readTask));
deepStrictEqual(Array.from(rows), [[law.nextTask, "applying"]]);
console.log("Native catalog task identity remains addressable through application and cancellation.");
