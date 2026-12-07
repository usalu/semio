/** 📦️ Repository producers respect the consumer's canonical lease and foreign ownership. */
import{test,expect}from"bun:test";import Ajv from"ajv";import{Database}from"bun:sqlite";import{mkdtempSync,mkdirSync,writeFileSync,readFileSync,rmSync,existsSync,renameSync}from"node:fs";import{join,relative}from"node:path";
import{stageRepositoryArtifacts,withRepositoryArtifactDestinationV1}from"../🟦️.ts";
import{withRepositoryArtifactV1,withRepositoryArtifactTaskV1}from"../👓️reading/🟦️.ts";
import{withRepositoryArtifactGroupV1,withRepositoryArtifactGroupTaskV1}from"../👓️reading/📚️group/🟦️.ts";
import{captureBrowserReceiptV1,verifyBrowserReceiptV1,verifyInspectedBrowserReceiptV1}from"../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts";
import{withRepositoryCacheStoreV1}from"../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import{createIssuedResourceControlV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";import schema from"../🧬️schema/🔣️.json";import fixture from"./🔣️.json";
import{withBuildTestInvocationV1,registerIsolatedBuildTestV1}from"@semio-tech/process/testing/invocation";
import{scriptCompilerAdmissionControlV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import{stretchedBudgetMillisecondsV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import{acquireResourceLease}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{captureOwnedCommandV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import{pinExecutableArtifact}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import authority from"./🎟️authority.json";
import{open}from"node:fs/promises";
import{privateRepositoryWorkspaceV1}from"../../../🧪️testing/🧫️private-repository/🟦️.ts";
const repository=await privateRepositoryWorkspaceV1();
await repository.prepare("leases","products");
/** ⏱️ Runs a body under the private repository's Original: a refused artifact closes that Original, never the receiver of this process. */
const invokeV1:typeof repository.invoke=(body,options)=>repository.invoke(body,{maximumElapsedMilliseconds:110000,...options});
/** 🧾️ Flattens a scope aggregate so the primary refusal remains observable. */
const failureText=(error:unknown):string=>error instanceof AggregateError?[String(error),...error.errors.map(failureText)].join("\n"):String(error);
/** 🧮️ A completed async hash read cannot publish after its actual original deadline expires. */
test("executable pin checks original deadline after asynchronous hash reads",async()=>{await withBuildTestInvocationV1(async original=>{const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"eh-")),source=join(root,"x"),cache=join(root,"p"),leaseDirectory=join(repository.root,fixture.publicationStore);writeFileSync(source,"original-executable");const handle=await open(source,"r"),prototype=Object.getPrototypeOf(handle),read=prototype.read;await handle.close();let reads=0;prototype.read=async function(this:unknown,...args:unknown[]){const result=await read.apply(this,args);if(++reads===1)await Bun.sleep(authority.observeMilliseconds);return result;};try{const control=scriptCompilerAdmissionControlV1(original,"test:pin-hash",authority.admissionMilliseconds);await expect(pinExecutableArtifact(source,cache,"pin-test",{control,signal:control.signal,leaseDirectory})).rejects.toThrow(/Original (?:compiler admission|resource loan) deadline exhausted/u);expect(reads).toBe(1);expect(existsSync(cache)).toBe(false);}finally{prototype.read=read;rmSync(root,{recursive:true,force:true});}});},60000);
/** ⏳️ A pin waiter expires under its original admission before the publisher releases custody. */
test("executable pin preserves original deadline through the shared publication lease",async()=>{expect(new Ajv({strict:true}).validate(schema.definitions.PinnedAuthority,authority)).toBe(true);await withBuildTestInvocationV1(async original=>{const workspace=repository.root,root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"ep-")),source=join(root,"x"),cache=join(root,"p"),leaseDirectory=join(workspace,fixture.publicationStore),heldControl=scriptCompilerAdmissionControlV1(original,"test:pin-publisher",stretchedBudgetMillisecondsV1(30000));writeFileSync(source,"original-executable");const held=await acquireResourceLease({directory:leaseDirectory,resource:"artifact:"+root,mode:"exclusive",control:heldControl,signal:heldControl.signal}),control=scriptCompilerAdmissionControlV1(original,"test:pin-waiter",authority.admissionMilliseconds),db=new Database(":memory:");db.exec("create table budget(admitted integer, observed integer)");db.query("insert into budget values(?,?)").run(authority.admissionMilliseconds,authority.observeMilliseconds);let settled=false,failure:unknown;const pending=pinExecutableArtifact(source,cache,"pin-test",{control,signal:control.signal,leaseDirectory}).then(()=>{settled=true;},error=>{settled=true;failure=error;});try{await Bun.sleep(authority.observeMilliseconds);expect(db.query("select observed>admitted as expired from budget").get()).toEqual({expired:1});expect(()=>control.remainingMilliseconds()).toThrow(/Original (?:compiler admission|resource loan) deadline exhausted/u);expect(settled).toBe(authority.settledBeforePublisherRelease);expect(String(failure)).toMatch(/Original (?:compiler admission|resource loan) deadline exhausted/u);expect(existsSync(cache)).toBe(authority.outputPublished);}finally{held.release();await pending;db.close();rmSync(root,{recursive:true,force:true});}});},60000);
/** 🔎️ Checks publication defining types and registered prototype and release invocations. */
test("artifact publication defining types and typed dashboard source control are complete",async()=>{await withBuildTestInvocationV1(async original=>{const control=scriptCompilerAdmissionControlV1(original,"test:artifact-publication-source",stretchedBudgetMillisecondsV1(30000)),workspace=process.cwd();await captureOwnedCommandV1(process.execPath,[Bun.resolveSync("typescript/bin/tsc",import.meta.dir),...(Number((await import("typescript")).default.version.split(".")[0])>=6?["--ignoreConfig"]:[]),"--noEmit","--strict","--skipLibCheck","--allowImportingTsExtensions","--resolveJsonModule","--esModuleInterop","--target","ESNext","--module","ESNext","--moduleResolution","bundler","--types","bun",join(import.meta.dir,"../🟦️.ts")],workspace,{control});const{parse}=await import("jsonc-parser");{const dashboard=JSON.parse(readFileSync(process.cwd()+"/📋️project.json","utf8")).metadata.semio.dashboard,tool=dashboard.tools.find((row:any)=>row.id==="run-script");expect(tool.command).toEqual(["repo","exec","--projects={project}","--dry-run={dry-run}","--","repo","{workspace}/{script}"]);expect(tool.parameters.find((row:any)=>row.id==="script")).toMatchObject({kind:"text",required:true});}});},60000);
test("repository artifact publisher preserves foreign bytes behind the actual consumer lease",async()=>{let settled=false;const checkpoint=()=>{settled=true;};expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);const closed=await invokeV1(original=>withRepositoryCacheStoreV1(repository.root,"products",original,createIssuedResourceControlV1(original,"cache:store-entry",0),async(store,phase)=>{const control=scriptCompilerAdmissionControlV1(original,"test:artifact-repository-ownership",stretchedBudgetMillisecondsV1(30000)),workspace=repository.root,root=mkdtempSync(join(store.root,"af-")),staging=join(root,"out"),source=join(root,"new.bin"),absent=join(root,"vanished/Cargo.toml"),oldOwner=relative(workspace,absent)+":browser:prototype";expect(existsSync(absent)).toBe(false);mkdirSync(staging);writeFileSync(source,"new");writeFileSync(join(staging,"old.bin"),"original");writeFileSync(join(staging,".semio-artifact.json"),JSON.stringify({version:1,owner:oldOwner,files:["old.bin"]}));const db=new Database(":memory:");db.exec("create table original(value text)");db.query("insert into original values(?)").run("original");const held=await acquireResourceLease({directory:join(workspace,fixture.publicationStore),resource:"artifact:"+staging,mode:"shared",control,signal:control.signal});let failure:unknown,settled=false;const pending=withRepositoryArtifactDestinationV1({workspace,invocation:original,storage:store.storage,control:store.control,phaseControl:phase,directory:staging},destination=>stageRepositoryArtifacts(destination,"new-owner",new Map([["new.bin",source]]))).then(()=>{settled=true;},error=>{failure=error;settled=true;});try{await Bun.sleep(30);expect(settled).toBe(false);expect(existsSync(join(staging,"old.bin"))).toBe(true);expect(readFileSync(join(staging,"old.bin"),"utf8")).toBe((db.query("select value from original").get()as{value:string}).value);held.release();await pending;expect(failureText(failure)).toMatch(/Unowned artifact directory/u);expect(readFileSync(join(staging,"old.bin"),"utf8")).toBe("original");expect(existsSync(join(staging,"new.bin"))).toBe(false);checkpoint();}finally{held.release();await pending;db.close();rmSync(root,{recursive:true,force:true});}})).then(()=>undefined,(error:unknown)=>error);expect(settled).toBe(true);expect(failureText(closed)).toMatch(/Unowned artifact directory/u);},120000);

