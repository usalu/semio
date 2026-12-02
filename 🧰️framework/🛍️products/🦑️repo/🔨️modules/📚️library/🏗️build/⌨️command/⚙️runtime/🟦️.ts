import{maintainTaskStoresV1,runTaskGraphV1,ensureTaskDependenciesV1}from"../🏃️task/🤝️shared/🟦️.ts";
import {answerKernelCheckV1} from "../📥️entry/✅️check/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{createIssuedResourceControlV1,requireIssuedResourceControlInvocationV1,withRequestedIssuedResourceControlV1,scriptResourceProcessEnvironmentV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { join, resolve, dirname } from "node:path";
import { COMMAND_RUNTIME_LIMITS_V1 } from "./🧬️schema/🟦️.ts";
import { readScriptPolicy,Script, ScriptRouter, findWorkspaceRoot, scriptInvocationBudget, scriptInvocationEnvironment,checkScriptInvocation,advanceScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { readBuildMode } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import{withRepositoryCommandEnvironmentV1,withRepositoryCommandDiagnosticsV1}from"../📥️context/🟦️.ts";
import{runCapturedRepositoryKernelV1,type CapturedBuildCommandProofV1}from"../📥️entry/🟦️.ts";
import {profileMarkV1} from "../../⏱️profile/🟨️.mjs";
import {markBuildCapacityPhaseV1} from "../../🌡️host-capacity/🚏️marks/🟦️.ts";
import {profilePhaseV1} from "../../⏱️profile/🟨️.mjs";
import { runtimeSleepV1, runtimeSpawnV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🚀️process/🟦️.ts";
import {runOwnedBuildInvocationV1} from "../🏃️invocation/🟦️.ts";
import {writeResultLineV1,machineOutputV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
async function runAdmittedBuildInvocationV1(root:string,args:readonly string[],parent:import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation,phaseControl:ResourceLeaseControl):Promise<void> {
 requireIssuedResourceControlInvocationV1(phaseControl,parent);checkResourceLeaseControl(phaseControl);const{readOwnedBuildInvocationV1}=await profilePhaseV1("invocation.load",()=>import("../../📥️caller/🟦️.ts"));profilePhaseV1("invocation.read",()=>readOwnedBuildInvocationV1(root,parent,args));
 const{parseBuildInvocationV1,resolveBuildInvocationV1,buildInvocationRequestsHelpV1}=await profilePhaseV1("invocation.parse-load",()=>import("../../🧭️invocation/🟦️.ts")),selected=parseBuildInvocationV1(args,{SEMIO_BUILD_TOOL:(parent.capabilities as {tool?:string}).tool});
 if(["preflight","dependencies","cache"].includes(selected.args[0]??""))throw Error("Runtime command kernel required");
 const dashboard=selected.args[0]==="run"&&selected.args[1]?.startsWith("@semio-tech/repo-dashboard-rs:")?(await import("../../../⚡️caching/🚀️bootstrap/🎛️dashboard/📦️installation/🟦️.ts")).dashboardInvocation(selected.args):undefined;
 if(buildInvocationRequestsHelpV1(selected.args)&&dashboard===undefined){const{buildHelpForArgumentsV1}=await import("../../⚙️operations/📖️help/🟦️.ts");writeResultLineV1(buildHelpForArgumentsV1(selected.args,process.env));return;}
 if(selected.args[0]==="tools"){const{requiresNativeToolchainScopeV1,runToolsCommandV1}=await import("../../🧰️tool-registry/⌨️command/🟦️.ts");if(requiresNativeToolchainScopeV1(selected.args.slice(1),process.platform)){process.exitCode=await runToolsCommandV1(selected.args.slice(1),{environment:process.env,write:writeResultLineV1,root,signal:phaseControl.signal,issued:{original:parent,control:phaseControl}});return;}}
 const{readNativeRepoRecoveryPlanV1}=await import("../../🚀️bootstrap/⌨️cli/🟦️.ts");
 if(profilePhaseV1("invocation.recovery-plan",()=>readNativeRepoRecoveryPlanV1(root,resolveBuildInvocationV1(root,selected.args,{...process.env,SEMIO_BUILD_MODE:(parent.capabilities as {buildMode:string}).buildMode}).args))){await runOwnedBuildInLeasesV1(root,args,parent,phaseControl);return;}
 {const{withTicketBuildLeaseV1}=await import("../../🔒️leases/🎫️ticket-build/🟦️.ts");await withTicketBuildLeaseV1(root,selected.args,()=>withRepositoryCommandDiagnosticsV1(root,parent,phaseControl,diagnosticPhase=>runOwnedBuildInLeasesV1(root,args,parent,diagnosticPhase)),{signal:phaseControl.signal,notice:line=>console.error(line)});}
}
async function runOwnedBuildInLeasesV1(root:string,args:readonly string[],parent:import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation,phaseControl:ResourceLeaseControl):Promise<void>{await withRepositoryCommandEnvironmentV1(root,args,parent,phaseControl,async({capabilities,selected,resolved,original,ancestor,invocation,previous})=>{
    if(await profilePhaseV1("recovery.run",async()=>(await import("../../🚀️bootstrap/⌨️cli/🟦️.ts")).runNativeRepoRecoveryV1(root,resolved.args,invocation,phaseControl,(await import("../../🚀️bootstrap/⌨️cli/🔌️ports/🟦️.ts")).nativeRepoRecoveryPortsV1)))return;
    if(resolved.args[0]==="run"&&resolved.args[1]?.startsWith("@semio-tech/repo-dashboard-rs:")){
      const native=await import("../../../⚡️caching/🚀️bootstrap/🎛️dashboard/📦️installation/🟦️.ts"),mode=readBuildMode((capabilities as {buildMode?:unknown}).buildMode??resolved.env.SEMIO_BUILD_MODE??"prototype");
      const nativeArguments=native.dashboardInvocation(resolved.args);
      if(nativeArguments!==undefined){
        const {readNativeCallerAuthorityV1}=await import("../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts");const code=await native.launchDashboard(root,nativeArguments,{invocation,workspace:root,mode,network:readNativeCallerAuthorityV1(invocation.capabilities).network,control:scriptCompilerAdmissionControlV1(invocation,"dashboard:launch",0)});
        if(code!==0)throw new Error(`Dashboard invocation failed (${code})`);
        return;
      }
    }
    const command=resolved.args[0];if(command===undefined)throw Error("Build command required");
    if(["run","run-many","affected","exec","watch"].includes(command)){
      const {validateBuildTaskArgumentsV1}=await import("../../🧭️selection/🟦️.ts");
      profilePhaseV1("selection.validate",()=>validateBuildTaskArgumentsV1(resolved.args));
    }
    if(command==="cargo"){
      const {readRepositoryCargoLaunchV1,launchRepositoryCargoV1}=await import("../../../🏃️process/🦀️cargo/🚪️launcher/🟦️.ts");
      process.exitCode=await launchRepositoryCargoV1(invocation,createIssuedResourceControlV1(invocation,"cargo:build-entry",0),root,readRepositoryCargoLaunchV1(resolved.args.slice(1),process.env),process.cwd(),process.env,{maximumMilliseconds:0,output:"stream"});return;
    }
    const subject=resolved.args[1],sealedProject=command==="show"&&subject==="project"?resolved.args[2]:undefined;
    const sealedQuery=command==="show"?Boolean(sealedProject)||subject==="projects"||subject==="targets":command==="graph"&&process.env.SEMIO_BUILD_GRAPH_VERIFY!=="1";
    if(sealedQuery&&selected.graphPolicy==="current"&&process.env.SEMIO_BUILD_REUSE_GRAPH!=="true"&&(await import("../../🕸️graph/📍️pin/🟦️.ts")).boundGenerationPinV1()===undefined){await runBuildGraphQueryV1(root,resolved.args,invocation,phaseControl,"current",sealedProject);return;}
    await ensureTaskDependenciesV1(root,phaseControl,{capabilities,selected,resolved,original,ancestor,invocation,previous});
    if(command==="remote-execution"){
      const {runRemoteExecutionCommandV1}=await import("../../🌐️remote-execution/⌨️command/🟦️.ts");
      const entry=join(import.meta.dirname,"🌐️remote-execution","🏃️entry","🟦️.ts");
      const spawnWorker=(args:readonly string[],environment:Readonly<Record<string,string>>)=>{
        const child=runtimeSpawnV1([process.execPath,entry,...args],{cwd:root,env:{...process.env,...environment},stdin:"ignore",stdout:"inherit",stderr:"inherit"});
        return {exited:child.exited,stop:async()=>{child.kill("SIGTERM");await Promise.race([child.exited,runtimeSleepV1(COMMAND_RUNTIME_LIMITS_V1.serverStopGraceMilliseconds).then(()=>{child.kill("SIGKILL");})]);}};
      };
      const outcome=await runRemoteExecutionCommandV1(resolved.args.slice(1),{root,environment:process.env,signal:phaseControl.signal,progress:async stage=>{checkResourceLeaseControl(phaseControl);await advanceScriptInvocation(invocation,"build:"+stage,"running");},write:writeResultLineV1,spawnWorker});
      if(outcome.result!==undefined)writeResultLineV1(JSON.stringify(outcome.result,null,2));
      if(outcome.exitCode!==0)process.exitCode=outcome.exitCode;
      return;
    }
    if(command==="tools"&&resolved.args[1]==="verify"){const{runToolsVerifyV1}=await import("../../🧰️tool-setup/⌨️command/🟦️.ts");process.exitCode=await runToolsVerifyV1(root,phaseControl,resolved.args.slice(2));return;}
    let role:string|undefined,prepare:Readonly<{settled:Promise<void>;finish():void}>|undefined;
    if(command==="tools"&&resolved.args[1]==="setup"&&resolved.args[2]==="all"){
      role=(await import("../../🧰️tool-setup/🎯️role-scope/🟦️.ts")).parseToolsSetupAllV1(resolved.args).role;
      prepare=(await import("../../🧰️tool-setup/📈️step-progress/🟦️.ts")).watchToolStepV1({tool:"dependencies",step:"prepare",signal:phaseControl.signal});
      await Promise.race([(await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/🟦️.ts")).setupRepositoryDependencyPublicationV1(invocation,phaseControl),prepare.settled.then(()=>new Promise<never>(()=>undefined))]);
    }
    const {withRepositoryCacheStoreV1}=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts");
    profileMarkV1("dependencies.opening");try{await Promise.race([...prepare===undefined?[]:[prepare.settled.then(()=>new Promise<never>(()=>undefined))],withRepositoryCacheStoreV1(root,"dependencies",parent,phaseControl,async(_dependencies,phaseControl)=>{profileMarkV1("dependencies.opened");prepare?.finish();
    if(command==="tools"){
      const {buildBackendIdsV1,buildBackendAlternationV1,requireBuildBackendIdV1}=await import("../../🔌️backends/🟦️.ts"),{loadBuildBackendV1}=await import("../../🔌️backends/🚚️loading/🟦️.ts");
      if(resolved.args[1]!=="setup"||(resolved.args.length>3&&resolved.args[2]!=="toolchains"&&resolved.args[2]!=="all"))throw new Error(`Expected repo tools setup [${buildBackendAlternationV1()}|toolchains [tool...]|all [role]] or repo tools verify [tool...]`);
      const tools=resolved.args[2]??selected.tool;
      if(!["toolchains","all"].includes(tools))requireBuildBackendIdV1(tools);
      let refusals:readonly string[]=[];
      if(tools==="toolchains"||tools==="all"){const{runToolchainsSetupV1,parseToolSetupSelectionV1}=await import("../../🧰️tool-setup/⌨️command/🟦️.ts"),names=tools==="toolchains"?parseToolSetupSelectionV1(resolved.args):[],{issueBuildTaskEnvironmentV1:issueToolsEnvironmentV1}=await import("../../📥️caller/🟦️.ts"),reports=await runToolchainsSetupV1(root,invocation,phaseControl,names,["bazel"],issueToolsEnvironmentV1(root,invocation,{kind:"noop"},[],process.env).CARGO_NET_OFFLINE==="true",role);const{toolSetupRefusalLinesV1}=await import("../../🧰️tool-setup/🛑️refusal/🟦️.ts");refusals=toolSetupRefusalLinesV1(reports);if(refusals.length>0)process.exitCode=1;}
      try{
       for(const id of tools==="toolchains"?[]:tools==="all"?(await import("../../🧰️tool-setup/🎯️role-scope/🟦️.ts")).toolBackendsForRoleV1(buildBackendIdsV1(),role,process.platform,(await import("../../🧰️tool-setup/🟦️.ts")).TOOL_SETUP_V1):[tools])await(await loadBuildBackendV1(id)).setup({root,invocation,phase:phaseControl,args:resolved.args,tool:id});
      }finally{for(const line of refusals)console.error(line);}
      return;
    }
    if(command==="reset"){
      if(resolved.args.length!==1)throw new Error("Expected repo reset without task arguments");
      await(await(await import("../../🔌️backends/🚚️loading/🟦️.ts")).loadBuildBackendV1(selected.tool)).reset({root,invocation,phase:phaseControl,args:resolved.args,tool:selected.tool});
      return;
    }
    await maintainTaskStoresV1(root,invocation,phaseControl);
    if(command==="graph"||command==="show"){await runBuildGraphQueryV1(root,resolved.args,invocation,phaseControl,selected.graphPolicy);return;}
    await runTaskGraphV1(root,args,parent,phaseControl,{capabilities,selected,resolved,original,ancestor,invocation,previous});

    })]);}finally{prepare?.finish();}});}
/** 🔎️ Answers graph queries with the selected policy and projects the requested machine output. */
async function runBuildGraphQueryV1(root:string,args:readonly string[],invocation:import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation,phaseControl:ResourceLeaseControl,policy?:"fresh"|"current",sealedProject?:string):Promise<void>{
  const command=args[0];
  await markBuildCapacityPhaseV1("plan");
  const {loadBuildGraphV1}=await import("../../🕸️graph/🟦️.ts"),{buildInvocationGraphSelectionV1}=await import("../../🕸️graph/🚪️admission/🟦️.ts"),selection=sealedProject?{kind:"all" as const}:buildInvocationGraphSelectionV1(args),whole=selection.kind==="all";
  if(selection.kind==="owners"){const{readBuildOwnerRegistryV1}=await import("../../🕸️graph/🚪️admission/🟦️.ts"),{selectBuildNamesV1}=await import("../../🧭️selection/📥️options/🟦️.ts"),producer=await import("../../🕸️graph/📥️inference/🟨️.mjs");if(!selectBuildNamesV1(readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(root))).owners,selection.projects,selection.exclude).length)throw new Error(`Unknown build project: ${args[2]}`);}
  const graph=await loadBuildGraphV1(root,invocation,phaseControl,{selection,reuse:process.env.SEMIO_BUILD_REUSE_GRAPH==="true",graph:{policy:policy??(whole?"current":"fresh"),...(sealedProject?{closure:[sealedProject],sealedOnly:true}:whole&&command==="show"&&args[1]==="project"&&args[2]?{closure:[args[2]]}:{}),...(command==="show"&&(args[1]==="projects"||args[1]==="targets")?{lean:true}:{})}});
  const {buildOptionV1}=await import("../../🧭️selection/🟦️.ts");
  let result:unknown=graph;
  const describeWithheld=async()=>{const{describeUnavailableProjectV1}=await import("../../🕸️graph/🕰️generations/🔌️load/🟨️.mjs"),{resolveLanguageV1}=await import("../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts"),{CATALOG_LANGUAGES_V1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts"),language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language;return(row:Parameters<typeof describeUnavailableProjectV1>[0])=>describeUnavailableProjectV1(row,language);};
  if(graph.unavailable?.length){const describe=await describeWithheld();for(const row of graph.unavailable)console.error(describe(row));}
  if(command==="show"){
    const subject=args[1];
    if(subject==="project"){const name=args[2];if(!name)throw new Error("Build project name required");result=graph.projects[name];const withheld=graph.unavailable?.find(row=>row.project===name);if(!result)throw new Error(withheld?(await describeWithheld())(withheld):`Unknown build project: ${name}`);}
    else if(subject==="projects")result=Object.keys(graph.projects).sort();
    else if(subject==="targets")result=[...new Set(Object.values(graph.projects).flatMap(project=>Object.keys(project.targets)))].sort();
    else throw new Error("Expected repo show projects|project <name>|targets");
  }
  const output=buildOptionV1(args,"file");
  if(output){const {withRepositoryBuildReportV1}=await import("../../📊️reporting/🟦️.ts");await withRepositoryBuildReportV1(root,output,result,invocation,async artifact=>{writeResultLineV1(artifact.path);});}
  else if(Array.isArray(result)&&!args.includes("--json"))writeResultLineV1(result.join("\n"));else{const {writeJsonStreamV1}=await import("../../🕸️graph/🕰️generations/🌊️json-stream/🟨️.mjs");await writeJsonStreamV1(result,text=>new Promise<void>((resolve,reject)=>{machineOutputV1.write(text,error=>error?reject(error):resolve());}),{signal:invocation.control.signal});machineOutputV1.write("\n");}
}
/** ⚙️ Executes the existing graph and tool command body inside its captured runtime kernel. */
export async function runCapturedBuildSourceV1(args:readonly string[],proof:CapturedBuildCommandProofV1):Promise<void>{if(answerKernelCheckV1(args,proof))return;await runCapturedRepositoryKernelV1(args,proof,import.meta.semioCapturedImplementationIdentity,import.meta.semioCapturedLoaderIdentity,runAdmittedBuildInvocationV1);}
