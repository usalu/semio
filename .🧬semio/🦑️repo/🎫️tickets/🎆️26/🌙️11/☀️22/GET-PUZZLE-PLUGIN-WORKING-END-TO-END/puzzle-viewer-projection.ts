import { mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { parsePlaygroundsForCrate } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🔎️discovery/🟦️.ts";
import { emitPlaygroundsTypeScript } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts";

type Row = Parameters<typeof emitPlaygroundsTypeScript>[0][number];
const root = process.cwd();
const crate = "🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust";
const output = "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated";
const variantNames = new Set(["puzzle2d", "puzzle3d", "puzzle5d"]);
const authored = new Map(parsePlaygroundsForCrate(join(root, crate, "Cargo.toml"), "puzzle", crate, root)
  .filter(row => variantNames.has(row.variant))
  .map(row => [row.variant, row]));
const project = (row: Row): Row => {
  const source = authored.get(row.variant);
  if (!source) return row;
  if (source.app !== row.app || source.cratePath !== row.cratePath || !source.viewerPath)
    throw new Error(`The source and projected Puzzle row differ for ${row.variant}`);
  const { viewerPath, examples, engines, assets, ...base } = row;
  if (viewerPath && viewerPath !== source.viewerPath)
    throw new Error(`The projected viewer path changed for ${row.variant}`);
  return { ...base, viewerPath: source.viewerPath, examples, engines, assets };
};
const jsonNames = ["🎠️playgrounds.json", "🚀️playgrounds.json"];
const tsName = "🎮️playgrounds/🟦️.ts";
const read = (name: string) => readFileSync(join(output, name), "utf8");
const snapshots = Object.fromEntries([...jsonNames, tsName].map(name => [name, read(name)]));
const projected: Record<string, string> = {};
const json = (rows: Row[]) => JSON.stringify(rows, null, 2) + "\n";
for (const name of jsonNames) {
  const rows: Row[] = JSON.parse(snapshots[name]);
  if (json(rows) !== snapshots[name]) throw new Error(`The generated JSON has other changes: ${name}`);
  if (rows.filter(row => authored.has(row.variant)).length !== variantNames.size)
    throw new Error(`The three Puzzle rows are missing from ${name}`);
  const next = rows.map(project);
  if (name === jsonNames[1]) {
    const previousTs = emitPlaygroundsTypeScript(rows).split("\n");
    const nextTs = emitPlaygroundsTypeScript(next).split("\n");
    const lines = snapshots[tsName].split("\n");
    for (const variant of variantNames) {
      const start = `\t{ variant: "${variant}",`;
      const index = lines.findIndex(line => line.startsWith(start));
      const previous = previousTs.find(line => line.startsWith(start));
      const replacement = nextTs.find(line => line.startsWith(start));
      if (lines[index] !== previous || !replacement)
        throw new Error(`The generated TypeScript row changed for ${variant}`);
      lines[index] = replacement;
    }
    projected[tsName] = lines.join("\n");
  }
  projected[name] = json(next);
}
const scratch = mkdtempSync(join(import.meta.dir, "🗑️generated", "viewer-projection-"));
try {
  const updates = Object.entries(projected).filter(([name, bytes]) => bytes !== snapshots[name]);
  updates.forEach(([, bytes], index) => writeFileSync(join(scratch, String(index)), bytes));
  for (const name of Object.keys(snapshots))
    if (read(name) !== snapshots[name]) throw new Error(`The catalog changed during projection: ${name}`);
  updates.forEach(([name], index) => renameSync(join(scratch, String(index)), join(output, name)));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
console.log("Projected three authored Puzzle viewer paths to both JSON catalogs and the TypeScript catalog.");
