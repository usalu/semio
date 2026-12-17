/** 🧪️ Parses each staged Rust file with the repository's pinned nightly. */
import {applyPatch,parsePatch} from "diff";
import {unlink} from "node:fs/promises";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
const staged=await Bun.file(new URL(process.argv[2]??"raster-samples-candidate.patch",import.meta.url)).text();
const compiler=Bun.spawnSync(["rustup","which","rustc"]);if(compiler.exitCode!==0)throw Error("pinned rustc unavailable");
const rustc=new TextDecoder().decode(compiler.stdout).trim();
let count=0;
for(const row of parsePatch(staged)){
 const name=resolve(row.newFileName!.replace(/^b\//,""));if(!name.endsWith(".rs"))continue;
 const original=row.oldFileName==="/dev/null"?"":await Bun.file(name).text();
 const changed=applyPatch(original,row);if(changed===false)throw Error(`source changed: ${name}`);
 const temporary=new URL(`🗑️generated/raster-parse-${count++}.rs`,import.meta.url);
 await Bun.write(temporary,changed);
 try{const result=Bun.spawnSync([rustc,"--edition=2024","-Zparse-crate-root-only=yes","--crate-type=lib",fileURLToPath(temporary)]);if(result.exitCode!==0)throw Error(new TextDecoder().decode(result.stderr));}
 finally{await unlink(temporary);}
}
console.log(`pinned rustc parsed ${count} staged files; no Rust typecheck`);
