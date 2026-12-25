/** 🔮️ three.js GLTFLoader is the oracle of the shared scene-graph fixture. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Matrix3, Mesh, Vector3 } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";

const fixture = (name: string) => readFileSync(new URL(`../🧩️fixtures/🌳️scene-graph/${name}`, import.meta.url), "utf8");

test("the shared scene-graph fixture matches GLTFLoader", async () => {
  const gltf = await new GLTFLoader().parseAsync(fixture("🧊️.gltf"), "");
  gltf.scene.updateMatrixWorld(true);
  const rows: [string, number[]][] = [];
  let base = 1;
  gltf.scene.traverse((object) => {
    if (!(object instanceof Mesh)) return;
    const { position, normal } = object.geometry.attributes;
    const normalMatrix = new Matrix3().getNormalMatrix(object.matrixWorld);
    for (let i = 0; i < position.count; i++) rows.push(["v", new Vector3().fromBufferAttribute(position, i).applyMatrix4(object.matrixWorld).toArray()]);
    for (let i = 0; i < normal.count; i++) rows.push(["vn", new Vector3().fromBufferAttribute(normal, i).applyMatrix3(normalMatrix).normalize().toArray()]);
    const index = Array.from(object.geometry.index!.array);
    const mirrored = object.matrixWorld.determinant() < 0;
    for (let i = 0; i < index.length; i += 3) rows.push(["f", (mirrored ? [index[i], index[i + 2], index[i + 1]] : index.slice(i, i + 3)).map((k) => k + base)]);
    base += position.count;
  });
  const expected = fixture("🗽️.obj")
    .split("\n")
    .map((line) => line.split(" "))
    .filter(([tag]) => tag === "v" || tag === "vn" || tag === "f");
  expect(rows.map(([tag]) => tag)).toEqual(expected.map(([tag]) => tag!));
  rows.forEach(([, values], row) => values.forEach((value, column) => expect(value).toBeCloseTo(Number(expected[row]![column + 1]), 5)));
});
