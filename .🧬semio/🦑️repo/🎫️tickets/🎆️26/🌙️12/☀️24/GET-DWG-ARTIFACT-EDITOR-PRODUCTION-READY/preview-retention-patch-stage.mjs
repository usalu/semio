import assert from "node:assert/strict";
import { readFile,mkdtemp,writeFile,rm,stat } from "node:fs/promises";
import { join,resolve } from "node:path";
import { createHash } from "node:crypto";
import { createTwoFilesPatch } from "diff";
import { pathToFileURL } from "node:url";
import { changes } from "./preview-retention-next.mjs";
const repoRoot=resolve(".");
const lib="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/";
const own=s=>import(pathToFileURL(resolve(lib+s)).href);
const [{readLandPolicyV1},{readPatchStageV1}]=await Promise.all([own("🟦️.ts"),own("🎭️stage-run/🩹️patch/🟦️.ts")]);
const policy=readLandPolicyV1();
const hash=value=>createHash("sha256").update(value).digest("hex");
const files=[],patchSections=[],newFiles=[];
const requested=[];
for(const [path,after] of changes) {
  const statBefore=await stat(path).catch(e=>{if(e.code==="ENOENT")return undefined;throw e;});
  if(!statBefore){newFiles.push(path);continue;}
  assert(path.startsWith("✏️s/")&&Buffer.byteLength(path)<=256&&resolve(path).length<=256,path);
  const bytes=await readFile(path);
  const before=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true}).decode(bytes);
  const diff=createTwoFilesPatch("a/"+path,"b/"+path,before,after,"","",{context:3});
  const hunks=diff.split("\n").findIndex(l=>l.startsWith("@@ "));
  assert(hunks>=0,path);
  const patch=["diff --git a/"+path+" b/"+path,"--- a/"+path,"+++ b/"+path,...diff.split("\n").slice(hunks)].join("\n");
  patchSections.push(patch.endsWith("\n")?patch:patch+"\n");
  files.push({path,pre:hash(bytes),post:hash(after)});
  requested.push([path,after]);
}
assert.equal(files.length,19);
assert.equal(newFiles.length,1);
const patch=patchSections.join("");
const ownerBase=files.find(row=>row.path.includes("🚪️io/📥️import/📦️objects/🗃️tables/")).path.split("/🚪️io/")[0]+"/🚪️io/📤️export/🧪️tests/🧫️fixtures/";
const inputs=[];
for(const name of ["r2004-block-header.json","r2004-block-header-loss.json","r2004-block-preview-boundary.json"]){
 const path=ownerBase+name;const bytes=await readFile(path);inputs.push({path,sha256:hash(bytes)});
}
const descriptor={version:1,lane:"dwg-preview",patch:"preview.diff",patchSha256:hash(patch),files,inputs};
const stage=await mkdtemp(new URL("./🗑️generated/pv-",import.meta.url));
try{
 await writeFile(join(stage,"preview.diff"),patch,{flag:"wx"});
 await writeFile(join(stage,"patch-stage.json"),JSON.stringify(descriptor,null,2)+"\n",{flag:"wx"});
 const proof=readPatchStageV1(repoRoot,stage,policy);
 proof.verify();
 const actual=proof.changeset.bytes;
 for(const [path,after] of requested)assert.equal(Buffer.from(actual.get(path)).toString("utf8"),after,path);
 assert.equal(actual.size,files.length);
 assert.equal(proof.inputPaths.length,inputs.length);
 console.log(JSON.stringify({stage,existing:files.length,newFileExcluded:newFiles[0],pinnedInputs:inputs.length,patchBytes:Buffer.byteLength(patch),descriptorDigest:proof.digest}));
}catch(error){await rm(stage,{recursive:true,force:true});throw error;}