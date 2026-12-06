/** 🔒️ Contract: a snapshot is sealed self-consistent. A Cargo lockfile that lags its manifests is refreshed offline inside the staged copy, so the snapshot digest holds the refreshed lockfile, the live lockfile keeps its bytes and the capture needs no restart; a lockfile that cannot be settled fails a strict capture before any grant is waited for. Roots come from a shared JSON fixture and an independent Python oracle.
 * @see ../🧬️schema/🔣️.json */
import{expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{requireTestToolV1}from"../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import{captureCheckoutSnapshotV1,verifyCheckoutSnapshotV1}from"../../🟦️.ts";
import{ensureCargoLockV1,type CargoLockPortV1}from"../../../../🦀️cargo-workspace/🔒️lock/🟦️.ts";
import{settleSnapshotCargoLocksV1,snapshotLockRootsV1,strictSnapshotLockSettlerV1,type SnapshotLockEnsureV1}from"../🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const manifestText="[package]\nname=\"a\"\nversion=\"2.0.0\"\n",staleLock="# lock for 1.0.0\n",currentLock="# lock for "+sha(manifestText)+"\n";

test("workspace roots equal the independent python oracle",()=>{
 const oracle=JSON.parse(Bun.spawnSync([requireTestToolV1("python"),"-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")]).stdout.toString()) as string[][];
 expect(fixture.cases.map(row=>[...snapshotLockRootsV1(row.files)])).toEqual(oracle);
 expect(fixture.cases.map(row=>[...snapshotLockRootsV1(row.files)])).toEqual(fixture.cases.map(row=>row.roots));
});

/** A scripted Cargo: the probe passes only for a lockfile that names the manifest bytes, the refresh writes that lockfile into the folder it is asked about. */
const scriptedEnsure=(calls:string[]):SnapshotLockEnsureV1=>({manifest,report,language})=>{
 const lock=join(dirname(manifest),"Cargo.lock"),port:CargoLockPortV1={
  async run(args){
   calls.push(args[0]!);
   if(args[0]==="locate-project")return{status:0,stdout:manifest+"\n",stderr:""};
   if(args[0]==="update"&&args.includes("--locked"))return readFileSync(lock,"utf8")===currentLock?{status:0,stdout:"",stderr:""}:{status:101,stdout:"",stderr:"error: the lock file needs to be updated but --locked was passed"};
   if(args[0]==="update"){writeFileSync(lock,"# lock for "+sha(readFileSync(manifest,"utf8"))+"\n");return{status:0,stdout:"",stderr:""};}
   return{status:1,stdout:"",stderr:"unexpected"};
  },
  async tryHold(){return{release:()=>undefined};},async pause(){},report,
 };
 return ensureCargoLockV1({workspaceRoot:dirname(manifest),manifest,receiptDirectory:null,language,offline:true,force:false},port);
};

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
