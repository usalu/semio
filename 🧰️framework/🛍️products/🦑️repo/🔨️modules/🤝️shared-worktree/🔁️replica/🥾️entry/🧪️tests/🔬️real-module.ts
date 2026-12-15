import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {chmodSync,copyFileSync,cpSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {basename,dirname,extname,join,relative as relativePath,resolve,sep} from "node:path";
import {codeDigestV1} from "../../../🩺️attest/🟦️.ts";
import {sealCodeV1} from "../../../🛡️resilience/🟦️.ts";
import {applyQueue,closeReplicaV1,followOnceV1,joinV1,openReplicaV1,publishOnceV1,runV1,seedV1,type ReplicaEventV1,type ReplicaOptionsV1} from "../../🟦️.ts";
import {admitEntryScriptV1,entryDirectoryV1,entryGuardedV1,entryScriptPathV1,maintainEntryV1,migrateAgentV1,readEntryStateV1,requireEntryShapeV1} from "../🟦️.ts";
import {running,scratch,relative,temp,put,cleanEnvironment,until,inProcessInstallV1} from "./🧰️support.ts";

setDefaultTimeout(180_000);
afterAll(()=>{for(const proc of running)try{proc.kill("SIGKILL");}catch{}for(const path of scratch)rmSync(path,{recursive:true,force:true});});

/** 🔏️ The digest of a pristine copy of the module: every copy is the same bytes, so the first test computes it and the others share it. */
let pristineDigest:Promise<string>|undefined;
const pristineDigestV1=(module:string):Promise<string>=>pristineDigest??=codeDigestV1(module);

/** 📸️ The module as it was when this run first needed it, copied once into a scratch directory: every per-test copy derives from it, so edits to the live tree during the run cannot change a copy or its digest. */
let snapshot:string|undefined;
const snapshotV1=():string=>{
 if(snapshot!==undefined)return snapshot;
 snapshot=temp("snapshot");
 cpSync(join(import.meta.dirname,"..","..",".."),snapshot,{recursive:true,filter:source=>!source.includes("node_modules")});
 return snapshot;
};

/** 🔗️ Links the live modules into a seeded worktree and copies the shared-worktree module beside them; done after the seed, because a seed that walks the symlinked live tree costs seconds for nothing. */
const linkModule=(repo:string):string=>{
 const module=join(repo,...relative.split("/")),live=join(import.meta.dirname,"..","..","..","..","..","..","..");
 mkdirSync(join(repo,"🧰️framework","🛍️products","🦑️repo","🔨️modules"),{recursive:true});
 symlinkSync(join(live,"📦️packages"),join(repo,"🧰️framework","📦️packages"));
 const modules=join(import.meta.dirname,"..","..","..","..");
 for(const item of readdirSync(modules))if(item!=="🤝️shared-worktree")symlinkSync(join(modules,item),join(repo,"🧰️framework","🛍️products","🦑️repo","🔨️modules",item));
 symlinkSync(join(live,"🔨️modules"),join(repo,"🧰️framework","🔨️modules"));
 cpSync(snapshotV1(),module,{recursive:true});
 return module;
};

test.concurrent("the real module end to end: a worktree module that does not load is named in start-failure.json and in the fallback reason of the attestation, not only as exit 70",async()=>{
 const repo=temp("named"),module=join(repo,...relative.split("/")),store=temp("store"),entry=join(temp("entry"),"e");
 put(repo,"a.txt","alpha\n");
 const options:ReplicaOptionsV1={worktree:repo,storeRoot:store,originId:"w1",groupId:"g1",pollMilliseconds:20,scanSeconds:5,persistMilliseconds:0};
 await seedV1(options);linkModule(repo);
 const digest=await pristineDigestV1(module);
 expect((await sealCodeV1({root:repo,moduleRoot:module,digest,digestOf:async()=>digest})).created).toBe(true);
 expect((await maintainEntryV1({worktree:repo,moduleRoot:module,storeRoot:store,entryDirectory:entry,install:inProcessInstallV1})).action).toBe("installed");
 writeFileSync(join(module,"🔁️replica","📜️script.ts"),"export const x=;\n");
 const proc=Bun.spawn(["sh",join(entry,"boot.sh"),"run"],{cwd:repo,stdout:"pipe",stderr:"pipe",env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:entry,PATH:`${dirname(process.execPath)}:${process.env.PATH??""}`,SEMIO_FLEET_ENTRY_EARLY_MS:"20000",SEMIO_FLEET_ENTRY_BACKOFF_MS:"200"})});
 running.push(proc);
 await until(()=>{try{const attestation=JSON.parse(readFileSync(join(store,"v1","origins","w1","attest.json"),"utf8")) as {fallback?:{guard:string}};return attestation.fallback?.guard==="code-fallback";}catch{return false;}},120_000);
 const failure=JSON.parse(readFileSync(join(repo,".cache","f","boot","start-failure.json"),"utf8")) as {reason:string};
 expect(failure.reason).toContain("does not load");
 const attestation=JSON.parse(readFileSync(join(store,"v1","origins","w1","attest.json"),"utf8")) as {fallback:{reason:string}};
 expect(attestation.fallback.reason).toContain("exit 70");expect(attestation.fallback.reason).toContain("does not load");
 proc.kill("SIGTERM");
 expect(await Promise.race([proc.exited,Bun.sleep(30_000).then(()=>"hung")])).not.toBe("hung");
},180_000);

