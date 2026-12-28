import { readdir, readFile, stat } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";

const root = process.cwd();
const roots = process.argv.slice(2).map(path => resolve(root, path));
const declarations = /\b(?:from\s+|import\s*(?:\(\s*)?)["'](\.{1,2}\/[^"'\r\n]*?\.json)["']/gu;
const positions = [];
let scanned = 0, imports = 0;
const directories = [...roots];
while (directories.length) {
  const directory = directories.pop();
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) {
      if (!entry.name.startsWith(".") && entry.name !== "node_modules" && entry.name !== "target") directories.push(path);
      continue;
    }
    if (!entry.isFile() || !/\.[mc]?tsx?$/u.test(entry.name)) continue;
    const source = await readFile(path, "utf8");
    scanned++;
    for (const match of source.matchAll(declarations)) {
      imports++;
      const target = resolve(dirname(path), match[1]);
      try { await stat(target); }
      catch (failure) {
        if (failure.code !== "ENOENT") throw failure;
        positions.push({ source: relative(root, path), target: relative(root, target) });
      }
    }
  }
}
positions.sort((left, right) => left.source.localeCompare(right.source));
console.log(JSON.stringify({ scanned, imports, unresolved: positions }));
