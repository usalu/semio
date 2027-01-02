/** 🧱️ Independently validate the neutral external KTX2 package document and companion. */
import assert from "node:assert/strict";
import { validateString } from "gltf-validator";
import { NodeIO } from "@gltf-transform/core";
import { KHRTextureBasisu } from "@gltf-transform/extensions";

const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io";
const law = await Bun.file(`${root}/🎬️scene-assembly/🧪️tests/🔬️unit/external-ktx2.json`).json();
const fixture = await Bun.file(`${root}/🧱️ktx2/🧪️tests/🧫️fixtures/ktx2.json`).json();
const image = Buffer.from(fixture.textures[0].ktx2, "base64");
const text = JSON.stringify(law.document);
const report = await validateString(text, { uri: law.documentPath, externalResourceFunction: async (uri: string) => {
  assert.equal(uri, "../textures/surface%20one.ktx2"); return new Uint8Array(image);
}});
assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
const document = await new NodeIO().registerExtensions([KHRTextureBasisu]).readJSON({ json: law.document, resources: { "../textures/surface%20one.ktx2": image } });
assert.ok(Buffer.from(document.getRoot().listTextures()[0]!.getImage()!).equals(image));
console.log(JSON.stringify({ bytes: image.length, mime: document.getRoot().listTextures()[0]!.getMimeType(), errors: report.issues.numErrors }));
