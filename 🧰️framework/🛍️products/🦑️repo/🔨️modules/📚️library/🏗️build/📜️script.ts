#!/usr/bin/env repo
import {runOwnedBuildInvocationV1} from "./⌨️command/🏃️invocation/🟦️.ts";
import{repositoryCommandKernelV1}from"./⌨️command/🧭️selection/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLease,type ResourceLeaseControl} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{createIssuedResourceControlV1,requireIssuedResourceControlInvocationV1,withRequestedIssuedResourceControlV1,scriptResourceProcessEnvironmentV1}from"../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { join, resolve, dirname,relative } from "node:path";
import {profileMarkV1,profilePhaseV1} from "./⏱️profile/🟨️.mjs";
import {createBuildBootstrapCapabilitiesV1} from "./📥️caller/📤️child/🟦️.ts";
import {issueRepositoryScriptProvidersV1} from "../🏃️process/🔌️providers/🟦️.ts";
import { readScriptPolicy,Script, ScriptRouter, findWorkspaceRoot, scriptInvocationBudget, scriptInvocationEnvironment,checkScriptInvocation,advanceScriptInvocation } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { receiveScriptProcessInvocation } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runScriptMain } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runOwnedCommand } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { readBuildMode } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { runBuildWithRestartV1 } from "./🚪️door/🔄️restart/🟦️.ts";
import { buildBudgetMs } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";

