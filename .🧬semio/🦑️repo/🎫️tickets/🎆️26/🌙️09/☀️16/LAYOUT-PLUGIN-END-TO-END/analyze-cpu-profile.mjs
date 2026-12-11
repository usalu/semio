import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const root = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
for (const name of readdirSync(root).filter(name => name.endsWith(".cpuprofile"))) {
  const profile = JSON.parse(readFileSync(join(root, name), "utf8"));
  const nodes = new Map(profile.nodes.map(node => [node.id, node]));
  const parent = new Map();
  for (const node of profile.nodes) for (const child of node.children ?? []) parent.set(child, node.id);
  const selected = profile.nodes.filter(node => /_lowerImportBackwardsCompat|AsyncTask|_trampoline23/.test(node.callFrame.functionName)).sort((a, b) => (b.hitCount ?? 0) - (a.hitCount ?? 0)).slice(0, 12);
  if (!selected.length) continue;
  const frame = node => `${node.callFrame.functionName || "(anonymous)"}@${node.callFrame.url.split("/").at(-1)}:${node.callFrame.lineNumber + 1}`;
  for (const node of selected) { let current = node.id; const ancestry = []; for (let i = 0; i < 12 && current !== undefined; i++) { const item = nodes.get(current); if (!item) break; ancestry.push(frame(item)); current = parent.get(current); } console.log(JSON.stringify({ file: name, hits: node.hitCount ?? 0, ancestry })); }
}
