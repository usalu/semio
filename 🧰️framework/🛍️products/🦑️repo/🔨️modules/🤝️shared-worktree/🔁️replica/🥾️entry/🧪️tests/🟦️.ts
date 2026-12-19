import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {Database} from "bun:sqlite";
import {chmodSync,copyFileSync,cpSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {basename,dirname,extname,join,relative as relativePath,resolve,sep} from "node:path";
import {applyQueue,closeReplicaV1,followOnceV1,joinV1,openReplicaV1,publishOnceV1,runV1,seedV1,type ReplicaEventV1,type ReplicaOptionsV1} from "../../🟦️.ts";
import {nativePromotionProofV1,nativePromotionHoldsV1,promoteNativeV1,gateCompanionsV1,gateClosureV1,runBootV1,nativeUpgradeHoldV1,rebaseliningV1,rebaselineAgeV1,bootChannelPolicyV1,diskPressureV1,freeDiskInBackgroundV1,lockHolderV1,clearReplicaTmpV1,startWatchdogV1,bootProgressV1,selfTestScaleV1,pruneRunsV1,selectRunFoldersV1,restoreGateV1,pruneSnapshots,recordBootFaultV1,adoptNativeV1,bootChannelV1,gateNativeV1,refreshGateV1,limitsV1,nativeEngineV1,nativePublicationV1,nativeRecordsV1,nativeSourceDigestsV1,nativeUpgradeV1,publishBootstrapV1,publishNativeV1,stageNativeV1,upgradeNativeFromStoreV1} from "../🟨️.mjs";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {admitEntryScriptV1,entryDirectoryV1,entryGuardedV1,entryScriptPathV1,maintainEntryV1,migrateAgentV1,readEntryStateV1,requireEntryShapeV1} from "../🟦️.ts";
import {running,scratch,sha,relative,put,fixture,sourceDirectory,program,sandbox,readerInstalled,readerSource,closureInstalled,closureSource,cleanEnvironment,temp,installWith,makeSource,startShim,until,ranOf,phaseOf,stopShim,supervisorFile,workingSupervisor,trampoline,reporting} from "./🧰️support.ts";

setDefaultTimeout(180_000);
afterAll(()=>{for(const proc of running)try{proc.kill("SIGKILL");}catch{}for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const failingSupervisor="import \"./does-not-exist.ts\";\nexport const x=1;\n";
const slot=(base:string,digest:string):string=>base.endsWith(join("f","k"))?digest.slice(0,12):digest;
const writeSnapshot=(codeDirectory:string,seed:string,body:string,tamper=false,createdMs=Date.now()):string=>{
 const digest=sha(seed),directory=join(codeDirectory,slot(codeDirectory,digest)),path=`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`;
 put(directory,`files/${path}`,tamper?`${body}// tampered\n`:body);
 writeFileSync(join(directory,"sealed.json"),JSON.stringify({version:1,digest,createdMs,moduleRoot:relative,files:[{path,bytes:Buffer.byteLength(body),sha256:sha(body)}]}));
 return digest;
};

test("the install directory follows the language-agnostic vectors for every operating system, and the digest vectors equal sha256",()=>{
 for(const item of fixture.directories)expect(entryDirectoryV1(item.env,item.platform,item.home)).toBe(item.expected);
 for(const item of fixture.hashes)expect(sha(item.text)).toBe(item.sha256);
 const boot=readFileSync(join(sourceDirectory,program),"utf8");
 expect(boot).toContain("export function entryDirectoryV1(");
 expect(entryDirectoryV1({},"darwin","/Users/x")).not.toContain("Documents");
});

test("provisioning installs the boot program: three files, a manifest that matches the schema and the bytes, a worktree file, and verify agrees",()=>{
 const box=sandbox("install");
 for(const name of ["boot.mjs","boot.sh","boot.ps1",readerInstalled,"worktree","entry.json"])expect(existsSync(join(box.entry,name))).toBe(true);
 expect(readFileSync(join(box.entry,...readerInstalled.split("/")))).toEqual(readFileSync(readerSource));
 expect(readFileSync(join(box.entry,...closureInstalled.split("/")))).toEqual(readFileSync(closureSource));expect(Object.keys(JSON.parse(readFileSync(join(box.entry,"entry.json"),"utf8")).files)).toContain(closureInstalled);
 const manifest=JSON.parse(readFileSync(join(box.entry,"entry.json"),"utf8")) as {files:Record<string,{sha256:string;bytes:number}>;worktree:string};
 requireEntryShapeV1("EntryManifest",manifest,"manifest");
 for(const [name,item] of Object.entries(manifest.files)){expect(sha(readFileSync(join(box.entry,name)))).toBe(item.sha256);expect(readFileSync(join(box.entry,name)).length).toBe(item.bytes);}
 expect(readFileSync(join(box.entry,"worktree"),"utf8").trim()).toBe(box.repo);
 const verified=Bun.spawnSync([process.execPath,join(box.entry,"boot.mjs"),"verify"],{env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:box.entry}),stdout:"pipe"});
 expect(JSON.parse(verified.stdout.toString())).toEqual({ok:true,problems:[]});
 writeFileSync(join(box.entry,"boot.mjs"),`${readFileSync(join(box.entry,"boot.mjs"),"utf8")}\n//x`);
 const damaged=Bun.spawnSync([process.execPath,join(box.entry,"boot.mjs"),"verify"],{env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:box.entry}),stdout:"pipe"});
 expect(damaged.exitCode).toBe(1);expect(JSON.parse(damaged.stdout.toString()).problems).toEqual(["boot.mjs differs"]);
});

test("the boot channel names the statfs reader as the schema does, the worktree path of the reader exists and a program without it names the reader in its refusal",async()=>{
 const policy=(schema as {definitions:{BootChannel:{const:{readerFile:string;readerSource:string;closureFile:string;closureSource:string}}}}).definitions.BootChannel.const;
 expect(bootChannelPolicyV1.closureFile).toBe(policy.closureFile);expect(bootChannelPolicyV1.closureSource).toBe(policy.closureSource);
 expect(closureInstalled).toBe(policy.closureFile);expect(join(sourceDirectory,...policy.closureSource.split("/"))).toBe(closureSource);expect(existsSync(closureSource)).toBe(true);
 expect(bootChannelPolicyV1.readerFile).toBe(policy.readerFile);expect(bootChannelPolicyV1.readerSource).toBe(policy.readerSource);
 expect(readerInstalled).toBe(policy.readerFile);expect(join(sourceDirectory,...policy.readerSource.split("/"))).toBe(readerSource);expect(existsSync(readerSource)).toBe(true);
 const lone=temp("reader-missing");mkdirSync(join(lone,"src"));for(const name of [program,"🐚️.sh","🔵️.ps1"])copyFileSync(join(sourceDirectory,name),join(lone,"src",name));
 mkdirSync(join(lone,"src","🧩️gate-closure"),{recursive:true});copyFileSync(closureSource,join(lone,"src",...closureInstalled.split("/")));
 const run=Bun.spawnSync([process.execPath,join(lone,"src",program),"install","--worktree",lone],{env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:join(lone,"entry")}),stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode).not.toBe(0);expect(run.stdout.toString()+run.stderr.toString()).toContain("statfs");
});

