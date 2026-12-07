import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {proveJavascriptDependencyPartitionV1} from "../../../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/📥️runtime/🟦️.ts";
import {withRepositoryBuildGraphArtifactV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/🟦️.ts";
import {mkdir,mkdtemp,readFile,readdir,rm,writeFile} from "node:fs/promises";
import {dirname,join,relative,resolve} from "node:path";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,withIssuedResourceControlV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {runRuntimeBuildInvocationV1} from "../../🔎️verification/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../🏗️build/📥️caller/🟦️.ts";
import {withBuildCapacityV1} from "../../../../🏗️build/🌡️host-capacity/🟦️.ts";
import {privateRepositoryWorkspaceV1} from "../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {adoptAuthorizerSourcesForV1,adoptBuildOwnerRegistryForV1} from "../../../../🧪️testing/🧫️private-repository/🧰️adoption/🟦️.ts";
import {buildInvocationGraphSelectionV1,closeBuildOwnerAdmissionV1,readBuildOwnerRegistryV1} from "../../../../🏗️build/🕸️graph/🚪️admission/🟦️.ts";
import {readBuildGraphV1} from "../../../../🏗️build/🕸️graph/📜️contract/🟦️.ts";
import {parseBuildInvocationV1,resolveBuildInvocationV1} from "../../../../🏗️build/🧭️invocation/🟦️.ts";
import {repositoryCommandKernelV1} from "../../../../🏗️build/⌨️command/🧭️selection/🟦️.ts";
import {bazelCacheLayoutV1} from "../../../../🏗️build/🔧️tools/🏗️bazel/💾️storage/🟦️.ts";
import {bazelServerDirectoryV1} from "../../../../🏗️build/🔧️tools/🏗️bazel/🧵️sessions/📖️status/🟦️.ts";
import {removeBazelTreeV1,stopBazelServerV1} from "../../../../🏗️build/🔧️tools/🏗️bazel/🧵️sessions/🔌️port/🟦️.ts";
import {repositoryCachePartitionRootV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {withRepositoryCompilerRuntimeEntriesV1} from "../../../../🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

async function configureBuildEntry(root:string,checkout:string){
  const relativeRegistry="🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json";
  const registry=JSON.parse(await readFile(join(checkout,relativeRegistry),"utf8"));
  registry.implementation.entries.build={runtime:registry.selected,script:"producer.ts",prefix:[]};
  const registryFile=join(root,relativeRegistry), protocol=join(root,registry.language.protocol);
  await mkdir(dirname(registryFile),{recursive:true});
  await mkdir(dirname(protocol),{recursive:true});
  await writeFile(registryFile,JSON.stringify(registry));
  await writeFile(protocol,await readFile(join(checkout,registry.language.protocol)));
  const namespacePolicy="🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/🧬️schema/🔣️.json";
  await mkdir(dirname(join(root,namespacePolicy)),{recursive:true});
  await writeFile(join(root,namespacePolicy),await readFile(join(checkout,namespacePolicy)));
  await writeFile(join(root,"package.json"),JSON.stringify({workspaces:[]}));
  await writeFile(join(root,"📋️project.json"),"{}");
  return {...process.env,SEMIO_LANGUAGE:"en",[registry.cache.environment]:join(checkout,...registry.cache.toolsPartition)};
}

test("runtime verification executes a neutral producer with the original process authority",async()=>{
 const checkout=resolve(import.meta.dir,"../../../../../../../../.."),repository=await privateRepositoryWorkspaceV1("socket"),root=repository.root;
 const projectRoot=`packages/${fixture.project}`,directory=join(root,projectRoot);
 try {
  await mkdir(directory,{recursive:true});
  const environment={...await configureBuildEntry(root,checkout),SEMIO_BUILD_PARALLEL:"1"};
  await writeFile(join(root,".bazelrc"),await readFile(join(checkout,".bazelrc")));
  const checkoutLock=Bun.JSONC.parse(await readFile(join(checkout,"bun.lock"),"utf8")) as {packages:Readonly<Record<string,unknown>>};
  const parsers=join(checkout,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/📦️parsers/package.json");
  const {devDependencies}=JSON.parse(await readFile(parsers,"utf8"));
  if(typeof checkoutLock!=="object"||checkoutLock===null||!("packages" in checkoutLock)||typeof checkoutLock.packages!=="object"||checkoutLock.packages===null)throw Error("Invalid checkout lock packages");
  const lockPackages=checkoutLock.packages as Record<string,unknown>;
  const packages=Object.fromEntries(Object.keys(devDependencies).map(name=>{if(!(name in lockPackages))throw Error(`Missing checkout lock package: ${name}`);return [name,lockPackages[name]];}));
  await writeFile(join(root,"package.json"),JSON.stringify({name:"producer-test",private:true,workspaces:[],devDependencies,semio:{workspace:{schemaVersion:1,members:["packages/**"],owners:[]}}}));
  await writeFile(join(root,"bun.lock"),JSON.stringify({lockfileVersion:2,configVersion:1,workspaces:{"":{name:"producer-test",devDependencies}},packages}));

  const kernel="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📜️script.ts";
  await adoptAuthorizerSourcesForV1(root,checkout,kernel);
  const matrix=process.env.SEMIO_BUILD_SOURCE_TRACE_CASES==="1";
  const scoped=matrix?fixture.scopeActions:fixture.scopeActions.filter(row=>row.target===fixture.target),targets=scoped.map(row=>row.target);
  const target=fixture.project+":"+(matrix?"all":fixture.target),selected=["run",target,"--skip-remote-cache",...matrix?[]:["--",...fixture.arguments]],args=["--tool=bazel",...selected];
  const taskEntry=repositoryCommandKernelV1(args,environment).entry;
  await adoptAuthorizerSourcesForV1(root,checkout,relative(checkout,taskEntry).replaceAll("\\","/"));
  await writeFile(join(root,"producer.ts"),'import {runBuildMainV1} from '+JSON.stringify('./'+kernel)+'; await runBuildMainV1(import.meta.dir,["repo",...process.argv.slice(2)]);');
  await mkdir(join(root,".cache","b"),{recursive:true});
  await writeFile(join(directory,"📜️script.ts"),'const original=JSON.parse(process.env.SEMIO_SCRIPT_PROCESS_INVOCATION);await Bun.write(import.meta.dir+"/result-"+process.env.SEMIO_FIXTURE_TARGET+".json",JSON.stringify({policy:original.policy,deadline:original.deadlineEpochMilliseconds,tool:process.env.SEMIO_BUILD_TOOL,arguments:process.argv.slice(2)}));console.log("[TRACE] Runtime producer retained original authority");');
  const direct=Object.fromEntries(scoped.map(row=>[row.target,{
   execution:{kind:"command" as const,command:"repo ./📜️script.ts",cwd:projectRoot,env:{SEMIO_FIXTURE_TARGET:row.target},...(matrix?{args:fixture.arguments}:{})},cache:false,
   ...(row.semioKind==="source"?{metadata:{semio:{execution:{kind:"source"}}}}:{})
  }]));
  const project={name:fixture.project,root:projectRoot,targets:{...direct,...matrix?{all:{execution:{kind:"noop"},dependsOn:targets}}:{}}};
  const manifest=`${projectRoot}/📋️project.json`,sources=[manifest,`${projectRoot}/📜️script.ts`];
  await writeFile(join(root,manifest),JSON.stringify(project));
  const registry=readBuildOwnerRegistryV1({version:1,owners:[{name:project.name,root:projectRoot,manifest,packages:[]}],catalogProviders:[]});
  const registrySource=JSON.stringify(registry);
  await writeFile(join(root,"📋️build-owners.json"),registrySource);
  const selection=buildInvocationGraphSelectionV1(resolveBuildInvocationV1(root,parseBuildInvocationV1(args,environment).args,environment).args);
  const closure=await closeBuildOwnerAdmissionV1(selection,registry,async owner=>({project:JSON.parse(await readFile(join(root,owner.manifest),"utf8")),files:sources,observedFiles:sources,dependencies:[]}));
  const digest=(source:string)=>createHash("sha256").update(source).digest("hex");
  const graph=readBuildGraphV1({version:1,projects:{[project.name]:project},dependencies:[],admission:{selection,registry:digest(registrySource),closure:digest(JSON.stringify(closure))}});
  await repository.prepare("dependencies");
  await repository.invoke(original=>proveJavascriptDependencyPartitionV1(root,original),{owner:"runtime-producer-dependencies",maximumElapsedMilliseconds:150000});
  await withBuildCapacityV1(args,environment,async()=>{
   if(fixture.policy.version!==1)throw Error("Exact runtime producer policy version required");
   const capabilities=createNativeBuildCallerCapabilitiesV1(root,selected,fixture.expected.tool,environment);
   const envelope=createScriptProcessEnvelope({...fixture.policy,version:fixture.policy.version},capabilities,Date.now());
   await withScriptProcessEnvelope(envelope,invocation=>withIssuedResourceControlV1(invocation,"test:runtime-producer",0,
    phase=>withRepositoryCompilerRuntimeEntriesV1(checkout,invocation,phase,()=>withRepositoryBuildGraphArtifactV1(root,graph,invocation,phase,(pin,reader)=>
     runRuntimeBuildInvocationV1(root,args,invocation,reader,{...environment,SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest,SEMIO_BUILD_REUSE_GRAPH:"true"})))));
   const results=await Promise.all(targets.map(name=>readFile(join(directory,"result-"+name+".json"),"utf8").then(JSON.parse)));
   for(const result of results)expect(result.policy).toEqual(fixture.policy);
   const layout=bazelCacheLayoutV1({tools:repositoryCachePartitionRootV1(root,"tools"),dependencies:repositoryCachePartitionRootV1(root,"dependencies"),products:repositoryCachePartitionRootV1(root,"products")});
   const directories=(path:string)=>readdir(path,{withFileTypes:true}).then(entries=>entries.filter(entry=>entry.isDirectory()).map(entry=>join(path,entry.name)));
   const slots=await directories(layout.workspace),packages=(await Promise.all(slots.map(directories))).flat();
   expect(packages).toHaveLength(1);
   const runtime=JSON.parse(await readFile(join(packages[0]!,"runtime.json"),"utf8"));
   const issued=JSON.parse(runtime.environment.SEMIO_SCRIPT_PROCESS_INVOCATION);
   expect(issued.policy).toEqual(fixture.policy);
   const rules=await readFile(join(packages[0]!,"BUILD.bazel"),"utf8");
   expect(rules.match(/source = "implementation\.executor-command\.json"/gu)?.length).toBe(targets.length);
   for(const result of results){
    expect(result.deadline).toBe(issued.deadlineEpochMilliseconds);
    expect(result.deadline).toBeGreaterThan(Date.now());
    expect(result.tool).toBe(fixture.expected.tool);
    expect(result.arguments).toEqual(fixture.expected.arguments);
   }
  },{cwd:root,repositoryRoot:root,admitDeferred:true,tool:fixture.expected.tool});
 } finally {
  const server=bazelServerDirectoryV1(repositoryCachePartitionRootV1(root,"products"));
  const slots=await readdir(server,{withFileTypes:true}).catch(error=>{if(error.code==="ENOENT")return [];throw error;});
  try{for(const slot of slots)if(slot.isDirectory()){const output=join(server,slot.name);await stopBazelServerV1(output,AbortSignal.timeout(10000));await removeBazelTreeV1(output);}}
  finally{await rm(directory,{recursive:true,force:true});}
 }
},720000);


test("runtime verification refuses a missing caller before launching a producer", async () => {
 const root=resolve(import.meta.dir,"../../../../../../../../..");
 const envelope=createScriptProcessEnvelope({version:1,owner:fixture.policy.owner,maximumElapsedMilliseconds:10000},{},Date.now());
 await expect(withScriptProcessEnvelope(envelope,invocation=>withIssuedResourceControlV1(invocation,"test:producer-refusal",0,
  phase=>runRuntimeBuildInvocationV1(root,["run",fixture.project+":"+fixture.target],invocation,phase,{SEMIO_REPO_BINARY:"absent-runtime-producer"})))).rejects.toThrow("Original Repo build caller required");
});

test("an isolated public build entry receives the original producer and its exact selection",async()=>{
 const checkout=resolve(import.meta.dir,"../../../../../../../../..");
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!artifacts)throw Error("Runtime producer artifacts required");
 const root=await mkdtemp(join(artifacts,"producer-"));
 try {
  const environment=await configureBuildEntry(root,checkout);
  await writeFile(join(root,"producer.ts"),'const wire=JSON.parse(process.env.SEMIO_SCRIPT_PROCESS_INVOCATION); await Bun.write(import.meta.dir+"/result.json",JSON.stringify({policy:wire.policy,deadline:wire.deadlineEpochMilliseconds,argv:process.argv.slice(2)}));');
  const args=["run",fixture.project+":"+fixture.target,"--",...fixture.arguments];
  const capabilities=createNativeBuildCallerCapabilitiesV1(root,args,fixture.expected.tool,process.env);
  if(fixture.policy.version!==1)throw Error("Exact runtime producer policy version required");
  const envelope=createScriptProcessEnvelope({...fixture.policy,version:fixture.policy.version},capabilities,Date.now());
  await withScriptProcessEnvelope(envelope,original=>withIssuedResourceControlV1(original,"test:public-producer",0,
   phase=>runRuntimeBuildInvocationV1(root,args,original,phase,environment)));
  const result=JSON.parse(await readFile(join(root,"result.json"),"utf8"));
  expect(result.argv).toEqual(args);
  expect(result.policy).toEqual(fixture.policy);
  expect(result.deadline).toBeLessThanOrEqual(envelope.deadlineEpochMilliseconds!);
  expect(result.deadline).toBeGreaterThan(Date.now());
 } finally {await rm(root,{recursive:true,force:true});}
},30000);

test("the Hub's registered producers cross the public gate with their own selection and the original deadline",async()=>{
 const checkout=resolve(import.meta.dir,"../../../../../../../../.."),repository=await privateRepositoryWorkspaceV1("socket"),root=await repository.scratch("hub-child-");
 try{
  const environment=await configureBuildEntry(root,checkout),{neutralBuildTargetV1}=await import("../../../../🏗️build/🕸️graph/📜️contract/🟦️.ts"),api=await import("../../../../🏗️build/📥️caller/📤️orchestration/🟨️.mjs");
  adoptBuildOwnerRegistryForV1(root,checkout);
  const rows=[
   ["🌎️hub/📦️packages/🦀️rust",["runtime-fixture-graph"]],
   ["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry",["guest-framework-check"]],
   ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🟦️typescript",["wasm","generate-frame-worker"]]
  ]as const;
  const projects=Object.fromEntries(await Promise.all(rows.map(async([directory,names])=>{
   const manifest=await readFile(join(checkout,directory,"📋️project.json"),"utf8"),project=JSON.parse(manifest);
   await mkdir(join(root,directory),{recursive:true});await writeFile(join(root,directory,"📋️project.json"),manifest);
   return[project.name,{targets:Object.fromEntries(names.map(name=>[name,neutralBuildTargetV1(project.targets[name])]))}];
  })));
  const parent={project:Object.keys(projects)[0]!,target:"runtime-fixture-graph"},context=api.buildOrchestrationContextV1(projects,parent)!,args=["run",parent.project+":"+parent.target];
  const initial=createNativeBuildCallerCapabilitiesV1(root,args,"bazel",environment),policy={version:1 as const,owner:"hub-runtime-graph",maximumElapsedMilliseconds:60000},envelope=createScriptProcessEnvelope(policy,initial,Date.now());
  const capabilities=api.projectBuildOrchestrationCapabilitiesV1(envelope,root,"bazel",context,Date.now());
  expect(capabilities.launches).toHaveLength(4);
  await writeFile(join(root,"producer.ts"),'const wire=JSON.parse(process.env.SEMIO_SCRIPT_PROCESS_INVOCATION); await Bun.write(import.meta.dir+"/result.json",JSON.stringify({wire,argv:process.argv.slice(2),graph:process.env.SEMIO_BUILD_GRAPH_PATH??null}));');
  await withScriptProcessEnvelope({...envelope,capabilities},invocation=>withIssuedResourceControlV1(invocation,"test:hub-producers",0,async phase=>{
   for(const request of capabilities.launches.slice(1)){
    await runRuntimeBuildInvocationV1(root,request.slice(1),invocation,phase,{...environment,SEMIO_BUILD_GRAPH_PATH:"parent-only"});
    const result=JSON.parse(await readFile(join(root,"result.json"),"utf8"));
    expect(result.argv).toEqual(request.slice(1));expect(result.graph).toBeNull();expect(result.wire.policy).toEqual(policy);expect(result.wire.capabilities.selection).toEqual(request);expect(result.wire.deadlineEpochMilliseconds).toBe(envelope.deadlineEpochMilliseconds);
   }
  }));
 }finally{await rm(root,{recursive:true,force:true});}
},90000);
