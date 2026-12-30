import { readFileSync } from "node:fs";
const load = async (file) => (await WebAssembly.instantiate(readFileSync(new URL(file, import.meta.url)))).instance.exports;
const scalar = await load("./scalar.wasm"), lanes = await load("./lanes.wasm");
for (const lensed of [0, 1]) for (const wild of [0, 1]) {
  const a = scalar.run(0, lensed, 200000, wild), b = lanes.run(1, lensed, 200000, wild), c = lanes.run(0, lensed, 200000, wild);
  console.log(`lens ${lensed} wild ${wild} equal ${a === b && a === c} ${a}`);
}
for (const lensed of [0, 1]) {
  const best = [1e9, 1e9];
  for (let round = 0; round < 9; round++) for (const [slot, module] of [[0, scalar], [1, lanes]]) {
    const start = performance.now(); module.run(slot, lensed, 400000, 0); best[slot] = Math.min(best[slot], performance.now() - start);
  }
  console.log(`lens ${lensed} scalar ${best[0].toFixed(0)} ms, simd ${best[1].toFixed(0)} ms, ratio ${(best[0] / best[1]).toFixed(2)}`);
}