test("a scratch worktree never redirects the boot program of the machine, only provisioning takes it over",()=>{
 const box=sandbox("foreign"),other=join(box.base,"other");
 put(other,".cache/f/machine.json","{}");
 const before=readFileSync(join(box.entry,"entry.json"),"utf8");
 const refused=installWith(box.source,box.entry,other,null);
 expect(refused.result.action).toBe("refused-foreign");expect(refused.status).toBe(3);
 expect(readFileSync(join(box.entry,"entry.json"),"utf8")).toBe(before);expect(readFileSync(join(box.entry,"worktree"),"utf8").trim()).toBe(box.repo);
 const taken=installWith(box.source,box.entry,other,null,"--take-over");
 expect(taken.result.action).toBe("current");
 expect(readFileSync(join(box.entry,"worktree"),"utf8").trim()).toBe(other);
 rmSync(join(other,".cache"),{recursive:true,force:true});
 expect(installWith(box.source,box.entry,box.repo,null).result.action).toBe("current");
});

test("update decisions follow the language-agnostic table: newer installs, never a downgrade or a same-version change, a failing self-test refuses, a damaged installation is repaired",()=>{
 for(const item of fixture.decisions){
  const base=temp("decision"),entry=join(base,"entry"),repo=join(base,"wt");
  mkdirSync(repo,{recursive:true});
  if(item.installed!==null){
   const first=makeSource(join(base,"first"),{version:item.installed,variant:item.identical&&item.installed===item.source?undefined:"installed"});
   expect(installWith(first,entry,repo,null).result.action,item.name).toBe("installed");
   if(item.damaged)writeFileSync(join(entry,"boot.mjs"),`${readFileSync(join(entry,"boot.mjs"),"utf8")}\n// damaged\n`);
  }
  const second=makeSource(join(base,"second"),{version:item.source,broken:item.selfTestBroken});
  const before=existsSync(join(entry,"entry.json"))?readFileSync(join(entry,"entry.json"),"utf8"):"",bytes=existsSync(join(entry,"boot.mjs"))?readFileSync(join(entry,"boot.mjs"),"utf8"):"";
  const done=installWith(second,entry,repo,null);
  expect(done.result.action,`${item.name}: ${done.result.reason??""}`).toBe(item.expected);
  if(item.expected.startsWith("refused")){if(before!==""){expect(readFileSync(join(entry,"entry.json"),"utf8")).toBe(before);expect(readFileSync(join(entry,"boot.mjs"),"utf8")).toBe(bytes);}else expect(existsSync(join(entry,"boot.mjs"))).toBe(false);expect(done.status).toBe(3);}
  if(item.expected==="installed"&&item.installed!==null&&!item.damaged)expect(sha(readFileSync(join(entry,"boot.prev.mjs")))).toBe(sha(bytes));
 }
});

test("an installer whose program was replaced after it loaded refuses with refused-incomplete and writes nothing, instead of judging the new bytes by the old version",async()=>{
 const {installV1}=await import("../🟨️.mjs"),base=temp("replaced"),entry=join(base,"entry"),repo=join(base,"wt");
 mkdirSync(repo,{recursive:true});
 const source=makeSource(join(base,"src"),{version:99,variant:"replaced after load"});
 const result=await installV1({entry,worktree:repo,store:null,from:dirname(source)});
 expect(result.action).toBe("refused-incomplete");expect(result.reason).toContain("changed after");
 expect(existsSync(join(entry,"entry.json"))).toBe(false);
});

test("an update whose self-test fails is refused through the daemon call, leaves the installed program and manifest byte for byte, and a good newer one installs next with the previous kept",async()=>{
 const box=sandbox("refuse"),module=join(box.base,"module");
 const manifestBefore=readFileSync(join(box.entry,"entry.json"),"utf8"),programBefore=readFileSync(join(box.entry,"boot.mjs"),"utf8"),baseVersion=JSON.parse(manifestBefore).bootVersion;
 const place=(directory:string,source:string):void=>{mkdirSync(directory,{recursive:true});for(const name of readdirSync(dirname(source)))if([".mjs",".sh",".ps1"].includes(extname(name)))copyFileSync(join(dirname(source),name),join(directory,name));mkdirSync(join(directory,"💽️statfs"),{recursive:true});copyFileSync(readerSource,join(directory,...readerInstalled.split("/")));mkdirSync(join(directory,"🧩️gate-closure"),{recursive:true});copyFileSync(closureSource,join(directory,...closureInstalled.split("/")));};
 place(join(module,"🔁️replica","🥾️entry"),makeSource(join(box.base,"bad"),{version:baseVersion+1,broken:true}));
 const refused=await maintainEntryV1({worktree:box.repo,moduleRoot:module,storeRoot:box.store,entryDirectory:box.entry});
 expect(refused.action).toBe("refused-selftest");expect(refused.reason).toContain("scenario");
 expect(readFileSync(join(box.entry,"entry.json"),"utf8")).toBe(manifestBefore);expect(readFileSync(join(box.entry,"boot.mjs"),"utf8")).toBe(programBefore);
 rmSync(join(module,"🔁️replica","🥾️entry"),{recursive:true});
 place(join(module,"🔁️replica","🥾️entry"),makeSource(join(box.base,"good"),{version:baseVersion+2}));
 const installed=await maintainEntryV1({worktree:box.repo,moduleRoot:module,storeRoot:box.store,entryDirectory:box.entry});
 expect(installed.action).toBe("installed");
 const manifest=JSON.parse(readFileSync(join(box.entry,"entry.json"),"utf8")) as {bootVersion:number;previous:{sha256:string}};
 expect(manifest.bootVersion).toBe(baseVersion+2);expect(manifest.previous.sha256).toBe(sha(programBefore));expect(sha(readFileSync(join(box.entry,"boot.prev.mjs")))).toBe(sha(programBefore));
 const again=await maintainEntryV1({worktree:box.repo,moduleRoot:module,storeRoot:box.store,entryDirectory:box.entry});
 expect(again.action).toBe("current");
 rmSync(join(module,"🔁️replica","🥾️entry"),{recursive:true});
 place(join(module,"🔁️replica","🥾️entry"),makeSource(join(box.base,"old"),{version:2}));
 expect((await maintainEntryV1({worktree:box.repo,moduleRoot:module,storeRoot:box.store,entryDirectory:box.entry})).action).toBe("refused-downgrade");
});

test("the service shim runs the worktree supervisor although the worktree script 📜️script.ts is garbage, and stops on SIGTERM",async()=>{
 const box=sandbox("garbage",{script:"export const x=;\n@@@ not a program\n"});
 const shim=startShim(box);
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 requireEntryShapeV1("EntryState",readEntryStateV1(box.entry),"state");
 expect(shim.proc.exitCode).toBeNull();
 const code=await stopShim(shim);
 expect<unknown>([0,143]).toContain(code);
});

