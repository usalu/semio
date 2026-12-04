import assert from "node:assert/strict";
import {constants,copyFileSync,mkdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),module=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot"),load=(path:string)=>import(pathToFileURL(join(module,path)).href);
const native=await load("📜️manifest/🚪️worker/🟦️.ts"),reference=await load("📜️manifest/🟦️.ts");
const output=join(import.meta.dir,"🗑️generated/manifest-comparison");mkdirSync(output,{recursive:true});
const cut=join(output,"sealed.manifest.json");copyFileSync(process.argv[3]!,cut,constants.COPYFILE_FICLONE);
const frozen=await load("🧊️frozen/🟦️.ts"),admitted=frozen.snapshotCutV1(output,"sealed");
for(const used of [[],["Cargo.toml","package.json","missing/Cargo.lock"]]){
 const input={sources:"checked-cut",toolchain:"test",flags:["--release"],used};
 for(let index=0;index<3;index++){
  let previous="",key:string|undefined,retainedMs=0,nativeMs=0;
  const retained=()=>{const started=performance.now();previous=reference.manifestWriteV1(join(output,"reference"),reference.manifestCaptureV1({...input,cut:admitted.hashes}));retainedMs=performance.now()-started;};
  const rust=async()=>{const started=performance.now();const selection=used.length?{entries:native.manifestSelectedEntriesV1(admitted,used)}:{cut};key=await native.writeNativeManifestV1(join(output,"native"),{...input,...selection},undefined,process.argv[2]);nativeMs=performance.now()-started;};
  if(index%2===0){retained();await rust();}else{await rust();retained();}
  assert.equal(key,previous);const bytes=readFileSync(join(output,"native"));assert(bytes.equals(readFileSync(join(output,"reference"))));
  console.log(JSON.stringify({scoped:used.length>0,entries:admitted.hashes.size,bytes:bytes.length,key,retainedMs,nativeMs}));
 }
}
