// ⏱️ Converts a binary STL and an OBJ of about 20 MB through the host's sliced model step and reports the whole time, the
// longest the thread was not handed back and the size of the GLB. Run: node --experimental-transform-types model-import-timing.ts
import { modelFilesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🟦️.ts";

const SIDE = 448;
const at = (x: number, y: number): [number, number, number] => [x, y, Math.sin(x / 7) * Math.cos(y / 11) * 5];

function stl(): Uint8Array {
  const count = SIDE * SIDE * 2, bytes = new Uint8Array(84 + count * 50), words = new DataView(bytes.buffer);
  words.setUint32(80, count, true);
  let offset = 84;
  for (let x = 0; x < SIDE; x++)
    for (let y = 0; y < SIDE; y++)
      for (const face of [[at(x, y), at(x + 1, y), at(x + 1, y + 1)], [at(x, y), at(x + 1, y + 1), at(x, y + 1)]]) {
        face.forEach((point, corner) => point.forEach((value, axis) => words.setFloat32(offset + 12 + corner * 12 + axis * 4, value, true)));
        offset += 50;
      }
  return bytes;
}

function obj(): Uint8Array {
  const side = 600, lines: string[] = [];
  for (let x = 0; x <= side; x++) for (let y = 0; y <= side; y++) lines.push(`v ${at(x, y).map((value) => value.toFixed(4)).join(" ")}`);
  for (let x = 0; x < side; x++)
    for (let y = 0; y < side; y++) {
      const first = x * (side + 1) + y + 1;
      lines.push(`f ${first} ${first + side + 1} ${first + side + 2} ${first + 1}`);
    }
  return new TextEncoder().encode(lines.join("\n"));
}

for (const [name, bytes] of [["grid.stl", stl()], ["grid.obj", obj()]] as const) {
  const file = new File([bytes as BlobPart], name);
  let last = performance.now(), longest = 0, ticks = 0;
  const watch = setInterval(() => {
    const now = performance.now();
    longest = Math.max(longest, now - last);
    last = now;
  }, 1);
  const start = performance.now();
  const [model] = await modelFilesV1([file], 193_512, 128 * 1024 * 1024, { signal: new AbortController().signal, progress: () => ticks++ });
  const seconds = (performance.now() - start) / 1000;
  longest = Math.max(longest, performance.now() - last);
  clearInterval(watch);
  if (!model || !("file" in model)) throw new Error(`${name}: ${JSON.stringify(model)}`);
  console.log(`${name}: ${(bytes.length / 1e6).toFixed(1)} MB -> GLB ${(model.file.size / 1e6).toFixed(1)} MB in ${seconds.toFixed(2)} s, ${ticks} progress reports, longest block ${longest.toFixed(0)} ms`);
}
