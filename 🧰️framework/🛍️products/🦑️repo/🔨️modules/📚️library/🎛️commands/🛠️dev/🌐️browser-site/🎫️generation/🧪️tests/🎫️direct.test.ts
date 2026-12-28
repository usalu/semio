import {test,expect} from "bun:test";
import Ajv from "ajv";
import {join} from "node:path";
import {writeFile,mkdir,mkdtemp,rm} from "node:fs/promises";
import schema from "../🧬️schema/🔣️.json";
import vectors from "./🔣️.json";
import {privateRepositoryWorkspaceV1} from "../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../🏗️build/📥️caller/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1} from "@semio-tech/process/routing";
import {stageArtifacts} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import {withRepositoryCacheStoreV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {withViteArtifactInputsV1} from "../../../../../⚡️caching/🌐️vite/📥️inputs/🟦️.ts";
import {repositoryCachePartitionRootV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {withNativeSiteGenerationsV1,requireNativeSiteGenerationsV1} from "../🟦️.ts";

test("closed native generation declaration agrees with independent schema validator",()=>{
 const valid=new Ajv({strict:false}).compile(schema);
 expect(valid(vectors.valid)).toBe(true);
 for(const value of vectors.invalid)expect(valid(value)).toBe(false);
});

test("collector requires live proofs, settled reports and the exact Original",async()=>{
 const scratch=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!scratch)throw Error("Ticket test artifact directory required");
 await mkdir(scratch,{recursive:true});const root=await mkdtemp(join(scratch,"native-")),environment={...process.env,SEMIO_BUILD_MODE:"release"};
 delete environment.SEMIO_SOURCE_SNAPSHOT;delete environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT;
 try{
  const caps=createNativeBuildCallerCapabilitiesV1(root,["dev","browser-site","shooting","release"],"semio",environment);
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:site-proof",maximumElapsedMilliseconds:60000},caps,Date.now()),async invocation=>{
   const control=createIssuedResourceControlV1(invocation,"site:proof",0),products=repositoryCachePartitionRootV1(root,"products"),output={path:join(products,"a"),owner:"engine:a"},source=join(root,"asset"),leases=join(root,"leases"),declaration={version:1,mode:"release",outputs:[output]};
   await mkdir(products,{recursive:true});await writeFile(source,"neutral");
   await expect(withNativeSiteGenerationsV1(invocation,control,declaration,async c=>c.produce([output],async report=>report({})))).rejects.toThrow("Live published");
   await expect(withNativeSiteGenerationsV1(invocation,control,declaration,async c=>c.produce([output],async()=>{}))).rejects.toThrow("Complete published");
   await expect(withNativeSiteGenerationsV1(invocation,control,declaration,async c=>{void c.produce([output],async()=>{})})).rejects.toThrow("Detached native site generation work");
   await expect(withNativeSiteGenerationsV1(invocation,control,declaration,async c=>c.produce([output],async report=>stageArtifacts(output.path,output.owner,new Map([["asset",source]]),{control,leaseDirectory:leases,onPublished:async(_row,proof)=>{void report(proof)}})))).rejects.toThrow("Detached published generation report");
   let expired:unknown,collector:unknown;
   await withNativeSiteGenerationsV1(invocation,control,declaration,async c=>{
    collector=c;expect(requireNativeSiteGenerationsV1(c,invocation,[output])).toBe(c);
    expect(()=>requireNativeSiteGenerationsV1(c,{...invocation})).toThrow();
    expect(()=>requireNativeSiteGenerationsV1(c,invocation,[{...output,owner:"foreign"}])).toThrow();
    await c.produce([output],async report=>stageArtifacts(output.path,output.owner,new Map([["asset",source]]),{control,leaseDirectory:leases,onPublished:async(_row,proof)=>{expired=proof;await report(proof)}}));
    await expect(Promise.resolve(c.produce([output],async()=>{}))).rejects.toThrow();
   });
   expect(()=>requireNativeSiteGenerationsV1(collector,invocation)).toThrow();
   await expect(withNativeSiteGenerationsV1(invocation,control,declaration,async c=>c.produce([output],async report=>report(expired)))).rejects.toThrow("Live published");
   await withNativeSiteGenerationsV1(invocation,control,declaration,async c=>{
    await expect(Promise.resolve(c.produce([output],async report=>{await stageArtifacts(output.path,output.owner,new Map([["asset",source]]),{control,leaseDirectory:leases,onPublished:async(_row,proof)=>report(proof)});throw Error("producer failed")}))).rejects.toThrow("producer failed");
    await expect(Promise.resolve(c.use({} as never,async()=>{}))).rejects.toThrow("Live native site generation");
   });
  });
 }finally{await rm(root,{recursive:true,force:true})}
},60000);

test("collector compares a complete held group and a declared subset",async()=>{
 const repo=await privateRepositoryWorkspaceV1("graph");await repo.prepare("leases","products");
 const root=repo.root,caps=createNativeBuildCallerCapabilitiesV1(root,["dev","browser-site","shooting","release"],"semio",{...process.env,SEMIO_BUILD_MODE:"release"});
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:site-group",maximumElapsedMilliseconds:120000},caps,Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"site:group",0),source=join(root,"input"),leases=join(root,".cache/b/l/m/data");await writeFile(source,"neutral");
  await withRepositoryCacheStoreV1(root,"products",invocation,control,async(store,phase)=>{
   const outputs=[{path:join(store.root,"a"),owner:"engine:a"},{path:join(store.root,"b"),owner:"fonts"}],requests=outputs.map(row=>({version:1 as const,...row,maximumBytes:1048576,maximumFiles:5}));
   await withNativeSiteGenerationsV1(invocation,phase,{version:1,mode:"release",outputs},async collector=>withNativeSiteGenerationsV1(invocation,phase,{version:1,mode:"release",outputs:[outputs[0]!] },async subset=>{
    await collector.produce(outputs,async report=>{
     await subset.produce([outputs[0]!],async sub=>stageArtifacts(outputs[0]!.path,outputs[0]!.owner,new Map([["asset",source]]),{control:phase,leaseDirectory:leases,onPublished:async(_row,proof)=>{await report(proof);await sub(proof)}}));
     await stageArtifacts(outputs[1]!.path,outputs[1]!.owner,new Map([["asset",source]]),{control:phase,leaseDirectory:leases,onPublished:async(_row,proof)=>report(proof)});
    });
    let count=0;
    await withViteArtifactInputsV1({workspace:root,invocation,store,control:phase,requests,groupScope:(group,run)=>Promise.resolve(collector.use(group,run))},async()=>{count++});
    await withViteArtifactInputsV1({workspace:root,invocation,store,control:phase,requests,groupScope:(group,run)=>Promise.resolve(subset.useSubset(group,run))},async()=>{count++});
    expect(count).toBe(2);
   }));
  });
 });
},120000);