import bazelTestSchema from "./🔧️tools/🏗️bazel/🧪️tests/🧬️schema/📋️dispatch.json" with { type: "json" };
import {compileJsonSchemaSubset} from "../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { guardStandardStreamsV1, isMainModuleV1 } from "../../../../../🔨️modules/⚙️runtime/🏁️main/🟦️.ts";
import {installOutputContractV1,machineOutputV1,writeResultLineV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import { refuseBuildV1 } from "./📖️texts/🟦️.ts";
let bazelTestContractV1:ReturnType<typeof compileJsonSchemaSubset>|undefined;
const bazelTestContract=()=>bazelTestContractV1??=compileJsonSchemaSubset(bazelTestSchema);
profileMarkV1("boot.loaded");

/** 🧪️ Selects closed independently bounded Bazel contracts without replacing their Original. */
export function bazelTestCommandsV1(arguments_:readonly string[]):readonly Readonly<{phase:string|null;pattern:string;maximumMilliseconds:number}>[]{
 const phase=arguments_[0]??null;if(arguments_.length>1||bazelTestContract().validate({phase}).length)throw new Error("Expected test bazel [declared runtime phase]");const policy=bazelTestSchema.definitions.Policy.const,phases=phase===null?[null,...bazelTestSchema.definitions.Phase.enum]:[phase];return phases.map(phase=>({phase,pattern:phase===null?policy.sourcePattern:policy.runtimePrefix+phase+policy.runtimeSuffix,maximumMilliseconds:policy.maximumChildMilliseconds}));
}

/** 🏗️ Executes the workspace build slices that keep their TypeScript custody (`canvas fonts`, `storybook`, the empty selection); every target slice runs natively as `repo build` over `repo run`.
 * @see 🦀️.rs */
export class BuildScript extends Script {
  async run(segments: string[]): Promise<void> {
    const mode = readBuildMode(process.env.SEMIO_BUILD_MODE), slice = segments[0];
    if (!slice) {
      console.log(`[build] Completed the ${mode} workspace build graph.`);
      return;
    }
    if (slice === "canvas") {
      if (segments.length !== 2 || segments[1] !== "fonts") throw new Error("Expected build canvas fonts");
      const cwd = join(this.repoRoot, "🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust");
      const { repositoryProcessOwnerContextV1 } = await import("../🏃️process/📋️context/🔣️policy/🟦️.ts");
      const { repositoryCargoArtifactBuildPolicyV1 } = await import("../⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts");
      const { prepareCargoWorkspaceInvocation } = await import("../🗂️workspaces/🦀️cargo/🟦️.ts");
      const {repositoryCargoPreparationStorageV1}=await import("../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts");
      const { devToolingEnv } = await import("../🏃️process/🌿️environment/🟦️.ts");
      await prepareCargoWorkspaceInvocation(repositoryCargoPreparationStorageV1(this.originalRoot, this.implementationRoot), this.repoRoot, ["build", "--manifest-path", join(cwd, "Cargo.toml")], this.repoRoot, scriptInvocationEnvironment(this.invocation,process.env),scriptCompilerAdmissionControlV1(this.invocation,"cargo:font-preparation",buildBudgetMs()));
      const env = devToolingEnv({ SEMIO_PROCESS_OWNER_CONTEXT: JSON.stringify(repositoryProcessOwnerContextV1(cwd)), SEMIO_CARGO_ARTIFACT_POLICY: JSON.stringify(repositoryCargoArtifactBuildPolicyV1(cwd, this.repoRoot)) });
      await runOwnedCommand(process.execPath, [join(cwd, "📜️script.ts"), "build"], cwd, "canvas-font-assets:build", scriptInvocationBudget(this.invocation, buildBudgetMs()), { env, signal: this.invocation.control.signal });
      return;
    }
    if (slice === "storybook") {
      if(segments.length!==1)throw new Error("Storybook build accepts only its declared intent");const {buildRepositoryStorybookV1}=await import("./📖️storybook/🏃️execution/🟦️.ts");await buildRepositoryStorybookV1(this.repoRoot,mode,this.invocation);return;
    }
    throw new Error(`Unknown build slice: ${slice}`);
  }
}

/** 📜️ Runs the independently bundled workspace build ownership contract. */
class TestScript extends Script {
  async run(args: string[]): Promise<void> {
    if(args.length===1&&args[0]==="graph-memory"){
      const root=this.repoRoot,original=this.invocation,initial=createIssuedResourceControlV1(original,"build:graph-memory",120000),{repoTestArtifactEnvironment}=await import("../🏃️process/🌿️environment/🧪️test-output/🟦️.ts"),artifacts=repoTestArtifactEnvironment(root,"graph-memory"),environment={...process.env,...artifacts,SEMIO_TEST_ARTIFACT_DIR:process.env.SEMIO_TEST_ARTIFACT_DIR??artifacts.SEMIO_TEST_ARTIFACT_DIR},sources=["🧠️memory/🧪️tests/🟦️.ts","🧠️memory/🧪️tests/🎫️reservation/🟦️.ts","🧠️memory/🧪️tests/🍎️available/🟦️.ts","🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🧪️tests/🟦️.ts"];
      await withRequestedIssuedResourceControlV1(initial,120000,phase=>runOwnedCommand(process.execPath,["test",...sources.map(path=>resolve(import.meta.dirname,path))],root,"build:graph-memory",0,{deadline:phase,control:phase,signal:phase.signal,env:scriptResourceProcessEnvironmentV1(phase,environment),onProgress:()=>advanceScriptInvocation(original,"build:graph-memory","running")}));return;
    }
    if(args.length===1&&args[0]==="dependency-readmission"){
      const root=this.repoRoot,original=this.invocation,initial=createIssuedResourceControlV1(original,"build:dependency-readmission",120000),{repoTestArtifactEnvironment}=await import("../🏃️process/🌿️environment/🧪️test-output/🟦️.ts"),artifacts=repoTestArtifactEnvironment(root,"dependency-readmission"),environment={...process.env,...artifacts,SEMIO_TEST_ARTIFACT_DIR:process.env.SEMIO_TEST_ARTIFACT_DIR??artifacts.SEMIO_TEST_ARTIFACT_DIR},base=resolve(import.meta.dirname,"📥️source/🔏️closure/🔁️dependencies/🧪️tests");
      await withRequestedIssuedResourceControlV1(initial,120000,phase=>runOwnedCommand(process.execPath,["test",resolve(base,"🟦️.ts"),resolve(base,"📥️process/🟦️.ts"),resolve(import.meta.dirname,"🧷️format-stamps/🔄️reexec/🧪️tests/🟦️.ts")],root,"build:dependency-readmission",0,{deadline:phase,control:phase,signal:phase.signal,env:scriptResourceProcessEnvironmentV1(phase,environment),onProgress:()=>advanceScriptInvocation(original,"build:dependency-readmission","running")}));return;
    }
    if(args[0]==="bazel"){
      const original=this.invocation,root=this.repoRoot,environment=Object.freeze({...process.env}),initial=createIssuedResourceControlV1(original,"build:bazel",0),commands=bazelTestCommandsV1(args.slice(1)),{repoTestArtifactEnvironment}=await import("../🏃️process/🌿️environment/🧪️test-output/🟦️.ts"),source=resolve(import.meta.dirname,"🔧️tools/🏗️bazel/🧪️tests/🟦️.ts");
      for(const command of commands){
        const label="build:bazel:"+(command.phase??"source-parity");await advanceScriptInvocation(original,label,"running");
        await withRequestedIssuedResourceControlV1(initial,command.maximumMilliseconds,async phase=>{const progress=async()=>{checkResourceLeaseControl(phase);await advanceScriptInvocation(original,label,"running");checkResourceLeaseControl(phase);};checkResourceLeaseControl(phase);await runOwnedCommand(process.execPath,["test",source,"--test-name-pattern",command.pattern],root,label,0,{deadline:phase,env:scriptResourceProcessEnvironmentV1(phase,{...environment,...repoTestArtifactEnvironment(root,"build-bazel"),SEMIO_WORKSPACE_ROOT:root,SEMIO_BAZEL_INTEGRATION:"1",SEMIO_BAZEL_FIXTURE_PHASE:command.phase??undefined}),signal:phase.signal,onProgress:progress});checkResourceLeaseControl(phase);});
        await advanceScriptInvocation(original,label,"complete");
      }
      return;
    }
    if (args.length === 1 && ["bazel-bootstrap", "runtime-build-producer"].includes(args[0]!)) {
      const { repoTestArtifactEnvironment } = await import("../🏃️process/🌿️environment/🧪️test-output/🟦️.ts");
      const source = args[0] === "runtime-build-producer" ? resolve(import.meta.dirname, "../🔍️discovery/🕸️runtime/🧪️tests/🏗️build-producer/🟦️.ts") : resolve(import.meta.dirname, "../⚡️caching/🚀️bootstrap/🛠️tools/🏗️bazel/🧪️tests/🟦️.ts");
      const env = { ...process.env, ...repoTestArtifactEnvironment(this.repoRoot, `build-${args[0]}`) };
      await runOwnedCommand(process.execPath, ["test", source], this.repoRoot, `build:${args[0]}:contract`, scriptInvocationBudget(this.invocation, 300_000), { env, signal: this.invocation.control.signal });
      return;
    }
    if (args.length) throw new Error("Workspace build tests accept no arguments");
    const{runWorkspaceBuildTestsV1}=await import("./🗂️suites/🌐️workspace/🟦️.ts");await runWorkspaceBuildTestsV1(this.invocation,this.repoRoot);
  }
}


/** 🧭️ Routes the repository's portable build commands to the selected implementation. */
export class RepoScript extends Script {
  async run(args:string[]):Promise<void> {
    const {cadPreGraphDependencyOwnerV1}=await import("./🧭️invocation/📦️cad-dependencies/🟦️.ts"),dependencyOwner=cadPreGraphDependencyOwnerV1(args,process.env.HUB_CAD_ROOT_E2E==="1");
    if(dependencyOwner){const {prepareJavascriptDependencies}=await import("../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts"),{withGrowableJavascriptDependencyStorageV1}=await import("../⚡️caching/🚀️bootstrap/📦️dependencies/🪴️image-growth/🌿️storage/🟦️.ts"),control=createIssuedResourceControlV1(this.invocation,"hub:pregraph-dependencies",0);await withGrowableJavascriptDependencyStorageV1(this.repoRoot,this.invocation,control,(store,actual)=>prepareJavascriptDependencies("sync",this.repoRoot,store,actual,{kind:"scopes",owners:[dependencyOwner]}));}
    const {runRepoInvocationV1}=await import("./🧭️invocation/🏃️run/🟦️.ts");
    await runRepoInvocationV1({root:this.repoRoot,args,signal:this.invocation.control.signal,execute:async(verifiedPlanBytes,phase)=>{
      const {admitPlannedTaskExecutionV1}=await import("./🧭️invocation/🏃️run/🎫️admission/🟦️.ts");
      const control=createIssuedResourceControlV1(this.invocation,"repository:command",0);
      await admitPlannedTaskExecutionV1(this.repoRoot,control,phase?.needsDependencies);
      if(phase?.residentInputs){
        const {source,hash,size,target}=phase.residentInputs;
        const {nativeResidentTaskInputsV1}=await import("./🕸️graph/🔍️projection/📡️worker/🟦️.ts");
        const document=await nativeResidentTaskInputsV1(this.repoRoot,source,{hash,size},target,this.invocation,control);
        if(document!==undefined){
          checkResourceLeaseControl(control);
          profileMarkV1("inputs.resident-slice.served");
          console.log(document);
          return;
        }
      }
      await runOwnedBuildInvocationV1(this.repoRoot,args,this.invocation,control,verifiedPlanBytes,phase?.verifiedTaskExecution,this.originalRoot);
    }});
  }
}

/** 🌳️ Preserves caller cancellation and deadline while selecting configured build resources. */



/** 🏛️ Returns the single authored ordinary policy used before a fresh build CLI birth. */
export function readDefaultBuildCliPolicyV1(environment:Readonly<Record<string,string|undefined>>={}){return readScriptPolicy(Object.freeze({version:1,owner:"repository:build",maximumElapsedMilliseconds:buildBudgetMs(environment)}));}

/** 🚪️ Admits the original authored CLI policy and resources before any backend or installed application launch. */
export async function runBuildCliV1(root:string,typed:readonly string[],environment:NodeJS.ProcessEnv=process.env,held?:import("../🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🟦️.ts").HeldRuntimeBootstrapV1):Promise<void> {
  const heldScope=held===undefined?undefined:(await import("../🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🟦️.ts")).requireHeldRuntimeExecTokenV1(held,root,typed);
  const{normalizeBuildOptionsV1}=await import("./⚙️operations/🔤️options/🟦️.ts"),{resolveBuildCliLanguageV1}=await import("./⚙️operations/📖️help/🟦️.ts"),args=normalizeBuildOptionsV1(typed);
  const chosen=resolveBuildCliLanguageV1(args,environment);
  if(environment===process.env)process.env.SEMIO_LANGUAGE=chosen;
  const prefix=args[0]==="repo"||args[0]==="build"?1:0;
  const{parseBuildInvocationV1}=await import("./🧭️invocation/🟦️.ts"),diagnostic=parseBuildInvocationV1(args.slice(prefix),environment).args,diagnosticEnvironment={...environment,SEMIO_LANGUAGE:chosen};
  if(diagnostic[0]==="leases"){const{buildInvocationRequestsHelpV1}=await import("./🧭️invocation/🟦️.ts");if(buildInvocationRequestsHelpV1(diagnostic)){const{buildHelpForArgumentsV1}=await import("./⚙️operations/📖️help/🟦️.ts");writeResultLineV1(buildHelpForArgumentsV1(diagnostic,diagnosticEnvironment));return;}const{runLeasesCliV1}=await import("./🔒️leases/⌨️command/🟦️.ts");process.exitCode=await runLeasesCliV1(root,diagnostic.slice(1),diagnosticEnvironment);return;}
  if(diagnostic[0]==="capacity"){const{buildInvocationRequestsHelpV1}=await import("./🧭️invocation/🟦️.ts");if(buildInvocationRequestsHelpV1(diagnostic)){const{buildHelpForArgumentsV1}=await import("./⚙️operations/📖️help/🟦️.ts");writeResultLineV1(buildHelpForArgumentsV1(diagnostic,diagnosticEnvironment));return;}const{runCapacityCommandV1}=await import("./🌡️host-capacity/⌨️command/🟦️.ts");process.exitCode=await runCapacityCommandV1(diagnostic.slice(1),{environment:diagnosticEnvironment,write:writeResultLineV1});return;}
  if(diagnostic[0]==="session"){const{buildInvocationRequestsHelpV1}=await import("./🧭️invocation/🟦️.ts");if(buildInvocationRequestsHelpV1(diagnostic)){const{buildHelpForArgumentsV1}=await import("./⚙️operations/📖️help/🟦️.ts");writeResultLineV1(buildHelpForArgumentsV1(diagnostic,diagnosticEnvironment));return;}const{runSessionCommandV1}=await import("./🪪️agent-sessions/⌨️command/🟦️.ts");process.exitCode=await runSessionCommandV1(root,diagnostic.slice(1),{environment:diagnosticEnvironment,write:writeResultLineV1});return;}
  if(diagnostic[0]==="claim"){const{buildInvocationRequestsHelpV1}=await import("./🧭️invocation/🟦️.ts");if(buildInvocationRequestsHelpV1(diagnostic)){const{buildHelpForArgumentsV1}=await import("./⚙️operations/📖️help/🟦️.ts");writeResultLineV1(buildHelpForArgumentsV1(diagnostic,diagnosticEnvironment));return;}const{runClaimCommandV1}=await import("./🏷️claims/⌨️command/🟦️.ts");process.exitCode=await runClaimCommandV1(root,diagnostic.slice(1),{environment:diagnosticEnvironment,write:writeResultLineV1});return;}
  if(diagnostic[0]==="serve"){const{buildInvocationRequestsHelpV1}=await import("./🧭️invocation/🟦️.ts");if(buildInvocationRequestsHelpV1(diagnostic)){const{buildHelpForArgumentsV1}=await import("./⚙️operations/📖️help/🟦️.ts");writeResultLineV1(buildHelpForArgumentsV1(diagnostic,diagnosticEnvironment));return;}const{runServeCommandV1}=await import("./🛰️serve/⌨️command/🟦️.ts");process.exitCode=await runServeCommandV1(root,diagnostic.slice(1),{environment:diagnosticEnvironment,write:writeResultLineV1,progress:line=>{process.stderr.write(line+"\n");}});return;}
  {const{buildInvocationRequestsHelpV1}=await import("./🧭️invocation/🟦️.ts");if(buildInvocationRequestsHelpV1(diagnostic)&&diagnostic[0]!=="tools"){const{buildHelpForArgumentsV1}=await import("./⚙️operations/📖️help/🟦️.ts");writeResultLineV1(buildHelpForArgumentsV1(diagnostic,diagnosticEnvironment));return;}}
  let graphAdmission:ResourceLease|undefined;
  if(environment.SEMIO_CACHE_BACKGROUND==="1"&&diagnostic[0]==="cache"){
    const{backgroundGraphCollectorInvocationV1,tryAcquireGraphCollectorAdmissionV1}=await import("./🧹️cache-gc/🚀️launch/🟦️.ts");
    if(backgroundGraphCollectorInvocationV1(diagnostic,environment)){
      const{repositoryLeaseDirectoryV1}=await import("../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts");
      graphAdmission=await tryAcquireGraphCollectorAdmissionV1(repositoryLeaseDirectoryV1(root),root);
      if(!graphAdmission){
        const{cacheTextV1}=await import("../⚡️caching/💾️storage/🧾️ledger/🟦️.ts");
        const{resolveLanguageV1}=await import("../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts");
        const{CATALOG_LANGUAGES_V1}=await import("../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts");
        writeResultLineV1(cacheTextV1(resolveLanguageV1(CATALOG_LANGUAGES_V1,args,environment).language,"gc.graph.running"));
        return;
      }
    }
  }
  try{
    const{reclaimFullDiskFirstV1}=await import("./🗄️cas/🆘️full-disk/🟦️.ts");await reclaimFullDiskFirstV1(diagnostic,{workspace:root,environment,write:line=>{process.stderr.write(line+"\n");}});
    const{attachAgentSessionV1}=await import("./🪪️agent-sessions/🟦️.ts");attachAgentSessionV1(root,environment);
    if(diagnostic[0]==="tools"&&["exec","list"].includes(diagnostic[1]??"")){const{buildInvocationRequestsHelpV1}=await import("./🧭️invocation/🟦️.ts");if(buildInvocationRequestsHelpV1(diagnostic)){const{buildHelpForArgumentsV1}=await import("./⚙️operations/📖️help/🟦️.ts");writeResultLineV1(buildHelpForArgumentsV1(diagnostic,diagnosticEnvironment));return;}const{requiresNativeToolchainScopeV1,runToolsCommandV1}=await import("./🧰️tool-registry/⌨️command/🟦️.ts");if(!requiresNativeToolchainScopeV1(diagnostic.slice(1),process.platform)){process.exitCode=await runToolsCommandV1(diagnostic.slice(1),{environment,write:writeResultLineV1,root});return;}}
    const{withBuildCapacityV1}=await profilePhaseV1("door.load",()=>import("./🌡️host-capacity/🟦️.ts"));
    const{withImplementationPinV1}=await import("./📥️inputs/🔏️revision/🟨️.mjs");
    const plannedByService=await(async()=>{try{return(await(await import("./🧭️invocation/🛰️plan/🟦️.ts")).invocationPlanRequestV1(root,args.slice(prefix),environment))!==undefined;}catch{return false;}})();
    const{withIdleCollectorAdmissionV1}=await import("./🧹️cache-gc/🛌️idle/🔒️single/🟦️.ts");
    const{isBuildCapacityJoinedV1,reportBuildCapacityJoinedV1}=await import("./🌡️host-capacity/🟦️.ts");await withIdleCollectorAdmissionV1(diagnostic,async options=>{const outcome=await profilePhaseV1("door.capacity",()=>withBuildCapacityV1(args.slice(prefix),environment,async granted=>{(await import("./🕸️graph/🧮️derived-nodes/🧩️closure-kinds/🟨️.mjs")).useCapacityGrantV1(()=>({handle:granted.handle,limit:granted.limit}));return profilePhaseV1("door.admitted",()=>withImplementationPinV1(()=>runAdmittedBuildCliV1(root,[...args.slice(0,prefix),...granted.args],environment,granted.signal,held===undefined||heldScope===undefined?undefined:{token:held,argv:typed,...heldScope})));},{plannedByService,repositoryRoot:root,...options,...graphAdmission===undefined?{}:{background:true}}));if(isBuildCapacityJoinedV1(outcome))process.exitCode=reportBuildCapacityJoinedV1(outcome,line=>{process.stderr.write(line+"\n");});},writeResultLineV1);
  }finally{graphAdmission?.release();}
}

/** 🌡️ Creates the original script envelope and runs the CLI once the machine has admitted the invocation, so its budget starts with the grant and not with the queue. */
async function runAdmittedBuildCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,signal?:AbortSignal,held?:Readonly<{token:import("../🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🟦️.ts").HeldRuntimeBootstrapV1;argv:readonly string[];origin:string;executionRoot:string;bound:boolean}>):Promise<void> {
  issueRepositoryScriptProvidersV1(environment);
  const {createScriptProcessEnvelope,readScriptProcessEnvelope,readScriptPolicy,withScriptProcessEnvelope,withScriptInvocationSignalV1,withScriptInvocationCapacityV1,SCRIPT_PROCESS_INVOCATION_ENV}=await import("../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
  const wire=environment[SCRIPT_PROCESS_INVOCATION_ENV];
  const incoming=wire===undefined?undefined:readScriptProcessEnvelope(JSON.parse(wire),Date.now());
  const policy=environment.SEMIO_SCRIPT_POLICY===undefined?incoming?.policy??readDefaultBuildCliPolicyV1(environment):readScriptPolicy(JSON.parse(environment.SEMIO_SCRIPT_POLICY));
  if(incoming&&(incoming.policy.owner!==policy.owner||incoming.policy.version!==policy.version||incoming.policy.maximumElapsedMilliseconds!==policy.maximumElapsedMilliseconds))throw refuseBuildV1("failed","build.original-build-policy-changed-across-handoff");
  if(held&&incoming)throw Error("Fresh held repository exec required");
  const fresh=incoming?.capabilities??await profilePhaseV1("door.capabilities",()=>createBuildBootstrapCapabilitiesV1(root,args,environment)),capabilities=held?{...fresh,codeRoot:held.executionRoot}:fresh,envelope=incoming??createScriptProcessEnvelope(policy,capabilities,Date.now());
  await withScriptProcessEnvelope(envelope,original=>{const run=(invocation:typeof original)=>profilePhaseV1("door.script",()=>runScriptMain(new ScriptRouter(held?.executionRoot??root,held?.executionRoot??root).register("repo",RepoScript).register("build",BuildScript).register("test",TestScript),{invocation,argv:[...args]}));const dispatch=(invocation:typeof original)=>held?withScriptInvocationCapacityV1(invocation,Object.fromEntries(Object.entries(environment).filter((entry):entry is [string,string]=>typeof entry[1]==="string")),()=>import("../🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🟦️.ts").then(owner=>owner.withHeldRuntimeBootstrapInvocationV1(held.token,invocation,async()=>{if(!held.bound)return owner.withHeldRuntimeBoundCloneV1(invocation,createIssuedResourceControlV1(invocation,"build:runtime-overlay",0),held.executionRoot,held.origin,held.argv);const {stageHeldExecInputsV1}=await import("./⌨️command/🏃️task/📥️exec-input/🟦️.ts");await stageHeldExecInputsV1(invocation,createIssuedResourceControlV1(invocation,"build:exec-input",0));return run(invocation);}))) :run(invocation);return signal?withScriptInvocationSignalV1(original,signal,dispatch):dispatch(original);});
}


/** ♻️ Runs the command line of one process as the unit a fresh process can run again: this process is one invocation unless it is the resident service, which runs invocations side by side and never opts in (so the pin of an admitted run covers the modules it loads), and when it yields because a declared format stamp moved, its loaded implementation was edited, a module was half edited or a concurrent edit escaped every layer, the outermost command starts again with the current implementation and a new snapshot, as often as the stamp table bounds it; a nested command only passes the exit code on. Every entry point of the command line, the door included, runs through here. */
export async function runBuildCliWithRestartV1(root:string,argv:readonly string[],environment:NodeJS.ProcessEnv=process.env):Promise<void> {
  await runBuildWithRestartV1(()=>runBuildCliV1(root,argv,environment),argv,environment);
}

/** 🔨️ The command line entry that installs the output contract first. */
export async function runBuildMainV1(root:string,argv:readonly string[],environment:NodeJS.ProcessEnv=process.env):Promise<void> {
  guardStandardStreamsV1();
  installOutputContractV1(argv);
  await runBuildCliWithRestartV1(root,argv,environment);
}

if(isMainModuleV1(import.meta.url)){profileMarkV1("boot.main");await profilePhaseV1("cli.run",()=>runBuildMainV1(findWorkspaceRoot(import.meta.dirname),process.argv.slice(2)).catch(async error=>{const{reportBoundaryErrorV1}=await import("../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📣️progress/🟦️.ts");reportBoundaryErrorV1(error);}));}
