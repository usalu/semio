/** 🔎️ Checks authored relative source imports before starting a release snapshot. */
import { readdirSync } from "node:fs";
import { dirname, extname, join, relative, resolve } from "node:path";
import ts from "typescript";

const roots = [
  "✏️s",
  "🧰️framework/🔨️modules",
  "🧰️framework/🛍️products/💻️os",
  "🧰️framework/🛍️products/🦑️repo",
];
const ignored = new Set(["node_modules", "dist", "target"]);
const sources = new Set([".ts", ".tsx", ".mts", ".cts", ".mjs", ".cjs", ".js", ".jsx"]);
const generatedBindings = /\/🕸️bindings\/(?:cad_geometry|flow_core)\.js$/u;
const workspace = process.cwd();
const problems: { file: string; specifier: string }[] = [];
const generated: { file: string; specifier: string }[] = [];
let checked = 0;
for (const location of roots) {
  const directories = [resolve(workspace, location)];
  let directory: string | undefined;
  while ((directory = directories.pop()) !== undefined) {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      const file = join(directory, entry.name);
      if (entry.isDirectory()) {
        if (!entry.name.startsWith(".") && !ignored.has(entry.name)) directories.push(file);
        continue;
      }
      const extension = extname(entry.name);
      if (!entry.isFile() || !sources.has(extension)) continue;
      const code = await Bun.file(file).text();
      const imports = ts.preProcessFile(code, true, true).importedFiles;
      checked++;
      for (const { fileName: specifier } of imports) {
        if (!/^\.\.?\//u.test(specifier) || specifier.includes("🤖️generated/")) continue;
        const suffix = extname(specifier);
        if (!sources.has(suffix) && suffix !== ".json") continue;
        try {
          Bun.resolveSync(specifier, dirname(file));
        } catch {
          const missing = { file: relative(workspace, file), specifier };
          (generatedBindings.test(specifier) ? generated : problems).push(missing);
        }
      }
    }
  }
  console.log(JSON.stringify({ location, checked }));
}
console.log(JSON.stringify({ checked, problems, generated }));
if (problems.length) process.exitCode = 1;