/** 🛡️ Existing unmarked input remains outside publication ownership. */
test("repository artifact publication refuses unmarked directories without deleting input",async()=>{let settled=false;const checkpoint=()=>{settled=true;};const closed=await invokeV1(original=>withRepositoryCacheStoreV1(repository.root,"products",original,createIssuedResourceControlV1(original,"cache:store-entry",0),async(store,phase)=>{const root=mkdtempSync(join(store.root,"au-")),staging=join(root,"out"),source=join(root,"new.bin");try{mkdirSync(staging);writeFileSync(join(staging,"input.txt"),"original-input");writeFileSync(source,"new");const refusal=await withRepositoryArtifactDestinationV1({workspace:repository.root,invocation:original,storage:store.storage,control:store.control,phaseControl:phase,directory:staging},destination=>stageRepositoryArtifacts(destination,"new-owner",new Map([["new.bin",source]]))).then(()=>undefined,(error:unknown)=>error);expect(failureText(refusal)).toMatch(/Unowned artifact directory/u);expect(readFileSync(join(staging,"input.txt"),"utf8")).toBe("original-input");expect(existsSync(join(staging,"new.bin"))).toBe(false);checkpoint();}finally{rmSync(root,{recursive:true,force:true});}})).then(()=>undefined,(error:unknown)=>error);expect(settled).toBe(true);expect(failureText(closed)).toMatch(/Unowned artifact directory/u);},120000);

