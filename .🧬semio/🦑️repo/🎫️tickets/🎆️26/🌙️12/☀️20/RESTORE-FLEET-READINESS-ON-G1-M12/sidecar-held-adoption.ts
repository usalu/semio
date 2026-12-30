import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {mkdtemp,readFile,rm,writeFile,stat} from "node:fs/promises";
import {join,resolve} from "node:path";

const shared=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica");
const {
 createSidecarsV1,sidecarEntryHashV1,sidecarFilesV1,writeSidecarRecordV1,
}=await import(join(shared,"🧷️sidecars/🟦️.ts"));
const {processIdentityForPidV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts"));
const fixtures=JSON.parse(await readFile(join(import.meta.dir,"sidecar-hold-cases.json"),"utf8"));
const root=await mkdtemp(join(import.meta.dir,"🗑️generated","sc-hold-"));
try {
 for(const fixture of fixtures){
  const entry=join(root,"child.ts");
  await writeFile(entry,"setInterval(() => {}, 250);\n");
  const child=fixture.adopt?spawn(process.execPath,[entry],{stdio:"ignore"}):undefined;
  const exited=child?new Promise<void>(finish=>child.once("exit",()=>finish())):undefined;
  let starts=0;
  const settings={enabled:true,startAfterSeconds:0,restart:{initialMilliseconds:60,maximumMilliseconds:240,stableMilliseconds:60000},graceSeconds:1,children:[{name:"build-agent",script:"child.ts",arguments:[],roles:["member","server"],requires:"none",enabled:true,root:"worktree",onRetired:"execute-only",outlives:true}]};
  const facts={worktree:root,storeRoot:join(root,"store"),originId:"g1-scratch",groupId:"g1",platform:"macos"};
  const files=sidecarFilesV1(root,"build-agent");
  await rm(files.record,{force:true});
  const supervisor=createSidecarsV1({settings,facts,environment:{},launch:()=>{starts++;throw Error("unexpected launch");}});
  try{
   if(child){
    const pid=child.pid!;
    const deadline=Date.now()+1000;
    let identity;
    while(!identity&&Date.now()<deadline){
     identity=processIdentityForPidV1(pid);
     if(!identity)await Bun.sleep(20);
    }
    assert(identity);
    const hash=sidecarEntryHashV1(entry);
    assert(hash);
    writeSidecarRecordV1(files.record,{version:1,name:"build-agent",pid,startMs:identity.startMs,startedMs:identity.startMs,wallMs:Date.now(),entrySha256:hash});
   }
   supervisor.tick(fixture.healthy,fixture.retirement);
   const report=supervisor.report()[0]!;
   assert.equal(report.state,fixture.state);
   assert.equal(report.pid,fixture.state==="running"?child?.pid:null);
   assert.equal(starts,0);
   if(child&&fixture.state==="running")assert((await stat(files.record.replace(".json", "."+child.pid+".lease"))).isFile());
   console.log(JSON.stringify({retirement:fixture.retirement,healthy:fixture.healthy,prior:fixture.adopt,observed:report.state}));
  }finally{
   supervisor.release();
   if(child){child.kill("SIGTERM");await exited;}
  }
 }
}finally{await rm(root,{recursive:true,force:true});}
