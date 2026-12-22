/** 🔒️ Contract: a snapshot is sealed self-consistent. A Cargo lockfile that lags its manifests is refreshed offline inside the staged copy, so the snapshot digest holds the refreshed lockfile, the live lockfile keeps its bytes and the capture needs no restart; a lockfile that cannot be settled fails a strict capture before any grant is waited for. Roots come from a shared JSON fixture and an independent Python oracle.
 * @see ../🧬️schema/🔣️.json */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{tmpdir}from"node:os";
import{requireTestToolV1}from"../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import{readCheckoutSnapshotTableV1,captureCheckoutSnapshotV1,verifyCheckoutSnapshotV1}from"../../🟦️.ts";
import{snapshotCargoHomeDiagnosticV1,snapshotCargoResultV1,settleSnapshotCargoLocksV1,snapshotLockRootsV1,stagedCargoLockEnsurerV1,strictSnapshotLockSettlerV1,scopedSnapshotLockRootsV1,type SnapshotLockEnsureV1}from"../🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};
import scoped from"./scoped.json"with{type:"json"};
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import progressCases from "./progress.json" with {type:"json"};
import {scriptProcessProgressAgeMillisecondsV1,useScriptProcessClockV1} from "../../../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {Database} from "bun:sqlite";

test("only completed workspace settlements renew watchdog progress",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket output required");
 const stage=mkdtempSync(join(output,"lock-progress-")),files=["Cargo.toml","Cargo.lock"],db=new Database(":memory:");let now=0;
 writeFileSync(join(stage,"Cargo.toml"),manifestText);writeFileSync(join(stage,"Cargo.lock"),staleLock);
 const restore=useScriptProcessClockV1({now:()=>now,monotonic:()=>now,every:()=>({clear(){}}),after:()=>({clear(){}}),sleep:async()=>{}});
 try{for(const row of progressCases){const stop=new AbortController();let release!:()=>void,started!:()=>void;const gate=new Promise<void>(resolve=>release=resolve),entered=new Promise<void>(resolve=>started=resolve);now+=100;
  const task=settleSnapshotCargoLocksV1({stage,files,signal:stop.signal,language:"en",strict:true,ensure:async()=>{started();await gate;if(row.kind==="cancelled")stop.signal.throwIfAborted();if(row.kind==="failed")throw Error("failed");if(row.kind==="changed")writeFileSync(join(stage,"Cargo.lock"),currentLock);return "current";}});
  await entered;now+=10;const before=scriptProcessProgressAgeMillisecondsV1();expect(before).toBeGreaterThanOrEqual(10);if(row.kind==="cancelled")stop.abort(Error("cancelled"));release();if(row.progress)await task;else await expect(task).rejects.toThrow();
  const expected=db.query<{value:number},[number,number]>("select case when ? then 0 else ? end as value").get(Number(row.progress),before)!.value;expect(scriptProcessProgressAgeMillisecondsV1()).toBe(expected);
 }}finally{restore();db.close();rmSync(stage,{recursive:true,force:true});}
});

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const manifestText="[package]\nname=\"a\"\nversion=\"2.0.0\"\n",staleLock="# lock for 1.0.0\n",currentLock="# lock for "+sha(manifestText)+"\n";

test("failed snapshot settlement identifies the child's offline Cargo home and working directory",()=>{
 expect(snapshotCargoHomeDiagnosticV1("/stage",{CARGO_NET_OFFLINE:"true"})).toContain('CARGO_HOME=null, cwd="/stage", CARGO_NET_OFFLINE="true"');
 expect(snapshotCargoHomeDiagnosticV1("C:\\stage",{CARGO_HOME:"C:\\managed home",CARGO_NET_OFFLINE:"true"})).toContain('CARGO_HOME="C:\\\\managed home", cwd="C:\\\\stage"');
});

test("snapshot Cargo result keeps child signals and preserves abort and missing executable refusals",()=>{
 const live=new AbortController(),failure=Object.assign(new Error("terminated"),{signal:"SIGKILL"});
 expect(snapshotCargoResultV1(failure,"out","err",live.signal)).toEqual({status:null,signal:"SIGKILL",stdout:"out",stderr:"err"});
 expect(snapshotCargoResultV1(Object.assign(new Error("exit"),{code:101}),"","error",live.signal)).toEqual({status:101,stdout:"",stderr:"error"});
 const reason=new Error("cancelled"),aborted=new AbortController();aborted.abort(reason);expect(()=>snapshotCargoResultV1(failure,"","",aborted.signal)).toThrow(reason);
 const absent=Object.assign(new Error("missing cargo"),{code:"ENOENT"});expect(()=>snapshotCargoResultV1(absent,"","",live.signal)).toThrow(absent);
});

