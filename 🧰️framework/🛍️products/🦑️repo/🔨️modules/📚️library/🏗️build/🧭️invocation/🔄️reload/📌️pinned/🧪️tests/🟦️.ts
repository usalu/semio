/** 📌️ Contract: a host service that was started with a pinned tool set follows the newest published set: it stays while the service code is the same, while somebody uses it or while the set is incomplete, else it names exactly the set `repo service host start` would run. The decision equals the vectors and an independent Python model; the rest runs over a real store of a throwaway checkout.
 * @see ../🟦️.ts @see ../🧪️vectors.json @see ../🐍️.py */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative,sep} from "node:path";
import {existsSync} from "node:fs";
import {hostServiceRevisionPathsV1} from "../../../🛰️plan/🟦️.ts";
import {readSealedPointerV1,sealedEntryOfV1} from "../../../../🏛️sealed/🟦️.ts";
import {resolveSealedImplementationV1} from "../../../../🏛️sealed/📤️promotion/🟦️.ts";
import {acquirePartitionGroupV1,partitionGroupDigestV1,partitionGroupV1,releasePartitionPinV1} from "../../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import {trampolineKernelEntriesV1} from "../../../../🏛️sealed/🚦️trampoline/🟦️.ts";
import {fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,testPolicyV1} from "../../../../🏛️sealed/🧪️tests/🧫️fixtures/🟦️.ts";
import {pinOwnerTokenV1} from "../../../../🏛️sealed/🪪️pin-scope/🟦️.ts";
import {hostReloadIdentityV1} from "../../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import {createPinnedSuccessorV1,pinnedRenewalV1,pinnedServiceEntryV1,pinnedServicePathsV1,pinnedSuccessorEntriesV1,type PinnedFactsV1} from "../🟦️.ts";

const here=join(import.meta.dir,".."),base=mkdtempSync(join(tmpdir(),"pinned-renews-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));

test("the verdicts equal the vectors and the Python model",()=>{
 const model=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🧪️vectors.json")],{encoding:"utf8"}),valid=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Facts"});
 expect(model.status,model.stderr).toBe(0);
 for(const row of vectors)expect(valid(row.facts),row.name).toBe(true);
 const own=vectors.map(row=>pinnedRenewalV1(row.facts as PinnedFactsV1));
 expect<unknown>(own).toEqual(vectors.map(row=>row.verdict));expect<unknown>(own).toEqual(JSON.parse(model.stdout));
});

test("the predicted set is the one the start command acquires, and the clean-up and the cache endpoint are service code",()=>{
 expect([...pinnedSuccessorEntriesV1()].sort()).toEqual([...trampolineKernelEntriesV1(["repo","service","host","start","--output=json"],{})].sort());
 expect(pinnedSuccessorEntriesV1()).toContain(pinnedServiceEntryV1());
 const files=pinnedServicePathsV1(),host=hostServiceRevisionPathsV1();
 for(const path of schema.definitions.Policy.const.alsoServiceCode)expect(existsSync(join(here,"../../..",path)),path).toBe(true);
 for(const path of host)expect(files,path).toContain(path);
 expect(files.filter(path=>path.includes("🧪️tests")||path.includes("📖️texts"))).toEqual([]);expect(new Set(files).size).toBe(files.length);
 for(const path of ["🗄️cas/🚦️guard/🟦️.ts","🗄️cas/🔔️watermark/🟦️.ts","🗄️cas/🧹️collector/🟦️.ts","🌐️remote-cache/🏠️hosted/🟦️.ts","🌐️remote-cache/🖥️server/🟦️.ts","🧭️invocation/🔄️reload/📌️pinned/🟦️.ts"])expect(files,path).toContain(path);
});

test("a pinned service follows the newest published set only for other service code and only while nobody uses it, and names the set a fresh start acquires",async()=>{
 const root=makeFixtureWorkspaceV1("A",base),entry=pinnedServiceEntryV1(),folder=dirname(join(root,entry));
 mkdirSync(folder,{recursive:true});copyFileSync(join(root,fixtureEntryV1),join(root,entry));for(const name of ["helper.ts","data.json"])copyFileSync(join(root,"tool",name),join(folder,name));
 const publish=async()=>{for(const name of [fixtureEntryV1,entry])await resolveSealedImplementationV1(root,sealedEntryOfV1(root,name),{capture:fixtureCaptureV1(root,name),loader:fixtureLoaderV1,policy:testPolicyV1});};
 const pointer=(name:string)=>readSealedPointerV1(sealedEntryOfV1(root,name,testPolicyV1))!,acquire=()=>acquirePartitionGroupV1(root,fixtureEntryV1,[entry],partitionGroupV1(pointer(fixtureEntryV1),[pointer(entry)]),testPolicyV1);
 await publish();const held=acquire(),running=partitionGroupDigestV1(held.group);let roomy=true;
 try{
  const environment={SEMIO_SEALED_PARTITION_PIN:held.token,SEMIO_SEALED_PARTITION_ROOT:root,SEMIO_SEALED_PARTITION_DIGEST:running,SEMIO_SEALED_DOOR_DIGEST:held.group.door.digest,SEMIO_SEALED_PARTITION_OWNER:pinOwnerTokenV1()};
  const service=(files:readonly string[])=>hostReloadIdentityV1(root,environment,running,{successor:input=>createPinnedSuccessorV1({...input,entries:[entry],sealed:testPolicyV1,paths:files,room:()=>roomy})});
  const code=join(dirname(entry),"helper.ts"),identify=service([code]),unrelated=service([join(dirname(entry),"data.json")]);
  expect(await identify()).toEqual({implementation:running});
  writeFileSync(join(folder,"helper.ts"),'export const v="B";');await publish();
  const next=acquire(),wanted=partitionGroupDigestV1(next.group);releasePartitionPinV1(root,next.token,testPolicyV1);
  expect(wanted).not.toBe(running);
  expect(await unrelated()).toEqual({implementation:running});
  const busy=await identify(undefined,false,false);expect(busy.implementation).toBe(wanted);expect(busy.blocked).toContain("no client");expect(busy.blocked).toContain("kein Client");
  roomy=false;const crowded=await identify();expect(crowded.implementation).toBe(wanted);expect(crowded.blocked).toContain("no room");expect(crowded.blocked).toContain("kein Platz");roomy=true;
  expect(await identify(undefined,false,true)).toEqual({implementation:wanted});
  expect(await unrelated(undefined,true,true)).toEqual({implementation:wanted});
  await expect(hostReloadIdentityV1(root,{...environment,SEMIO_SEALED_PARTITION_OWNER:"0:1"},running)()).rejects.toThrow();
 }finally{releasePartitionPinV1(root,held.token,testPolicyV1);}
},60000);

