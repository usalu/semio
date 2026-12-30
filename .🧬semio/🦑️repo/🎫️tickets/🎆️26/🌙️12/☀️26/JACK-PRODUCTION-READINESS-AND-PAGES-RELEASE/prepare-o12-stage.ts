import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,mkdir,mkdtemp,readFile,rename,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {o12StageId,readJackNativePublicationRowsV1,readJackPublicationTransitionV1} from "./o2-final-proof";
import {releaseSourceStage} from "./editor-release-source";

const sha=(data:string|Uint8Array)=>createHash("sha256").update(data).digest("hex");
async function physical(path:string){const s=await lstat(path);assert(s.isFile()&&!s.isSymbolicLink(),path);return readFile(path)}
async function sourceBytes(path:string,pin:string){const bytes=await physical(path);assert.equal(sha(bytes),pin,path);return bytes}

/** 🧰 Stages only the deterministic remainder between the exact NT and NZ inventories. */
export async function planO12StageV1(generated:string){
 const [entries,initial]=await Promise.all([readJackPublicationTransitionV1(generated),readJackNativePublicationRowsV1(generated)]);
 assert.equal(sha(JSON.stringify(entries)),"ee19f760774aaf57abb83457129a573f3f0c7adcd386c1a797a70c4d25ab0809");
 const previous=new Map(initial.files.map(({path,sha})=>[path,sha]));
 const base=new Map<string,Buffer>(),blob=new Map<string,Buffer>(),deletes:string[]=[];
 const bases:Record<string,string|null>={},blobs:Record<string,string>={};
 for(const row of entries){
  bases[row.path]=row.base;
  if(row.base!==null&&!base.has(row.base)){
   const path=previous.get(row.path)===row.base?join(generated,releaseSourceStage.nt,"tree",row.path):join(generated,releaseSourceStage.nz,"base",row.base);
   base.set(row.base,await sourceBytes(path,row.base));
  }
  if(row.after===null){deletes.push(row.path);continue}
  blobs[row.path]=row.after;
  if(!blob.has(row.after))blob.set(row.after,await sourceBytes(join(generated,releaseSourceStage.nz,"tree",row.path),row.after));
 }
 const manifest=JSON.stringify({version:1,id:o12StageId,lane:"agent",title:"Land reconciled Jack publication remainder",bases,deletes,blobs},null,2)+"\n";
 return {entries,base,blob,manifest,manifestSha256:sha(manifest)};
}

/** 🔏 Proves the retained compact stage against the independently derived transition. */
export async function verifyO12StageV1(generated:string){
 const expected=await planO12StageV1(generated),dir=join(generated,o12StageId);
 await sourceBytes(join(dir,"stage.json"),expected.manifestSha256);
 for(const [kind,files] of [["base",expected.base],["blob",expected.blob]] as const)
  for(const [pin] of files)await sourceBytes(join(dir,kind,pin),pin);
 await sourceBytes(join(dir,"stage.json"),expected.manifestSha256);
 return {entries:expected.entries,manifestSha256:expected.manifestSha256};
}

if(import.meta.main){
 const [option,...extra]=process.argv.slice(2);
 assert((option==="--plan"||option==="--write"||option==="--verify")&&extra.length===0);
 const generated=join(import.meta.dirname,"🗑️generated"),plan=await planO12StageV1(generated),target=join(generated,o12StageId);
 if(option==="--write"){
  await assert.rejects(lstat(target),{code:"ENOENT"});
  const tmp=await mkdtemp(join(generated,"o12-assembly-"));
  try{
   for(const [kind,files] of [["base",plan.base],["blob",plan.blob]] as const){
    await mkdir(join(tmp,kind));
    for(const [pin,bytes] of files){
     const path=join(tmp,kind,pin);
     assert(resolve(path).length<=256);
     await writeFile(path,bytes,{flag:"wx",mode:0o644});
    }
   }
   await writeFile(join(tmp,"stage.json"),plan.manifest,{flag:"wx",mode:0o644});
   await rename(tmp,target);
  }finally{await rm(tmp,{recursive:true,force:true})}
 }
 if(option!=="--plan")await verifyO12StageV1(generated);
 console.log(JSON.stringify({id:o12StageId,manifestSha256:plan.manifestSha256,entries:plan.entries.length}));
}
