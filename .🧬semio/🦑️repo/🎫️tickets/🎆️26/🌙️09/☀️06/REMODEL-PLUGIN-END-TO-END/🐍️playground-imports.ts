/** 🕸️ Lists unresolved relative imports of the playground copy (and syntax errors), with the non-test files that import them. Usage: bun <this file> [copy] */
import { readdirSync, readFileSync, existsSync, statSync } from "node:fs";
import { dirname, join, resolve, relative } from "node:path";

const root = resolve(process.argv[2] ?? `${process.env.HOME}/.rb/pg`);
const loaders = { ts: new Bun.Transpiler({ loader: "ts" }), tsx: new Bun.Transpiler({ loader: "tsx" }) };
const files: string[] = [];
const walk = (directory: string) => {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    if (["node_modules", "target", "🗑️generated", ".deps", ".cache", "🧪️tests", "📖️stories"].includes(entry.name)) continue;
    const path = join(directory, entry.name);
    if (entry.isDirectory()) walk(path);
    else if (/\.(ts|tsx|mts)$/.test(entry.name) && !/\.(test|spec|stories|d)\.tsx?$/.test(entry.name)) files.push(path);
  }
};
for (const top of ["🧰️framework", "✏️s"]) walk(join(root, top));
const suffixes = ["", ".ts", ".tsx", ".js", ".mjs", ".json", "/index.ts", "/index.tsx", "/index.js"];
const found = (path: string) => [path, path.replace(/\.js$/u, ".ts"), path.replace(/\.js$/u, ".tsx")].some(base => suffixes.some(suffix => existsSync(base + suffix) && statSync(base + suffix).isFile()));
const missing = new Map<string, string[]>(), broken: string[] = [];
for (const file of files) {
  const source = readFileSync(file, "utf8").replace(/^#!.*/u, "");
  let imports;
  try {
    const loader = file.endsWith(".tsx") ? loaders.tsx : loaders.ts;
    imports = loader.scanImports(source);
    loader.transformSync(source);
  } catch (error) {
    broken.push(`${relative(root, file)}: ${String((error as { errors?: unknown[] }).errors?.[0] ?? error).slice(0, 200)}`);
    continue;
  }
  for (const { path } of imports) {
    if (!path.startsWith(".")) continue;
    const target = resolve(dirname(file), path.split("?")[0]!);
    if (found(target)) continue;
    const key = relative(root, target);
    missing.set(key, [...(missing.get(key) ?? []), relative(root, file)]);
  }
}
for (const [target, importers] of [...missing].sort()) console.log(`MISSING ${target}\n  <- ${importers.slice(0, 4).join("\n  <- ")}${importers.length > 4 ? `\n  (+${importers.length - 4})` : ""}`);
for (const row of broken) console.log(`BROKEN ${row}`);
console.log(`files ${files.length} missing ${missing.size} broken ${broken.length}`);