test("a verified graceful worker reload keeps the shim and its detached stage alive, a real stop ends both",async()=>{
 const oracle=new Database(":memory:");
 try{
  for(const row of fixture.reloads.filter(row=>row.name==='matched worker reload'||row.name==='ordinary zero exit')){
   const expected=oracle.query("select ?1='matching' and ?2='matching' as reload").get(row.pid,row.token) as {reload:number};
   const outcome=JSON.stringify(row);
   const stageCode='const fs=require("node:fs"),file=process.argv[1],born=Date.now();const timer=setInterval(()=>{if(fs.existsSync(file)||Date.now()-born>12000){clearInterval(timer);fs.writeFileSync(file+".ended",String(process.pid));}},30);';
   const supervisor=`
import {spawn} from "node:child_process";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const root=process.env.SEMIO_FLEET_BOOT_ROOT,boot=join(root,".cache","f","boot"),born=join(root,"first"),stop=join(root,"stop"),stagePath=join(root,"stage");
const fixture=${outcome};
mkdirSync(boot,{recursive:true});
const ready=(pid,token)=>writeFileSync(join(boot,"ready.json"),JSON.stringify({pid,waiting:false,...token===undefined?{}:{reloadToken:token}}));
if(!existsSync(born)){
 writeFileSync(born,String(process.pid));
 if(fixture.pid==="matching"&&fixture.token==="matching"){
  const stage=spawn(process.execPath,["-e",${JSON.stringify(stageCode)},stop],{detached:true,stdio:"ignore"});
  writeFileSync(stagePath,String(stage.pid));stage.unref();
 }
 const token=fixture.token==="matching"?process.env.SEMIO_FLEET_BOOT_RELOAD_TOKEN:fixture.token==="different"?"0".repeat(32):undefined;
 ready(fixture.pid==="matching"?process.pid:process.pid+1,token);
}else{
 ready(process.pid);
 const pid=Number(readFileSync(stagePath,"utf8"));
 process.kill(pid,0);
 writeFileSync(join(root,"adopted"),JSON.stringify({pid,worker:process.pid}));
 const keep=setInterval(()=>{},20);
 process.on("SIGTERM",()=>{writeFileSync(stop,"stop");clearInterval(keep);const joined=setInterval(()=>{if(existsSync(stop+".ended"))clearInterval(joined);},30);});
}`;
   const box=sandbox("r",{supervisor}),shim=startShim(box);
   try{
    if(expected.reload){
     await until(()=>existsSync(join(box.repo,"adopted"))||shim.proc.exitCode!==null,5000);
     expect(shim.proc.exitCode,row.name).toBeNull();
     const rec=JSON.parse(readFileSync(join(box.repo,"adopted"),"utf8"));
     expect(rec.worker).not.toBe(Number(readFileSync(join(box.repo,"first"),"utf8")));
     expect(rec.pid).toBe(Number(readFileSync(join(box.repo,"stage"),"utf8")));
     expect(readEntryStateV1(box.entry)?.attempts.some(item=>item.outcome==="graceful reload")).toBe(true);
     await stopShim(shim);
     expect(readFileSync(join(box.repo,"stop.ended"),"utf8")).toBe(String(rec.pid));
    }else{
     await until(()=>shim.proc.exitCode!==null,5000);
     expect(await shim.proc.exited,row.name).toBe(0);
     expect(existsSync(join(box.repo,"adopted"))).toBe(false);
    }
   }finally{
    if(existsSync(join(box.repo,"stage"))){
     writeFileSync(join(box.repo,"stop"),"stop");
     await until(()=>existsSync(join(box.repo,"stop.ended")),5000);
    }
    if(shim.proc.exitCode===null)await stopShim(shim);
   }
  }
 }finally{oracle.close();}
},60000);

test("the actual replica worker signals a graceful reload only after an issued ready and successful reloading event",async()=>{
 const supervisor=readFileSync(supervisorFile,"utf8"),box=sandbox("r",{supervisor});
 put(box.repo,`${relative}/🛡️resilience/🟦️.ts`,"export const selfCheckV1=async()=>({ok:true}),startRejectionV1=async()=>null;");
 put(box.repo,`${relative}/🩺️attest/🟦️.ts`,"export const codeDigestV1=async()=> 'a'.repeat(64);");
 put(box.repo,`${relative}/🔁️replica/⌨️command/🟦️.ts`,`
import {existsSync,writeFileSync} from "node:fs";
import {join} from "node:path";
export async function runReplicaCommandV1(_args,context){
 if(context.environment.SEMIO_FLEET_BOOT_RELOAD_TOKEN!==undefined||process.env.SEMIO_FLEET_BOOT_RELOAD_TOKEN!==undefined)throw Error("The worker token escaped its boundary");
 const record=join(context.root,"started"),first=!existsSync(record);
 context.write(JSON.stringify({version:1,event:"started"}));
 if(first){
  writeFileSync(record,String(process.pid));
  context.write(JSON.stringify({version:1,event:"restarting"}));
  return {exitCode:0};
 }
 writeFileSync(join(context.root,"next"),String(process.pid));
 await new Promise(done=>{if(context.signal.aborted)done();else context.signal.addEventListener("abort",done,{once:true});});
 return {exitCode:0};
}`);
 const shim=startShim(box);
 try{
  await until(()=>existsSync(join(box.repo,"next"))||shim.proc.exitCode!==null,8000);
  expect(shim.proc.exitCode).toBeNull();
  expect(readFileSync(join(box.repo,"next"),"utf8")).not.toBe(readFileSync(join(box.repo,"started"),"utf8"));
  expect(readEntryStateV1(box.entry)?.attempts.some(item=>item.outcome==="graceful reload")).toBe(true);
 }finally{if(shim.proc.exitCode===null)await stopShim(shim);}
},30000);

test("the installed supervisor replaces its exact child after a proven asynchronous Git progress stall",async()=>{
 const box=sandbox("async-progress",{supervisor:readFileSync(supervisorFile,"utf8")});
 const progress=join(sourceDirectory,"..","💓️progress","🟦️.ts");
 put(box.repo,`${relative}/🛡️resilience/🟦️.ts`,"export const selfCheckV1=async()=>({ok:true}),startRejectionV1=async()=>null;");
 put(box.repo,`${relative}/🩺️attest/🟦️.ts`,"export const codeDigestV1=async()=> 'a'.repeat(64);");
 put(box.repo,`${relative}/🔁️replica/⌨️command/🟦️.ts`,`
 import {existsSync,writeFileSync,readFileSync} from "node:fs";
 import {join} from "node:path";
 import {createReplicaProgressWatchV1} from ${JSON.stringify(progress)};
 export async function runReplicaCommandV1(_args,context){
  const first=join(context.root,"started"),record=join(context.root,"progress-intent");
  context.write(JSON.stringify({version:1,event:"started"}));
  if(existsSync(first)){
   writeFileSync(join(context.root,"next"),String(process.pid));
   await new Promise(done=>context.signal.addEventListener("abort",done,{once:true}));
   return {exitCode:0};
  }
  writeFileSync(first,String(process.pid));
  let advance=0;
  const monitor=createReplicaProgressWatchV1({
   pid:process.pid,now:()=>Date.now()+advance,signal:context.signal,
   probe:async()=>({store:true,local:true}),
   prepare:async value=>{
    const beat=JSON.parse(readFileSync(join(context.root,".cache/f/boot/beat.json"),"utf8"));
    if(beat.pid!==process.pid||beat.phase!=="run"||beat.lagMs>=1000)throw Error("Live owned child heartbeat required");
    writeFileSync(record,JSON.stringify(value));return true;
   },
   restart:()=>{
    const arm=globalThis[Symbol.for("semio.fleet.gitProgressRestart")];
    if(typeof arm!=="function"||arm()!==true)throw Error("Actual boot child force bound required");
   },
  });
  monitor.attested();
  setTimeout(()=>{advance=120001;},100);
  await monitor.run("git-heal-metadata",()=>new Promise(()=>{}));
  return {exitCode:0};
 }
 `);
 const shim=startShim(box,{SEMIO_FLEET_ENTRY_EARLY_MS:"300",SEMIO_FLEET_BOOT_GRACE_MS:"400",SEMIO_FLEET_BOOT_BEAT_MS:"100"});
 try{
  await until(()=>existsSync(join(box.repo,"next"))||shim.proc.exitCode!==null,9000);
  expect(shim.proc.exitCode).toBeNull();
  const first=Number(readFileSync(join(box.repo,"started"),"utf8")),next=Number(readFileSync(join(box.repo,"next"),"utf8"));
  expect(next).not.toBe(first);
  const intent=JSON.parse(readFileSync(join(box.repo,"progress-intent"),"utf8"));
  expect(intent).toMatchObject({pid:first,scope:"git-heal-metadata",reason:"git-metadata-progress-stall"});
  expect(intent.at-intent.began).toBeGreaterThanOrEqual(120000);
  expect(intent.at-intent.attested).toBeGreaterThanOrEqual(120000);
  expect(readEntryStateV1(box.entry)?.attempts.some(item=>item.outcome==="exit 1")).toBe(true);
  expect(existsSync(join(box.repo,".cache/f/boot/loop-blocked-restart.json"))).toBe(false);
 }finally{if(shim.proc.exitCode===null)await stopShim(shim);}
},20000);

