/** 🧮️ Typechecks the React renderer project as it is now, or as it was before the hub files were brought in (backup overlay, tree untouched).
 * repo tools exec bun -- <this file> current|before <output.json>, from the workspace root. */
import { readFileSync, existsSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { homedir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";

const [mode, output, root] = process.argv.slice(2), workspace = resolve(root ?? process.cwd());
if ((mode !== "current" && mode !== "before") || !output) throw new Error("current|before <output.json>");
const ts = createRequire(join(workspace, "package.json"))("typescript") as typeof import("typescript");
const keep = join(homedir(), ".l", "raster-pages-backup");
const overlay = new Map<string, string | null>();
if (mode === "before") for (const line of readFileSync(join(keep, "all-files.tsv"), "utf8").split("\n").filter(Boolean)) {
  const path = line.split("\t")[1]!;
  const saved = [join(keep, path), join(keep, "second", path)].find(existsSync);
  overlay.set(resolve(workspace, path), saved ? readFileSync(saved, "utf8") : null);
}
const config = resolve(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/tsconfig.json");
const parsed = ts.parseJsonConfigFileContent(ts.readConfigFile(config, ts.sys.readFile).config, ts.sys, dirname(config), { noEmit: true, incremental: false }, config);
const host = ts.createCompilerHost(parsed.options);
const exists = host.fileExists.bind(host), read = host.readFile.bind(host);
host.fileExists = (file) => (overlay.has(resolve(file)) ? overlay.get(resolve(file)) !== null : exists(file));
host.readFile = (file) => (overlay.has(resolve(file)) ? (overlay.get(resolve(file)) ?? undefined) : read(file));
const roots = parsed.fileNames.filter((file) => overlay.get(resolve(file)) !== null);
const program = ts.createProgram({ rootNames: roots, options: parsed.options, host });
const rows = ts.getPreEmitDiagnostics(program).map((diagnostic) => ({
  file: diagnostic.file ? relative(workspace, diagnostic.file.fileName) : "",
  line: diagnostic.file ? diagnostic.file.getLineAndCharacterOfPosition(diagnostic.start!).line + 1 : 0,
  code: diagnostic.code,
  message: ts.flattenDiagnosticMessageText(diagnostic.messageText, " ").slice(0, 400),
}));
const files = program.getSourceFiles().map((source) => relative(workspace, source.fileName)).filter((file) => file.startsWith("🧰️framework/") && !file.includes("node_modules"));
writeFileSync(output, JSON.stringify({ roots: roots.length, rows, files }, null, 1));
console.log(`${mode}: ${roots.length} roots, ${rows.length} diagnostics`);
