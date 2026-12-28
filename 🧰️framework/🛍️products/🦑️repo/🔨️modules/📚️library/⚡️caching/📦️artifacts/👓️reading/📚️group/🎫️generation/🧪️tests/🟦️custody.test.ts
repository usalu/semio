import groupSchema from "../🧬️schema/🔣️.json";
import {acquireResourceLease} from "../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {test,expect} from "bun:test";
import Ajv from "ajv";
import {mkdtemp,writeFile,readFile,rm,rename} from "node:fs/promises";
import {join} from "node:path";
import {createHash} from "node:crypto";
import {stageArtifacts,requirePublishedArtifactGenerationV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import {createIssuedResourceControlV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/📥️invocation/🟦️.ts";
import schema from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🧬️schema/🎫️generation.json";
import {assertArtifactGenerationMatchV1} from "../🟦️.ts";
declareBuildTestEnvelopeV1({owner:"generation-published-custody",maximumElapsedMilliseconds:60000,capabilities:{artifacts:true}});
test("publication callback observes exact staged bytes while writer is held and refuses stale generation",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Explicit test artifact directory required");
 const root=await mkdtemp(join(output,"gc-")),destination=join(root,"out"),source=join(root,"in"),leases=join(root,"leases"),owner="neutral:producer",validate=new Ajv({strict:false}).compile(schema);
 try{await withBuildTestInvocationV1(async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"generation:test",0);await writeFile(source,"asset generation one");
  let first:any,second:any,expired:any;
  const observe=async(row:any)=>{expect(validate(row)).toBe(true);expect(schema.properties).toEqual(groupSchema.properties.artifacts.items.properties);const digests:Record<string,string>={},bytes:Record<string,number>={};for(const file of row.files){const data=await readFile(join(destination,file.path));digests[file.path]=createHash("sha256").update(data).digest("hex");bytes[file.path]=data.length;}assertArtifactGenerationMatchV1({version:1,artifacts:[row]},[{path:destination,owner,files:["asset.bin"],fileDigests:digests,fileBytes:bytes}]);};
  await stageArtifacts(destination,owner,new Map([["asset.bin",source]]),{control,leaseDirectory:leases,onPublished:async (row,proof)=>{first=row;expired=proof;expect(requirePublishedArtifactGenerationV1(proof,invocation)).toBe(row);expect(()=>requirePublishedArtifactGenerationV1({},invocation)).toThrow();await observe(row);await expect(acquireResourceLease({directory:leases,resource:"artifact:"+destination,mode:"exclusive",control,signal:control.signal,timeoutMs:1})).rejects.toThrow(/timed out/i);}});
  expect(first).toBeDefined();expect(()=>requirePublishedArtifactGenerationV1(expired,invocation)).toThrow();let reused:any;const reader=await acquireResourceLease({directory:leases,resource:"artifact:"+destination,mode:"shared",control,signal:control.signal});try{await stageArtifacts(destination,owner,new Map([["asset.bin",source]]),{control,leaseDirectory:leases,immutable:true,timeoutMs:1000,onPublished:async row=>{reused=row;await observe(row);}});await expect(stageArtifacts(destination,owner,new Map([["asset.bin",source]]),{control,leaseDirectory:leases,immutable:true,onPublished:async()=>{throw Error("receipt rejected");}})).rejects.toThrow("receipt rejected");}finally{reader.release();}expect(reused).toEqual(first);await writeFile(source,"asset generation two");
  await stageArtifacts(destination,owner,new Map([["asset.bin",source]]),{control,leaseDirectory:leases,onPublished:async row=>{second=row;await observe(row);}});
  expect(second).toBeDefined();const observed={path:destination,owner,files:["asset.bin"],fileDigests:Object.fromEntries(second.files.map((x:any)=>[x.path,x.sha256])),fileBytes:Object.fromEntries(second.files.map((x:any)=>[x.path,x.bytes]))};
  expect(()=>assertArtifactGenerationMatchV1({version:1,artifacts:[first]},[observed])).toThrow();
  await expect(stageArtifacts(destination,owner,new Map([["asset.bin",source]]),{control,leaseDirectory:leases,onPublished:async()=>{await writeFile(join(destination,"asset.bin"),"external tamper");}})).rejects.toThrow();
  await expect(stageArtifacts(destination,owner,new Map([["asset.bin",source]]),{control,leaseDirectory:leases,onPublished:async()=>{const replacement=join(root,"replacement");await writeFile(replacement,"asset generation two");await rename(replacement,join(destination,"asset.bin"));}})).rejects.toThrow();
 });}finally{await rm(root,{recursive:true,force:true});}
});