test("a worktree supervisor with a broken static import falls back to the newest sealed snapshot, which runs with its reason shown in both languages",async()=>{
 const box=sandbox("static",{supervisor:failingSupervisor});
 const digest=writeSnapshot(join(box.repo,".cache","f","k"),"sealed-1",workingSupervisor);
 const shim=startShim(box);
 await until(()=>ranOf(box).startsWith("snapshot")&&phaseOf(box)==="running");
 const state=readEntryStateV1(box.entry)!;
 expect(state.source).toBe("snapshot");expect(state.digest).toBe(digest);
 expect(state.attempts.map(item=>item.source)).toEqual(["worktree"]);expect(state.attempts[0]!.outcome).toStartWith("early");
 await until(()=>shim.out().includes("startet nicht"));expect(shim.out()).toContain("startet nicht");
 await stopShim(shim);
});

test("a missing worktree is a visible waiting state that never exits, and the program starts the code when the worktree appears",async()=>{
 const box=sandbox("missing",{worktree:false});
 const shim=startShim(box);
 await until(()=>phaseOf(box)==="waiting");
 expect(readEntryStateV1(box.entry)!.reason).toContain("does not exist");
 await Bun.sleep(1200);
 expect(shim.proc.exitCode).toBeNull();expect(phaseOf(box)).toBe("waiting");
 put(box.repo,`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`,workingSupervisor);
 put(box.repo,".cache/f/machine.json",JSON.stringify({version:1,originId:"w1",groupId:"g1",storeRoot:box.store,key:"0".repeat(32)}));
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 await stopShim(shim);
});

test("with the store unreachable and no local code the program keeps polling with a state file, and runs the snapshot of the store as soon as the store answers",async()=>{
 const box=sandbox("unreachable",{supervisor:failingSupervisor});
 const shim=startShim(box);
 await until(()=>phaseOf(box)==="exhausted");
 const state=readEntryStateV1(box.entry)!;
 expect(state.nextMs).toBeGreaterThan(Date.now()-1000);expect(state.reason.length).toBeGreaterThan(0);
 await Bun.sleep(1200);
 expect(shim.proc.exitCode).toBeNull();
 const wall=readEntryStateV1(box.entry)!.wallMs;
 await Bun.sleep(300);
 expect(existsSync(join(box.entry,"code"))).toBe(false);
 const digest=writeSnapshot(join(box.store,"v1","bootstrap","code"),"store-1",workingSupervisor);
 await until(()=>ranOf(box).startsWith("store")&&phaseOf(box)==="running");
 expect(readEntryStateV1(box.entry)!.digest).toBe(digest);expect(readEntryStateV1(box.entry)!.wallMs).toBeGreaterThanOrEqual(wall);
 expect(existsSync(join(box.entry,"code",digest,"sealed.json"))).toBe(true);
 await stopShim(shim);
});

test("a corrupt store snapshot (hash mismatch) is never run or installed, and a valid one next to it is used",async()=>{
 const box=sandbox("corrupt",{supervisor:failingSupervisor,store:true});
 const bad=writeSnapshot(join(box.store,"v1","bootstrap","code"),"corrupt",workingSupervisor,true);
 const shim=startShim(box);
 await until(()=>phaseOf(box)==="exhausted");
 await Bun.sleep(400);
 expect(ranOf(box)).toBe("");expect(existsSync(join(box.entry,"code",bad))).toBe(false);
 expect(shim.out()).toContain("hashes differ");
 const good=writeSnapshot(join(box.store,"v1","bootstrap","code"),"valid",workingSupervisor);
 await until(()=>ranOf(box).startsWith("store")&&phaseOf(box)==="running");
 expect(readEntryStateV1(box.entry)!.digest).toBe(good);expect(existsSync(join(box.entry,"code",bad))).toBe(false);
 await stopShim(shim);
});

test("a snapshot that fails early is refused for a while and not run again, while the worktree code is tried again every round",async()=>{
 const box=sandbox("refused",{supervisor:failingSupervisor,store:true});
 const bad=writeSnapshot(join(box.repo,".cache","f","k"),"bad","process.exit(70);\n");
 const shim=startShim(box);
 await until(()=>(readEntryStateV1(box.entry)?.attempts.filter(item=>item.source==="worktree").length??0)>=2);
 const attempts=readEntryStateV1(box.entry)!.attempts;
 expect(attempts.filter(item=>item.digest===bad)).toHaveLength(1);
 expect(JSON.parse(readFileSync(join(box.entry,"refused.json"),"utf8")).digests[bad]).toBeGreaterThan(Date.now());
 await stopShim(shim);
});

test("a worktree that does not start never runs a sealed snapshot older than the code the store pins: the pinned code runs instead, and without it the daemon stays stopped with the reason",async()=>{
 const old=Date.now()-3_600_000;
 const first=sandbox("floor-pinned",{supervisor:failingSupervisor,store:true});
 const ancient=writeSnapshot(join(first.repo,".cache","f","k"),"ancient",workingSupervisor,false,old);
 const pinned=writeSnapshot(join(first.store,"v1","bootstrap","code"),"pinned",workingSupervisor);
 writeFileSync(join(first.store,"v1","bootstrap","event-pins.json"),JSON.stringify({version:1,pins:{"1":pinned}}));
 const running=startShim(first);
 await until(()=>ranOf(first).length>0&&phaseOf(first)==="running");
 expect(ranOf(first).startsWith("store")).toBe(true);expect(readEntryStateV1(first.entry)!.digest).toBe(pinned);expect(readEntryStateV1(first.entry)!.digest).not.toBe(ancient);
 await stopShim(running);
 const second=sandbox("floor-stopped",{supervisor:failingSupervisor,store:true});
 writeSnapshot(join(second.repo,".cache","f","k"),"ancient",`${workingSupervisor}// another build\n`,false,old);
 const newest=writeSnapshot(join(second.store,"v1","bootstrap","code"),"pinned-only-in-pin",workingSupervisor);
 rmSync(join(second.store,"v1","bootstrap","code",newest,"files"),{recursive:true,force:true});
 writeFileSync(join(second.store,"v1","bootstrap","event-pins.json"),JSON.stringify({version:1,pins:{"1":newest}}));
 const stopped=startShim(second);
 await until(()=>phaseOf(second)==="exhausted"&&(readEntryStateV1(second.entry)?.reason??"").includes("stays stopped"));
 await Bun.sleep(400);
 expect(ranOf(second)).toBe("");
 await stopShim(stopped);
 const third=sandbox("floor-donor",{supervisor:failingSupervisor,store:true});
 const donor=writeSnapshot(join(third.repo,".cache","f","k"),"ancient",workingSupervisor,false,old);
 const rebuilt=writeSnapshot(join(third.store,"v1","bootstrap","code"),"pinned-from-donor",workingSupervisor);
 rmSync(join(third.store,"v1","bootstrap","code",rebuilt,"files"),{recursive:true,force:true});
 writeFileSync(join(third.store,"v1","bootstrap","event-pins.json"),JSON.stringify({version:1,pins:{"1":rebuilt}}));
 const healed=startShim(third);
 await until(()=>ranOf(third).length>0&&phaseOf(third)==="running");
 expect(ranOf(third).startsWith("store")).toBe(true);expect(readEntryStateV1(third.entry)!.digest).toBe(rebuilt);expect(readEntryStateV1(third.entry)!.digest).not.toBe(donor);
 await stopShim(healed);
});

