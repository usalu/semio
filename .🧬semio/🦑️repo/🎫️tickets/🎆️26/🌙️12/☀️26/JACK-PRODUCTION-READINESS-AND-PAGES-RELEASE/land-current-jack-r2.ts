import assert from "node:assert/strict";
import { releaseRunCutLine, requireSingleLandedBatchV1 } from "./release-run-cut";
import { requireManagedR2SourceCut } from "./r2-managed-cut";
import { verifyR2PreparationSelectionV1 } from "./r2-preparation-verifier";
import { preparePersistentPhysicalLockV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import { landChangesetV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { createHash } from "node:crypto";
import { lstat, open, readFile, readdir } from "node:fs/promises";
import { join, relative, sep } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { requireJavascriptLocksInSyncV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts";

const root=process.cwd(),ticket=import.meta.dirname,generated=join(ticket,"🗑️generated");
const [cancellationRun, editorRun, lockRun, oldPreparationRun, preparationRun, managedRun, ...extra] = process.argv.slice(2);
assert(cancellationRun && editorRun && lockRun && oldPreparationRun && preparationRun && managedRun && extra.length===0);
const cut={cancellationRun,editorRun,lockRun,preparationRun,managedRun};
releaseRunCutLine(cut);
const predecessors=["20261229T115223100Z-51067-8pfk02",...Object.values(cut)];
const managedCommand=["repo tools exec --light bun --",relative(root,join(ticket,"nq-r2-gate.ts")),oldPreparationRun,preparationRun].join(" ");
const managedCommandPrefix=new TextDecoder().decode(Buffer.from(managedCommand).subarray(0,200),{stream:true});
const stop=new AbortController();
const interrupt=()=>stop.abort();
process.once("SIGINT",interrupt);
process.once("SIGTERM",interrupt);
const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
async function run(args:string[],name:string) {
 const file=await open(join(generated,name),"wx");
 try{
  const process_=Bun.spawn(["repo",...args],{cwd:root,stdin:"ignore",stdout:file.fd,stderr:file.fd,signal:stop.signal});
  assert.equal(await process_.exited,0,args[0]+" did not pass");
 }finally{await file.close();}
 return await readFile(join(generated,name),"utf8");
}

const hold=preparePersistentPhysicalLockV1(join(generated,"jack-current-landing-dispatch.l"));
try {
 assert(hold.tryLock("exclusive"),"Current Jack landing already has a dispatcher");
 console.log("Waiting for the combined source tests, verified Cargo locks, and native Rust tests.");
 for(;;){
  hold.verify();
  const states=await Promise.all(predecessors.map(async id=>{
   const record=JSON.parse(await readFile(join(root,".cache","f","runs",id,"run.json"),"utf8"));
   assert.equal(record.id,id);
   if(record.state==="running")process.kill(record.pid,0);
   else {
    assert.equal(record.state,"finished",id);
    assert.equal(record.exitCode,0,id);
    if(id===managedRun){
     assert.equal(record.command,managedCommandPrefix);

    }

   }
   return record.state;
  }));
  if(states.every(state=>state==="finished"))break;
  await delay(20_000,undefined,{signal:stop.signal});
 }
 const receipt=await verifyR2PreparationSelectionV1({root,oldRun:oldPreparationRun,selectedRun:preparationRun});
 requireManagedR2SourceCut(await readFile(join(root,".cache/f/runs",managedRun,"output.log"),"utf8"),receipt);
 const receiptBytes=JSON.stringify(receipt);
 hold.verify();
 requireJavascriptLocksInSyncV1(root,undefined,process.env);
 await run(["tools","exec","--light","bun","--",join(ticket,"compose-current-jack-r2.ts"),"--write",cancellationRun,editorRun,lockRun],"mb-assemble-current-r2.log");
 const stage=join(generated,"mb7"),tests=join(generated,"nt7"),tree=join(stage,"tree");
 const manifest=JSON.parse(await readFile(join(stage,"stage.json"),"utf8"));
 const tested=JSON.parse(await readFile(join(tests,"stage.json"),"utf8"));
 for(const path of manifest.deletes)assert(tested.deletes.includes(path),path);
 for(const path of tested.deletes)if(!manifest.deletes.includes(path))await assert.rejects(lstat(join(root,path)),{code:"ENOENT"});
 const readPlan=async(directory:string)=>new Map(await Promise.all(
  (await readdir(directory,{recursive:true,withFileTypes:true})).filter(row=>row.isFile())
   .map(async row=>{const path=join(row.parentPath,row.name);return [relative(directory,path).split(sep).join("/"),sha(await readFile(path))] as const;}),
 ));
 const accepted=await readPlan(join(tests,"tree")), planned=await readPlan(tree);
 for(const [path,digest] of accepted)if(!path.endsWith("Cargo.lock"))assert.equal(planned.get(path)??sha(await readFile(join(root,path))),digest,path);
 for(const path of planned.keys())assert(accepted.has(path)||path.endsWith("Cargo.lock"),path);
 hold.verify();
 assert.equal(JSON.stringify(await verifyR2PreparationSelectionV1({root,oldRun:oldPreparationRun,selectedRun:preparationRun})),receiptBytes);
 const expected=landChangesetV1(stage).entries;
 assert(expected.length>0);
 const landingLog=await run(["land","batch","--json","--no-rebase",stage],"mb-live-landing-r2.log");
 const committed=requireSingleLandedBatchV1(landingLog,manifest.id);
 const ordered=(entries:readonly {path:string;op:string;base:string|null;after:string|null}[])=>entries.map(({path,op,base,after})=>({path,op,base,after})).sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
 assert.deepEqual(ordered(committed.entries),ordered(expected));
 hold.verify();
 for(const [path,digest] of planned)assert.equal(sha(await readFile(join(root,path))),digest,path);
 for(const path of manifest.deletes)await assert.rejects(lstat(join(root,path)),{code:"ENOENT"});
 console.log("[jack-r2-landing-committed] "+JSON.stringify({stage:manifest.id,entries:committed.entries.length,landingLogSha256:sha(Buffer.from(landingLog))}));
 console.log(releaseRunCutLine(cut));
 console.log("The live checkout matches the managed test source and regenerated locks.");
}finally{
 process.removeListener("SIGINT",interrupt);
 process.removeListener("SIGTERM",interrupt);
 hold.close();
}
