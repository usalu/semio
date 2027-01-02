import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
import ts from "typescript";

const root = process.cwd();
const fallbackExtensions = ["", ".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".json"];
const sourceExtension = /\.[cm]?[tj]sx?$/u;
const visited = new Set<string>();
const missing: { owner: string; specifier: string }[] = [];
const pending = process.argv.slice(2).map(path => resolve(root, path));

const regularFile = (file: string): boolean => existsSync(file) && statSync(file).isFile();

while (pending.length > 0) {
  const file = pending.pop()!;
  if (visited.has(file)) continue;
  visited.add(file);
  if (!regularFile(file)) throw Error(`Missing audit entry ${relative(root, file)}`);
  if (!sourceExtension.test(file)) continue;
  const scan = ts.preProcessFile(readFileSync(file, "utf8"), true, true);
  for (const { fileName: specifier } of scan.importedFiles) {
    if (!specifier.startsWith("./") && !specifier.startsWith("../")) continue;
    const target = resolve(dirname(file), specifier.replace(/[?#].*$/u, ""));
    const candidates = [
      ...fallbackExtensions.map(extension => target + extension),
      ...fallbackExtensions.slice(1).map(extension => resolve(target, `index${extension}`)),
    ];
    const found = candidates.find(regularFile);
    if (found) pending.push(found);
    else missing.push({ owner: relative(root, file), specifier });
  }
}

console.log(JSON.stringify({ visited: visited.size, missing }, null, 2));
process.exitCode = missing.length ? 1 : 0;
