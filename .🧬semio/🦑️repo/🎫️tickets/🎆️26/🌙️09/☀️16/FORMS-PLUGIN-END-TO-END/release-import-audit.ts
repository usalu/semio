/** 🕸 Audits missing relative runtime imports from the release owner entry points. */
import { statSync } from "node:fs";
import { dirname, extname, resolve, relative } from "node:path";

const workspace = process.cwd();
const entries = process.argv.slice(2).map(file => resolve(workspace, file));
const pending = [...entries];
const seen = new Set<string>();
const missing = new Map<string, Set<string>>();

function isFile(path: string): boolean {
  try { return statSync(path).isFile(); }
  catch { return false; }
}

function candidates(path: string): string[] {
  const extension = extname(path);
  if (!extension) return [path, ...[".ts", ".tsx", ".js", ".json"].map(ext => path + ext), resolve(path, "index.ts"), resolve(path, "index.js")];
  if (extension === ".js") return [path, path.slice(0, -3) + ".ts", path.slice(0, -3) + ".tsx"];
  return [path];
}

while (pending.length) {
  const file = pending.pop()!;
  if (seen.has(file)) continue;
  seen.add(file);
  if (!/\.[cm]?[jt]sx?$/u.test(file)) continue;
  const loader = file.endsWith(".tsx") ? "tsx" : /\.[cm]?ts$/u.test(file) ? "ts" : file.endsWith(".jsx") ? "jsx" : "js";
  const imports = new Bun.Transpiler({loader}).scanImports((await Bun.file(file).text()).replace(/^#![^\n]*\n/u, ""));
  for (const reference of imports) {
    if (!reference.path.startsWith(".") || reference.path.includes("?")) continue;
    const requested = resolve(dirname(file), reference.path);
    const target = candidates(requested).find(isFile);
    if (target) { pending.push(target); continue; }
    const consumers = missing.get(requested) ?? new Set<string>();
    consumers.add(relative(workspace, file));
    missing.set(requested, consumers);
  }
}

console.log(JSON.stringify({scanned: seen.size, missing: [...missing].map(([path, consumers]) => [relative(workspace,path), [...consumers]])}, null, 2));