// 🔮️ The GLBs the Rust converter wrote, read back by three.js with the product's own source-layer rule; run by `model-import-check.py`.
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Box3, Vector3 } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { sourceLayerNames } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🏷️source-layer/🟦️.ts";
import fixtures from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/🔣️.json";

globalThis.ProgressEvent ??= class extends Event {} as typeof ProgressEvent;

fixtures.models.forEach((row, index) => {
  test(row.case, async () => {
    const file = readFileSync(new URL(`./🗑️generated/model-import/${index}.glb`, import.meta.url));
    const json = JSON.parse(file.subarray(20, 20 + file.readUInt32LE(12)).toString());
    delete json.images;
    const text = Buffer.from(JSON.stringify(json).padEnd(Math.ceil(JSON.stringify(json).length / 4) * 4));
    const head = Buffer.from(file.subarray(0, 20));
    const rest = file.subarray(20 + file.readUInt32LE(12));
    head.writeUInt32LE(20 + text.length + rest.length, 8);
    head.writeUInt32LE(text.length, 12);
    const loaded = await new GLTFLoader().parseAsync(Uint8Array.from(Buffer.concat([head, text, rest])).buffer, "");
    let triangles = 0;
    let lines = 0;
    const box = new Box3();
    loaded.scene.traverse((object: any) => {
      if (!object.isMesh && !object.isLine) return;
      const positions = object.geometry.getAttribute("position");
      const count = object.geometry.getIndex()?.count ?? positions.count;
      if (object.isLine) lines += count / 2;
      else triangles += count / 3;
      for (let vertex = 0; vertex < positions.count; vertex++) box.expandByPoint(new Vector3().fromBufferAttribute(positions, vertex));
    });
    expect({ triangles, lines }).toEqual({ triangles: row.triangles, lines: row.lines });
    expect(sourceLayerNames(loaded.parser as never, loaded.scene).layers).toEqual(row.layers);
    for (const [actual, expected] of [[box.min, row.min], [box.max, row.max]] as const) actual.toArray().forEach((value, axis) => expect(value).toBeCloseTo(expected[axis]!, 6));
  });
});