test.concurrent("the real module end to end: a broken worktree script and a broken static import in the supervisor do not stop the daemon, which runs from its sealed snapshot and attests the fallback",async()=>{
 const repo=temp("module"),module=join(repo,...relative.split("/")),store=temp("store"),entry=join(temp("entry"),"e");
 put(repo,"a.txt","alpha\n");
 const options:ReplicaOptionsV1={worktree:repo,storeRoot:store,originId:"w1",groupId:"g1",pollMilliseconds:20,scanSeconds:5,persistMilliseconds:0};
 await seedV1(options);linkModule(repo);
 const digest=await pristineDigestV1(module);
 expect((await sealCodeV1({root:repo,moduleRoot:module,digest,digestOf:async()=>digest})).created).toBe(true);
 const installed=await maintainEntryV1({worktree:repo,moduleRoot:module,storeRoot:store,entryDirectory:entry,install:inProcessInstallV1});
 expect(installed.action).toBe("installed");
 writeFileSync(join(module,"🔁️replica","📜️script.ts"),"export const x=;\n");
 writeFileSync(join(module,"🔁️replica","🛟️supervisor","🟦️.ts"),"import \"./does-not-exist.ts\";\n");
 const proc=Bun.spawn(["sh",join(entry,"boot.sh"),"run"],{cwd:repo,stdout:"pipe",stderr:"pipe",env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:entry,PATH:`${dirname(process.execPath)}:${process.env.PATH??""}`,SEMIO_FLEET_ENTRY_EARLY_MS:"20000",SEMIO_FLEET_ENTRY_BACKOFF_MS:"200"})});
 running.push(proc);
 let out="";void (async()=>{for await(const chunk of proc.stdout)out+=Buffer.from(chunk).toString();})();void (async()=>{for await(const chunk of proc.stderr)out+=Buffer.from(chunk).toString();})();
 await until(()=>{try{const attestation=JSON.parse(readFileSync(join(store,"v1","origins","w1","attest.json"),"utf8")) as {fallback?:{guard:string;source:string}};return attestation.fallback?.guard==="code-fallback";}catch{return false;}},120_000).catch(error=>{throw Error(`${error.message}\nstate ${JSON.stringify(readEntryStateV1(entry))}\noutput ${out.slice(-3000)}`);});
 const attestation=JSON.parse(readFileSync(join(store,"v1","origins","w1","attest.json"),"utf8")) as {code:string;fallback:{source:string}};
 expect(attestation.code).toBe(digest);expect(attestation.fallback.source).toBe("snapshot");
 expect(readEntryStateV1(entry)!.source).toBe("snapshot");
 proc.kill("SIGTERM");
 expect(await Promise.race([proc.exited,Bun.sleep(30_000).then(()=>"hung")])).not.toBe("hung");
 void basename;void out;
});

test.concurrent("a healthy daemon installs the boot program of the code it runs, once at start, and reports a refused update as the failure kind entry-boot",async()=>{
 const repo=temp("healthy"),module=join(repo,...relative.split("/")),store=temp("store"),entry=join(temp("entry"),"e");
 put(repo,"a.txt","alpha\n");
 const options:ReplicaOptionsV1={worktree:repo,storeRoot:store,originId:"h1",groupId:"g1",pollMilliseconds:10,scanSeconds:1,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:100,restartStableMilliseconds:100,restartJitterMilliseconds:0,minimumUptimeMilliseconds:0,viewMilliseconds:300,viewDebounceMilliseconds:50,logFiles:[],codeRoot:module,gitState:async()=>({present:true,head:"refs/heads/main",commit:"a".repeat(40),indexTree:"c".repeat(40)}),gitView:async()=>null,selfCheck:async()=>({ok:true}),entryDirectory:entry,entryMilliseconds:400};
 await seedV1(options);linkModule(repo);
 const controller=new AbortController(),events:ReplicaEventV1[]=[],waiters:(()=>void)[]=[],done=runV1(options,controller.signal,event=>{events.push(event);for(const wake of waiters.splice(0))wake();});
 const happened=(match:(event:ReplicaEventV1)=>boolean):Promise<void>=>new Promise(resolve=>{const check=():void=>{if(events.some(match))resolve();else waiters.push(check);};check();});
 await happened(event=>event.event==="sync"&&event.stage==="entry");
 const manifest=JSON.parse(readFileSync(join(entry,"entry.json"),"utf8"));
 requireEntryShapeV1("EntryManifest",manifest,"manifest");
 const source=join(module,"🔁️replica","🥾️entry"),mjs=readdirSync(source).find(name=>extname(name)===".mjs")!;
 const edited=readFileSync(join(source,mjs),"utf8").replace(/export const bootVersionV1=\d+;/u,"export const bootVersionV1=99;").replace("process.on(\"SIGTERM\",()=>{process.exit(0);});","process.on(\"SIGTERM\",()=>{process.exit(9);});");
 writeFileSync(join(source,`${mjs}.tmp`),edited);renameSync(join(source,`${mjs}.tmp`),join(source,mjs));
 await happened(event=>event.event==="error"&&event.stage==="entry");
 expect(events.find(event=>event.event==="error"&&event.stage==="entry")!.message).toContain("refused-selftest");
 expect(JSON.parse(readFileSync(join(entry,"entry.json"),"utf8")).bootVersion).toBe(manifest.bootVersion);
 controller.abort();await done;
});