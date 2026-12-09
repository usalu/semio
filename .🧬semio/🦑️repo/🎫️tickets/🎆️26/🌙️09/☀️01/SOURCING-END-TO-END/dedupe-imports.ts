/** 🧽️ Removes named imports that a module already binds through another import line or a lazy loader, the residue of an interrupted import rewrite. */
import { readFileSync, writeFileSync } from "node:fs";
const line = /^import\s*\{([^}]*)\}\s*from\s*("[^"]+");\s*$/;
for (const file of process.argv.slice(2)) {
  const rows = readFileSync(file, "utf8").split("\n");
  const bound = new Map<string, number>();
  rows.forEach((row, index) => { const lazy = /^const ([A-Za-z0-9_$]+)=\(\.\.\.input/.exec(row); if (lazy) bound.set(lazy[1], index); });
  const names = (spec: string) => spec.split(",").map(name => name.trim()).filter(Boolean);
  const owners = new Map<string, number[]>();
  rows.forEach((row, index) => { const match = line.exec(row); if (match) for (const name of names(match[1])) owners.set(name, [...(owners.get(name) ?? []), index]); });
  const drop = new Map<number, Set<string>>();
  for (const [name, at] of owners) {
    const lines = bound.has(name) ? at : at.length > 1 ? [...at].sort((a, b) => names(line.exec(rows[a])![1]).length - names(line.exec(rows[b])![1]).length).slice(0, -1) : [];
    for (const index of lines) drop.set(index, new Set([...(drop.get(index) ?? []), name]));
  }
  if (!drop.size) continue;
  const out = rows.flatMap((row, index) => {
    const gone = drop.get(index); if (!gone) return [row];
    const match = line.exec(row)!, kept = names(match[1]).filter(name => !gone.has(name.split(/\s+as\s+/).pop()!));
    return kept.length ? [`import { ${kept.join(", ")} } from ${match[2]};`] : [];
  });
  writeFileSync(file, out.join("\n"));
  console.log(`${[...drop.values()].map(set => [...set].join(",")).join(";")} ${file}`);
}
