import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "./partition-vectors.schema.json" with {type:"json"};
import {createHash} from "node:crypto";
import {fileURLToPath} from "node:url";
import vectors from "./partition-vectors.json" with {type:"json"};
import {pinnedHostIdentityV1,hostImplementationV1} from "../../../🧭️invocation/🛰️plan/🟦️.ts";
import {hostReloadIdentityV1} from "../../../🧭️invocation/🔄️reload/🟦️.ts";
import {partitionGroupDigestV1} from "../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
const ref=(entry:string,digest:string)=>({entry,digest:digest.repeat(64),loader:"d".repeat(64),promotedAtMs:0});
test("host identity follows the exact authenticated group",()=>{
 expect(new Ajv({strict:true}).validate(schema,vectors)).toBe(true);
 for(const row of vectors){
  const one={version:1 as const,door:ref("door",row.door),kernels:[ref("utility",row.kernel)]},two={...one,kernels:[ref("utility",row.other)]};
  const expected=(group:typeof one)=>createHash("sha256").update(JSON.stringify([group.door,...group.kernels].map(({entry,digest,loader})=>({entry,digest,loader})))).digest("hex");
  const id=pinnedHostIdentityV1(one,one.door.digest,partitionGroupDigestV1(one),"utility");
  expect(id).toBe(expected(one));
  expect(id===pinnedHostIdentityV1(two,two.door.digest,partitionGroupDigestV1(two),"utility")).toBe(row.equal);
  expect(()=>pinnedHostIdentityV1(one,one.door.digest,"0".repeat(64),"utility")).toThrow();
  expect(()=>pinnedHostIdentityV1(one,one.door.digest,partitionGroupDigestV1(one),"missing")).toThrow();
 }
});

test("an unowned claimed pin cannot authorize a host reload",async()=>{
 const running="f".repeat(64);
 await expect(hostReloadIdentityV1("/unavailable",{SEMIO_SEALED_PARTITION_PIN:"held",SEMIO_SEALED_PARTITION_DIGEST:running,SEMIO_SEALED_DOOR_DIGEST:"a".repeat(64)},running)()).rejects.toThrow();
});

test("real held group binds host and endpoint and refuses changed door, group and owner",async()=>{
 const {mkdirSync,copyFileSync,rmSync,writeFileSync}=await import("node:fs");
 const {join,dirname}=await import("node:path");
 const {resolveSealedImplementationV1}=await import("../../../🏛️sealed/📤️promotion/🟦️.ts");
 const {readSealedPointerV1,sealedEntryOfV1}=await import("../../../🏛️sealed/🟦️.ts");
 const {acquirePartitionGroupV1,partitionGroupV1,releasePartitionPinV1}=await import("../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts");
 const {fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,testPolicyV1}=await import("../../../🏛️sealed/🧪️tests/🧫️fixtures/🟦️.ts");
 const {pinOwnerTokenV1}=await import("../../../🏛️sealed/🪪️pin-scope/🟦️.ts");
 const {repositoryCommandKernelKeyV1}=await import("../../../⌨️command/🧭️selection/🔑️key/🟦️.ts");
 const {hostEndpointsV1}=await import("../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs");
 const base=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END/🗑️generated"),root=makeFixtureWorkspaceV1("A",base);
 const utility=repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../../⌨️command/🧰️utility/🟦️.ts",import.meta.url)));
 try{
  mkdirSync(dirname(join(root,utility)),{recursive:true});copyFileSync(join(root,fixtureEntryV1),join(root,utility));for(const name of ["helper.ts","data.json"])copyFileSync(join(root,"tool",name),join(dirname(join(root,utility)),name));
  for(const entry of [fixtureEntryV1,utility])await resolveSealedImplementationV1(root,sealedEntryOfV1(root,entry),{capture:fixtureCaptureV1(root,entry),loader:fixtureLoaderV1,policy:testPolicyV1});
  const get=(entry:string)=>readSealedPointerV1(sealedEntryOfV1(root,entry,testPolicyV1))!;
  const held=acquirePartitionGroupV1(root,fixtureEntryV1,[utility],partitionGroupV1(get(fixtureEntryV1),[get(utility)]),testPolicyV1);
  try{
   const group=partitionGroupDigestV1(held.group);
   const env={SEMIO_SEALED_PARTITION_PIN:held.token,SEMIO_SEALED_PARTITION_ROOT:root,SEMIO_SEALED_PARTITION_DIGEST:group,SEMIO_SEALED_DOOR_DIGEST:held.group.door.digest,SEMIO_SEALED_PARTITION_OWNER:pinOwnerTokenV1()};
   const id=hostImplementationV1(root,env);
   expect(id).toBe(group);
   expect(hostEndpointsV1(id,env,process.platform,undefined,root).identity.implementation).toBe(group);
   expect(()=>hostImplementationV1(root,{...env,SEMIO_SEALED_DOOR_DIGEST:"0".repeat(64)})).toThrow();
   expect(()=>hostImplementationV1(root,{...env,SEMIO_SEALED_PARTITION_DIGEST:"0".repeat(64)})).toThrow();
   expect(()=>hostImplementationV1(root,{...env,SEMIO_SEALED_PARTITION_OWNER:"0:1"})).toThrow();
   expect(()=>hostEndpointsV1(held.group.door.digest,env,process.platform,undefined,root)).toThrow();
   const {withHostSealV1}=await import("../../../🚪️door/🔏️host-seal/🟦️.ts");
   let detached:NodeJS.ProcessEnv|undefined;
   await withHostSealV1(root,{SEMIO_HOST_SEAL:group},async child=>{
    detached=child;
    expect(hostImplementationV1(root,child)).toBe(group);
    expect(hostEndpointsV1(group,child,process.platform,undefined,root).identity.implementation).toBe(group);
    expect(await hostReloadIdentityV1(root,child,group)()).toEqual({implementation:group});
    await expect(hostReloadIdentityV1(root,child,"f".repeat(64))()).rejects.toThrow();
   });
   expect(()=>hostImplementationV1(root,detached!)).toThrow();
  }finally{releasePartitionPinV1(root,held.token,testPolicyV1)}
 }finally{rmSync(root,{recursive:true,force:true})}
},30000);

