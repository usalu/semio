import { test, expect } from "bun:test";
import { mkdtemp, mkdir, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
const processRoot=resolve("🧰️framework/🔨️modules/🏃️process");
const issuer=await import(join(processRoot,"📦️packages/🟦️typescript/🧭️routing/🟦️.ts"));
const storage=await import(join(processRoot,"📦️artifacts/🏗️native-build/💾️storage/🟦️.ts"));
test("issued reservation holds bounded read custody against retirement",async()=>{
 const generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated");await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"scope-"));
 try{await issuer.withScriptProcessEnvelope(issuer.createScriptProcessEnvelope({version:1,owner:"scope-fixture",maximumElapsedMilliseconds:60000},{workspaceRoot:process.cwd()},Date.now()),async original=>{
  const control=issuer.createIssuedResourceControlV1(original,"scope-fixture",0);let identity="original";
  const port={...storage.ordinaryNativeStoragePortV1(),withOperation:async(c,run)=>run(c),withJournal:async(c,run)=>run(c),observe:async()=>({root,identity:"original",maximumPhysicalBytes:100}),recheck:async()=>{if(identity!=="original")throw Error("backing changed");},syncMetadata:async()=>{},retire:async()=>{}};
  const reservation=await storage.acquireNativeStorageV1({policy:{version:1,root,leaseDirectory:join(root,"leases"),capacityBytes:100,maximumWorkspaceBytes:100,maximumArtifactBytes:100},control,port,owner:"scope",kind:"compiler-workspace",bytes:10});
  let release,entered;const gate=new Promise(done=>release=done),ready=new Promise(done=>entered=done);let retired=false,leaked;
  const read=storage.withNativeStorageReadCustodyV1(reservation,control,2,async check=>{leaked=check;await check();entered();await gate;await check();});
  await ready;const retiring=reservation.retire().then(()=>{retired=true;});await new Promise(done=>setTimeout(done,100));expect(retired).toBe(false);release();await read;await expect(leaked()).rejects.toThrow("custody exhausted");await retiring;expect(retired).toBe(true);

 });}finally{await rm(root,{recursive:true,force:true});}
},60000);
test("issued custody rejects changed backing and active cancellation",async()=>{
 for(const mode of ["identity","cancel"]){
  const generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated");await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"scope-fail-"));
  let failure;
  try{await issuer.withScriptProcessEnvelope(issuer.createScriptProcessEnvelope({version:1,owner:"scope-failure",maximumElapsedMilliseconds:60000},{workspaceRoot:process.cwd()},Date.now()),async original=>{
   const parent=issuer.createIssuedResourceControlV1(original,"scope-failure",0),abort=new AbortController(),control=issuer.createRequestedIssuedResourceControlV1(parent,0,abort.signal);let identity="original";
   const port={...storage.ordinaryNativeStoragePortV1(),withOperation:async(c,run)=>run(c),withJournal:async(c,run)=>run(c),observe:async()=>({root,identity:"original",maximumPhysicalBytes:100}),recheck:async()=>{if(identity!=="original")throw Error("backing changed");},syncMetadata:async()=>{},retire:async()=>{}};
   const reservation=await storage.acquireNativeStorageV1({policy:{version:1,root,leaseDirectory:join(root,"leases"),capacityBytes:100,maximumWorkspaceBytes:100,maximumArtifactBytes:100},control,port,owner:"scope",kind:"compiler-workspace",bytes:10});
   await storage.withNativeStorageReadCustodyV1(reservation,control,2,async check=>{await check();if(mode==="identity")identity="changed";else abort.abort(Error("active cancellation"));await check();});
  });}catch(error){failure=error;}finally{await rm(root,{recursive:true,force:true});}
  expect(String(failure)).toContain(mode==="identity"?"backing changed":"active cancellation");
 }
},60000);
test("real snapshot retains a roster across multiple bounded scopes",async()=>{
 const {writeFile,readFile}=await import("node:fs/promises"),{createHash}=await import("node:crypto"),{Database}=await import("bun:sqlite");
 const api=await import(join(processRoot,"📦️artifacts/🏗️native-build/🧾️receipt/📦️retention/📥️snapshot/🟦️.ts"));
 const generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated");await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"roster-")),db=new Database(":memory:");
 try{await issuer.withScriptProcessEnvelope(issuer.createScriptProcessEnvelope({version:1,owner:"snapshot-fixture",maximumElapsedMilliseconds:120000},{workspaceRoot:process.cwd()},Date.now()),async original=>{
  const control=issuer.createIssuedResourceControlV1(original,"snapshot-fixture",0),capacity=1<<20,port={...storage.ordinaryNativeStoragePortV1(),withOperation:async(c,run)=>run(c),withJournal:async(c,run)=>run(c),observe:async()=>({root,identity:"snapshot",maximumPhysicalBytes:capacity}),recheck:async()=>{},syncMetadata:async()=>{},retire:async()=>{}};
  const reservation=await storage.acquireNativeStorageV1({policy:{version:1,root,leaseDirectory:join(root,"leases"),capacityBytes:capacity,maximumWorkspaceBytes:capacity,maximumArtifactBytes:capacity},control,port,owner:"snapshot",kind:"compiler-workspace",bytes:capacity});
  db.run("create table expected(path text primary key, sha text)");const inputs=[];for(let i=0;i<33;i++){const path=join(root,"f"+i),bytes=Buffer.from("file "+i),sha256=createHash("sha256").update(bytes).digest("hex");await writeFile(path,bytes);db.run("insert into expected values (?,?)",[path,sha256]);inputs.push({path,kind:"file",sha256});}
  const buildDirectory=join(root,"build"),targetDirectory=join(root,"target"),cargoHome=join(root,"cargo"),manifest=join(root,"Cargo.toml"),pool=new api.CargoCompilationSnapshotPoolV1({workspace:root,mode:"prototype",buildDirectory,targetDirectory,cargoHome,directory:join(root,"copy"),maximumBytes:capacity,storage:reservation,control});
  const physical={maxBytes:capacity,maxWork:100000,chunkBytes:4096,cancelled:()=>false,remainingMs:()=>120000,onProgress:()=>{}};
  const observation={version:1,manifest,cwd:root,buildDirectory,status:0,cancelled:false,units:[{message:{package_id:"fixture",target:{kind:["lib"]}},depInfo:[],inputs,artifacts:[]}],invocationInputs:[],buildScripts:[],buildResources:[],compilerResources:[]};
  const snapshot=await pool.snapshot(observation,physical,control);expect(snapshot.copies.size).toBe(33);await pool.verifyMany([...snapshot.copies.values()],physical,control);const receipt=await import(join(processRoot,"📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts"));let now=0;const expired=receipt.cargoProvenancePhysicalControlV1({clock:()=>now,deadlineMs:10,cancelled:()=>control.signal.aborted,remainingMs:()=>120000,onProgress:()=>{}});now=11;expect(expired.remainingMs()).toBeLessThanOrEqual(0);expect(typeof pool.verifyManyContinued).toBe("function");await pool.verifyManyContinued([...snapshot.copies.values()],expired,control);for(const row of db.query("select path,sha from expected").all()){const copy=snapshot.copies.get(row.path);expect(copy.sha256).toBe(row.sha);expect(createHash("sha256").update(await readFile(copy.path)).digest("hex")).toBe(row.sha);}
 });}finally{db.close();await rm(root,{recursive:true,force:true});}
},120000);
test("bounded retained verification rejects replacement with equal bytes",async()=>{
 const {writeFile,rename}=await import("node:fs/promises"),{createHash}=await import("node:crypto"),api=await import(join(processRoot,"📦️artifacts/🏗️native-build/🧾️receipt/📦️retention/📥️snapshot/🟦️.ts"));
 const generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated");await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"replace-"));let failure;
 try{await issuer.withScriptProcessEnvelope(issuer.createScriptProcessEnvelope({version:1,owner:"replacement-fixture",maximumElapsedMilliseconds:60000},{workspaceRoot:process.cwd()},Date.now()),async original=>{
  const control=issuer.createIssuedResourceControlV1(original,"replacement-fixture",0),capacity=1<<20,port={...storage.ordinaryNativeStoragePortV1(),withOperation:async(c,run)=>run(c),withJournal:async(c,run)=>run(c),observe:async()=>({root,identity:"replace",maximumPhysicalBytes:capacity}),recheck:async()=>{},syncMetadata:async()=>{},retire:async()=>{}};
  const reservation=await storage.acquireNativeStorageV1({policy:{version:1,root,leaseDirectory:join(root,"leases"),capacityBytes:capacity,maximumWorkspaceBytes:capacity,maximumArtifactBytes:capacity},control,port,owner:"replace",kind:"compiler-workspace",bytes:capacity});const file=join(root,"retained"),bytes=Buffer.from("same bytes");await writeFile(file,bytes);const row={path:file,sha256:createHash("sha256").update(bytes).digest("hex"),byteLength:bytes.length,mode:0o600},pool=new api.CargoCompilationSnapshotPoolV1({workspace:root,mode:"prototype",buildDirectory:join(root,"build"),targetDirectory:join(root,"target"),cargoHome:join(root,"cargo"),directory:join(root,"copy"),maximumBytes:capacity,storage:reservation,control}),physical={maxBytes:capacity,maxWork:100000,chunkBytes:4096,cancelled:()=>false,remainingMs:()=>60000,onProgress:()=>{}};
  const receipt=await import(join(processRoot,"📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts")),continued=receipt.cargoProvenancePhysicalControlV1({cancelled:()=>control.signal.aborted,remainingMs:()=>60000,onProgress:()=>{}});await pool.verifyManyContinued([row],continued,control);await rename(file,file+".old");await writeFile(file,bytes);await pool.verifyManyContinued([row],continued,control);
 });}catch(error){failure=error;}finally{await rm(root,{recursive:true,force:true});}expect(String(failure)).toContain("identity changed");
},60000);

test("completed view continues its full retained receipt after the producer observation expires",async()=>{
 const {writeFile}=await import("node:fs/promises"),{createHash}=await import("node:crypto"),api=await import(join(processRoot,"📦️artifacts/🏗️native-build/🧾️receipt/📦️retention/📥️snapshot/🟦️.ts")),receipt=await import(join(processRoot,"📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts"));
 const generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated"),root=await mkdtemp(join(generated,"view-"));
 try{await issuer.withScriptProcessEnvelope(issuer.createScriptProcessEnvelope({version:1,owner:"view-fixture",maximumElapsedMilliseconds:120000},{workspaceRoot:process.cwd()},Date.now()),async original=>{
  const control=issuer.createIssuedResourceControlV1(original,"view-fixture",0),capacity=1<<20,port={...storage.ordinaryNativeStoragePortV1(),withOperation:async(c,run)=>run(c),withJournal:async(c,run)=>run(c),observe:async()=>({root,identity:"view",maximumPhysicalBytes:capacity}),recheck:async()=>{},syncMetadata:async()=>{},retire:async()=>{}};
  const reservation=await storage.acquireNativeStorageV1({policy:{version:1,root,leaseDirectory:join(root,"leases"),capacityBytes:capacity,maximumWorkspaceBytes:capacity,maximumArtifactBytes:capacity},control,port,owner:"view",kind:"compiler-workspace",bytes:capacity});let now=0,checks=0;
  const physical=receipt.cargoProvenancePhysicalControlV1({clock:()=>now,deadlineMs:10,cancelled:()=>control.signal.aborted,remainingMs:()=>120000,onProgress:()=>{}}),buildDirectory=join(root,"build"),manifest=join(root,"Cargo.toml"),pool=new api.CargoCompilationSnapshotPoolV1({workspace:root,mode:"prototype",buildDirectory,targetDirectory:join(root,"target"),cargoHome:join(root,"cargo"),directory:join(root,"copy"),maximumBytes:capacity,storage:reservation,control});
  const message={reason:"compiler-artifact",package_id:"fixture",manifest_path:manifest,target:{kind:["lib"],crate_types:["lib"],name:"fixture",src_path:join(root,"lib.rs")},profile:{test:false},features:[],filenames:[],executable:null,fresh:false},observation={version:1,manifest,cwd:root,command:"cargo",args:["build"],buildDirectory,builtAtMs:1000,status:0,cancelled:false,observedAtMs:2000,buildScripts:[],invocationInputs:[],units:[{message,observedAtMs:1500,depInfo:[],inputs:[],artifacts:[]}],buildResources:[],compilerResourceRoot:null,compilerResources:[]},wire=await receipt.encodeCargoProvenanceV1(observation),receiptPath=join(root,"receipt.json");await writeFile(receiptPath,wire);
  const snapshot=await pool.snapshot(observation,physical,control),view=await pool.finalize(snapshot,receiptPath,{sha256:createHash("sha256").update(wire).digest("hex"),byteLength:Buffer.byteLength(wire)},physical,async()=>{checks++;});expect(view.files.size).toBe(2);now=11;expect(physical.remainingMs()).toBeLessThanOrEqual(0);await view.recheck();expect(checks).toBe(2);expect(receipt.decodeCargoProvenanceV1(view.observation).manifest).toBe(manifest);
 });}finally{await rm(root,{recursive:true,force:true});}
},120000);
