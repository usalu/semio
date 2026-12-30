import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, extname, relative, resolve } from "node:path";
import ts from "typescript";

const root = resolve(process.argv[2]);
const scopes = process.argv.slice(3);
const ignored = new Set([".cache", "node_modules", "target", "🪞️mirror"]);
const missing = [];
let files = 0;
const pending = scopes.map(scope => resolve(root, scope));
for (const directory of pending) {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const source = resolve(directory, entry.name);
    if (entry.isDirectory() && !ignored.has(entry.name)) pending.push(source);
    if (!entry.isFile() || !/\.[mc]?tsx?$/.test(entry.name) || entry.name.endsWith(".d.ts")) continue;
    files++;
    const imports = ts.preProcessFile(readFileSync(source, "utf8"), true, true).importedFiles;
    for (const imported of imports) {
      if (!imported.fileName.startsWith(".")) continue;
      const path = imported.fileName.split(/[?#]/, 1)[0];
      const extension = extname(path);
      if (!/^\.(?:[mc]?[jt]sx?|json)$/.test(extension)) continue;
      const target = resolve(dirname(source), path);
      const authored = /^\.[mc]?jsx?$/.test(extension)
        ? [target, target.slice(0, -extension.length) + extension.replace("j", "t")]
        : [target];
      if (!authored.some(path => existsSync(path) && statSync(path).isFile())) {
        missing.push({ source: relative(root, source), target: relative(root, target) });
      }
    }
  }
}
console.log(JSON.stringify({ root, files, missing }, null, 2));