test("browser receipt is published to a sibling while the module reader remains held",async()=>{
 await invokeV1(original=>withRepositoryCacheStoreV1(repository.root,"products",original,createIssuedResourceControlV1(original,"test:browser-receipt",0),async(store,phase)=>{
  const root=mkdtempSync(join(store.root,"br-")),module=join(root,"module"),receiptDirectory=join(root,"receipt"),source=join(root,"app.js"),receiptFile=join(root,"receipt.json");
  const identity={owner:"component:fixture",plugin:"fixture",package:"fixture",profile:"prototype" as const,sourceTreeDigest:"a".repeat(64),provenanceSha256:"b".repeat(64),sourceCutDigest:"c".repeat(64)};
  try{
   writeFileSync(source,"export {};\n");const files=new Map([["app.js",source]]),receipt=await captureBrowserReceiptV1(files,identity,phase.signal);
   await withRepositoryArtifactDestinationV1({workspace:repository.root,invocation:original,storage:store.storage,control:store.control,phaseControl:phase,directory:module},destination=>stageRepositoryArtifacts(destination,identity.owner,files));
   await withRepositoryArtifactGroupV1({workspace:repository.root,invocation:original,storage:store.storage,control:store.control,phaseControl:phase,requests:[{version:1,path:module,owner:identity.owner,maximumBytes:65536,maximumFiles:16}],retainFileDigests:true},reader=>withRepositoryArtifactGroupTaskV1(reader,original,async held=>{
    const artifact=held.artifacts[0]!,published=new Map(artifact.files.map(name=>[name,join(artifact.path,name)]));
    expect(verifyInspectedBrowserReceiptV1(artifact.files,artifact.fileDigests,artifact.fileBytes,receipt,identity,artifact.control.signal)).toBe(await verifyBrowserReceiptV1(published,receipt,identity,artifact.control.signal));
    expect(verifyInspectedBrowserReceiptV1(artifact.files,artifact.fileDigests,artifact.fileBytes,receipt,identity,artifact.control.signal)).toBe(true);
    writeFileSync(receiptFile,JSON.stringify(receipt));await artifact.recheck();
    await withRepositoryArtifactDestinationV1({workspace:repository.root,invocation:original,storage:store.storage,control:store.control,phaseControl:artifact.control,directory:receiptDirectory},destination=>stageRepositoryArtifacts(destination,"browser-receipt:fixture",new Map([["receipt.json",receiptFile]])));
    await artifact.recheck();expect(JSON.parse(readFileSync(join(receiptDirectory,"receipt.json"),"utf8"))).toEqual(receipt);
   }));
  }finally{rmSync(root,{recursive:true,force:true});}
 }));
},120000);

