import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import fixture from "./release-grant-custody.json" with {type:"json"};

const root=process.cwd(), repository=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"),processRoot=join(root,"🧰️framework/🔨️modules/🏃️process");
const {BUILD_HOST_CAPACITY_POLICY_V1,growthHostV1,withBuildCapacityV1}=await import(join(repository,"🌡️host-capacity/🟦️.ts"));
const {readLiveHostCapacityJobMegabytesV1,readLiveHostCapacityReservationV1}=await import(join(processRoot,"🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts"));
const {decideGrantGrowthV1,parentCompilerMemoryAllowanceBytesV1}=await import(join(processRoot,"📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts"));
const {withCompilerCapacityScopeV1}=await import(join(processRoot,"🏗️build/🎟️capacity/🟦️.ts"));
const {createIssuedResourceControlV1,createScriptProcessEnvelope,scriptInvocationEnvironment,withScriptProcessEnvelope}=await import(join(processRoot,"🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
const {createBuildBootstrapCapabilitiesV1}=await import(join(repository,"📥️caller/📤️child/🟦️.ts"));
const {readNativeRepoRecoveryPlanV1}=await import(join(repository,"🚀️bootstrap/⌨️cli/🟦️.ts"));
const {captureOwnedCommandV1}=await import(join(processRoot,"🎛️owned-execution/🟦️.ts"));

test("an exact public release and its owned Cargo payload share one host-memory grant",async()=>{
 const artifact=process.env.SEMIO_TEST_ARTIFACT_DIR,cargo=process.env.SEMIO_RELEASE_PROOF_CARGO,rustc=process.env.SEMIO_RELEASE_PROOF_RUSTC;
 if(!artifact||!cargo||!rustc)throw Error("Owned ticket scratch and pinned Cargo compiler required");
 const scratch=mkdtempSync(join(artifact,"rcg-")),directory=join(scratch,"host"),leaseDirectory=join(scratch,"leases"),source=join(scratch,"source"),target=join(scratch,"target");
 const db=new Database(":memory:"),policy=BUILD_HOST_CAPACITY_POLICY_V1;
 const ask=fixture.arguments,env:NodeJS.ProcessEnv={SEMIO_LANGUAGE:"en",SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_BUILD_PARALLEL:String(fixture.policy.preferred),SEMIO_BUILD_MODE:"release"};
 const cpuRequest={kind:"exact",parallelism:fixture.compile.jobs} as const;
 const rows=(area:string)=>readdirSync(join(directory,area)).filter(name=>name.endsWith(".json")).map(name=>JSON.parse(readFileSync(join(directory,area,name),"utf8")));
 let samples=0;const progress:string[]=[];
 const ports={repositoryRoot:root,directory,policy,observe:async()=>256,write:(line:string)=>progress.push(line),sample:async()=>{samples++;return{host:{version:1,atMs:Date.now(),platform:process.platform,cores:fixture.sample.cores,totalMegabytes:fixture.sample.totalMiB,availableMegabytes:fixture.sample.availableMiB,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:2000,openFilesMaximum:245760,attachedImages:0},swappedOutMegabytes:0};}};
 const expected=db.query("with slots(n) as (select min(?1,cast((?2-?3-?4)/?5 as integer))) select n jobs, ?4+n*?5 grantMiB,n*?5 workerAllowanceMiB from slots").get(fixture.policy.preferred,fixture.sample.availableMiB,fixture.policy.floorMiB,fixture.policy.fixedMiB,fixture.policy.perJobMiB);
 expect(expected).toMatchObject({jobs:fixture.expected.jobs,grantMiB:fixture.expected.grantMiB,workerAllowanceMiB:fixture.expected.workerAllowanceMiB});
 expect(readNativeRepoRecoveryPlanV1(root,ask)).toMatchObject({kind:"frontend",mode:"release",target:"build"});
 for(const row of fixture.growth){
  const local=growthHostV1(policy,{origin:"local",totalMegabytes:fixture.sample.totalMiB,availableMegabytes:row.availableMiB});
  expect([local.floorMegabytes,local.interactiveReserveMegabytes]).toEqual([fixture.policy.floorMiB,row.interactiveReserveMiB]);
  const oracle=db.query("select ?1-?2 extraMegabytes, case when ?1-?2<=max(0,?3-?4-?5) then 'grow' else 'wait' end kind").get(row.unitMiB,fixture.expected.grantMiB,row.availableMiB,fixture.policy.floorMiB,row.interactiveReserveMiB);
  expect(oracle).toEqual({extraMegabytes:row.extraMiB,kind:row.kind});
  expect(decideGrantGrowthV1({needMegabytes:row.unitMiB,grantMegabytes:fixture.expected.grantMiB,local,fleet:[]})).toMatchObject(oracle!);
 }
 try{
  mkdirSync(join(source,"src"),{recursive:true});
  const manifest=join(source,"Cargo.toml");
  writeFileSync(manifest,`[package]\nname = "${fixture.compile.name}"\nversion = "0.1.0"\nedition = "2021"\n[workspace]\n`);
  writeFileSync(join(source,"Cargo.lock"),`version = 4\n\n[[package]]\nname = "${fixture.compile.name}"\nversion = "0.1.0"\n`);
  writeFileSync(join(source,"src","main.rs"),'fn main() { println!("{}", env!("SEMIO_HOST_CAPACITY_GRANT")); }\n');
  const caps=await createBuildBootstrapCapabilitiesV1(root,["repo",...ask],env);
  await withBuildCapacityV1(ask,env,async outer=>{
   const owner=outer.handle!;
   expect([owner.inherited,owner.jobs,owner.reservedMegabytes,owner.plan.floorMegabytes,owner.plan.fixedMegabytes,owner.plan.memoryMegabytes]).toEqual([false,fixture.expected.jobs,fixture.expected.grantMiB,fixture.policy.floorMiB,fixture.policy.fixedMiB,fixture.expected.workerAllowanceMiB]);
   expect(rows("grants").map(row=>[row.id,row.pid,row.operation,row.reservedMegabytes])).toEqual([[owner.id,process.pid,"run",fixture.expected.grantMiB]]);
   expect(readLiveHostCapacityReservationV1(env,policy)?.id).toBe(owner.id);
   const sampled=samples;
   const envelope=createScriptProcessEnvelope({version:1,owner:"test:release-grant-custody",maximumElapsedMilliseconds:30000},caps,Date.now());
   await withScriptProcessEnvelope(envelope,async original=>{
    const control=createIssuedResourceControlV1(original,"fixture:release",25000);
    await withBuildCapacityV1(ask,env,async nested=>{
     expect(nested.handle?.id).toBe(owner.id);expect(nested.handle?.inherited).toBe(true);expect(samples).toBe(sampled);
     expect(rows("queue")).toHaveLength(fixture.expected.newNestedWaiters);
     const inherited=scriptInvocationEnvironment(original,env);
     expect(parentCompilerMemoryAllowanceBytesV1(inherited)).toBe(fixture.expected.grantMiB*1048576);
     expect(parentCompilerMemoryAllowanceBytesV1({...inherited,SEMIO_HOST_CAPACITY_GRANT:"bogus-identity"})).toBe(0);
     expect(readLiveHostCapacityJobMegabytesV1(inherited)).toBe(fixture.expected.workerAllowanceMiB);
     await withCompilerCapacityScopeV1({directory:leaseDirectory,control,environment:inherited,request:cpuRequest},async (base,ownerControl)=>{
      expect(base.parallelism).toBe(1);
      await withCompilerCapacityScopeV1({directory:leaseDirectory,control:ownerControl,environment:inherited,request:cpuRequest},async (child,childControl)=>{
       expect(child.parallelism).toBe(1);
       expect(rows("grants")).toHaveLength(fixture.expected.hostRows);
       const compilerEnvironment:NodeJS.ProcessEnv={...process.env,...inherited,CARGO_HOME:join(scratch,"cargo"),CARGO_TARGET_DIR:target,CARGO_NET_OFFLINE:"true",RUSTC:rustc,RUSTC_WRAPPER:"",CARGO_BUILD_RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:"",CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER:""};
       delete compilerEnvironment.CARGO_MAKEFLAGS;delete compilerEnvironment.MAKEFLAGS;
       await captureOwnedCommandV1(cargo,["build","--release","--locked","--offline","--jobs","1","--manifest-path",manifest],source,{env:compilerEnvironment,control:childControl,output:{maximumBytes:32768,maximumLines:128}});
       const file=join(target,"release",fixture.compile.name+(process.platform==="win32"?".exe":""));
       const output=await captureOwnedCommandV1(file,[],source,{env:compilerEnvironment,control:childControl,output:{maximumBytes:1024,maximumLines:4}});
       expect(output.trim()).toBe(owner.id);
       expect(rows("grants").map(row=>row.id)).toEqual([owner.id]);
       expect(rows("queue")).toHaveLength(0);
      });
     });
    },{...ports,control});
   });
   expect(rows("grants").map(row=>row.id)).toEqual([owner.id]);
  },ports);
  expect(rows("grants")).toHaveLength(0);expect(rows("queue")).toHaveLength(0);
  expect(progress.filter(line=>line.includes("admitted run"))).toHaveLength(1);
 }finally{db.close();rmSync(scratch,{recursive:true,force:true});}
},30000);
