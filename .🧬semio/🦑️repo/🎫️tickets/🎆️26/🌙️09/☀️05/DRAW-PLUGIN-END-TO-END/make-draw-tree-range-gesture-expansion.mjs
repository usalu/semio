/** 🧩 Composes the coordinator gesture with the complete view expansion and message contract. */
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname } from "node:path";

const output = ".cache/drgm";
const inputs = [".cache/drtx", ".cache/drex", ".cache/drgq"];
const sources = new Map();
for (const stage of inputs) {
  const manifest = JSON.parse(await readFile(stage + "/stage.json", "utf8"));
  for (const [path, base] of Object.entries(manifest.bases)) {
    const source = await readFile(stage + "/tree/" + path);
    if (!sources.has(path)) {
      sources.set(path, { base, source });
      continue;
    }
    const earlier = sources.get(path);
    if (!path.endsWith("🪟️tree-windows/🟦️.ts") || earlier.base !== base) throw new Error("Unresolved overlap in " + path);
    let joined = earlier.source.toString();
    const later = source.toString();
    for (const line of ['import type { TreeRowReuseV1 } from "../♻️tree-row-reuse/🟦️.ts";', "  readonly reuse?: TreeRowReuseV1;"]) {
      if (!later.split(/\r?\n/u).includes(line) || joined.includes(line)) throw new Error("Unexpected overlap content");
    }
    joined = joined.replace("import { type UiInterpreterContext }", 'import type { TreeRowReuseV1 } from "../♻️tree-row-reuse/🟦️.ts";\r\nimport { type UiInterpreterContext }');
    joined = joined.replace("export type TreeWalkContextV1 = {\r\n", "export type TreeWalkContextV1 = {\r\n  readonly reuse?: TreeRowReuseV1;\r\n");
    if (!joined.includes("readonly captureExpansion?") || !joined.includes("readonly reuse?")) throw new Error("Missing composed view feature");
    sources.set(path, { base, source: Buffer.from(joined) });
  }
}
for (const [path, { source }] of sources) {
  const destination = output + "/tree/" + path;
  await mkdir(dirname(destination), { recursive: true });
  await writeFile(destination, source, { flag: "wx" });
}
const bases = Object.fromEntries([...sources].map(([path, value]) => [path, value.base]));
await writeFile(output + "/stage.json", JSON.stringify({ version: 1, id: "draw-tree-range-gesture-coordinator-expansion", lane: "agent", title: "Draw Tree Range Gesture With Complete Expansion", bases, deletes: [] }, null, 2) + "\n", { flag: "wx" });
console.log(Object.keys(bases).length + " guarded paths");