test("the trampoline hands run over to the installed program of its own worktree, and uses the supervisor for every other command, a foreign worktree, a damaged installation and a program that fails at once",async()=>{
 const base=temp("trampoline"),repo=join(base,"wt"),entry=join(base,"entry");
 const module=join(repo,...relative.split("/")),script=join(module,"🔁️replica","📜️script.ts");
 mkdirSync(dirname(script),{recursive:true});copyFileSync(trampoline,script);
 put(module,"🔁️replica/🛟️supervisor/🟦️.ts","export async function scriptMainV1(argv:readonly string[]):Promise<number>{process.stdout.write(`supervisor ${argv.join(\" \")}\\n`);return 0;}\n");
 const install=(shimText:string,worktree:string):void=>{
  mkdirSync(entry,{recursive:true});
  const files:Record<string,string>={"boot.mjs":"// boot\n","boot.sh":shimText,"boot.ps1":"# boot\n",[readerInstalled]:"// reader\n"};
  mkdirSync(join(entry,"💽️statfs"),{recursive:true});
  for(const [name,text] of Object.entries(files))writeFileSync(join(entry,name),text);
  chmodSync(join(entry,"boot.sh"),0o755);
  writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,bootVersion:1,files:Object.fromEntries(Object.entries(files).map(([name,text])=>[name,{sha256:sha(text),bytes:Buffer.byteLength(text)}])),worktree,module:relative,store:null,installedMs:1}));
 };
 const run=(...args:string[]):{out:string;code:number}=>{const done=Bun.spawnSync([process.execPath,script,...args],{cwd:base,env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:entry}),stdout:"pipe",stderr:"pipe"});return {out:done.stdout.toString(),code:done.exitCode??-1};};
 expect(run("run").out).toBe("supervisor run\n");
 install("#!/bin/sh\necho \"booted $@ $SEMIO_FLEET_ENTRY\"\nexit 0\n",repo);
 expect(run("run").out).toBe("booted run trampoline\n");
 expect(run("status").out).toBe("supervisor status\n");
 expect(run("--boot-child","run").out).toBe("supervisor --boot-child run\n");
 install("#!/bin/sh\necho \"booted $@\"\nexit 75\n",repo);
 expect(run("run")).toEqual({out:"booted run\n",code:75});
 install("#!/bin/sh\necho failing\nexit 3\n",repo);
 expect(run("run").out).toBe("failing\nsupervisor run\n");
 install("#!/bin/sh\necho \"booted\"\n",join(base,"other"));
 expect(run("run").out).toBe("supervisor run\n");
 install("#!/bin/sh\necho \"booted\"\n",repo);
 writeFileSync(join(entry,"boot.sh"),"#!/bin/sh\necho tampered\n");
 expect(run("run").out).toBe("supervisor run\n");
});

test("the guard admits a trampoline that parses and passes its self-test and refuses every other file, and the real trampoline passes it",async()=>{
 for(const item of fixture.guards){
  const file=join(temp("guard"),"script.ts");
  writeFileSync(file,item.source);
  const why=await admitEntryScriptV1(file,{timeoutMs:20_000});
  expect(why===undefined,`${item.name}: ${why??"admitted"}`).toBe(item.admitted);
 }
 expect(await admitEntryScriptV1(trampoline)).toBeUndefined();
 expect(entryGuardedV1(entryScriptPathV1)).toBe(true);expect(entryGuardedV1(`${relative}/🔁️replica/🟦️.ts`)).toBe(false);
 expect(readFileSync(trampoline,"utf8").match(/\bfrom\s*"([^"]+)"/gu)!.every(item=>item.includes("\"node:"))).toBe(true);
 expect(readFileSync(trampoline,"utf8").length).toBeLessThan(16*1024);
});

test("a daemon refuses an incoming change of the trampoline that does not pass the guard, keeps the previous content, reports the guard, and applies a good change afterwards",async()=>{
 const store=temp("store"),a=temp("a"),b=temp("b");
 const good=readFileSync(trampoline,"utf8"),path=entryScriptPathV1;
 put(a,path,good);
 const optionsA:ReplicaOptionsV1={worktree:a,storeRoot:store,originId:"a1",groupId:"g1",pollMilliseconds:10,persistMilliseconds:0,watch:false,moduleHold:{enabled:false}},optionsB:ReplicaOptionsV1={worktree:b,storeRoot:store,originId:"b1",groupId:"g1",pollMilliseconds:10,persistMilliseconds:0,watch:false};
 await seedV1(optionsA);mkdirSync(b,{recursive:true});await joinV1(optionsB);
 expect(readFileSync(join(b,...path.split("/")),"utf8")).toBe(good);
 const ra=await openReplicaV1(optionsA),events:ReplicaEventV1[]=[],rb=await openReplicaV1(optionsB,event=>events.push(event));
 put(a,path,"import {x} from \"left-pad\";\nexport const broken=;\n");await publishOnceV1(ra);
 await followOnceV1(rb);await applyQueue(rb,undefined);
 expect(readFileSync(join(b,...path.split("/")),"utf8")).toBe(good);
 const refusal=events.find(event=>event.event==="refused"&&event.path===path);
 expect(refusal?.reason).toStartWith("entry-guard:");
 expect(rb.failures.summary().map(item=>item.kind)).toContain("entry-guard");
 put(a,path,`${good}// a harmless comment\n`);await publishOnceV1(ra);
 await followOnceV1(rb);await applyQueue(rb,undefined);
 expect(readFileSync(join(b,...path.split("/")),"utf8")).toBe(`${good}// a harmless comment\n`);
 await closeReplicaV1(ra);await closeReplicaV1(rb);
});

