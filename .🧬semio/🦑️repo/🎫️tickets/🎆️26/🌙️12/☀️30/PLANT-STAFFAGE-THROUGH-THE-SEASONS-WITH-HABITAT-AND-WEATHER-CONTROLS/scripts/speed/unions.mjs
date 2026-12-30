/** 🔬️ Counts and times the unions of a run without touching the module: the polygon source is instrumented as node loads it. */
import { registerHooks } from "node:module";
globalThis.UNIONS = [];
registerHooks({
  load: (url, context, next) => {
    const loaded = next(url, context);
    if (!decodeURI(url).includes("🔺️polygon/")) return loaded;
    const source = String(loaded.source).replace("export function unionPolygons(", "export function unionPolygons(input: any) { const from = performance.now(); const out = united(input); globalThis.UNIONS.push([input.length, input.reduce((s: number, r: any) => s + r.length, 0), performance.now() - from, out.reduce((s: number, r: any) => s + r.length, 0)]); return out; }\nfunction united(");
    return { ...loaded, source };
  },
});
process.on("exit", () => {
  const all = globalThis.UNIONS;
  const sum = (i) => all.reduce((s, u) => s + u[i], 0);
  console.log(`unions ${all.length}, polygons ${sum(0)}, vertices ${sum(1)}, out ${sum(3)}, ms ${sum(2).toFixed(0)}`);
  for (const [lo, hi] of [[1, 1], [2, 3], [4, 10], [11, 50], [51, 1e9]]) {
    const some = all.filter((u) => u[0] >= lo && u[0] <= hi);
    console.log(`  ${lo}-${hi}: ${some.length} unions, ${some.reduce((s, u) => s + u[1], 0)} vertices, ${some.reduce((s, u) => s + u[2], 0).toFixed(0)} ms`);
  }
});
