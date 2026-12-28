import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, extname, join, relative, resolve } from "node:path";
import { parseArgs } from "node:util";
import ts from "typescript";

const { values, positionals } = parseArgs({ args: process.argv.slice(2), options: { workspace: { type: "string" } }, allowPositionals: true });
const workspace = resolve(values.workspace ?? process.cwd());
const ignored = new Set(["node_modules", "dist", "target"]);
const sources = new Set([".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs"]);
const typed = new Set([".ts", ".tsx", ".mts", ".cts"]);
const checked = new Set([...typed, ".json"]);
const missing = [];
let scanned = 0;

function scan(root) {
  for (const entry of readdirSync(root, { withFileTypes: true })) {
    const file = join(root, entry.name);
    if (entry.isDirectory()) {
      if (!entry.name.startsWith(".") && !ignored.has(entry.name)) scan(file);
      continue;
    }
    if (!entry.isFile() || !sources.has(extname(file))) continue;
    scanned++;
    const source = readFileSync(file, "utf8");
    for (const item of ts.preProcessFile(source, true, true).importedFiles) {
      const specifier = item.fileName;
      if ((!specifier.startsWith("./") && !specifier.startsWith("../")) || !checked.has(extname(specifier))) continue;
      const target = resolve(dirname(file), specifier);
      if (existsSync(target)) continue;
      const line = source.slice(0, item.pos).split("\n").length;
      missing.push({ source: relative(workspace, file), line, target: relative(workspace, target) });
    }
  }
}

if (!positionals.length) throw Error("Pass one or more source roots to audit");
for (const root of positionals) scan(resolve(workspace, root));
const generated = join(import.meta.dir, "🗑️generated");
mkdirSync(generated, { recursive: true });
const output = values.workspace ? "graph-import-audit-snapshot.json" : "graph-import-audit.json";
writeFileSync(join(generated, output), JSON.stringify({ workspace, scanned, missing }, null, 2)+"\n");
console.log(JSON.stringify({workspace, scanned, missing: missing.length, byRoot: Object.groupBy(missing.map(item => item.source), item => item.split("/").slice(0, 3).join("/"))}, (_, v) => Array.isArray(v) ? v.length : v));
