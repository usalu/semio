import { receiveOrOpenScriptProcessInvocationV1, createIssuedResourceControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import { acquirePhysicalFileLocksV1, preparePersistentPhysicalLockV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import { lstatSync, realpathSync, readdirSync, statfsSync, mkdirSync, copyFileSync, constants, createReadStream, unlinkSync, appendFileSync, existsSync } from "node:fs";
import { createHash } from "node:crypto";
import { join, relative, dirname, resolve, sep } from "node:path";
const lane = process.argv[2] ?? "nrpb";
if (!["nrpb", "nrb", "fwl"].includes(lane)) throw Error("Unexpected retired compiler lane");
const root = "G:/t/" + lane;
const profile = lane === "fwl" ? join(root, "build/debug") : join(root, "debug");
const source = join(profile, "build");
const cutoff = Date.parse(lane === "fwl" ? "2026-12-03T08:00:00Z" : "2026-11-28T00:00:00Z");
const discard = process.argv[3] === "--discard-retired-rlib";
if (discard && !["nrb", "nrpb"].includes(lane)) throw Error("Discard is only for the November 22 Rust scratch lanes");
const dest = "E:/t/codex-fem-retired-authority-scratch/" + lane;
const log = join(import.meta.dir, "🗑️generated/" + lane + (discard ? "-locked-discard.jsonl" : "-locked-offload.jsonl"));
const owner = "retired-" + lane + ":locked-offload";
function directory(p:string){const s=lstatSync(p);if(!s.isDirectory()||s.isSymbolicLink()||resolve(realpathSync(p)).toLowerCase()!==resolve(p).toLowerCase())throw Error("Unexpected directory identity: "+p);}
function free(p:string){const s=statfsSync(p);return Number(s.bavail)*Number(s.bsize);}
async function hash(p:string){const h=createHash("sha256");for await(const chunk of createReadStream(p))h.update(chunk);return h.digest("hex");}
function same(a:any,b:any){return a.isFile()&&!a.isSymbolicLink()&&a.nlink===1&&a.dev===b.dev&&a.ino===b.ino&&a.size===b.size&&a.mtimeMs===b.mtimeMs;}
await receiveOrOpenScriptProcessInvocationV1(process.env,owner,async original=>{
 const control=createIssuedResourceControlV1(original,owner,0);
 for (const p of ["G:/t", root, profile, source]) directory(p);
 const lockPaths = [".cargo-lock", ".cargo-build-lock", ".cargo-artifact-lock"].map(name => join(profile, name));
 for (const path of lockPaths) {
   if (!existsSync(path)) preparePersistentPhysicalLockV1(path).close();
 }
 const locks = await acquirePhysicalFileLocksV1(lockPaths, control, { version: 1, wait: false });
 try{
  for(const p of ["G:/t",root,join(root,"debug"),source,"E:/t","E:/t/codex-fem-retired-authority-scratch"])directory(p);
  mkdirSync(dest,{recursive:true});directory(dest);if(free("E:/")<55*1024**3)throw Error("Archive volume below reserve");
  const files:{path:string;size:number}[]=[];
  function scan(p:string){directory(p);for(const d of readdirSync(p,{withFileTypes:true})){const n=join(p,d.name);if(d.isSymbolicLink())throw Error("Unexpected source link: "+n);if(d.isDirectory())scan(n);else if(d.isFile()&&((discard ? /^lib[^/\\]+\.rlib$/u : /\.(?:rlib|rmeta|pdb|lib)$/u).test(d.name)) ){const s=lstatSync(n);if(s.mtimeMs<cutoff&&s.nlink===1)files.push({path:n,size:s.size});}}}
  scan(source);files.sort((a,b)=>b.size-a.size);let count=0,bytes=0;
  for(const f of files){
   locks.check();if(free("G:/")>=(discard&&lane==="nrpb"?32:25)*1024**3)break;if(!discard&&free("E:/")-f.size<55*1024**3)throw Error("Archive volume reserve reached");
   const rel=relative(root,f.path),target=join(dest,rel);if(rel.startsWith("..")||f.path.length>256||target.length>256)throw Error("Unsafe path: "+f.path);
   if(discard){
    const before=lstatSync(f.path);if(!same(before,before)||before.size!==f.size||before.mtimeMs>=cutoff)throw Error("Source changed: "+f.path);
    locks.check();if(!same(lstatSync(f.path),before))throw Error("Source changed: "+f.path);
    unlinkSync(f.path);appendFileSync(log,JSON.stringify({source:f.path,bytes:before.size,reproducible:true})+"\n");count++;bytes+=before.size;continue;
   }
   let p=dest;for(const part of relative(dest,dirname(target)).split(sep)){if(!part)continue;p=join(p,part);if(!existsSync(p))mkdirSync(p,{recursive:false});directory(p);}
   if(existsSync(target))continue;
   const before=lstatSync(f.path);if(!same(before,before)||before.size!==f.size||before.mtimeMs>=cutoff)throw Error("Source changed: "+f.path);
   copyFileSync(f.path,target,constants.COPYFILE_EXCL);const sourceHash=await hash(f.path),targetHash=await hash(target);locks.check();
   if(sourceHash!==targetHash||lstatSync(target).size!==before.size||!same(lstatSync(f.path),before))throw Error("Verification failed: "+f.path);
   unlinkSync(f.path);appendFileSync(log,JSON.stringify({source:f.path,destination:target,bytes:before.size,sha256:sourceHash})+"\n");count++;bytes+=before.size;
  }
  console.log(JSON.stringify({count,bytes,free:free("G:/")}));
 }finally{locks.close();}
});
