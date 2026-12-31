/** ⚖️ The gate's reading of every workspace lock beside Cargo's own answers on the page `locks-proven-2026-12-31.md` of live-is-whole: every workspace where the two differ, and the counts.
 * usage: repo tools exec bun -- gate-locks-compare.ts <page> (reads the staged module copied to `🗑️generated/m`) */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../.."), crates = await import("./🗑️generated/m/crates.ts"), tree = crates.gateDiskTreeV1(root), rows: any[] = [];
let section = "";
for (const line of readFileSync(process.argv[2]!, "utf8").split("\n")) {
  if (line.startsWith("## ")) section = line.slice(3);
  const found = /^(?:- |\| )`([^`]+)`/.exec(line);
  if (found) rows.push({ section, workspace: found[1] });
}
const out = rows.map((row) => {
  const manifest = row.workspace === "." ? "Cargo.toml" : row.workspace.replace(/\/?Cargo\.(toml|lock)$/, "") + "/Cargo.toml";
  let gaps: any[] | undefined;
  try { gaps = crates.gateLockGapsV1(manifest, tree); } catch (error) { return { ...row, error: String(error).slice(0, 200) }; }
  return { ...row, gaps: gaps!.length, first: gaps!.slice(0, 2).map(crates.gateLockLineV1) };
});
writeFileSync(join(import.meta.dir, "🗑️generated", "gate-locks-compare.json"), JSON.stringify(out, null, 1));
console.log(JSON.stringify([...new Set(rows.map((row) => row.section))]));
console.log(out.length);
