/** 📏️ Lists the active lines and bytes of every source file of a crate's closure, the largest count over the repository limits' cfg sets. Usage: repo <this file> <crate root file>... */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
const tree = process.cwd();
const { readRustSourceClosureV1 } = await import(join(tree, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const { limitsCfgSetsV1 } = await import(join(tree, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts"));
for (const root of process.argv.slice(2)) {
  const files = new Map<string, { lines: number; bytes: number }>();
  for (const set of limitsCfgSetsV1([]) as { cfg: string[] }[]) for (const input of await readRustSourceClosureV1([join(tree, root)], tree, set.cfg, async (path: string) => existsSync(path) ? readFileSync(path) : null)) if (input.kind !== "embedded") files.set(input.path, { lines: Math.max(input.activeLines, files.get(input.path)?.lines ?? 0), bytes: input.bytes });
  console.log(`# ${root}`);
  for (const [path, one] of [...files].sort((a, b) => b[1].lines - a[1].lines)) console.log(`${one.lines}\t${one.bytes}\t${path}`);
  console.log(`# total ${[...files.values()].reduce((sum, one) => sum + one.lines, 0)} lines, ${[...files.values()].reduce((sum, one) => sum + one.bytes, 0)} bytes, ${files.size} files`);
}