test("graph reads retain the verified identity of each held partition",async()=>{
 const {mkdirSync,copyFileSync,rmSync,writeFileSync}=await import("node:fs");
 const {join,dirname}=await import("node:path");
 const {resolveSealedImplementationV1}=await import("../../../🏛️sealed/📤️promotion/🟦️.ts");
 const {readSealedPointerV1,sealedEntryOfV1}=await import("../../../🏛️sealed/🟦️.ts");
 const {acquirePartitionGroupV1,partitionGroupV1,releasePartitionPinV1}=await import("../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts");
 const {fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,testPolicyV1}=await import("../../../🏛️sealed/🧪️tests/🧫️fixtures/🟦️.ts");
 const {pinOwnerTokenV1}=await import("../../../🏛️sealed/🪪️pin-scope/🟦️.ts");
 const {repositoryCommandKernelKeyV1}=await import("../../../⌨️command/🧭️selection/🔑️key/🟦️.ts");
 const {hostEndpointsV1}=await import("../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs");
 const base=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/🗑️generated"),root=makeFixtureWorkspaceV1("A",base);
 const utility=repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../../⌨️command/🧰️utility/🟦️.ts",import.meta.url)));
 try{
  mkdirSync(dirname(join(root,utility)),{recursive:true});copyFileSync(join(root,fixtureEntryV1),join(root,utility));for(const name of ["helper.ts","data.json"])copyFileSync(join(root,"tool",name),join(dirname(join(root,utility)),name));
  for(const entry of [fixtureEntryV1,utility])await resolveSealedImplementationV1(root,sealedEntryOfV1(root,entry),{capture:fixtureCaptureV1(root,entry),loader:fixtureLoaderV1,policy:testPolicyV1});
  const get=(entry:string)=>readSealedPointerV1(sealedEntryOfV1(root,entry,testPolicyV1))!;
  const held=acquirePartitionGroupV1(root,fixtureEntryV1,[utility],partitionGroupV1(get(fixtureEntryV1),[get(utility)]),testPolicyV1);
  try{
   const group=partitionGroupDigestV1(held.group);
   const env={SEMIO_SEALED_PARTITION_PIN:held.token,SEMIO_SEALED_PARTITION_ROOT:root,SEMIO_SEALED_PARTITION_DIGEST:group,SEMIO_SEALED_DOOR_DIGEST:held.group.door.digest,SEMIO_SEALED_PARTITION_OWNER:pinOwnerTokenV1()};
   const {graphReadCodeIdentityV1}=await import("../../../🕸️graph/🪪️read-identity/🟦️.ts");
   const first=await graphReadCodeIdentityV1(root,{environment:env});
   expect(first.digest).toBe(group);expect(await first.current()).toBe(group);
   writeFileSync(join(dirname(join(root,utility)),"helper.ts"),'export const v="B";');
   await resolveSealedImplementationV1(root,sealedEntryOfV1(root,utility),{capture:fixtureCaptureV1(root,utility),loader:fixtureLoaderV1,policy:testPolicyV1});
   const next=acquirePartitionGroupV1(root,fixtureEntryV1,[utility],partitionGroupV1(get(fixtureEntryV1),[get(utility)]),testPolicyV1);
   try {
    const nextGroup=partitionGroupDigestV1(next.group),nextEnv={...env,SEMIO_SEALED_PARTITION_PIN:next.token,SEMIO_SEALED_PARTITION_DIGEST:nextGroup,SEMIO_SEALED_DOOR_DIGEST:next.group.door.digest};
    expect(nextGroup).not.toBe(group);
    const second=await graphReadCodeIdentityV1(root,{environment:nextEnv});
    expect(second.digest).toBe(nextGroup);expect(await second.current()).toBe(nextGroup);
    expect(await first.current()).toBe(group);
    const invalid=await graphReadCodeIdentityV1(root,{environment:{...nextEnv,SEMIO_SEALED_PARTITION_OWNER:"0:1"}});
    expect(invalid.digest).toBe("");expect(await invalid.current()).toBeUndefined();
   } finally {releasePartitionPinV1(root,next.token,testPolicyV1);}
  }finally{releasePartitionPinV1(root,held.token,testPolicyV1)}
 }finally{rmSync(root,{recursive:true,force:true})}
},30000);
