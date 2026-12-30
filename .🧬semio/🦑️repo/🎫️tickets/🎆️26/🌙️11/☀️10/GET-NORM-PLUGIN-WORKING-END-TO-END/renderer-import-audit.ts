/** 🧭️ Checks the authored renderer's relative module references with TypeScript's bundler resolver. */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import ts from "typescript";

const root = resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine");
const options: ts.CompilerOptions = {
  moduleResolution: ts.ModuleResolutionKind.Bundler,
  allowImportingTsExtensions: true,
  resolveJsonModule: true,
  jsx: ts.JsxEmit.ReactJSX,
};
const cache = ts.createModuleResolutionCache(root, path => path, options);
const missing: { file: string; specifier: string }[] = [];
let files = 0, imports = 0;

for (const entry of readdirSync(root, { recursive: true, withFileTypes: true })) {
  if (!entry.isFile() || !/\.[cm]?tsx?$/u.test(entry.name)) continue;
  const file = join(entry.parentPath, entry.name);
  files++;
  for (const { fileName: specifier } of ts.preProcessFile(readFileSync(file, "utf8"), true, true).importedFiles) {
    if (!specifier.startsWith("./") && !specifier.startsWith("../")) continue;
    imports++;
    const path = specifier.replace(/\?(?:raw|url|inline)$/u, "");
    if (existsSync(resolve(dirname(file), path)) || ts.resolveModuleName(path, file, options, ts.sys, cache).resolvedModule) continue;
    missing.push({ file: relative(root, file), specifier });
  }
}

missing.sort((first, second) => first.file.localeCompare(second.file) || first.specifier.localeCompare(second.specifier));
console.log(JSON.stringify({ files, imports, missing }, null, 2));
if (missing.length) process.exitCode = 1;
