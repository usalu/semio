/** 🔎️ Inventories explicitly named relative source and JSON module imports within the selected live source tree. */
import { existsSync } from "node:fs";
import { dirname, extname, join, relative, resolve } from "node:path";

const workspace = process.cwd();
const args = process.argv.slice(2);
const includeTests = args.includes("--include-tests");
const scopes = args.filter(arg => arg !== "--include-tests");
if (scopes.length === 0) throw Error("Provide one or more workspace source directories");
const parsers = new Map(["ts", "tsx", "js", "jsx"].map(loader => [loader, new Bun.Transpiler({ loader })]));
const inputs = new Bun.Glob("**/*.{ts,tsx,js,jsx,mts,mjs,cts,cjs}");
const missing = [], failures = [];
let files = 0, edges = 0;
for (const name of scopes) {
  const scope = resolve(workspace, name);
  for await (const source of inputs.scan({ cwd: scope, onlyFiles: true, followSymlinks: false })) {
    if (/\.d\.[cm]?ts$/u.test(source) || (!includeTests && (source.includes("🧪") || /\.(?:test|spec)\.[jt]sx?$/u.test(source)))) continue;
    const file = join(scope, source);
    const kind = extname(source).slice(1).replace(/^[cm]/u, "");
    files++;
    try {
      const code = (await Bun.file(file).text()).replace(/^#![^\r\n]*/u, "");
      for (const specifier of parsers.get(kind).scanImports(code)) {
        if (!specifier.path.startsWith(".") || !/\.(?:[cm]?[jt]sx?|json)$/u.test(specifier.path)) continue;
        const target = resolve(dirname(file), specifier.path);
        edges++;
        if (!existsSync(target)) missing.push({ from: relative(workspace, file), to: relative(workspace, target), kind: specifier.kind });
      }
    } catch (error) {
      failures.push({ file: relative(workspace, file), error: error.message });
    }
  }
}
console.log(JSON.stringify({ files, edges, missing: missing.sort((left, right) => left.from.localeCompare(right.from)), failures }, null, 2));
