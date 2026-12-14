/** Self and inclusive seconds per function and per file of a bun .cpuprofile: bun analyze.ts <file.cpuprofile> [top=40] */
import { readFileSync } from "node:fs";

type Node = { id: number; callFrame: { functionName: string; url: string; lineNumber: number }; children?: number[] };
const profile = JSON.parse(readFileSync(process.argv[2]!, "utf8")) as { nodes: Node[]; samples: number[]; timeDeltas: number[] };
const top = Number(process.argv[3] ?? 40);
const byId = new Map(profile.nodes.map((n) => [n.id, n]));
const parent = new Map<number, number>();
for (const n of profile.nodes) for (const c of n.children ?? []) parent.set(c, n.id);
const self = new Map<number, number>();
let total = 0;
for (let i = 0; i < profile.samples.length; i++) {
  const dt = profile.timeDeltas[i + 1] ?? profile.timeDeltas[i] ?? 0;
  self.set(profile.samples[i]!, (self.get(profile.samples[i]!) ?? 0) + dt);
  total += dt;
}
const key = (n: Node): string => `${n.callFrame.functionName || "(anonymous)"} ${n.callFrame.url.replace(/^.*\/(🔨️modules|🧰️framework|node_modules)\//u, "$1/").slice(-90)}:${n.callFrame.lineNumber + 1}`;
const fileOf = (n: Node): string => n.callFrame.url.replace(/^file:\/\//u, "").replace(/^.*\/(🔨️modules|🧰️framework|node_modules|🧪️tests)\//u, "$1/").slice(-100) || "(native)";
const selfByFn = new Map<string, number>();
const inclByFn = new Map<string, number>();
const selfByFile = new Map<string, number>();
for (const [id, t] of self) {
  const n = byId.get(id)!;
  selfByFn.set(key(n), (selfByFn.get(key(n)) ?? 0) + t);
  selfByFile.set(fileOf(n), (selfByFile.get(fileOf(n)) ?? 0) + t);
  const seen = new Set<string>();
  for (let at: number | undefined = id; at !== undefined; at = parent.get(at)) {
    const k = key(byId.get(at)!);
    if (seen.has(k)) continue;
    seen.add(k);
    inclByFn.set(k, (inclByFn.get(k) ?? 0) + t);
  }
}
const show = (title: string, m: Map<string, number>): void => {
  console.log(`\n== ${title} (total ${(total / 1e6).toFixed(1)} s)`);
  for (const [k, v] of [...m].sort((a, b) => b[1] - a[1]).slice(0, top)) console.log(`${(v / 1e6).toFixed(2).padStart(7)} s ${((100 * v) / total).toFixed(1).padStart(5)} %  ${k}`);
};
show("self by function", selfByFn);
show("inclusive by function", inclByFn);
show("self by file", selfByFile);
