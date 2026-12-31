import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import validator from "gltf-validator";
for (const name of ["paid", "inexact", "cap", "reparam"]) {
  const paid = name === "paid" || name === "reparam";
  const data = readFileSync(new URL(`./🗑️generated/owner-${name}.glb`, import.meta.url));
  const verdict = await validator.validateBytes(new Uint8Array(data), { maxIssues: 100 });
  assert.equal(verdict.issues.numErrors, 0, JSON.stringify(verdict.issues.messages));
  const length = data.readUInt32LE(12);
  const doc = JSON.parse(data.subarray(20, 20 + length).toString("utf8"));
  const read = (name: string) => {
    const view = doc.bufferViews[doc.extensions[name].bufferView];
    return data.subarray(28 + length + view.byteOffset, 28 + length + view.byteOffset + view.byteLength);
  };
  assert.deepEqual([...read("SEMIO_brep")], name === "cap" ? Array(5000).fill(42) : [1,2,3,4,5]);
  assert.equal(Boolean(doc.extensions.SEMIO_brep_topology), paid);
  if (paid) {
    const { version, edges } = JSON.parse(read("SEMIO_brep_topology").toString("utf8"));
    assert.equal(version, 1);
    assert.equal(edges.length, 3);
    const pairs = edges.map(({curve:{origin,direction}}: any) => [origin, origin.map((x: number,i: number) => x + direction[i])]);
    assert.deepEqual(pairs, [[[0,0,0],[1,0,0]],[[1,0,0],[0,1,0]],[[0,1,0],[0,0,0]]]);
  }
}
console.log("PASS glTF Validator and independent owner attachment checks");
