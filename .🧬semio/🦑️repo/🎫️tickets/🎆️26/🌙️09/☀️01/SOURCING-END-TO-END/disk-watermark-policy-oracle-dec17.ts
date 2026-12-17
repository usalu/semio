import { strict as assert } from "node:assert";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import vectors from "./disk-watermark-policy-vectors-dec17.json" with { type: "json" };
import document from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔣️.json" with { type: "json" };
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧬️schema/🔣️.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { landOverlayVolumePathsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🟦️.ts";

const require = createRequire(resolve("package.json"));
const Ajv = require("ajv").default;
const ajv = new Ajv({ strict: false, allErrors: true });
const validate = ajv.compile(schema);
const variants = [
  { name: "authored", value: document, expected: true },
  { name: "both image forms", value: { ...document, floor: { ...document.floor, sparseImages: vectors.images } }, expected: true },
  ...vectors.invalidImages.map((image, index) => ({ name: `invalid image ${index}`, value: { ...document, floor: { ...document.floor, sparseImages: [image] } }, expected: false })),
  { name: "missing failure bound", value: Object.fromEntries(Object.entries(document).filter(([key]) => key !== "failureMaximumMilliseconds")), expected: false },
  { name: "unknown root field", value: { ...document, unexpected: true }, expected: false },
];
for (const row of variants) {
  assert.equal(validate(row.value), row.expected, `${row.name}: Ajv ${JSON.stringify(validate.errors)}`);
  assert.equal(validateJsonSchemaSubset(schema as never, row.value, schema as never).length === 0, row.expected, `${row.name}: repository validator`);
}
const { diskFloorSparseImagesV1 } = await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts");
const actual = diskFloorSparseImagesV1({ ...document.floor, sparseImages: vectors.images } as never, vectors.home);
const overlay = landOverlayVolumePathsV1(vectors.home);
assert.deepEqual(actual, [{ id: "overlay", backing: overlay.image, mount: overlay.mount }, { id: "external", backing: `${vectors.home}/cache/image.bin`, mount: `${vectors.home}/cache/mount` }]);
assert.ok(document.failureMaximumMilliseconds >= 1000);
console.log(`disk watermark policy: ${variants.length} schema cases and owner-derived overlay paths passed`);
