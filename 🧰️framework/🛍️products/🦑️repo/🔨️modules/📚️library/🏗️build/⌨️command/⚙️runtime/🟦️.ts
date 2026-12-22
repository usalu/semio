import retainedRustTransport from "../../🦀️test-rust/📸️retained/🚚️transport/🔣️.json" with {type:"json"};
import {raiseRemoteCacheFileLimitCommandV1} from "../../🌐️remote-cache/📏️fd-budget/🟦️.ts";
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
import {runBuildGraphQueryV1} from "../🔎️graph-query/🟦️.ts";
import {profilePhaseV1} from "../../⏱️profile/🟨️.mjs";
import { runtimeSleepV1, runtimeSpawnV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🚀️process/🟦️.ts";
import {runOwnedBuildInvocationV1} from "../🏃️invocation/🟦️.ts";
import {writeResultLineV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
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
    if(command==="inputs"&&selected.tool==="semio"&&process.env.SEMIO_BUILD_REUSE_GRAPH==="true"&&ancestor===undefined){
      const {nativeTaskInputsEnabledV1,projectPinnedSemioTaskInputsV1}=await import("../../📥️inputs/⌨️command/🟦️.ts");
      if(nativeTaskInputsEnabledV1(process.env)){
        const document=await projectPinnedSemioTaskInputsV1(root,resolved.args,invocation,phaseControl);
        phaseControl.signal.throwIfAborted();writeResultLineV1(document);return;
      }
    }
    if(["run","run-many","affected","exec","watch"].includes(command)){
      const {validateBuildTaskArgumentsV1}=await import("../../🧭️selection/🟦️.ts");
      profilePhaseV1("selection.validate",()=>validateBuildTaskArgumentsV1(resolved.args));
    }
    if(command==="cargo")throw (await import("../../📖️texts/🟦️.ts")).refuseBuildV1("invalid","command.cargo-native-only");
    if(command==="prelaunch")throw (await import("../../📖️texts/🟦️.ts")).refuseBuildV1("invalid","command.prelaunch-native-only");
    const subject=resolved.args[1],sealedProject=command==="show"&&subject==="project"?resolved.args[2]:undefined;
    const sealedQuery=command==="show"?Boolean(sealedProject)||subject==="projects"||subject==="targets":command==="graph"&&process.env.SEMIO_BUILD_GRAPH_VERIFY!=="1";
    if(sealedQuery&&(selected.graphPolicy==="current"||selected.graphPolicy===undefined&&!(command==="show"&&subject==="project"))&&process.env.SEMIO_BUILD_REUSE_GRAPH!=="true"&&(await import("../../🕸️graph/📍️pin/🟦️.ts")).boundGenerationPinV1()===undefined){await runBuildGraphQueryV1(root,resolved.args,invocation,phaseControl,"current",sealedProject);return;}
    await ensureTaskDependenciesV1(root,phaseControl,{capabilities,selected,resolved,original,ancestor,invocation,previous});
    if(process.platform==="darwin"&&(await import("../../🧰️tool-setup/🎯️role-scope/🟦️.ts")).isCompilerLaneDemandV1(resolved.args))await(await import("../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🛠️setup.ts")).ensureDarwinCompilerLaneV1(invocation,phaseControl);
    if(command==="remote-execution"){
      const {runRemoteExecutionCommandV1}=await import("../../🌐️remote-execution/⌨️command/🟦️.ts");
      const entry=join(import.meta.dirname,"🌐️remote-execution","🏃️entry","🟦️.ts");
      const spawnWorker=(args:readonly string[],environment:Readonly<Record<string,string>>)=>{
        const child=runtimeSpawnV1([...raiseRemoteCacheFileLimitCommandV1([process.execPath,entry,...args])],{cwd:root,env:{...process.env,...environment},stdin:"ignore",stdout:"inherit",stderr:"inherit"});
        return {exited:child.exited,stop:async()=>{child.kill("SIGTERM");await Promise.race([child.exited,runtimeSleepV1(COMMAND_RUNTIME_LIMITS_V1.serverStopGraceMilliseconds).then(()=>{child.kill("SIGKILL");})]);}};
      };
      const outcome=await runRemoteExecutionCommandV1(resolved.args.slice(1),{root,environment:process.env,signal:phaseControl.signal,progress:async stage=>{checkResourceLeaseControl(phaseControl);await advanceScriptInvocation(invocation,"build:"+stage,"running");},write:writeResultLineV1,spawnWorker});
      if(outcome.result!==undefined)writeResultLineV1(JSON.stringify(outcome.result,null,2));
      if(outcome.exitCode!==0)process.exitCode=outcome.exitCode;
      return;
    }
    if(command==="tools"&&resolved.args[1]==="verify"){
      const custody=process.env.SEMIO_PRINT_VERIFY_CUSTODY;
      if(custody!==undefined){
        if(resolved.args.length!==3||resolved.args[2]!=="tectonic")throw Error("Exact Print verification scope required");
        const{runTectonicCustodyIssuerV1}=await import("../../../../../../📓️print/🔨️modules/🖨️tectonic-template-compilation/🔧️toolchain/🟦️.ts");
        await runTectonicCustodyIssuerV1(root,invocation,phaseControl,custody);
        return;
      }
      const{runToolsVerifyV1}=await import("../../🧰️tool-setup/⌨️command/🟦️.ts");
      process.exitCode=await runToolsVerifyV1(root,phaseControl,resolved.args.slice(2));
      return;
    }
    let role:string|undefined;
    const preparing=command==="tools"&&resolved.args[1]==="setup"&&resolved.args[2]==="all";
    const prepare=preparing?(await import("../../🧰️tool-setup/📈️step-progress/🟦️.ts")).watchDependencyPreparationV1(phaseControl):undefined;
    const runPreparation=prepare===undefined?async<T>(body:(control:ResourceLeaseControl)=>Promise<T>)=>body(phaseControl):prepare.run;
    try{await runPreparation(async phaseControl=>{
    if(preparing){
      role=(await import("../../🧰️tool-setup/🎯️role-scope/🟦️.ts")).parseToolsSetupAllV1(resolved.args).role;
      if(process.platform==="darwin"){
        await (await import("../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🛠️setup.ts")).rebirthUndersizedDarwinCompilerChildV1(invocation,phaseControl);
        await (await import("../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🛠️setup.ts")).provisionDarwinCompilerSubstrateV1(invocation,phaseControl);
        await (await import("../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🟦️.ts")).retireFoldSafeOriginalCompilerV1(root,invocation,phaseControl);
        await (await import("../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🟦️.ts")).retireOrphanedOriginalCompilerV1(root,phaseControl);
      }
      await (await import("../../🧰️tool-setup/🧷️store-stamp/🟦️.ts")).setupDependencyStoreSealedV1(invocation,phaseControl,root);
    }
    const {withRepositoryCacheStoreV1}=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts");
    profileMarkV1("dependencies.opening");await withRepositoryCacheStoreV1(root,"dependencies",parent,phaseControl,async(_dependencies,phaseControl)=>{profileMarkV1("dependencies.opened");prepare?.finish();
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
    if(!(await import("../../🧭️selection/🟦️.ts")).repositoryTaskPlanOnlyV1(selected.tool,resolved.args))await maintainTaskStoresV1(root,invocation,phaseControl);
    if(command==="graph"||command==="show"){await runBuildGraphQueryV1(root,resolved.args,invocation,phaseControl,selected.graphPolicy);return;}
    if(!(await import("../🧭️selection/🟦️.ts")).repositoryCommandReadsGraphV1(resolved.args)&&process.env.SEMIO_BUILD_REUSE_GRAPH!=="true"&&process.env.SEMIO_BUILD_PLAN_REPLY===undefined)throw(await import("../../📖️texts/🟦️.ts")).refuseBuildV1("unsupported","native.required",{command});
    await runTaskGraphV1(root,args,parent,phaseControl,{capabilities,selected,resolved,original,ancestor,invocation,previous});

    });});}finally{prepare?.finish();}
    const{publishProcessMatrixReadinessAdvisoryV1}=await import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️process-matrix/🚦️readiness/🏠️local.ts");
    await publishProcessMatrixReadinessAdvisoryV1(root,invocation,phaseControl,process.env,(process.exitCode??0)===0);
  });}
