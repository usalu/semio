import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { verifyBrepAssembly } from "./🧪️mounted-block-brep-glb.ts";
import { writeMeshPartsV1, type MeshPartV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🧊️mesh-parts/🟦️.ts";

export async function placedBrepHandoffFixture(): Promise<Buffer> {
  const sources = await Promise.all(["Window", "Sphere"].map(async name => ({
    name, model: await readFile(new URL("./🗑️generated/pinned-" + name + "-preview.glb", import.meta.url)),
    original: await readFile(new URL("./🗑️generated/pinned-" + name + ".sbrep", import.meta.url)),
  })));
  const parts: MeshPartV1[] = sources.map(({ name }, index) => ({
    name, url: name, translation: [index ? 4 : -3, 0.4, index ? 1 : -0.5],
    rotation: [0, 0, 0, 1], scale: [1, 1, 1],
  }));
  const signal = new AbortController().signal;
  const file = await writeMeshPartsV1({ format: "glb", parts }, {
    read: async url => sources.find(source => source.name === url)!.model,
    signal, progress: () => {},
  });
  const result = Buffer.from(await file.arrayBuffer());
  const expected = sources.map(({ name, original }, index) => {
    const [x, y, z] = parts[index]!.translation;
    return { name, bytes: original, position: [x, y, z] as [number, number, number] };
  });
  await verifyBrepAssembly(result, expected);
  await assert.rejects(verifyBrepAssembly(result, expected.map(({ position: [x, y, z], ...source }) =>
    ({ ...source, position: [x, -y, z] }))), /Block world placement/);
  return result;
}

if (import.meta.main) {
  const result = await placedBrepHandoffFixture();
  console.log(JSON.stringify({ meshBytes: result.length, carriers: 2, poseOracle: "Three.js" }));
}
