/** 🧷️ Type-checks files of the React renderer together with the files that import them directly, so a changed interface whose caller did not come along shows up although everything still bundles.
 *
 * usage: bun importer-types.ts [--stage <stage>] [--since <file with known errors>] <changed file> [<changed file> …]
 *
 * Paths start at the repo root. With a stage its files lie over live. Errors are reported for the changed files and their direct importers only; the program still reads everything they import, which costs time and memory. `--since` names a JSON list of errors that are already known; new ones are reported once and added to it. Exit 0: no new error, 1: new errors.
 * @see https://github.com/microsoft/TypeScript/wiki/Using-the-Compiler-API */
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import ts from "typescript";

const root = resolve(import.meta.dir, "../../../../../../..");
process.chdir(root);
const values = process.argv.slice(2);
const option = (name: string): string | undefined => {
  const at = values.indexOf(name);
  return at < 0 ? undefined : values.splice(at, 2)[1];
};
const stageName = option("--stage"), knownFile = option("--since"), changed = values.map((path) => resolve(root, path));
const stage = stageName === undefined ? undefined : join(homedir(), ".local/share/semio", stageName);
const overlay = new Map<string, string>();
if (stage !== undefined) for (const path of Object.keys(JSON.parse(readFileSync(join(stage, "stage.json"), "utf8")).bases)) if (/\.tsx?$/u.test(path)) overlay.set(resolve(root, path), readFileSync(join(stage, "tree", path), "utf8"));
const text = (path: string): string | undefined => overlay.get(path) ?? (existsSync(path) ? readFileSync(path, "utf8") : undefined);

const renderer = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer");
const engine = join(renderer, readdirSync(renderer).find((name) => name.endsWith("engine"))!);
const started = Date.now(), wanted = new Set(changed), roots = new Set(changed);
for (const name of readdirSync(engine, { recursive: true, encoding: "utf8" })) {
  if (!/\.tsx?$/u.test(name) || name.endsWith(".d.ts") || name.includes("🤖️generated") || name.includes("🧪️tests")) continue;
  const path = join(engine, name);
  for (const match of (text(path) ?? "").matchAll(/(?:from|import)\s*\(?\s*"(\.[^"]+)"/gu)) if (wanted.has(resolve(dirname(path), match[1]!))) { roots.add(path); break; }
}
const searched = Date.now() - started;

const configuration = join(engine, "🎯️targets/⚛️react/📦️packages/🟦️typescript/tsconfig.json");
const parsed = ts.parseJsonConfigFileContent(ts.readConfigFile(configuration, ts.sys.readFile).config, ts.sys, dirname(configuration));
const options: ts.CompilerOptions = { ...parsed.options, noEmit: true, incremental: false, composite: false, skipLibCheck: true };
const host = ts.createCompilerHost(options, true), read = host.readFile.bind(host), source = host.getSourceFile.bind(host);
host.readFile = (path) => overlay.get(resolve(path)) ?? read(path);
host.getSourceFile = (path, language, ...rest) => {
  const own = overlay.get(resolve(path));
  return own === undefined ? source(path, language, ...rest) : ts.createSourceFile(path, own, language, true);
};
const program = ts.createProgram({ rootNames: [...roots, ...parsed.fileNames.filter((path) => path.endsWith(".d.ts"))], options, host });
const errors = [...roots].flatMap((path) => {
  const file = program.getSourceFile(path);
  if (file === undefined) return [`${relative(root, path)} is not in the program`];
  return [...program.getSyntacticDiagnostics(file), ...program.getSemanticDiagnostics(file)].map((entry) => `${relative(root, path)} TS${entry.code} ${ts.flattenDiagnosticMessageText(entry.messageText, " ").slice(0, 400)}`);
});
const known = new Set<string>(knownFile !== undefined && existsSync(knownFile) ? JSON.parse(readFileSync(knownFile, "utf8")) : []);
const fresh = errors.filter((entry) => !known.has(entry));
if (knownFile !== undefined && fresh.length > 0) writeFileSync(knownFile, JSON.stringify([...known, ...fresh], null, 1));
console.log(`${changed.length} changed, ${roots.size - changed.length} direct importers, ${program.getSourceFiles().length} files read | search ${searched} ms, all ${Date.now() - started} ms | ${errors.length} errors, ${fresh.length} new`);
for (const entry of fresh.slice(0, 20)) console.log(entry);
process.exitCode = fresh.length === 0 ? 0 : 1;
