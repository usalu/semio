import {assertArtifactGenerationMatchV1} from "../../👓️reading/📚️group/🎫️generation/🟦️.ts";
import {test,expect} from "bun:test";
import {mkdtemp,writeFile,rm} from "node:fs/promises";
import {join} from "node:path";
import {stageTreePublicationsV1} from "../🟦️.ts";
import {stageArtifacts,requirePublishedArtifactGenerationV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import {createIssuedResourceControlV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/📥️invocation/🟦️.ts";
import {runtimeAssetStageTrees} from "../../../../../../../../🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts";
declareBuildTestEnvelopeV1({owner:"canvas-publication-hook-test",maximumElapsedMilliseconds:60000,capabilities:{artifacts:true}});
test("seven staged trees forward live distinct proofs and reject stale reuse and failures",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Explicit test artifact directory required");const root=await mkdtemp(join(output,"cv-")),source=join(root,"source"),leases=join(root,"leases"),trees=runtimeAssetStageTrees(root,"release").filter(x=>x.files.length).map(x=>({...x,files:[{name:"asset",source}]}));
 try{await writeFile(source,"one");await withBuildTestInvocationV1(async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"canvas:test",0),old:any[]=[],proofs:any[]=[];
  const stage=async(tree:any,callback:any)=>stageArtifacts(tree.root,tree.owner,new Map([["asset",source]]),{control,leaseDirectory:leases,immutable:true,onPublished:callback});
  await stageTreePublicationsV1(trees,stage,async(row,proof)=>{expect(requirePublishedArtifactGenerationV1(proof,invocation)).toBe(row);old.push(row);proofs.push(proof)});
  expect(old.length).toBe(7);expect(new Set(old.map(x=>x.path)).size).toBe(7);for(const proof of proofs)expect(()=>requirePublishedArtifactGenerationV1(proof,invocation)).toThrow();
  const reused:any[]=[];await stageTreePublicationsV1(trees,stage,async(row,proof)=>{expect(requirePublishedArtifactGenerationV1(proof,invocation)).toBe(row);reused.push(row)});expect(reused).toEqual(old);
  await writeFile(source,"two");const changed:any[]=[];await stageTreePublicationsV1(trees,stage,async(row)=>{changed.push(row)});expect(changed.every((x,i)=>x.files.find((f:any)=>f.path==="asset").sha256!==old[i].files.find((f:any)=>f.path==="asset").sha256)).toBe(true);
  const observed=changed.map(row=>({path:row.path,owner:row.owner,files:["asset"],fileDigests:Object.fromEntries(row.files.map((file:any)=>[file.path,file.sha256])),fileBytes:Object.fromEntries(row.files.map((file:any)=>[file.path,file.bytes]))}));
  assertArtifactGenerationMatchV1({version:1,artifacts:changed},observed);expect(()=>assertArtifactGenerationMatchV1({version:1,artifacts:old},observed)).toThrow();
  let count=0;await expect(stageTreePublicationsV1(trees,stage,async()=>{if(++count===3)throw Error("rejected")})).rejects.toThrow("rejected");expect(count).toBe(3);
 });}finally{await rm(root,{recursive:true,force:true})}
},60000);
