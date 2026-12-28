import { strict as assert } from "node:assert";
import { readFileSync, mkdtempSync, writeFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { NodeIO } from "@gltf-transform/core";
import { validateBytes } from "gltf-validator";

const [cursor, generated] = process.argv.slice(2);
const fixture = JSON.parse(readFileSync(new URL("./🧪️compact-glb.json", import.meta.url), "utf8"));
const directory = mkdtempSync(join(generated, "compact-glb-"));
const attachment = join(directory, "carrier.sbrep");
const output = join(directory, "preview.glb");
writeFileSync(attachment, Buffer.from(fixture.attachment));
const run = (law, fragment, mode = "stream") => spawnSync(cursor, [law.vertices, law.last, fragment, law.compact ? "compact" : "word", law.triangles ?? 1, attachment, output, mode].map(String), { encoding: "utf8" });
try {
  let compactTriangle;
  for (const law of fixture.cases) {
    const whole = run(law, 1024);
    assert.equal(whole.status, 0, whole.stderr);
    const glb = readFileSync(output);
    const fragmented = run(law, 1, "prepare");
    assert.equal(fragmented.status, 0, fragmented.stderr);
    assert.deepEqual(readFileSync(output), glb);
    const report = await validateBytes(glb);
    assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
    const io = new NodeIO().setLogger({ warn() {} });
    const parsed = await io.readBinary(glb);
    const primitive = parsed.getRoot().listMeshes()[0].listPrimitives()[0];
    assert.equal(primitive.getIndices().getComponentType(), law.format);
    assert.deepEqual([...primitive.getIndices().getArray()], Array.from({ length: law.triangles ?? 1 }, () => [0, 1, law.last]).flat());
    const uv = primitive.getAttribute("TEXCOORD_0").getArray();
    assert.deepEqual([...uv.subarray(0, 6)], [0, 0, 1, 0, 0, 1]);

    const jsonLength = glb.readUInt32LE(12);
    const json = JSON.parse(glb.toString("utf8", 20, 20 + jsonLength));
    const binary = glb.subarray(28 + jsonLength);
    const index = json.bufferViews[2];
    const indexEnd = index.byteOffset + index.byteLength;
    const uvStart = json.bufferViews[3].byteOffset;
    const carrier = json.bufferViews[json.extensions.SEMIO_brep.bufferView];
    assert.equal(index.byteLength, law.indexBytes);
    assert.equal(uvStart - indexEnd, law.padding);
    assert.deepEqual([...binary.subarray(indexEnd, uvStart)], Array(law.padding).fill(0));
    assert.deepEqual([...binary.subarray(carrier.byteOffset, carrier.byteOffset + carrier.byteLength)], fixture.attachment);
    if (law.id === "byte-padding") compactTriangle = glb.length;
    if (law.id === "word-default") assert.ok(glb.length > compactTriangle);
    console.log(law.id, "validated", glb.length, "bytes");
  }
  const rejected = run({ ...fixture.invalid, compact: true }, 1, "prepare");
  assert.equal(rejected.status, 2);
  assert.match(rejected.stderr, /invalid GLB index/);
} finally {
  rmSync(directory, { recursive: true, force: true });
}
