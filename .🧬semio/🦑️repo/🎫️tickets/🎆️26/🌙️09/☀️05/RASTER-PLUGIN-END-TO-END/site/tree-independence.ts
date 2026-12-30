/** 🧷️ Proves a bundle tree depends on nothing outside itself: no link leaves it, and every interface file the check copy holds is the same in it.
 * <bun> <this file> <tree> <check copy> <live workspace> */
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, readlinkSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const [tree, check, live] = process.argv.slice(2).map((path) => resolve(path));
const leaving: string[] = [];
let links = 0;
const walk = (folder: string): void => {
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) walk(path);
    else if (entry.isSymbolicLink()) {
      links++;
      const target = resolve(dirname(path), readlinkSync(path));
      if (target.startsWith(check + "/") || target.startsWith(live + "/") || target === check || target === live) leaving.push(`${path} -> ${target}`);
    }
  }
};
walk(tree!);
console.log(`links ${links}, leading into the check copy or live ${leaving.length}`);
for (const row of leaving.slice(0, 10)) console.log(row);

const roots = ["🧰️framework", "✏️s", "🌎️hub"], source = /\.(?:tsx?|json|css|rs|toml)$/u;
const digest = (path: string) => createHash("sha256").update(readFileSync(path)).digest("hex");
const differs: string[] = [], added: string[] = [];
let compared = 0;
const compare = (folder: string): void => {
  for (const entry of readdirSync(join(tree!, folder), { withFileTypes: true })) {
    const path = `${folder}/${entry.name}`;
    if (entry.isDirectory()) { if (!["node_modules", "target", ".cache", "dist", "📤️distribution", "🗑️generated", ".🧬semio", "🤖️generated"].includes(entry.name)) compare(path); }
    else if (entry.isFile() && source.test(entry.name)) {
      if (!existsSync(join(check!, path))) added.push(path);
      else if (compared++, digest(join(tree!, path)) !== digest(join(check!, path))) differs.push(path);
    }
  }
};
for (const root of roots) compare(root);
console.log(`source files equal to the check copy ${compared - differs.length} of ${compared}; differing ${differs.length}; only in the tree (filled from live) ${added.length}`);
for (const path of differs.slice(0, 20)) console.log(`differs ${path}`);
for (const path of added.filter((path) => /\.(?:tsx?|css)$/u.test(path) && !/test|story|stories/u.test(path)).slice(0, 30)) console.log(`live-only ${path}`);
process.exit(leaving.length || differs.length ? 1 : 0);
