import {strict as assert} from "node:assert";
import {mkdir,writeFile} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {join} from "node:path";
import {applyPatch,createTwoFilesPatch,parsePatch} from "diff";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const hash=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex"),rows=[];let normalized="";
for(const p of parsePatch(await Bun.file(new URL("./surface-area-f64.patch",import.meta.url)).text())){const name=p.newFileName?.slice(2);if(!name||p.oldFileName!=="a/"+name)throw Error("path");const old=await Bun.file(name).text();const next=applyPatch(old,p,{fuzzFactor:0});if(next===false)throw Error("preimage changed");rows.push({path:name,pre:hash(old),post:hash(next)});const d=createTwoFilesPatch("a/"+name,"b/"+name,old,next,"","",{context:3});normalized+=d.replace(/^={3,}\n/u,`diff --git a/${name} b/${name}\n`).replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n");}
assert.equal(rows.length,2);
const dir=fileURLToPath(new URL("./🗑️generated/surface-area-f64",import.meta.url));await mkdir(dir,{recursive:false});
const descriptor={version:1,lane:"area",patch:"refusal.patch",patchSha256:hash(normalized),files:rows};await writeFile(join(dir,"refusal.patch"),normalized,{flag:"wx"});await writeFile(join(dir,"patch-stage.json"),JSON.stringify(descriptor,null,2)+"\n",{flag:"wx"});
const checked=readPatchStageV1(process.cwd(),dir,readLandPolicyV1());assert.equal(checked.changeset.entries.length,2);checked.verify();console.log(JSON.stringify({stage:dir,patchSha256:descriptor.patchSha256,files:rows.length}));
