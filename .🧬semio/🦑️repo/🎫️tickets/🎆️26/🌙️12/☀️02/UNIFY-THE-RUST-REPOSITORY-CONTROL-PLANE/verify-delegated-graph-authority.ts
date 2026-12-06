import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {projectOwnedBuildChildEnvironmentV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import callerSchema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📥️caller.json" with {type:"json"};
import authoringSchema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📥️authoring.json" with {type:"json"};
import identityCases from "./parent-graph-identity-cases.json" with {type:"json"};
import {loadBuildInvocationGraphV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🕸️graph/🟦️.ts";
import {readBuildGraphV1,resolveBuildTargetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🟦️.ts";
import {withRepositoryBuildGraphArtifactV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/🟦️.ts";
import {createIssuedResourceControlV1,readIssuedScriptProcessEnvelopeV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {privateRepositoryWorkspaceV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧫️private-repository/🟦️.ts";
import {withBuildOrchestrationTaskEnvironmentV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️orchestration/🟦️.ts";
import {withProcessEnvironmentPatchV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/📥️context/🟦️.ts";

import {mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";
import {buildOrchestrationContextV1,projectBuildOrchestrationCapabilitiesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️orchestration/🟨️.mjs";
import {readBuildGraphAncestorSelectionV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🟦️.ts";

test("orchestration launch argv and the outer graph ancestor scope are different authorities",async()=>{
 const scratch=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!scratch)throw Error("Private artifact root required");
 const root=await mkdtemp(join(scratch,"oa-"));
 try{
  const probe={execution:{kind:"command",command:"repo ./📜️script.ts"},configurations:{prototype:{execution:{}}}};
  const projects={
   parent:{name:"parent",root:"p",targets:{probe:{...probe,metadata:{semio:{execution:{version:1,kind:"orchestration",children:[{project:"child",target:"probe"}]}}}}}},
   child:{name:"child",root:"c",targets:{probe}},
  };
  const registry={version:1,owners:Object.values(projects).map(owner=>({name:owner.name,root:owner.root,manifest:owner.root+"/📋️project.json",packages:[]})),catalogProviders:[]};
  await writeFile(join(root,"📋️build-owners.json"),JSON.stringify(registry));
  for(const owner of Object.values(projects)){
   await mkdir(join(root,owner.root));
   await writeFile(join(root,owner.root,"📋️project.json"),JSON.stringify(owner));
  }
  const task={project:"parent",target:"probe",configuration:"prototype"};
  const context=buildOrchestrationContextV1(projects,task);
  for(const args of [["run","parent:probe"],["run","parent:probe:prototype"],["run-many","--projects=parent,child","--targets=probe"]]){
   const caller=createNativeBuildCallerCapabilitiesV1(root,args,"semio",{SEMIO_BUILD_MODE:"prototype"});
   const envelope={version:1,policy:{version:1,owner:"test:orchestration-graph-authority",maximumElapsedMilliseconds:0},deadlineEpochMilliseconds:null,capabilities:caller};
   const actualGraph=readBuildGraphAncestorSelectionV1(root,caller),digest="9".repeat(64),path=join(root,"snapshots",digest+".json");
   const identity={version:1 as const,digest,path,selectionDigest:createHash("sha256").update(JSON.stringify(actualGraph)).digest("hex")};
   const capability=projectBuildOrchestrationCapabilitiesV1(envelope,root,"semio",context,Date.now(),identity);
   expect(capability.parentGraph).toEqual(identity);
   expect(capability.launches).toEqual([["repo","run","parent:probe:prototype"],["repo","run","child:probe"]]);
   expect(()=>projectBuildOrchestrationCapabilitiesV1(envelope,root,"semio",context,Date.now(),{...identity,path:"relative"})).toThrow();
   expect(()=>projectBuildOrchestrationCapabilitiesV1(envelope,root,"semio",context,Date.now(),{...identity,digest:"bad"})).toThrow();
   if(process.env.SEMIO_TEST_PINNED_AJV){
    const Ajv=createRequire(import.meta.url)(process.env.SEMIO_TEST_PINNED_AJV);
    const ajv=new Ajv({strict:true}),match=ajv.compile(callerSchema.properties.parentGraph),author=ajv.compile(authoringSchema);
    expect(author(caller)).toBe(true);
    expect(author({...caller,parentGraph:identity})).toBe(false);
    for(const row of identityCases.cases){
     const input={...identity,...row.patch};
     expect(match(input),row.name).toBe(row.schema);
     const apply=()=>projectBuildOrchestrationCapabilitiesV1(envelope,root,"semio",context,Date.now(),input as typeof identity);
     if(row.admitted)expect(apply().parentGraph,row.name).toEqual(identity);else expect(apply,row.name).toThrow();
    }
   }
   const fromProjectedArgv=readBuildGraphAncestorSelectionV1(root,capability);
   const agrees=JSON.stringify(actualGraph)===JSON.stringify(fromProjectedArgv);
   expect(agrees).toBe(args[1]==="parent:probe:prototype");
   console.log(JSON.stringify({args,actualGraph,fromProjectedArgv,agrees}));
  }
 }finally{await rm(root,{recursive:true,force:true});}
});


if(process.env.SEMIO_TEST_PARENT_GRAPH_PHYSICAL==="1")test("authentic parent graph scope is held and an authorized child resolves only its selection",async()=>{
 const workspace=await privateRepositoryWorkspaceV1("graph"),root=workspace.root;
 const childArgs=["run","child:probe"],parentArgs=["run","parent:probe"],execution={kind:"command" as const,command:"repo ./📜️script.ts",forwardAllArgs:false};
 const declaration={version:1,kind:"orchestration",children:[{project:"child",target:"probe"}]};
 const projects={parent:{name:"parent",root:"p",targets:{probe:{execution,metadata:{semio:{execution:declaration}},configurations:{prototype:{execution:{}}}}}},child:{name:"child",root:"c",targets:{probe:{execution}}}};
 await writeFile(join(root,"📋️build-owners.json"),JSON.stringify({version:1,owners:Object.values(projects).map(p=>({name:p.name,root:p.root,manifest:p.root+"/📋️project.json",packages:[]})),catalogProviders:[]}));
 for(const owner of Object.values(projects)){await mkdir(join(root,owner.root));await writeFile(join(root,owner.root,"📋️project.json"),JSON.stringify(owner));}
 const caller=createNativeBuildCallerCapabilitiesV1(root,parentArgs,"semio",{SEMIO_BUILD_MODE:"prototype"}),selection=readBuildGraphAncestorSelectionV1(root,caller)!;
 const graph=readBuildGraphV1({version:1,projects,dependencies:[],admission:{selection,registry:"a".repeat(64),closure:"b".repeat(64)}}),context=buildOrchestrationContextV1(graph.projects,{project:"parent",target:"probe",configuration:"prototype"});
 if(!context)throw Error("Held orchestration context required");
 const issued=await workspace.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"test:publish-parent-graph",20000);
  return withRepositoryBuildGraphArtifactV1(root,graph,original,phase,async(pin,actual)=>{
   const environment={...process.env,SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest,SEMIO_BUILD_REUSE_GRAPH:"true"};
   let admitted:import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📋️contract/🟦️.ts").NativeBuildCallerCapabilitiesV1|undefined;
   await withProcessEnvironmentPatchV1({SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest,SEMIO_BUILD_REUSE_GRAPH:"true"},async()=>{
    admitted=await withBuildOrchestrationTaskEnvironmentV1(root,original,actual,resolveBuildTargetV1(graph.projects.parent!.targets.probe!,"prototype").execution,[],environment,context,()=>({tasks:{"parent:probe:prototype":{args:[]}}}),async transformed=>{
     const envelope=JSON.parse(transformed.SEMIO_SCRIPT_PROCESS_INVOCATION!);
     expect(envelope.capabilities.launches).toEqual([["repo","run","parent:probe:prototype"],["repo","run","child:probe"]]);
     expect(envelope.capabilities.parentGraph.path).toBe(pin.path);
     expect(envelope.capabilities.parentGraph.digest).toBe(pin.digest);
     expect(envelope.capabilities.parentGraph.selectionDigest).toBe(createHash("sha256").update(JSON.stringify(selection)).digest("hex"));
     expect(readIssuedScriptProcessEnvelopeV1(original).capabilities).toEqual(caller);
     return envelope.capabilities;
    });
   });
   if(!admitted)throw Error("Child caller was not issued");
   return {pin,capabilities:admitted};
  });
 },{owner:"test:parent-graph-issuer",arguments:parentArgs,capabilities:()=>caller,maximumElapsedMilliseconds:45000});
 const environment={SEMIO_BUILD_GRAPH_PATH:issued.pin.path,SEMIO_BUILD_GRAPH_DIGEST:issued.pin.digest,SEMIO_BUILD_REUSE_GRAPH:"true"};
 let selected=0;
 const exercise=(capabilities:typeof issued.capabilities,args=childArgs,patch=environment)=>workspace.invoke(async original=>{
  let result:Awaited<ReturnType<typeof loadBuildInvocationGraphV1>>|undefined;
  await withProcessEnvironmentPatchV1(patch,async()=>{
  result=await loadBuildInvocationGraphV1(root,args,original,original,createIssuedResourceControlV1(original,"test:verify-parent-graph",20000),true,async(_root,_invocation,_phase,options)=>{
   selected++;
   expect(options.reuse).toBe(false);
   expect(options.selection).toEqual({kind:"tasks",tasks:[{project:"child",target:"probe"}]});
   return readBuildGraphV1({version:1,projects:{child:projects.child},dependencies:[]});
  });
  });
  return result!;
 },{owner:"test:parent-graph-consumer",arguments:childArgs,capabilities:()=>capabilities,maximumElapsedMilliseconds:45000});
 const selectedGraph=await exercise(issued.capabilities);
 expect(Object.keys(selectedGraph.projects)).toEqual(["child"]);
 await expect(exercise(issued.capabilities,["run","parent:other"])).rejects.toThrow("Undeclared original Repo build selection");
 await expect(exercise(issued.capabilities,childArgs,{...environment,SEMIO_BUILD_GRAPH_DIGEST:"0".repeat(64)})).rejects.toThrow("Original parent Graph identity changed");
 await expect(exercise(issued.capabilities,childArgs,{...environment,SEMIO_BUILD_GRAPH_PATH:issued.pin.path+".foreign"})).rejects.toThrow("Original parent Graph identity changed");
 await expect(exercise({...issued.capabilities,parentGraph:{...issued.capabilities.parentGraph!,selectionDigest:"0".repeat(64)}})).rejects.toThrow("Original parent Graph identity changed");
 const independent=await workspace.invoke(original=>projectOwnedBuildChildEnvironmentV1(root,childArgs,original,createIssuedResourceControlV1(original,"test:verified-direct-child",20000),undefined,{...process.env,...environment}),{owner:"test:parent-graph-independent-child",arguments:childArgs,capabilities:()=>issued.capabilities,maximumElapsedMilliseconds:45000});
 const parsed=JSON.parse(independent.SEMIO_SCRIPT_PROCESS_INVOCATION!);
 expect(parsed.capabilities.parentGraph).toBeUndefined();
 expect(parsed.capabilities.arguments).toEqual(["repo",...childArgs]);
 expect(parsed.capabilities.launches).toContainEqual(["repo",...childArgs]);
 expect(parsed.capabilities.native).toEqual(issued.capabilities.native);
 for(const key of Object.keys(environment))expect(independent[key]).toBeUndefined();
 expect(selected).toBe(1);
},120000);