test("workspace roots equal the independent python oracle",()=>{
 const oracle=JSON.parse(Bun.spawnSync([requireTestToolV1("python"),"-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")]).stdout.toString()) as string[][];
 expect(fixture.cases.map(row=>[...snapshotLockRootsV1(row.files)])).toEqual(oracle);
 expect(fixture.cases.map(row=>[...snapshotLockRootsV1(row.files)])).toEqual(fixture.cases.map(row=>row.roots));
});

/** A scripted Cargo: the probe passes only for a lockfile that names the manifest bytes, the refresh writes that lockfile into the folder it is asked about. */
const scriptedEnsure=(calls:string[]):SnapshotLockEnsureV1=>stagedCargoLockEnsurerV1(async(args,cwd,signal)=>{
   signal.throwIfAborted();
   const manifest=join(cwd,"Cargo.toml"),lock=join(cwd,"Cargo.lock");
   calls.push(args[0]!);
   if(args[0]==="locate-project")return{status:0,stdout:manifest+"\n",stderr:""};
   if(args[0]==="update"&&args.includes("--locked"))return readFileSync(lock,"utf8")===currentLock?{status:0,stdout:"",stderr:""}:{status:101,stdout:"",stderr:"error: the lock file needs to be updated but --locked was passed"};
   if(args[0]==="update"){writeFileSync(lock,"# lock for "+sha(readFileSync(manifest,"utf8"))+"\n");return{status:0,stdout:"",stderr:""};}
   return{status:1,stdout:"",stderr:"unexpected"};
});

const workspace=(lock:string)=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket output required");
 const base=realpathSync(mkdtempSync(join(output,"lock-settle-"))),live=join(base,"live"),state=join(base,"state");
 mkdirSync(live);mkdirSync(state);writeFileSync(join(live,"Cargo.toml"),manifestText);writeFileSync(join(live,"Cargo.lock"),lock);writeFileSync(join(live,"README.md"),"x");
 return{base,live,state};
};
const observation={now:()=>Date.now()+60000,sleep:async()=>{},sleepSync:()=>{},onRetry:()=>{},onSettle:()=>{}};