test("the LaunchAgent of a macOS account is pointed at the shim by its own daemon: only the exact rendered shape, linted, the previous file kept, and a second run changes nothing",()=>{
 const home=temp("home"),entry=join(home,"Library","Application Support","semio","fleet","entry"),file=join(home,"Library","LaunchAgents","tech.semio.fleet.replica.plist");
 const old=`<?xml version="1.0" encoding="UTF-8"?>\n<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">\n<plist version="1.0">\n<dict>\n<key>Label</key><string>tech.semio.fleet.replica</string>\n<key>LimitLoadToSessionType</key><string>Aqua</string>\n<key>WorkingDirectory</key><string>/Users/w/Documents/semio/r</string>\n<key>ProgramArguments</key><array><string>/usr/local/bin/repo</string><string>./📜️script.ts</string><string>run</string></array>\n<key>RunAtLoad</key><true/>\n<key>KeepAlive</key><true/>\n</dict>\n</plist>\n`;
 put(home,"Library/LaunchAgents/tech.semio.fleet.replica.plist",old);
 expect(migrateAgentV1({home,entryDirectory:entry,platform:"linux"})).toBe("absent");
 expect(migrateAgentV1({home,entryDirectory:entry,platform:"darwin",lint:process.platform==="darwin"})).toBe("rewritten");
 const next=readFileSync(file,"utf8");
 expect(next).toContain(`<array><string>/bin/sh</string><string>${join(entry,"boot.sh")}</string><string>run</string></array>`);
 expect(next).not.toContain("WorkingDirectory");expect(next).not.toContain("script.ts");expect(next).toContain("<key>KeepAlive</key><true/>");
 expect(readFileSync(join(entry,"agent.plist.previous"),"utf8")).toBe(old);
 if(process.platform==="darwin")expect(Bun.spawnSync(["plutil","-lint",file]).exitCode).toBe(0);
 expect(migrateAgentV1({home,entryDirectory:entry,platform:"darwin"})).toBe("current");
 writeFileSync(file,old.replace("<string>run</string>","<string>run</string><string>extra</string>"));
 expect(migrateAgentV1({home,entryDirectory:entry,platform:"darwin"})).toBe("unrecognised");
});

test("the Windows entry shim keeps the output of the boot program in a size-limited log beside it (checked as text, simulated: no PowerShell here)",()=>{
 const text=readFileSync(join(sourceDirectory,"🔵️.ps1"),"utf8");
 expect(text).toContain("$log = Join-Path $dir 'run.log'");
 expect(text).toContain("& $Runtime $Program @Rest 2>&1 | ForEach-Object");
 expect(text).toContain("Write-Log $text");
 expect(text).toContain("-gt 8MB");
 expect(text).toContain("-Tail 20000");
 expect(text.indexOf("Limit-Log\n")).toBeLessThan(text.indexOf("function Get-CachedBun"));
 expect(text).toContain("exit $code");
});

test("the boot program judges an order file with the rows of the supervisor fixture, like the stage and the Rust twin",async()=>{
 const {directiveVerdictV1,bootRefreshDueV1}=await import("../🟨️.mjs");
 const rows=(JSON.parse(readFileSync(join(sourceDirectory,"..","🛟️supervisor","🧪️tests","🧫️fixtures","🔣️.json"),"utf8")) as {directive:{name:string;present:boolean;content?:unknown;originId:string;handled:number;expected:string}[]}).directive;
 expect(rows.length).toBeGreaterThan(10);
 for(const row of rows){const got=directiveVerdictV1(row.present?row.content:undefined,row.originId,row.handled);expect(got.kind==="refused"?`refused-${got.why}`:got.kind,row.name).toBe(row.expected);}
 expect(bootRefreshDueV1(temp("no-manifest"),"a",1,"/x/boot.mjs")).toBe(false);
});

test("a directive in the origin folder stops the daemon gracefully, the boot stage ends 75 with a bilingual outcome, the shim starts it again in place, the new boot stage confirms it and never runs the same sequence twice",async()=>{
 const box=sandbox("directive"),origin=join(box.store,"v1","origins","w1"),extra={SEMIO_FLEET_ENTRY_DIRECTIVE_MS:"100"};
 mkdirSync(origin,{recursive:true});
 const shim=startShim(box,extra);
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 writeFileSync(join(origin,"supervisor-restart.json"),JSON.stringify({version:1,originId:"w1",by:"g1-server",sequence:5,wallMs:Date.now(),reason:"store guard latched",drainMs:3000}));
 await until(()=>existsSync(join(origin,"supervisor-outcome.json")));
 await until(()=>(JSON.parse(readFileSync(join(origin,"supervisor-outcome.json"),"utf8")) as {state:string}).state==="restarted",60_000);
 const outcome=JSON.parse(readFileSync(join(origin,"supervisor-outcome.json"),"utf8")) as Record<string,unknown>;
 expect(outcome).toMatchObject({state:"restarted",sequence:5,by:"g1-server",classification:"directed-restart"});
 expect((outcome.message as {en:string;de:string}).de).toContain("Neustart");
 expect(shim.out()).toContain("asked to be started again");
 expect(existsSync(join(box.repo,".cache","f","boot","loop-blocked-restart.json"))).toBe(false);
 expect(JSON.parse(readFileSync(join(box.repo,".cache","f","boot","directed-handled.json"),"utf8"))).toEqual({version:1,sequence:5});
 await until(()=>phaseOf(box)==="running");
 await Bun.sleep(1500);
 expect(shim.proc.exitCode,"a handled sequence must not stop the daemon again").toBeNull();
 expect(await stopShim(shim)).not.toBe(75);
});

test("a daemon that finds its worktree held (74) is not restarted in a loop: the shim waits for the live holder and starts again only when it has ended",async()=>{
 const box=sandbox("held"),lock=join(box.repo,".cache","f","daemon.lock"),runs=join(box.base,"runs.txt");
 writeFileSync(join(box.entry,"boot.mjs"),`import {appendFileSync,readFileSync} from "node:fs";\nif(process.argv[2]==="held"){try{process.kill(JSON.parse(readFileSync(${JSON.stringify(lock)},"utf8")).pid,0);process.exit(0);}catch{process.exit(1);}}\nappendFileSync(${JSON.stringify(runs)},"run\\n");\nprocess.exit(74);\n`);
 const holder=Bun.spawn(["sleep","300"],{stdout:"ignore",stderr:"ignore"});
 mkdirSync(dirname(lock),{recursive:true});
 const beat=setInterval(()=>{writeFileSync(lock,JSON.stringify({version:1,pid:holder.pid,hb:true}));},200);
 writeFileSync(lock,JSON.stringify({version:1,pid:holder.pid,hb:true}));
 const shim=startShim(box,{SEMIO_BOOT_HELD_POLL_SECONDS:"1",SEMIO_BOOT_HELD_MIN_SECONDS:"2"});
 try{
  await until(()=>shim.out().includes("(74)"),15_000);
  await Bun.sleep(5000);
  expect(readFileSync(runs,"utf8").split("\n").filter(line=>line==="run")).toHaveLength(1);
  expect(shim.out().split("waiting for it to end").length-1).toBe(1);
  expect(shim.proc.exitCode).toBeNull();
  holder.kill("SIGKILL");
  await until(()=>readFileSync(runs,"utf8").split("\n").filter(line=>line==="run").length>=2,15_000);
 }finally{clearInterval(beat);holder.kill("SIGKILL");if(shim.proc.exitCode===null)await stopShim(shim);}
});

test("a directive is refused while the worktree entry does not import: the daemon keeps running, the outcome and the state name the refusal in both languages",async()=>{
 const box=sandbox("refused-swap"),origin=join(box.store,"v1","origins","w1"),extra={SEMIO_FLEET_ENTRY_DIRECTIVE_MS:"100"};
 mkdirSync(origin,{recursive:true});
 const shim=startShim(box,extra);
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 writeFileSync(join(box.repo,...relative.split("/"),"🔁️replica","🛟️supervisor","🟦️.ts"),'import {gone} from "./absent.ts";\nexport const x=gone;\n');
 writeFileSync(join(origin,"supervisor-restart.json"),JSON.stringify({version:1,originId:"w1",by:"g1-server",sequence:6,wallMs:Date.now(),reason:"swap to broken code",drainMs:3000}));
 await until(()=>existsSync(join(origin,"supervisor-outcome.json"))&&(JSON.parse(readFileSync(join(origin,"supervisor-outcome.json"),"utf8")) as {state:string}).state==="refused",60_000);
 const outcome=JSON.parse(readFileSync(join(origin,"supervisor-outcome.json"),"utf8")) as {message:{en:string;de:string}};
 expect(outcome.message.en).toContain("does not import");expect(outcome.message.de).toContain("nicht importieren");
 const state=readEntryStateV1(box.entry) as {phase:string;finding?:{code:string;en:string;de:string}};
 expect(state.phase).toBe("running");expect(state.finding?.code).toBe("swap-refused");
 expect(state.finding?.en).toContain("stays");expect(state.finding?.de).toContain("bleibt");
 expect(shim.proc.exitCode).toBeNull();
 expect(await stopShim(shim)).not.toBe(75);
});

