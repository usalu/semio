import { deepStrictEqual, ok } from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv2020 from "ajv/dist/2020";

const rows = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/🧪️tests/catalog-progress.json", import.meta.url), "utf8"));
const unsigned = { type: "integer", minimum: 0 };
const properties = { done: unsigned, total: unsigned, accepted: unsigned, acceptedTotal: unsigned, cancel: { type: "boolean" } };
ok(new Ajv2020().compile({ type: "array", items: { type: "object", required: ["done", "total", "accepted", "acceptedTotal"],
  additionalProperties: false, properties } })(rows));
let cancelled = false;
let current = [0, 0];
const packed = new DataView(new ArrayBuffer(8));
for (const row of rows) {
  cancelled ||= row.cancel === true;
  if (!cancelled && row.total > 0 && row.done <= row.total && (current[1] === 0 || current[1] === row.total && current[0] < row.done)) {
    packed.setUint32(0, row.done);
    packed.setUint32(4, row.total);
    current = [packed.getUint32(0), packed.getUint32(4)];
  }
  deepStrictEqual(current, [row.accepted, row.acceptedTotal]);
}
console.log("Native catalog progress fixture verified monotonic coherent byte extent and cancellation.");