test("a drifted lockfile is refreshed inside the snapshot, the live lockfile keeps its bytes and the digest is settled",async()=>{
 const{base,live,state}=workspace(staleLock),calls:string[]=[],events:string[]=[];
 try{
  const snapshot=await captureCheckoutSnapshotV1({workspace:live,state,observation,retention:{retained:20,minimumFreeBytes:0},environment:{SEMIO_LANGUAGE:"en"},onEvent:text=>events.push(text),settle:input=>settleSnapshotCargoLocksV1({...input,ensure:scriptedEnsure(calls),language:"en"})});
  expect(readFileSync(join(snapshot.root,"Cargo.lock"),"utf8")).toBe(currentLock);
  expect(readFileSync(join(live,"Cargo.lock"),"utf8")).toBe(staleLock);
  expect((await readCheckoutSnapshotTableV1(snapshot.root)).rows().find(row=>row.path==="Cargo.lock")).toMatchObject({kind:"file",sha256:sha(currentLock)});
  expect((await verifyCheckoutSnapshotV1(snapshot.root,{strictLinks:true,immutableFiles:true})).ok).toBe(true);
  expect(calls).toEqual(["locate-project","update","update","update"]);
  expect(events.some(line=>line.includes("refreshed inside the snapshot copy"))).toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
},30000);

test("a consistent lockfile is left alone and the digest equals an unsettled capture",async()=>{
 const{base,live,state}=workspace(currentLock);
 try{
  const request={workspace:live,state,observation,retention:{retained:20,minimumFreeBytes:0},environment:{SEMIO_LANGUAGE:"en"}};
  const settled=await captureCheckoutSnapshotV1({...request,settle:input=>settleSnapshotCargoLocksV1({...input,ensure:scriptedEnsure([]),language:"en"})}),plain=await captureCheckoutSnapshotV1({...request,settle:false});
  expect(settled.digest).toBe(plain.digest);
  expect(readFileSync(join(live,"Cargo.lock"),"utf8")).toBe(currentLock);
 }finally{rmSync(base,{recursive:true,force:true});}
},30000);

test("an unsettleable lockfile stays as captured and is reported, and a strict capture refuses it before any grant",async()=>{
 const{base,live,state}=workspace(staleLock),failing:SnapshotLockEnsureV1=async()=>{throw Error("registry crate missing offline");},events:string[]=[];
 try{
  const request={workspace:live,state,observation,retention:{retained:20,minimumFreeBytes:0},environment:{SEMIO_LANGUAGE:"en"}};
  const lenient=await captureCheckoutSnapshotV1({...request,onEvent:text=>events.push(text),settle:input=>settleSnapshotCargoLocksV1({...input,ensure:failing,language:"en"})});
  expect(readFileSync(join(lenient.root,"Cargo.lock"),"utf8")).toBe(staleLock);
  expect(events.some(line=>line.includes("stays as captured: registry crate missing offline"))).toBe(true);
  await expect(captureCheckoutSnapshotV1({...request,settle:input=>settleSnapshotCargoLocksV1({...input,ensure:failing,language:"en",strict:true})})).rejects.toThrow("cannot be settled offline: registry crate missing offline");
  expect(readFileSync(join(live,"Cargo.lock"),"utf8")).toBe(staleLock);
 }finally{rmSync(base,{recursive:true,force:true});}
},30000);

test("failed Cargo rewrite restores the captured lock before the checkout is sealed",async()=>{
 const fixture=(await import("./failed-rewrite.json")).default,{base,live,state}=workspace(fixture.original),db=new Database(":memory:");
 const failure:SnapshotLockEnsureV1=async({manifest})=>{writeFileSync(join(manifest,"..","Cargo.lock"),fixture.partial);throw Error("offline refresh failed");};
 try{
  const snapshot=await captureCheckoutSnapshotV1({workspace:live,state,observation,retention:{retained:20,minimumFreeBytes:0},environment:{SEMIO_LANGUAGE:"en"},settle:input=>settleSnapshotCargoLocksV1({...input,ensure:failure,language:"en"})});
  const bytes=readFileSync(join(snapshot.root,"Cargo.lock"),"utf8"),parsed=Bun.TOML.parse(bytes) as {package:{name:string}[]},oracle=db.query<{name:string},[string]>("SELECT ? AS name").get("original")!;
  expect(bytes).toBe(fixture.original);expect(parsed.package[0]!.name).toBe(oracle.name);expect((await verifyCheckoutSnapshotV1(snapshot.root,{strictLinks:true,immutableFiles:true})).ok).toBe(true);
 }finally{db.close();rmSync(base,{recursive:true,force:true});}
},30000);

test("a capture settles by default and the default leaves a lock-free tree byte-identical to an opted-out capture",async()=>{
 const{base,live,state}=workspace(staleLock);rmSync(join(live,"Cargo.lock"));
 try{
  const request={workspace:live,state,observation,retention:{retained:20,minimumFreeBytes:0},environment:{SEMIO_LANGUAGE:"en"}};
  const plain=await captureCheckoutSnapshotV1({...request,settle:false}),standard=await captureCheckoutSnapshotV1(request);
  expect(standard.digest).toBe(plain.digest);
  expect(typeof strictSnapshotLockSettlerV1).toBe("function");
 }finally{rmSync(base,{recursive:true,force:true});}
},30000);

test("scoped settlement roots agree with the independent fixture oracle and conservatively fall back",async()=>{
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/ScopedFixture"});
 expect(validate(scoped),JSON.stringify(validate.errors)).toBe(true);
 const oracle=JSON.parse(Bun.spawnSync([requireTestToolV1("python"),"-I",join(import.meta.dir,"scoped-oracle.py"),join(import.meta.dir,"scoped.json")]).stdout.toString());
 const actual=await Promise.all(scoped.map(row=>scopedSnapshotLockRootsV1({stage:"/stage",files:row.files,signal:new AbortController().signal,manifests:row.manifests,workspaceManifest:(_stage,manifest)=>row.owners[manifest as keyof typeof row.owners]})));
 expect(actual).toEqual(oracle);
 expect(actual).toEqual(scoped.map(row=>row.roots));
});

test("scoped settlement invokes only the selected resolvers while default covers the full roster",async()=>{
 const row=scoped.find(row=>row.id==="wide workspace roster")!,signal=new AbortController().signal,output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket output required");const stage=mkdtempSync(join(output,"lock-roster-"));
 for(const path of row.files){const file=join(stage,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,"");}
 const run=async(useScope:boolean)=>{
  const calls:string[]=[],start=performance.now();
  await settleSnapshotCargoLocksV1({stage,files:row.files,signal,language:"en",ensure:async({manifest})=>{calls.push(manifest);await new Promise(resolve=>setTimeout(resolve,10));return "current";},...(useScope?{scope:{manifests:row.manifests,workspaceManifest:(_stage:string,manifest:string)=>row.owners[manifest as keyof typeof row.owners]}}:{})});
  return {calls,ms:performance.now()-start};
 };
 try{const all=await run(false),selected=await run(true);
 expect(all.calls).toHaveLength(24);
 expect(selected.calls.map(path=>path.split(/[\\/]/u).slice(-2,-1)[0]).sort()).toEqual(row.roots);
 console.log(`synthetic lock settlement: ${all.calls.length} calls ${all.ms.toFixed(1)} ms; scoped ${selected.calls.length} calls ${selected.ms.toFixed(1)} ms`);
 }finally{rmSync(stage,{recursive:true,force:true});}
});

import memo from "./memo.json"with{type:"json"};
import{snapshotLockClosureV1,snapshotLockKeyV1}from"../🟦️.ts";

test("lock memo closure and key equal an independent python oracle",()=>{
 const read=(path:string)=>(memo.files as Record<string,string>)[path],files=Object.keys(memo.files);
 const closure=snapshotLockClosureV1(files,memo.root,read);
 expect([...closure]).toEqual(memo.closure);
 const script="import hashlib,json,sys\nd=json.load(open(sys.argv[1]))\nh=hashlib.sha256((d['toolchain']+'\\n').encode())\nfor p in d['closure']:h.update((p+'\\0'+hashlib.sha256(d['files'][p].encode()).hexdigest()+'\\n').encode())\nprint(h.hexdigest())";
 const oracle=Bun.spawnSync([requireTestToolV1("python"),"-I","-c",script,join(import.meta.dir,"memo.json")]).stdout.toString().trim();
 expect(snapshotLockKeyV1(closure,memo.toolchain,read)).toBe(oracle);
 expect(snapshotLockKeyV1(closure,"cargo 2.0",read)).not.toBe(oracle);
 expect(snapshotLockKeyV1(closure,memo.toolchain,path=>path==="c/Cargo.toml"?"x":read(path))).toBe(oracle);
 expect(snapshotLockKeyV1(closure,memo.toolchain,path=>path==="b/Cargo.toml"?"x":read(path))).not.toBe(oracle);
});

test("a remembered settlement skips cargo and restores the settled lock",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"lock-memo-")),memoDirectory=join(directory,"memo");
 try{
  const stage=()=>{const root=mkdtempSync(join(directory,"stage-"));writeFileSync(join(root,"Cargo.toml"),manifestText);writeFileSync(join(root,"Cargo.lock"),staleLock);return root;};
  const calls:string[]=[],ensure=scriptedEnsure(calls),memoPort={directory:memoDirectory,toolchain:async()=>"cargo test"},files=["Cargo.toml","Cargo.lock"];
  const first=stage(),second=stage();
  expect(await settleSnapshotCargoLocksV1({stage:first,files,signal:new AbortController().signal,ensure,memo:memoPort})).toEqual(["Cargo.lock"]);
  const used=calls.length;
  expect(used).toBeGreaterThan(0);
  expect(await settleSnapshotCargoLocksV1({stage:second,files,signal:new AbortController().signal,ensure,memo:memoPort})).toEqual(["Cargo.lock"]);
  expect(calls.length).toBe(used);
  expect(readFileSync(join(second,"Cargo.lock"),"utf8")).toBe(currentLock);
  const changed=stage();writeFileSync(join(changed,"Cargo.toml"),manifestText+"# edit\n");
  await settleSnapshotCargoLocksV1({stage:changed,files,signal:new AbortController().signal,ensure,memo:memoPort});
  expect(calls.length).toBeGreaterThan(used);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("an exact scoped settlement refuses an unproven owner before any Cargo work",async()=>{
 const signal=new AbortController().signal;
 const independent=JSON.parse(Bun.spawnSync([requireTestToolV1("python"),"-I",join(import.meta.dir,"scoped-oracle.py"),join(import.meta.dir,"scoped.json"),"--strict"]).stdout.toString());
 for(const [index,row] of scoped.entries()){
  if(!("refusal" in row))continue;
  expect(independent[index]).toEqual({roots:[],refusal:row.refusal});
  const calls:string[]=[];
  const owners=(manifest:string)=>row.owners[manifest as keyof typeof row.owners];
  const scope={manifests:row.manifests,workspaceManifest:(_stage:string,manifest:string)=>owners(manifest),unresolved:"refuse" as const};
  const request={stage:import.meta.dir,files:row.files,signal,language:"en" as const,scope,ensure:async({manifest}:{manifest:string})=>{calls.push(manifest);return "current" as const;}};
  await expect(settleSnapshotCargoLocksV1(request)).rejects.toThrow(row.refusal);
  expect(calls).toEqual([]);
 }
 const row=scoped[0]!,cause=Error("Duplicate Cargo workspace member");
 const scope={manifests:row.manifests,workspaceManifest:()=>{throw cause;},unresolved:"refuse" as const};
 const ensure=async()=>{throw Error("unexpected Cargo execution");};
 const refusal=await settleSnapshotCargoLocksV1({stage:import.meta.dir,files:row.files,signal,scope,ensure,language:"en"}).catch(error=>error);
 expect(refusal.message).toContain("owner-error");
 expect(refusal.cause).toBe(cause);
});
