import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";

const require = createRequire(process.cwd() + "/package.json");
const { NodeIO } = require("@gltf-transform/core");
const { ALL_EXTENSIONS } = require("@gltf-transform/extensions");
const indexWidths = new Map([[5121, 1], [5123, 2], [5125, 4]]);

/** 🧊 Replace only triangle index bytes with zeros while retaining all scene and vertex inputs. */
export function hideIndexedTriangles(original) {
  assert.equal(original.toString("ascii", 0, 4), "glTF");
  assert.equal(original.readUInt32LE(4), 2);
  assert.equal(original.readUInt32LE(8), original.length);
  const jsonLength = original.readUInt32LE(12);
  assert.equal(original.toString("ascii", 16, 20), "JSON");
  const asset = JSON.parse(original.toString("utf8", 20, 20 + jsonLength));
  const binary = 28 + jsonLength;
  const binaryLength = original.readUInt32LE(binary - 8);
  assert.equal(original.toString("ascii", binary - 4, binary), "BIN\0");
  assert.equal(binary + binaryLength, original.length);
  assert.equal(asset.buffers.length, 1);
  assert.equal(asset.buffers[0].uri, undefined);
  const hidden = Buffer.from(original);
  const used = new Set();

  for (const mesh of asset.meshes) {
    for (const primitive of mesh.primitives) {
      assert.equal(primitive.mode ?? 4, 4);
      assert.equal(primitive.extensions, undefined);
      const accessor = asset.accessors[primitive.indices];
      const width = indexWidths.get(accessor.componentType);
      assert.ok(width);
      assert.equal(accessor.type, "SCALAR");
      assert.equal(accessor.sparse, undefined);
      assert.ok(Number.isSafeInteger(accessor.count) && accessor.count > 0 && accessor.count % 3 === 0);
      assert.ok(!used.has(accessor.bufferView));
      used.add(accessor.bufferView);
      const view = asset.bufferViews[accessor.bufferView];
      assert.equal(view.buffer, 0);
      assert.equal(view.byteStride, undefined);
      assert.equal(view.extensions, undefined);
      const offset = (view.byteOffset ?? 0) + (accessor.byteOffset ?? 0);
      const size = accessor.count * width;
      assert.ok(Number.isSafeInteger(offset) && offset >= (view.byteOffset ?? 0));
      assert.ok(size <= view.byteLength - (accessor.byteOffset ?? 0));
      assert.ok(offset + size <= binaryLength);
      assert.equal(asset.accessors.filter(other => other.bufferView === accessor.bufferView).length, 1);
      assert.ok(asset.bufferViews.every(other => other === view ||
        (other.byteOffset ?? 0) >= offset + size || (other.byteOffset ?? 0) + other.byteLength <= offset));
      hidden.fill(0, binary + offset, binary + offset + size);
    }
  }
  assert.ok(used.size > 0);
  assert.notDeepEqual(original, hidden);
  return hidden;
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const mesh = await readFile(process.argv[2]);
  const hidden = hideIndexedTriangles(mesh);
  const io = new NodeIO().registerExtensions(ALL_EXTENSIONS);
  const [present, absent] = await Promise.all([io.readBinary(mesh), io.readBinary(hidden)]);
  const primitives = document => document.getRoot().listMeshes().flatMap(model => model.listPrimitives());
  const visible = primitives(present), controls = primitives(absent);
  assert.equal(visible.length, controls.length);
  let distinctTriangles = 0;
  let indexCount = 0;
  visible.forEach((primitive, i) => {
    const control = controls[i];
    const indexes = primitive.getIndices().getArray();
    const hiddenIndexes = control.getIndices().getArray();
    assert.equal(indexes.length, hiddenIndexes.length);
    assert.ok(hiddenIndexes.every(index => index === 0));
    assert.deepEqual(primitive.listSemantics(), control.listSemantics());
    primitive.listSemantics().forEach(semantic => {
      assert.deepEqual(primitive.getAttribute(semantic).getArray(), control.getAttribute(semantic).getArray());
    });
    for (let j = 0; j < indexes.length; j += 3) {
      if (new Set(indexes.subarray(j, j + 3)).size === 3) distinctTriangles++;
    }
    indexCount += indexes.length;
  });
  assert.ok(distinctTriangles > 0);
  console.log(JSON.stringify({ meshBytes: mesh.length, primitives: visible.length, indexCount, distinctTriangles }));
}
