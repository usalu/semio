import assert from "node:assert/strict";
import { unzipSync } from "fflate";
import { validateBytes } from "gltf-validator";
import sharp from "sharp";
const fixture = await Bun.file(process.argv[2]!).json();
const files = unzipSync(Uint8Array.from(fixture.archive));
const image = files[fixture.image.path];
assert.ok(image);
const { data, info } = await sharp(image).raw().toBuffer({ resolveWithObject: true });
assert.deepEqual([info.width, info.height, info.channels], [2, 1, 4]);
assert.deepEqual(Array.from(data), fixture.image.rgba);
const original = files[fixture.root]!;
const document = JSON.parse(new TextDecoder().decode(original));
assert.equal(document.images[0].uri, fixture.image.uri);
assert.equal("data:image/png;base64," + Buffer.from(image).toString("base64"), fixture.image.dataUri);
const requested = new Set<string>();
const report = await validateBytes(original, {
  format: "gltf",
  externalResourceFunction: async uri => {
    const path = decodeURIComponent(new URL(uri, `https://archive.invalid/${fixture.root}`).pathname).slice(1);
    const resource = files[path];
    assert.ok(resource, path);
    requested.add(path);
    return resource;
  },
});
assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
assert.ok(requested.has(fixture.image.path));
assert.ok(requested.has(fixture.sidecar));
console.log("Khronos, fflate and Sharp verified the exact archived PNG, URI, and RGBA pixels.");
