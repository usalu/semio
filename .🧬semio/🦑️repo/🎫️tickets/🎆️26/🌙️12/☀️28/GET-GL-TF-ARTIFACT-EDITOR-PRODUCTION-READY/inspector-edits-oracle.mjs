import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { NodeIO } from "@gltf-transform/core";
import { ALL_EXTENSIONS } from "@gltf-transform/extensions";
import { validateBytes } from "gltf-validator";

const law = JSON.parse(await readFile(process.argv[2], "utf8"));
const io = new NodeIO().registerExtensions(ALL_EXTENSIONS);
const close = (actual, expected, label) => assert.ok([actual].flat().every((value, at) => Math.abs(value - [expected].flat()[at]) < 1e-6), `${label}: ${actual} != ${expected}`);
const read = {
  clearcoatAndDispersion: (root) => {
    const material = root.listMaterials()[0];
    close(material.getExtension("KHR_materials_clearcoat").getClearcoatFactor(), 0.5, "clearcoat");
    close(material.getExtension("KHR_materials_dispersion").getDispersion(), 0.1, "dispersion");
    close(material.getExtension("KHR_materials_volume").getThicknessFactor(), 2, "thickness");
  },
  volumeAndIridescence: (root) => {
    const material = root.listMaterials()[0];
    close(material.getExtension("KHR_materials_volume").getAttenuationDistance(), 3, "distance");
    close(material.getExtension("KHR_materials_iridescence").getIridescenceThicknessMaximum(), 500, "maximum");
    close(material.getExtension("KHR_materials_anisotropy").getAnisotropyRotation(), Math.PI / 2, "rotation");
  },
  unlit: (root) => assert.ok(root.listMaterials()[0].getExtension("KHR_materials_unlit")),
  clearcoatNormalSlot: (root) => {
    const clearcoat = root.listMaterials()[0].getExtension("KHR_materials_clearcoat");
    close(clearcoat.getClearcoatNormalScale(), 0.8, "scale");
    const transform = clearcoat.getClearcoatNormalTextureInfo().getExtension("KHR_texture_transform");
    close(transform.getOffset(), [0.5, 0], "offset");
    close(transform.getRotation(), Math.PI / 2, "rotation");
  },
  coreSlotTransform: (root) => {
    const info = root.listMaterials()[0].getBaseColorTextureInfo();
    assert.equal(info.getTexCoord(), 1);
    close(info.getExtension("KHR_texture_transform").getScale(), [1, 2], "scale");
  },
  variants: (root) => assert.deepEqual(mappings(root), [["B", ["Variant 2"]], ["A", ["Red"]]]),
  variantRemovedShiftsMappings: (root) => assert.deepEqual(mappings(root), [["B", ["Variant 2"]]]),
  nodeWeight: (root) => assert.deepEqual(root.listNodes()[0].getWeights(), [0, 0.75]),
  meshWeight: (root) => assert.deepEqual(root.listMeshes()[0].getWeights(), [0.25, 0]),
};
function mappings(root) {
  return root.listMeshes()[0].listPrimitives()[0].getExtension("KHR_materials_variants").listMappings()
    .map((mapping) => [mapping.getMaterial().getName(), mapping.listVariants().map((variant) => variant.getName())]);
}

for (const { name, patch } of law.cases) {
  const document = { ...structuredClone(law.document), ...structuredClone(patch) };
  const report = await validateBytes(new TextEncoder().encode(JSON.stringify(document)));
  assert.equal(report.issues.numErrors, 0, `${name}: ${JSON.stringify(report.issues.messages)}`);
  const resources = Object.fromEntries([...document.buffers, ...document.images].map(({ uri }) => [uri, Uint8Array.from(Buffer.from(uri.split(",")[1], "base64"))]));
  const loaded = await io.readJSON({ json: structuredClone(document), resources });
  read[name]?.(loaded.getRoot());
  console.log(`ok ${name}`);
}
