/** 🔒️ Contract: a snapshot is sealed self-consistent. A Cargo lockfile that lags its manifests is refreshed offline inside the staged copy, so the snapshot digest holds the refreshed lockfile, the live lockfile keeps its bytes and the capture needs no restart; a lockfile that cannot be settled fails a strict capture before any grant is waited for. Roots come from a shared JSON fixture and an independent Python oracle.
 * @see ../🧬️schema/🔣️.json */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{requireTestToolV1}from"../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import{captureCheckoutSnapshotV1,verifyCheckoutSnapshotV1}from"../../🟦️.ts";
import{settleSnapshotCargoLocksV1,snapshotLockRootsV1,stagedCargoLockEnsurerV1,strictSnapshotLockSettlerV1,scopedSnapshotLockRootsV1,type SnapshotLockEnsureV1}from"../🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};
import scoped from"./scoped.json"with{type:"json"};
import schema from"../🧬️schema/🔣️.json"with{type:"json"};

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const manifestText="[package]\nname=\"a\"\nversion=\"2.0.0\"\n",staleLock="# lock for 1.0.0\n",currentLock="# lock for "+sha(manifestText)+"\n";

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
  expect(snapshot.rows.find(row=>row.path==="Cargo.lock")).toMatchObject({kind:"file",sha256:sha(currentLock),bytes:currentLock.length});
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
 const row=scoped.find(row=>row.id==="wide workspace roster")!,signal=new AbortController().signal;
 const run=async(useScope:boolean)=>{
  const calls:string[]=[],start=performance.now();
  await settleSnapshotCargoLocksV1({stage:import.meta.dir,files:row.files,signal,language:"en",ensure:async({manifest})=>{calls.push(manifest);await new Promise(resolve=>setTimeout(resolve,10));return "current";},...(useScope?{scope:{manifests:row.manifests,workspaceManifest:(_stage:string,manifest:string)=>row.owners[manifest as keyof typeof row.owners]}}:{})});
  return {calls,ms:performance.now()-start};
 };
 const all=await run(false),selected=await run(true);
 expect(all.calls).toHaveLength(24);
 expect(selected.calls.map(path=>path.split(/[\\/]/u).slice(-2,-1)[0]).sort()).toEqual(row.roots);
 console.log(`synthetic lock settlement: ${all.calls.length} calls ${all.ms.toFixed(1)} ms; scoped ${selected.calls.length} calls ${selected.ms.toFixed(1)} ms`);
});