test("the case of today: a change of the store clean-up renews an idle pinned service, a change of a module outside the two parts does not",async()=>{
 const checkout=join(here,"../../../../../../../../../.."),library=join(here,"../../.."),place=(path:string)=>relative(checkout,join(library,path)).split(sep).join("/"),collector=place("🗄️cas/🧹️collector/🟦️.ts"),outside=place("🚢️fleet-status/🟦️.ts");
 const files=pinnedServicePathsV1().map(place);expect(files).toContain(collector);expect(files).not.toContain(outside);
 const root=makeFixtureWorkspaceV1("A",base),entry=pinnedServiceEntryV1(),write=(path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);},step=(path:string)=>{const named=relative(dirname(entry),path).split(sep).join("/");return named.startsWith(".")?named:"./"+named;};
 write(collector,'export const collector="old";');write(outside,'export const outside="old";');
 copyFileSync(join(root,fixtureEntryV1),(mkdirSync(dirname(join(root,entry)),{recursive:true}),join(root,entry)));for(const name of ["helper.ts","data.json"])copyFileSync(join(root,"tool",name),join(dirname(join(root,entry)),name));
 writeFileSync(join(root,entry),`import {collector} from "${step(collector)}";
import {outside} from "${step(outside)}";
export const parts=[collector,outside];
`+readFileSync(join(root,entry),"utf8"));
 const publish=async()=>{for(const name of [fixtureEntryV1,entry])await resolveSealedImplementationV1(root,sealedEntryOfV1(root,name),{capture:fixtureCaptureV1(root,name),loader:fixtureLoaderV1,policy:testPolicyV1});};
 const pointer=(name:string)=>readSealedPointerV1(sealedEntryOfV1(root,name,testPolicyV1))!;
 await publish();const held=acquirePartitionGroupV1(root,fixtureEntryV1,[entry],partitionGroupV1(pointer(fixtureEntryV1),[pointer(entry)]),testPolicyV1),running=partitionGroupDigestV1(held.group),first=pointer(entry).digest;
 try{
  const look=()=>createPinnedSuccessorV1({root,group:held.group,running,entries:[entry],sealed:testPolicyV1,paths:files,room:()=>true})(false,true);
  write(outside,'export const outside="new";');await publish();
  expect(pointer(entry).digest).not.toBe(first);expect(look()).toEqual({implementation:running});
  write(collector,'export const collector="new";');await publish();
  const next=look();expect(next.blocked).toBeUndefined();expect(next.implementation).not.toBe(running);
 }finally{releasePartitionPinV1(root,held.token,testPolicyV1);}
},60000);

test("the clean-up and the endpoint count with everything they import inside their folders, by an import scan of another tool",()=>{
 const library=join(here,"../../.."),files=new Set(pinnedServicePathsV1()),scan=new Bun.Transpiler({loader:"ts"});
 for(const [start,folder] of [["🗄️cas/🚦️guard/🟦️.ts","🗄️cas/"],["🌐️remote-cache/🏠️hosted/🟦️.ts","🌐️remote-cache/"]] as const){
  const seen=new Set<string>(),open=[start as string];
  while(open.length>0){
   const path=open.pop()!;if(seen.has(path)||!path.startsWith(folder)||/🧪️tests|📖️texts/u.test(path)||!existsSync(join(library,path)))continue;
   seen.add(path);
   if(/\.(?:ts|mjs)$/u.test(path))for(const row of scan.scanImports(readFileSync(join(library,path),"utf8")))if(row.path.startsWith("."))open.push(relative(library,join(library,dirname(path),row.path)).split(sep).join("/"));
  }
  expect(seen.size,folder).toBeGreaterThan(5);
  expect([...seen].filter(path=>!files.has(path)),folder).toEqual([]);
 }
});
