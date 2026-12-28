/** 🔏️ Contract: a service started for the seal of a client (`SEMIO_HOST_SEAL`, the digest of the partition group the client runs from) is run by the launcher from that exact group while the live tree and the pointer moved on, and a group that is no longer retained ends the start with exit 1 and runs nothing, never the current code; without the variable the current promotion runs as before.
 * @see ../../🚦️trampoline/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawn}from"node:child_process";
import{copyFileSync,rmSync}from"node:fs";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{readSealedPointerV1,sealedEntryOfV1}from"../../🟦️.ts";
import{resolveSealedImplementationV1}from"../../📤️promotion/🟦️.ts";
import{acquirePartitionGroupV1,partitionGroupDigestV1,partitionGroupV1,releasePartitionPinV1}from"../../🔀️partition/📌️retention/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";

const script=fileURLToPath(new URL("../🧫️fixtures/📜️trampoline.ts",import.meta.url)),roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const kernelEntry="tool/second.ts",promoteEntry=async(root:string,entry:string)=>resolveSealedImplementationV1(root,sealedEntryOfV1(root,entry),{capture:fixtureCaptureV1(root,entry),loader:fixtureLoaderV1,policy:testPolicyV1});
const promote=(root:string)=>promoteEntry(root,fixtureEntryV1);
const run=(root:string,environment:Record<string,string|undefined>)=>new Promise<{code:number|null;out:string;err:string}>(accept=>{
 const child=spawn(process.execPath,[script,"x"],{env:{...process.env,FIXTURE_ROOT:root,SEMIO_REPO_SEAL:"sealed",SEMIO_HOST_SEAL:undefined,SEMIO_HOST_SEAL_ROOT:undefined,SEMIO_SEALED_PARTITION_PIN:undefined,SEMIO_SEALED_PARTITION_ROOT:undefined,SEMIO_SEALED_PARTITION_DIGEST:undefined,SEMIO_SEALED_DOOR_DIGEST:undefined,SEMIO_LANGUAGE:undefined,FIXTURE_PROMOTION:"drift",...environment} as NodeJS.ProcessEnv,stdio:["ignore","pipe","pipe"]});
 let out="",err="";child.stdout.on("data",data=>out+=data);child.stderr.on("data",data=>err+=data);child.on("close",code=>accept({code,out,err}));
});

test("the launcher runs the exact retained group of the seal while the tree moved on, and the current code without the seal",async()=>{
 const root=makeFixtureWorkspaceV1("A");roots.push(root);copyFileSync(join(root,fixtureEntryV1),join(root,kernelEntry));await promote(root);await promoteEntry(root,kernelEntry);
 const pointerOf=(entry:string)=>readSealedPointerV1(sealedEntryOfV1(root,entry,testPolicyV1))!,admission=acquirePartitionGroupV1(root,fixtureEntryV1,[kernelEntry],partitionGroupV1(pointerOf(fixtureEntryV1),[pointerOf(kernelEntry)]),testPolicyV1);
 try{
  setFixtureTreeV1(root,"B");
  const sealed=await run(root,{SEMIO_HOST_SEAL:partitionGroupDigestV1(admission.group)});
  expect(sealed).toMatchObject({code:0,out:"DOOR A x\n"});expect(sealed.err).not.toContain("Promoted");
  const current=await run(root,{});
  expect(current).toMatchObject({code:0,out:"DOOR B x\n"});expect(current.err).toContain("Promoted the sealed snapshot");
 }finally{releasePartitionPinV1(root,admission.token,testPolicyV1);}
},120_000);

test("a seal that is no longer retained ends the start with exit 1 and runs nothing, in both languages",async()=>{
 const root=makeFixtureWorkspaceV1("A");roots.push(root);await promote(root);
 const refused=await run(root,{SEMIO_HOST_SEAL:"a".repeat(64)});
 expect(refused.code).toBe(1);expect(refused.out).toBe("");expect(refused.err).toContain("no longer retained");expect(refused.err).toContain("nicht mehr vorhanden");
},120_000);

test("the live launcher acquires the exact pin from a separate retained source store",async()=>{
 const retained=makeFixtureWorkspaceV1("A"),live=makeFixtureWorkspaceV1("B");roots.push(retained,live);
 copyFileSync(join(retained,fixtureEntryV1),join(retained,kernelEntry));await promote(retained);await promoteEntry(retained,kernelEntry);await promote(live);
 const pointerOf=(entry:string)=>readSealedPointerV1(sealedEntryOfV1(retained,entry,testPolicyV1))!;
 const admission=acquirePartitionGroupV1(retained,fixtureEntryV1,[kernelEntry],partitionGroupV1(pointerOf(fixtureEntryV1),[pointerOf(kernelEntry)]),testPolicyV1);
 try{
  const seal=partitionGroupDigestV1(admission.group);
  expect(await run(live,{SEMIO_HOST_SEAL:seal,SEMIO_HOST_SEAL_ROOT:retained})).toMatchObject({code:0,out:"DOOR A x\n"});
  expect(await run(live,{SEMIO_HOST_SEAL:seal,SEMIO_HOST_SEAL_ROOT:live})).toMatchObject({code:1,out:""});
  expect(await run(live,{})).toMatchObject({code:0,out:"DOOR B x\n"});
 }finally{releasePartitionPinV1(retained,admission.token,testPolicyV1);}
},120_000);
