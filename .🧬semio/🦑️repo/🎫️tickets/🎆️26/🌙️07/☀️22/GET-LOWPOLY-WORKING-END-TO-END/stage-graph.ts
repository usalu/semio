/** 🕸️ Lists every file the lowpoly page and its preparation scripts read in a source folder: follows relative imports, workspace packages, stylesheets, `?raw`/`?url` assets, worker and asset URLs from the given roots, and names the references that resolve to no file. Reads only. Usage: `bun stage-graph.ts <root folder> <report.json> <root file> [...]`
 * @see https://bun.sh/docs/api/transpiler */
import { existsSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";

const [folder, report, ...starts] = process.argv.slice(2) as [string, string, ...string[]];
const root = resolve(folder);
const SCRIPT = /\.(?:[cm]?[jt]sx?)$/u;
const SUFFIXES = ["", ".ts", ".tsx", ".js", ".mjs", ".json", "/index.ts", "/index.tsx", "/index.js"];
const files = new Set<string>(), absent = new Map<string, Set<string>>(), unresolved = new Map<string, Set<string>>();
const transpilers = { ts: new Bun.Transpiler({ loader: "ts" }), tsx: new Bun.Transpiler({ loader: "tsx" }), js: new Bun.Transpiler({ loader: "js" }) };
const short = (path: string): string => relative(root, path).replaceAll("\\", "/");
const note = (table: Map<string, Set<string>>, key: string, from: string): void => void (table.get(key) ?? table.set(key, new Set()).get(key)!).add(from);
const isFile = (path: string): boolean => existsSync(path) && statSync(path).isFile();

function packageManifest(file: string): void {
  for (let folder = dirname(file); folder.startsWith(root) && folder !== root; folder = dirname(folder)) {
    if (folder.includes("/node_modules/")) return;
    if (isFile(`${folder}/package.json`)) return void queue(`${folder}/package.json`);
  }
}

function local(specifier: string, from: string): string | undefined {
  const base = resolve(dirname(from), specifier);
  const stem = /\.[cm]?js$/u.test(base) ? [base, base.replace(/\.[cm]?js$/u, ".ts"), base.replace(/\.[cm]?js$/u, ".tsx")] : [base];
  const found = stem.flatMap(item => SUFFIXES.map(suffix => item + suffix)).find(isFile);
  if (!found && !existsSync(base)) note(absent, short(base), short(from));
  return found;
}

function workspace(specifier: string, from: string): string | undefined {
  try {
    const found = Bun.resolveSync(specifier, dirname(from));
    return found.startsWith(`${root}/`) && !found.includes("/node_modules/") ? found : undefined;
  } catch {
    note(unresolved, specifier, short(from));
    return undefined;
  }
}

const pending: string[] = [];
function queue(file: string): void {
  if (!files.has(file)) {
    files.add(file);
    pending.push(file);
  }
}

function follow(specifier: string, from: string): void {
  const bare = specifier.split(/[?#]/u)[0]!;
  if (!bare || bare.includes("…") || /^(?:node:|bun:|virtual:|data:|https?:|\/)/u.test(bare)) return;
  const found = bare.startsWith(".") || bare.startsWith("/") ? local(bare, from) : bare.startsWith("@semio-tech/") ? workspace(bare, from) : undefined;
  if (!found) return;
  queue(found);
  packageManifest(found);
}

function scan(file: string): void {
  const text = readFileSync(file, "utf8");
  if (file.endsWith(".css")) {
    for (const match of text.matchAll(/@import\s+(?:url\()?["']?([^"')\s;]+)|url\(\s*["']?([^"')\s]+)/gu)) follow(match[1] ?? match[2]!, file);
    return;
  }
  if (!SCRIPT.test(file)) return;
  const loader = /\.tsx$/u.test(file) ? "tsx" : /\.[cm]?js$/u.test(file) ? "js" : "ts";
  const code = text.replace(/^#!.*\n/u, "");
  try {
    for (const row of transpilers[loader].scanImports(code)) follow(row.path, file);
  } catch {
    note(unresolved, "scanner fallback", short(file));
  }
  for (const match of code.matchAll(/(?:\bfrom|\bimport\s*\(?|\brequire\()\s*["']([^"']+)["']/gu)) follow(match[1]!, file);
  for (const match of text.matchAll(/new\s+URL\(\s*["'`](\.{1,2}\/[^"'`$]+)["'`]\s*,\s*import\.meta\.url/gu)) follow(match[1]!, file);
  for (const match of text.matchAll(/import\.meta\.glob(?:Eager)?\(\s*["'`](\.{1,2}\/[^"'`]+)["'`]/gu)) for (const name of new Bun.Glob(match[1]!).scanSync({ cwd: dirname(file) })) queue(resolve(dirname(file), name));
}

for (const start of starts) {
  const path = resolve(root, start);
  if (isFile(path)) queue(path);
  else note(absent, short(path), "root");
}
while (pending.length > 0) scan(pending.pop()!);
writeFileSync(report, JSON.stringify({
  files: [...files].map(short).sort(),
  absent: Object.fromEntries([...absent].map(([path, from]) => [path, [...from].sort()])),
  unresolved: Object.fromEntries([...unresolved].map(([name, from]) => [name, [...from].sort()])),
}, null, 1));
console.log(`${files.size} files, ${absent.size} absent, ${unresolved.size} unresolved`);
