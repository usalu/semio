/** 🔬 Typechecks a tsconfig over live with queued stage trees overlaid. usage: node overlay-tsc.mjs <tsconfig> <queue.txt|-> [extra stage dir...] ; later stages win, env LT1_SKIP=name,name excludes queue stages. */
import ts from "/Users/ueli/Documents/semio/node_modules/typescript/lib/typescript.js";
import fs from "node:fs";
import path from "node:path";

const root = "/Users/ueli/Documents/semio/";
const [config, queue, ...extra] = process.argv.slice(2);
const skip = new Set((process.env.LT1_SKIP ?? "").split(",").filter(Boolean));
const stages = [];
if (queue !== "-") {
  for (const line of fs.readFileSync(queue, "utf8").split("\n")) {
    const [name, dir] = line.trim().split(/\s+/);
    if (name && dir && !name.startsWith("#") && !skip.has(name)) stages.push(dir);
  }
}
stages.push(...extra);
const overlay = new Map();
const deleted = new Set();
const walk = (dir, base) => {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) walk(full, base);
    else overlay.set(path.join(root, path.relative(base, full)), full);
  }
};
for (const dir of stages) {
  const tree = [path.join(dir, "tree"), path.join(dir, "stage", "tree")].find((candidate) => fs.existsSync(candidate));
  if (!tree) continue;
  walk(tree, tree);
  try {
    const manifest = JSON.parse(fs.readFileSync(path.join(path.dirname(tree), "stage.json"), "utf8"));
    for (const gone of manifest.deletes ?? []) { deleted.add(path.join(root, gone)); overlay.delete(path.join(root, gone)); }
  } catch {}
}
const parsed = ts.getParsedCommandLineOfConfigFile(config, {}, { ...ts.sys, onUnRecoverableConfigFileDiagnostic: (d) => console.error(d.messageText) });
const host = ts.createCompilerHost(parsed.options);
const readFile = host.readFile.bind(host);
const fileExists = host.fileExists.bind(host);
host.readFile = (name) => (overlay.has(name) ? fs.readFileSync(overlay.get(name), "utf8") : deleted.has(name) ? undefined : readFile(name));
host.fileExists = (name) => overlay.has(name) || (!deleted.has(name) && fileExists(name));
host.getSourceFile = ((original) => (name, languageVersion, onError) => {
  const text = host.readFile(name);
  return text === undefined ? undefined : ts.createSourceFile(name, text, languageVersion, true);
})();
const program = ts.createProgram({ rootNames: parsed.fileNames, options: { ...parsed.options, incremental: false, tsBuildInfoFile: undefined }, host });
const diagnostics = ts.getPreEmitDiagnostics(program);
const prefix = root;
for (const d of diagnostics) {
  const where = d.file ? `${d.file.fileName.replace(prefix, "")}(${d.file.getLineAndCharacterOfPosition(d.start).line + 1},${d.file.getLineAndCharacterOfPosition(d.start).character + 1})` : "";
  console.log(`${where}: error TS${d.code}: ${ts.flattenDiagnosticMessageText(d.messageText, "\n  ")}`);
}
console.log(`overlay ${stages.length} stages, ${overlay.size} files, ${diagnostics.length} errors`);