test("completion publishes while sorted model and browser artifact readers remain held",async()=>{
 await invokeV1(original=>withRepositoryCacheStoreV1(repository.root,"products",original,createIssuedResourceControlV1(original,"test:completion-group",0),async(store,phase)=>{
  const root=mkdtempSync(join(store.root,"cg-")),source=join(root,"source"),paths=[join(root,"model"),join(root,"browser"),join(root,"receipt")],completion=join(root,"completion"),owners=["model:fixture","browser:fixture","receipt:fixture"];
  try{writeFileSync(source,"fixture");for(let index=0;index<paths.length;index++)await withRepositoryArtifactDestinationV1({workspace:repository.root,invocation:original,storage:store.storage,control:store.control,phaseControl:phase,directory:paths[index]!},destination=>stageRepositoryArtifacts(destination,owners[index]!,new Map([["value",source]])));
   const requests=paths.map((path,index)=>({version:1 as const,path,owner:owners[index]!,maximumBytes:65536,maximumFiles:1}));
   await withRepositoryArtifactGroupV1({workspace:repository.root,invocation:original,storage:store.storage,control:store.control,phaseControl:phase,requests},group=>withRepositoryArtifactGroupTaskV1(group,original,async held=>{
    expect(held.artifacts.length).toBe(3);await held.recheck();
    await withRepositoryArtifactDestinationV1({workspace:repository.root,invocation:original,storage:store.storage,control:store.control,phaseControl:held.control,directory:completion},destination=>stageRepositoryArtifacts(destination,"completion:fixture",new Map([["value",source]])));
    await withRepositoryArtifactV1({workspace:repository.root,invocation:original,storage:store.storage,control:store.control,phaseControl:held.control,request:{version:1,path:completion,owner:"completion:fixture",maximumBytes:65536,maximumFiles:1}},reader=>withRepositoryArtifactTaskV1(reader,original,async artifact=>{expect(readFileSync(join(artifact.path,"value"),"utf8")).toBe("fixture");await artifact.recheck();}));
    await held.recheck();
   }));
  }finally{rmSync(root,{recursive:true,force:true});}
 }));
},120000);


test("retained inspected browser facts reject mutation and replacement under real custody",async()=>{
 for(const change of ["unchanged","mutated","replaced"]){
  let compared=false;
  const failure=await invokeV1(original=>withRepositoryCacheStoreV1(repository.root,"products",original,createIssuedResourceControlV1(original,"test:inspected-browser",0),async(store,phase)=>{
   const root=mkdtempSync(join(store.root,"ib-")),source=join(root,"source"),module=join(root,"module");
   const identity={owner:"browser:fixture",plugin:"fixture",package:"fixture",profile:"prototype" as const,sourceTreeDigest:"a".repeat(64),provenanceSha256:"b".repeat(64),sourceCutDigest:"c".repeat(64)};
   try{
    writeFileSync(source,"fixture");const receipt=await captureBrowserReceiptV1(new Map([["value",source]]),identity,phase.signal);
    await withRepositoryArtifactDestinationV1({workspace:repository.root,invocation:original,storage:store.storage,control:store.control,phaseControl:phase,directory:module},destination=>stageRepositoryArtifacts(destination,identity.owner,new Map([["value",source]])));
    const request={version:1 as const,path:module,owner:identity.owner,maximumBytes:65536,maximumFiles:2};
    await withRepositoryArtifactGroupV1({workspace:repository.root,invocation:original,storage:store.storage,control:store.control,phaseControl:phase,requests:[request],retainFileDigests:true},group=>withRepositoryArtifactGroupTaskV1(group,original,async held=>{
     const artifact=held.artifacts[0]!;expect(verifyInspectedBrowserReceiptV1(artifact.files,artifact.fileDigests,artifact.fileBytes,receipt,identity,held.control.signal)).toBe(true);compared=true;
     if(change==="mutated")writeFileSync(join(module,"value"),"changed");
     if(change==="replaced"){const replacement=join(root,"replacement");writeFileSync(replacement,"fixture");renameSync(replacement,join(module,"value"));}
     await held.recheck();
    }));
   }finally{rmSync(root,{recursive:true,force:true});}
  })).then(()=>undefined,(error:unknown)=>error);
  expect(compared).toBe(true);
  if(change==="unchanged")expect(failure).toBeUndefined();else expect(failureText(failure)).toMatch(/artifact.*changed/iu);
 }
},120000);
