/** 🔎️ Parses source imports to find missing literal dependencies in the Architect browser closure. */
import { existsSync, lstatSync, readFileSync } from "node:fs";
import { dirname, extname, join, relative, resolve } from "node:path";

const roots = process.argv.slice(2);
const types = new Map<string, "ts" | "tsx" | "js" | "jsx">([
  [".ts", "ts"], [".mts", "ts"], [".cts", "ts"], [".tsx", "tsx"],
  [".mjs", "js"], [".cjs", "js"], [".js", "js"], [".jsx", "jsx"],
] as const);
const parsers = new Map([...new Set(types.values())].map(loader => [loader, new Bun.Transpiler({ loader })]));
const explicit = new Set([...types.keys(), ".json", ".css"]);
const skipped = new Set(["node_modules", ".git", ".cache", "target", "dist"]);
const walk = new Bun.Glob("**/*");
for (const prefix of roots) {
  let scanned = 0, failed = 0;
  const missing: [string, string, string][] = [];
  for (const local of walk.scanSync({ cwd: prefix, onlyFiles: true, followSymlinks: false })) {
    if (/\.d\.[cm]?ts$/u.test(local)) continue;
    if (local.split(/[\\/]/u).some(part => skipped.has(part))) continue;
    const loader = types.get(extname(local));
    if (!loader) continue;
    const source = join(prefix, local);
    if (!lstatSync(source).isFile()) continue;
    try {
      const text = readFileSync(source, "utf8").replace(/^#![^\r\n]*/u, "");
      const imports = parsers.get(loader)!.scanImports(text);
      scanned += 1;
      for (const { path } of imports) {
        if (!path.startsWith("./") && !path.startsWith("../")) continue;
        const clean = path.split(/[?#]/u, 1)[0]!;
        if (!explicit.has(extname(clean))) continue;
        const target = resolve(dirname(source), clean);
        if (!existsSync(target)) missing.push([relative(process.cwd(), source), path, relative(process.cwd(), target)]);
      }
    } catch (error) {
      failed += 1;
      if (failed <= 3) console.error(source + ": " + String(error).split("\n")[0]);
    }
  }
  console.log(JSON.stringify({ root: prefix, scanned, failed, missing }));
}
