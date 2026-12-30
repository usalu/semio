import { readFile, stat } from "node:fs/promises";
import { dirname, extname, relative, resolve } from "node:path";

const root = process.cwd();
const transpilers = new Map([
  ["ts", new Bun.Transpiler({ loader: "ts" })],
  ["tsx", new Bun.Transpiler({ loader: "tsx" })],
  ["js", new Bun.Transpiler({ loader: "js" })],
  ["jsx", new Bun.Transpiler({ loader: "jsx" })],
]);
const visited = new Set<string>();
const queue = process.argv.slice(2).map(entry => resolve(root, entry));
const unresolved = new Map<string, { importing: string; specifier: string }>();

while (queue.length) {
  const file = queue.pop()!;
  if (visited.has(file)) continue;
  const local = relative(root, file);
  if (local.startsWith("../") || local.split("/").includes("node_modules")) continue;
  visited.add(file);
  const extension = extname(file).slice(1);
  const compiler = transpilers.get(extension === "mjs" || extension === "cjs" ? "js" : extension === "mts" || extension === "cts" ? "ts" : extension);
  if (!compiler) continue;
  const info = await stat(file);
  if (info.size > 1_048_576) throw Error(`Source read exceeds audit ceiling: ${local}`);
  const source = (await readFile(file, "utf8")).replace(/^#![^\n]*\n/u, "");
  for (const { path: specifier, kind } of compiler.scanImports(source)) {
    if (!specifier.startsWith(".") || kind === "dynamic-import") continue;
    try {
      queue.push(Bun.resolveSync(specifier, dirname(file)));
    } catch (error) {
      if (!(error instanceof Error) || !/cannot find module|module not found/i.test(error.message)) throw error;
      unresolved.set(resolve(dirname(file), specifier), { importing: local, specifier });
    }
  }
}

for (const missing of unresolved.values()) console.log(JSON.stringify(missing));
console.log(JSON.stringify({ visited: visited.size, unresolved: unresolved.size }));
