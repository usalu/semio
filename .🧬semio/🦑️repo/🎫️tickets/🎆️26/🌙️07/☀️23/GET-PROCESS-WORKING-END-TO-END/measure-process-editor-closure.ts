import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = resolve(process.argv[2] ?? ".");
const entry = resolve(root, process.argv[3] ?? "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs");
for (const cfg of [["test"]]) {
 const files = await readRustSourceClosureV1([entry], root, cfg, async path => { try { return await readFile(path); } catch (e) { if ((e as NodeJS.ErrnoException).code === "ENOENT") return null; throw e; } }, {manifestDirectory: resolve(root, "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"), generated: () => undefined});
 console.log(JSON.stringify({root, cfg, files:files.length, bytes:files.reduce((n,f)=>n+f.bytes,0), activeBytes:files.reduce((n,f)=>n+f.activeBytes,0), rows:files.map(f=>({path:f.path, bytes:f.bytes, activeBytes:f.activeBytes}))},null,2));
}
