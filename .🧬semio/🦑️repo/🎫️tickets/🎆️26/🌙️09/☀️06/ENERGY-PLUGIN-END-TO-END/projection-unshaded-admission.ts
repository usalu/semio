import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {applyPatch,parsePatch} from "diff";
import {createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=resolve("."), overlay=new Map<string,Uint8Array>();
for(const p of parsePatch(await Bun.file(new URL("./projection-unshaded-triangle.patch",import.meta.url)).text())) {
  const name=p.newFileName?.replace(/^b\//u,"");if(!name)throw Error("bad path");
  const path=resolve(root,name), output=applyPatch(await readFile(path,"utf8"),p,{fuzzFactor:0});
  if(output===false)throw Error("preimage changed "+path);
  overlay.set(path,new TextEncoder().encode(output));
}
if(overlay.size!==2)throw Error("expected two owners");
const owner = resolve("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧠️precompute"), manifestDirectory = resolve(owner, "📦️packages/🦀️rust");
for (const test of [false, true]) {
  const cfg = ["target_arch=aarch64", "target_os=macos", "target_family=unix", "target_vendor=apple", "unix", "target_pointer_width=64", "target_endian=little", "panic=abort", ...["8", "16", "32", "64", "ptr"].map(n => "target_has_atomic=" + n), ...(test ? ["test", "debug_assertions"] : [])];
  const inputs = await readRustSourceClosureV1([resolve(owner, "🦀️.rs")], root, cfg, async path => {
    if (overlay.has(path)) return overlay.get(path)!;
    try {return await readFile(path);} catch (error) {if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error;}
  }, {manifestDirectory, generated(){}, compilerGenerated(){}}, createRustSourceAnalysisV1(), false);
  const counts = rustSourceCountsV1(inputs);
  console.log(JSON.stringify({test, counts}));
  if (counts.bytes > 262144 || counts.files > 256 || counts.lines > 4000) throw Error("default source boundary exceeded");
}
