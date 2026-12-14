import { resolve, dirname } from "node:path";
import { readFile } from "node:fs/promises";
import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const [rootArg, manifestArg, entryArg, ...cfg] = process.argv.slice(2);
if (!rootArg || !manifestArg || !entryArg || cfg.length === 0) throw Error("usage: <source-root> <manifest> <crate-entry> <exact-cfg>...");
const root = resolve(rootArg), manifest = resolve(root, manifestArg), entry = resolve(root, entryArg), started = performance.now();
const files = await readRustSourceClosureV1([entry], root, cfg, async path => {
  try { return await readFile(path); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; }
}, { manifestDirectory: dirname(manifest), generated: () => undefined });
console.log(JSON.stringify({version:1, root, manifest, entry, cfg, files:files.length, bytes:files.reduce((n,row)=>n+row.bytes,0), lines:files.reduce((n,row)=>n+row.activeLines,0), elapsedMs:performance.now()-started, scope:"one closure; not Cargo admission"}));
