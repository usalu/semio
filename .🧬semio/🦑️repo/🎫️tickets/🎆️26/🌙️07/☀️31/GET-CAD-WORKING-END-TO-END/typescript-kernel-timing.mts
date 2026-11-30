import { SemioGeometrySession } from "../../../../../../../✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🟦️.ts";

const session = new SemioGeometrySession();
const time = async <T>(label: string, run: () => Promise<T>): Promise<T> => {
  const start = performance.now();
  const value = await run();
  console.log(label, Math.round(performance.now() - start), "ms");
  return value;
};
const box = await time("box (includes wasm init)", () => session.invoke<{ handle: string }>("box", { width: 2, depth: 3, height: 4 }));
await time("box again", () => session.invoke<{ handle: string }>("box", { width: 2, depth: 3, height: 4 }));
await time("volume", () => session.invoke("volume", { shape: box.handle }));
await time("centerOfMass", () => session.invoke("centerOfMass", { shape: box.handle }));
await time("tessellate", () => session.invoke("tessellate", { shape: box.handle, tolerance: 0.1 }));
await time("deconstruct", () => session.invoke("deconstruct", { shape: box.handle }));
await time("translate", () => session.invoke("translate", { shape: box.handle, offset: [1, 0, 0] }));
let steps = 0;
await time("close maximumItems=100000", () => session.close({ maximumItems: 100000, onProgress: () => { steps += 1; } }));
console.log("close steps", steps);