/** ⚙️ Executes the existing graph and tool command body inside its captured runtime kernel. */
export async function runCapturedBuildSourceV1(args:readonly string[],proof:CapturedBuildCommandProofV1):Promise<void>{
 if(answerKernelCheckV1(args,proof))return;
 if(args[0]===retainedRustTransport.role){
  if(args.length!==1)throw Error("Exact sealed retained Rust worker role required");
  const [{requireCapturedBuildCommandV1},{runRetainedRustWorkerStdinV1},{sealedWorkspaceRootV1},{requireRetainedRustWorkerPartitionV1}]=await Promise.all([
   import("../../📥️source/🔏️closure/🚪️command/🟦️.ts"),import("../../🦀️test-rust/📸️retained/👷️worker/📜️script.ts"),
   import("../../🏛️sealed/🏠️workspace/🟦️.ts"),import("../../🦀️test-rust/📸️retained/🚚️transport/🧊️partition.ts"),
  ]);
  requireCapturedBuildCommandV1(proof,import.meta.semioCapturedImplementationIdentity,import.meta.semioCapturedLoaderIdentity);
  const workspace=sealedWorkspaceRootV1(proof.root,process.env);
  requireRetainedRustWorkerPartitionV1(workspace,process.env,proof.sha256);
  const receipt=await runRetainedRustWorkerStdinV1(workspace,proof.sha256);
  proof.recheck();
  writeResultLineV1(JSON.stringify(receipt));
  return;
 }
 await runCapturedRepositoryKernelV1(args,proof,import.meta.semioCapturedImplementationIdentity,import.meta.semioCapturedLoaderIdentity,runAdmittedBuildInvocationV1);
}
