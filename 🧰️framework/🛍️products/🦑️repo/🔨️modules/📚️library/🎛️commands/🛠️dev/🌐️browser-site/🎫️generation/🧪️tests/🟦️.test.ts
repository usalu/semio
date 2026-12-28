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
import {withNativeSiteGenerationsV1,requireNativeSiteGenerationsV1} from "../🟦️.ts";
import {runNativeBrowserToolPublicationV1} from "../../../🌐️browser-tools/🟦️.ts";
import {runNativeSiteStagesV1} from "../../📋️plan/🟦️.ts";
import {inspectNativeComponentSourceV1} from "../../📸️component-source/🟦️.ts";
import {repositoryCachePartitionRootV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";

test("closed generation declaration agrees with Ajv",()=>{const validate=new Ajv({strict:false}).compile(schema);expect(validate(vectors.valid)).toBe(true);for(const row of vectors.invalid)expect(validate(row)).toBe(false)});
test("accepts only live publisher proofs and settles successful producer returns",async()=>{
 const scratch=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!scratch)throw Error("Ticket test artifact directory required");await mkdir(scratch,{recursive:true});const root=await mkdtemp(join(scratch,"site-")),environment={...process.env,SEMIO_BUILD_MODE:"release"};delete environment.SEMIO_SOURCE_SNAPSHOT;delete environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT;
 try{const caps=createNativeBuildCallerCapabilitiesV1(root,["dev","browser-site","shooting","release"],"semio",environment);await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:site-proof",maximumElapsedMilliseconds:60000},caps,Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"site:proof",0),products=repositoryCachePartitionRootV1(root,"products"),output={path:join(products,"a"),owner:"engine:a"},source=join(root,"asset"),leases=join(root,"leases"),declaration={version:1,mode:"release",outputs:[output]};expect(await inspectNativeComponentSourceV1(root,invocation,control)).toBeUndefined();await mkdir(products,{recursive:true});await writeFile(source,"neutral");
  await expect(withNativeSiteGenerationsV1(invocation,control,declaration,async c=>c.produce([output],async report=>report({})))).rejects.toThrow("Live published");
  await expect(withNativeSiteGenerationsV1(invocation,control,declaration,async c=>c.produce([output],async()=>{}))).rejects.toThrow("Complete published");
  await expect(withNativeSiteGenerationsV1(invocation,control,declaration,async c=>{void c.produce([output],async()=>{})})).rejects.toThrow("Detached native site generation work");
  await expect(withNativeSiteGenerationsV1(invocation,control,declaration,async c=>c.produce([output],async report=>stageArtifacts(output.path,output.owner,new Map([["asset",source]]),{control,leaseDirectory:leases,onPublished:async(_row,proof)=>{void report(proof)}})))).rejects.toThrow("Detached published generation report");
  await expect(withNativeSiteGenerationsV1(invocation,control,declaration,async c=>c.produce([output],async report=>stageArtifacts(output.path,output.owner,new Map([["asset",source]]),{control,leaseDirectory:leases,onPublished:async(_row,proof)=>{await report(proof);await report(proof)}})))).rejects.toThrow("distinct");
  let expired:unknown,expiredCollector:unknown;expect(()=>requireNativeSiteGenerationsV1({},invocation)).toThrow();await withNativeSiteGenerationsV1(invocation,control,declaration,async c=>{expiredCollector=c;expect(requireNativeSiteGenerationsV1(c,invocation)).toBe(c);expect(requireNativeSiteGenerationsV1(c,invocation,[output])).toBe(c);expect(()=>requireNativeSiteGenerationsV1(c,invocation,[{...output,owner:"foreign"}])).toThrow();expect(()=>requireNativeSiteGenerationsV1(c,invocation,[output,output])).toThrow();expect(typeof c.useSubset).toBe("function");expect(()=>requireNativeSiteGenerationsV1(c,{...invocation})).toThrow();await runNativeBrowserToolPublicationV1(c,[output],async report=>stageArtifacts(output.path,output.owner,new Map([["asset",source]]),{control,leaseDirectory:leases,onPublished:async(row,proof)=>{expired=proof;await report(row,proof)}}))});expect(()=>requireNativeSiteGenerationsV1(expiredCollector,invocation)).toThrow();
  await expect(withNativeSiteGenerationsV1(invocation,control,declaration,async c=>c.produce([output],async report=>report(expired)))).rejects.toThrow("Live published");
  await withNativeSiteGenerationsV1(invocation,control,declaration,async c=>{await expect(Promise.resolve(c.produce([output],async report=>{await stageArtifacts(output.path,output.owner,new Map([["asset",source]]),{control,leaseDirectory:leases,onPublished:async(_row,proof)=>report(proof)});throw Error("producer failed")}))).rejects.toThrow("producer failed");await expect(Promise.resolve(c.use({} as never,async()=>{}))).rejects.toThrow("Live native site generation")});
 });}finally{await rm(root,{recursive:true,force:true})}
});
test("settles genuine publications and compares the complete held Vite group",async()=>{
 const repo=await privateRepositoryWorkspaceV1("graph");await repo.prepare("leases","products");const root=repo.root,caps=createNativeBuildCallerCapabilitiesV1(root,["dev","browser-site","shooting","release"],"semio",{...process.env,SEMIO_BUILD_MODE:"release"});
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:native-site",maximumElapsedMilliseconds:120000},caps,Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"site:generation-test",0),source=join(root,"input"),leases=join(root,".cache/b/l/m/data");await writeFile(source,"neutral geometry");
  let reached=false;await withRepositoryCacheStoreV1(root,"products",invocation,control,async(store,phase)=>{
   const outputs=[{path:join(store.root,"a"),owner:"engine:a"},{path:join(store.root,"b"),owner:"fonts"}],requests=outputs.map(row=>({version:1 as const,...row,maximumBytes:1048576,maximumFiles:5}));
   await expect(withNativeSiteGenerationsV1(invocation,phase,{version:1,mode:"prototype",outputs},async()=>{})).rejects.toThrow();
   await expect(withNativeSiteGenerationsV1(invocation,phase,{version:1,mode:"release",outputs:[outputs[0],outputs[0]]},async()=>{})).rejects.toThrow();
   await expect(withNativeSiteGenerationsV1(invocation,phase,{version:1,mode:"release",outputs},async c=>c.produce(outputs,async()=>{}))).rejects.toThrow("Complete published");
   await expect(withNativeSiteGenerationsV1(invocation,phase,{version:1,mode:"release",outputs},async c=>c.produce(outputs,async report=>report({})))).rejects.toThrow("Live published");
   await withNativeSiteGenerationsV1(invocation,phase,{version:1,mode:"release",outputs},async collector=>withNativeSiteGenerationsV1(invocation,phase,{version:1,mode:"release",outputs:[outputs[0]!] },async subset=>{
    await expect(Promise.resolve(collector.use({} as never,async()=>{}))).rejects.toThrow();
    await expect(Promise.resolve(collector.produce([{...outputs[0]!,owner:"foreign"}],async()=>{}))).rejects.toThrow();
    const stages:string[]=[];const result=await runNativeSiteStagesV1({signal:phase.signal,describe:async()=>{stages.push("describe")},session:async()=>{stages.push("session")},inputs:async()=>{stages.push("inputs");return outputs},producers:async(_outputs,next)=>{stages.push("producers");await collector.produce(outputs,async report=>{await subset.produce([outputs[0]!],async subsetReport=>stageArtifacts(outputs[0]!.path,outputs[0]!.owner,new Map([["asset",source]]),{control:phase,leaseDirectory:leases,onPublished:async(_value,proof)=>{await report(proof);await subsetReport(proof)}}));await stageArtifacts(outputs[1]!.path,outputs[1]!.owner,new Map([["asset",source]]),{control:phase,leaseDirectory:leases,onPublished:async(_value,proof)=>report(proof)})});await expect(Promise.resolve(collector.produce(outputs,async()=>{}))).rejects.toThrow();return next()},build:async()=>{stages.push("build");await withViteArtifactInputsV1({workspace:root,invocation,store,control:phase,requests,groupScope:(group,run)=>Promise.resolve(collector.use(group,run))},async()=>{});await withViteArtifactInputsV1({workspace:root,invocation,store,control:phase,requests,groupScope:(group,run)=>Promise.resolve(subset.useSubset(group,run))},async()=>{reached=true});return "site"}});expect(result).toBe("site");expect(stages).toEqual(["describe","session","inputs","producers","build"]);
   }));
  });expect(reached).toBe(true);
 });
},120000);