test("an installed boot program of a higher version makes the running one stop its daemon and end 75 so that the shim starts it again from the new program in place, and the old one never refreshes twice",async()=>{
 const box=sandbox("refresh"),extra={SEMIO_FLEET_ENTRY_REFRESH_MS:"100"};
 const shim=startShim(box,extra);
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 await Bun.sleep(600);
 expect(shim.proc.exitCode).toBeNull();
 const newer=installWith(makeSource(join(box.base,"src2"),{version:99,variant:"newer"}),box.entry,box.repo,box.store);
 expect(newer.result.action,newer.result.reason).toBe("installed");
 await until(()=>shim.out().includes("asked to be started again"),60_000);
 expect(shim.out()).toContain("A newer boot program is installed");
 expect(shim.proc.exitCode,"the shim stays: it starts the boot program again itself").toBeNull();
 await stopShim(shim);
});

test("the code seals of the entry directory are pruned to the newest three before a start, the staging of an hour ago goes and a file stays",()=>{
 const box=sandbox("prune"),base=join(box.entry,"code");
 mkdirSync(base,{recursive:true});
 const names=["1","2","3","4","5"].map(letter=>letter.repeat(64));
 names.forEach((name,index)=>{mkdirSync(join(base,name));writeFileSync(join(base,name,"f"),"x");const at=new Date(Date.now()-(10-index)*86_400_000);utimesSync(join(base,name),at,at);});
 mkdirSync(join(base,".tmp-old"));const old=new Date(Date.now()-7_200_000);utimesSync(join(base,".tmp-old"),old,old);writeFileSync(join(base,"note.txt"),"keep");
 pruneSnapshots(box.entry,3);
 expect(names.map(name=>existsSync(join(base,name)))).toEqual([false,false,true,true,true]);
 expect(existsSync(join(base,".tmp-old"))).toBe(false);expect(existsSync(join(base,"note.txt"))).toBe(true);
});

test("a rebaseline order is honoured by the boot program: it leaves the receive-only marker of the stage before the daemon stops and records the sequence as handled",async()=>{
 const box=sandbox("rebaseline-order"),origin=join(box.store,"v1","origins","w1"),extra={SEMIO_FLEET_ENTRY_DIRECTIVE_MS:"100"};
 mkdirSync(origin,{recursive:true});
 const shim=startShim(box,extra);
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 writeFileSync(join(origin,"supervisor-restart.json"),JSON.stringify({version:1,originId:"w1",by:"heal-g1-server",sequence:7,wallMs:Date.now(),reason:"out of the mesh for days",drainMs:3000,mode:"rebaseline"}));
 await until(()=>existsSync(join(box.repo,".cache","f","boot","rebaseline.json")),60_000);
 expect(JSON.parse(readFileSync(join(box.repo,".cache","f","boot","rebaseline.json"),"utf8"))).toMatchObject({version:1,sequence:7,by:"heal-g1-server"});
 await until(()=>existsSync(join(origin,"supervisor-outcome.json"))&&(JSON.parse(readFileSync(join(origin,"supervisor-outcome.json"),"utf8")) as {state:string}).state==="restarted",60_000);
 expect(JSON.parse(readFileSync(join(box.repo,".cache","f","boot","directed-handled.json"),"utf8"))).toEqual({version:1,sequence:7});
 await stopShim(shim);
});

test("the boot program prunes the runs of the worktree by the one bound of the product schema: the newest 32 stay, clean runs go after 3 days, failed and record-less ones after 14, a live run never, and nothing without the schema",()=>{
 const worktree=temp("runs-prune"),base=join(worktree,".cache","f","runs"),schemaFile=join(worktree,"🧰️framework","🛍️products","🦑️repo","🔨️modules","📚️library","🏗️build","🌡️host-capacity","🧹️disk-recovery","🧬️schema","🔣️.json"),real=join(sourceDirectory,"..","..","..","..","..","..","..","🧰️framework","🛍️products","🦑️repo","🔨️modules","📚️library","🏗️build","🌡️host-capacity","🧹️disk-recovery","🧬️schema","🔣️.json");
 const DAY=86_400_000,now=Date.now(),id=(index:number)=>`20261101T0000000${String(index).padStart(2,"0")}Z-${1000+index}-abcdef`.replace(/(\d{8}T)0000000(\d\d)Z/u,"$100000$2000Z");
 const run=(name:string,days:number,record:object|null)=>{const directory=join(base,name);mkdirSync(directory,{recursive:true});if(record!==null)writeFileSync(join(directory,"run.json"),JSON.stringify(record));writeFileSync(join(directory,"output.log"),"x");const at=new Date(now-days*DAY);utimesSync(join(directory,"output.log"),at,at);utimesSync(directory,at,at);if(record!==null)utimesSync(join(directory,"run.json"),at,at);};
 const clean={state:"finished",exitCode:0,pid:1},failed={state:"finished",exitCode:1,pid:1};
 const names=Array.from({length:36},(_,index)=>`2026110${String(1+Math.floor(index/10))}T0000000${String(index%10)}0Z-${2000+index}-abcde${index%10}`.slice(0,0)||`20261101T${String(index).padStart(2,"0")}0000000Z-${2000+index}-abcdef`);
 names.forEach((name,index)=>run(name,4+index*0.01,clean));
 run("20261102T000000000Z-3001-abcdef",5,failed);run("20261102T000000001Z-3002-abcdef",20,failed);run("20261102T000000002Z-3003-abcdef",20,null);run("20261102T000000003Z-3004-abcdef",30,{state:"running",pid:4242,startedAtMs:1});
 expect(pruneRunsV1(worktree,now,()=>true)).toEqual([]);
 mkdirSync(dirname(schemaFile),{recursive:true});copyFileSync(real,schemaFile);
 const gone=pruneRunsV1(worktree,now,pid=>pid===4242);
 expect(gone).toEqual(expect.arrayContaining(names.slice(32)));expect(names.slice(0,32).some(name=>gone.includes(name))).toBe(false);expect(gone).toContain("20261102T000000001Z-3002-abcdef");expect(gone).toContain("20261102T000000002Z-3003-abcdef");
 expect(gone).not.toContain("20261102T000000000Z-3001-abcdef");expect(gone).not.toContain("20261102T000000003Z-3004-abcdef");
 expect(existsSync(join(base,"20261102T000000003Z-3004-abcdef"))).toBe(true);expect(existsSync(join(base,names[0]!))).toBe(true);expect(existsSync(join(base,names[35]!))).toBe(false);
 const bound=JSON.parse(readFileSync(schemaFile,"utf8")).definitions.Bounds.const.runRecords;
 expect(bound).toMatchObject({keepNewest:32,maximumAgeMilliseconds:3*DAY,failedMaximumAgeMilliseconds:14*DAY});
 expect(selectRunFoldersV1([{name:"20261101T000000000Z-1-abcdef",newestMs:now,record:null}],now+100*DAY,bound,()=>false)).toEqual([]);
});

