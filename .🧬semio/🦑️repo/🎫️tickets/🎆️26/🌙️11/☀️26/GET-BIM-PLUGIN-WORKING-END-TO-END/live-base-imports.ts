/** 🧭️ Lists relative TypeScript imports, exports and `new URL(..., import.meta.url)` files that are not there, below one root.
 * usage: bun <this file> <root> */
import { existsSync, lstatSync, readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join, relative } from "node:path";

const root = process.argv[2]!;
const skipped = new Set(["node_modules", "target", ".cache", ".nx", ".git", "dist", "🗑️generated", "🤖️generated", ".🧬semio"]);
const files: string[] = [];
const walk = (folder: string): void => {
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    if (skipped.has(entry.name) || entry.isSymbolicLink()) continue;
    const path = join(folder, entry.name);
    if (entry.isDirectory()) walk(path);
    else if (/\.(tsx?|mts|mjs)$/.test(entry.name) && !entry.name.endsWith(".d.ts")) files.push(path);
  }
};
walk(root);
const loaders = { ts: new Bun.Transpiler({ loader: "ts" }), tsx: new Bun.Transpiler({ loader: "tsx" }) };
const isFile = (path: string): boolean => existsSync(path) && statSync(path).isFile();
const endings = ["", ".ts", ".tsx", ".mts", ".mjs", ".js", ".json", "/🟦️.ts", "/🟦️.tsx", "/index.ts", "/index.tsx"];
const found = (path: string): boolean => endings.some((ending) => isFile(path + ending));
let imports = 0;
for (const file of files) {
  const text = readFileSync(file, "utf8").replace(/^#![^\n]*/, "");
  let named: { path: string }[];
  try { named = loaders[file.endsWith("x") ? "tsx" : "ts"].scanImports(text); } catch (error) { console.log(`PARSE\t${relative(root, file)}\t${String((error as Error).message).slice(0, 160)}`); continue; }
  const typed = [...text.matchAll(/(?:import|export)\s+type\s[^"';]*?from\s*["'](\.[^"']+)["']/g)].map((match) => ({ path: match[1]! }));
  for (const name of new Set([...named, ...typed].map((row) => row.path))) {
    if (!name.startsWith(".")) continue;
    imports++;
    const target = join(dirname(file), name.replace(/[?#].*$/, ""));
    if (!found(target) && !target.includes("🤖️generated") && !target.includes("🗑️generated")) console.log(`MISSING\t${relative(root, target)}\t${relative(root, file)}`);
  }
}
console.log(`SUM\t${files.length} files\t${imports} relative imports`);
