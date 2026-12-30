/** 🔍 Finds unresolved explicit Rust source modules in the active shared source cut. */
import { existsSync as exists, statSync as stat } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

const workspace = process.cwd();
const since = Date.parse("2026-12-27T03:30:00Z");
const scopes = process.argv.slice(2);
const lookup = Bun.spawnSync(["rg","-l","-g","*.rs","#\\s*\\[\\s*path\\s*=", ...scopes], {maxBuffer: 16_000_000});
if (lookup.exitCode !== 0) throw Error(lookup.stderr.toString() || "Rust path attributes not found");
const candidates = lookup.stdout.toString().split("\n").filter(Boolean);
const missing: {file:string; target:string; module:string; mtime:string}[] = [];
const pathModule = /#\s*\[\s*path\s*=\s*"([^"\r\n]+)"\s*\]\s*(?:#\s*\[[^\r\n]*\]\s*|\/\/[^\r\n]*\r?\n\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_][\w]*)\s*;/gu;
let scanned = 0;
for (const file of candidates) {
  const statTime = stat(file).mtime;
  if (statTime.getTime() < since) continue;
  scanned++;
  const source = await Bun.file(file).text();
  for (const match of source.matchAll(pathModule)) {
    const target = resolve(dirname(file),match[1]!);
    if (!exists(target)) missing.push({file,target:relative(workspace,target),module:match[2]!,mtime:statTime.toISOString()});
  }
}
const report = {scanned, missing};
await Bun.write(join(import.meta.dir,"🗑️generated","rust-path-missing.json"), JSON.stringify(report,null,2));
console.log(JSON.stringify(report,null,2));