test("a running daemon is held while a rebaseline runs for less than its bound, before its dwell and before the newest record stood quiet, and takes over only after all three",async()=>{
 const box=sandbox("upgrade-hold",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),counter=join(box.base,"calls.txt"),file=join(box.entry,"native","repo"),source=join(box.base,"binary");
 const sources="b".repeat(64),body=reporting(sources,counter,"# published"),old=reporting(null,counter,"# old");
 writeFileSync(source,old);
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 const installedAt=Math.floor(statSync(file).mtimeMs),published=installedAt+10_000,dwell=nativePublicationV1.takeoverDwellMilliseconds,quiet=nativePublicationV1.takeoverQuietMilliseconds;
 writeFileSync(source,body);
 expect(publishNativeV1(box.store,source,{sourceDigest:sources,publisher:"g1-m01",nowMs:published})).toBe(true);
 promoteNativeV1(box.store,{flight:"flight-test",nowMs:1});
 expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,published+quiet,{uptimeMs:dwell,rebaselineAgeMs:0})).toEqual({action:"held",digest:null,reason:"rebaseline"});
 expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,published+quiet,{uptimeMs:dwell,rebaselineAgeMs:nativePublicationV1.rebaselineHoldMaximumMilliseconds-1})).toEqual({action:"held",digest:null,reason:"rebaseline"});
 expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,published+quiet,{uptimeMs:dwell-1,rebaselineAgeMs:null})).toEqual({action:"held",digest:null,reason:"dwell"});
 expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,published+quiet-1,{uptimeMs:dwell,rebaselineAgeMs:null})).toEqual({action:"held",digest:null,reason:"quiet"});
 expect(readFileSync(file,"utf8")).toBe(old);
 expect((await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,published+quiet,{uptimeMs:dwell,rebaselineAgeMs:nativePublicationV1.rebaselineHoldMaximumMilliseconds})).action).toBe("staged");
 expect(readFileSync(file,"utf8")).toBe(body);
});

test("a worktree is rebaselining while its marker exists and it is not yet resynced",()=>{
 const worktree=join(sandbox("rebaselining",{store:true}).base,"tree");
 mkdirSync(join(worktree,".cache","f","boot"),{recursive:true});
 expect(rebaseliningV1(worktree)).toBe(false);
 writeFileSync(join(worktree,".cache","f","boot","rebaseline.json"),"{}");expect(rebaseliningV1(worktree)).toBe(true);
 writeFileSync(join(worktree,".cache","f","boot","resynced.json"),"{}");expect(rebaseliningV1(worktree)).toBe(false);
});

test("the age of a rebaseline is the time since the modification of its marker, never negative, and null once it is resynced or without a marker",()=>{
 const worktree=join(sandbox("rebaseline-age",{store:true}).base,"tree"),boot=join(worktree,".cache","f","boot"),marker=join(boot,"rebaseline.json"),now=Date.now();
 mkdirSync(boot,{recursive:true});
 expect(rebaselineAgeV1(worktree,now)).toBeNull();
 writeFileSync(marker,"{}");utimesSync(marker,(now-90_000)/1000,(now-90_000)/1000);
 expect(rebaselineAgeV1(worktree,now)).toBe(90_000);
 utimesSync(marker,(now+60_000)/1000,(now+60_000)/1000);
 expect(rebaselineAgeV1(worktree,now)).toBe(0);
 writeFileSync(join(boot,"resynced.json"),"{}");
 expect(rebaselineAgeV1(worktree,now)).toBeNull();
});
/** 🔌️ Pins the install port of `maintainEntryV1`: the boot program is started through an injected installer (a fake that records the call), with the exact install command, and the three attempts of an incomplete install, a refused one and an abort behave without any real process. */
test("maintainEntryV1 runs the install through its port: the exact command, the retry of an incomplete install and an abort, all on a recording fake",async()=>{
 const root=temp("port"),module=join(root,"m"),source=join(module,"🔁️replica","🥾️entry");
 mkdirSync(source,{recursive:true});writeFileSync(join(source,"boot.mjs"),"");
 const calls:{program:string;args:readonly string[];entry:string|undefined}[]=[];
 const answering=(lines:string[])=>async(request:{program:string;args:readonly string[];environment:Readonly<Record<string,string|undefined>>})=>{calls.push({program:request.program,args:request.args,entry:request.environment.SEMIO_FLEET_ENTRY_DIR});return {out:lines.shift()??"",err:""};};
 const base={worktree:root,moduleRoot:module,storeRoot:"/store",entryDirectory:"/entry",runtime:"/runtime"};
 const done=await maintainEntryV1({...base,install:answering(['noise\n{"action":"installed","version":3}\n'])});
 expect(done).toEqual({action:"installed",version:3});
 expect(calls).toEqual([{program:"/runtime",args:[join(source,"boot.mjs"),"install","--worktree",root,"--module","m","--store","/store"],entry:"/entry"}]);
 calls.length=0;
 const retried=await maintainEntryV1({...base,storeRoot:null,install:answering(['{"action":"refused-incomplete","version":1}','{"action":"refused-incomplete","version":1}','{"action":"current","version":3}'])});
 expect(retried.action).toBe("current");expect(calls.length).toBe(3);expect(calls[0]!.args).not.toContain("--store");
 calls.length=0;
 const exhausted=await maintainEntryV1({...base,install:answering(Array(3).fill('{"action":"refused-incomplete","version":1}'))});
 expect(exhausted.action).toBe("refused-incomplete");expect(calls.length).toBe(3);
 calls.length=0;
 const garbled=await maintainEntryV1({...base,install:async()=>({out:"",err:"boom"})});
 expect(garbled).toEqual({action:"refused-selftest",version:0,reason:"boom"});
 const aborted=new AbortController();aborted.abort();
 const never=await maintainEntryV1({...base,signal:aborted.signal,install:async request=>{expect(request.signal?.aborted).toBe(true);return {out:'{"action":"refused-incomplete","version":1}',err:""};}});
 expect(never.action).toBe("refused-incomplete");
});

/** 🔌️ Pins the self-test port of `installV1`: the install asks its injected self-test exactly once before it writes anything, a failure is refused with its reason and leaves the entry untouched, and a pass installs, all without the real self-test spawning anything. */
test("installV1 asks its self-test port once before writing: a failure refuses and writes nothing, a pass installs",async()=>{
 const {installV1,bootVersionV1}=await import("../🟨️.mjs"),base=temp("selftest-port"),entry=join(base,"entry"),repo=join(base,"wt");
 mkdirSync(repo,{recursive:true});
 const source=makeSource(join(base,"src"),{version:bootVersionV1+1});
 const program=readFileSync(source);
 let asked=0;
 const refused=await installV1({entry,worktree:repo,store:null,from:dirname(source),program,selfTest:async()=>{asked+=1;return "port said no";}});
 expect(refused).toEqual({action:"refused-selftest",version:bootVersionV1,reason:"port said no"});
 expect(asked).toBe(1);expect(existsSync(join(entry,"entry.json"))).toBe(false);
 const installed=await installV1({entry,worktree:repo,store:null,from:dirname(source),program,selfTest:async()=>{asked+=1;return undefined;}});
 expect(installed.action).toBe("installed");expect(asked).toBe(2);
 expect(existsSync(join(entry,"entry.json"))).toBe(true);
});
