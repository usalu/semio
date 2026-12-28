import {readFileSync,rmSync} from "node:fs";
import {releaseKilledTestImagesV1} from "../../🚉️land/🎭️stage-run/💿️images/🟦️.ts";
import {randomBytes} from "node:crypto";
import {homedir,tmpdir} from "node:os";
import {dirname,relative,resolve,sep} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import reinstall from "../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json" with {type:"json"};
import {MACHINE_STATE_PROTOCOL_V1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,withScriptInvocationSignalV1,advanceScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {processTestCheckoutV1,runProcessTestSuiteV1,withProcessTestOutputV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🏃️run/🟦️.ts";
import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import type {ProcessTestSuiteV1,ProcessTestTableV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🟦️.ts";
import {suiteNativeBinderV1} from "../../🗂️suites/🦀️native/🟦️.ts";
import {processTestSuiteLaunchesV1,processTestSuiteNativeLaunchesV1,processTestSuiteRunBudgetV1,processTestSuiteToolsV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🟦️.ts";
import {testFileProgramReportedV1} from "../🩺️program-end/🟦️.ts";
import {testFileOriginalBudgetMs} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import {describeClampedBudgetV1,isTestLevel,stretchedBudgetV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import {issueRepositoryScriptProvidersV1} from "../../../🏃️process/🔌️providers/🟦️.ts";
import {genuineBirthLaunchersV1} from "../../../🧪️testing/🌱️genuine-birth/🚀️launchers/🟦️.ts";
import {createBuildBootstrapCapabilitiesV1} from "../../📥️caller/📤️child/🟦️.ts";
import {repoTestArtifactEnvironment} from "../../../🏃️process/🌿️environment/🧪️test-output/🟦️.ts";
import {workspaceTestPythonEnvironmentV1} from "../../🗂️suites/🐍️python/🟦️.ts";
import {ensureTestFileNeedsV1,type TestFileNeedsPortsV1} from "../🧰️needs/🟦️.ts";
import {testFileCaseArgumentsV1,type TestFileLevelV1,readTestFileTablesV1,testFileNeedV1,testFileUnmetTextV1,testFileBunCountsV1,testFileVitestCountsV1,testFileCaseCountsV1,testFileRanNothingV1,testFileOracleArgumentsV1,testFileEnvelopeArgumentsV1,testFileNarrowedSuiteV1,testFileResultV1,testFileTailV1,testFileProgramEndTextV1,type TestFilePolicyV1,type TestFileResultV1,type TestFileRouteV1,type TestFileRowV1} from "../🟦️.ts";
import {refuseTestFileV1,testFileTextV1,type TestFileLanguageV1} from "../📖️texts/🟦️.ts";
import {createTestFileCargoCountStreamV1} from "../🧭️runner/🟦️.ts";
import {CARGO_PREPARATION_CEILING_FACTOR_V1,cargoTestArgumentsV1,cargoTestDeadlineV1} from "./🦀️cargo-phases/🟦️.ts";
import {CARGO_PHASE_REQUEST_ENVIRONMENT_V1,runNativeCargoTestFileV1,type NativeCargoVerdictV1} from "./🦀️cargo-phases/native.ts";
import {nativeGoTestFileLaunchV1,runGoTestFileV1} from "./🐹️go/🟦️.ts";
import type {TestFileRemoteOutcomeV1,TestFileRemoteV1} from "../🌐️remote/🟦️.ts";
import {testFileRemoteGraceMsV1,testFileSettleWithinV1} from "../🌐️remote/⏳️grace/🟦️.ts";
import type {TestFileCapacityExpiredV1,TestFileCapacityV1} from "../🛂️capacity/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import {testFileRunningTestV1} from "../🧵️pool/🟦️.ts";

/** 🎛️ What a run touches besides the checkout: the clock, the notices, the policy, the suite tables and the host warden ensure (a local run holds a capacity grant of the `capacity` port for its whole child tree and waits for it at most `capacityWaitMs`, else the policy bound (`null`: without a bound, until admitted or cancelled, as a landing gate does), and a file that gets no grant in that time is reported not run (capacity), neither passed nor failed; so the warden never meets a tree without one, and each route makes sure the warden runs; `capacityQueuedSinceMs` is when the caller first queued, so the files of one gate keep their place in the line, and `capacitySignal` cancels a wait for a grant, which reports the file not run); tests replace them. */
export type TestFileRunPortsV1=Readonly<{toolRoot?:string;now?:()=>number;notice?:(line:string)=>void;policy?:TestFilePolicyV1;tables?:ReadonlyMap<string,ProcessTestTableV1>;ensureWarden?:()=>void;capacity?:TestFileCapacityV1;capacityWaitMs?:number|null;capacityQueuedSinceMs?:number;capacitySignal?:AbortSignal;remote?:TestFileRemoteV1;needs?:TestFileNeedsPortsV1;schedule?:typeof import("../../🧭️invocation/🗓️schedule/🟦️.ts").runScheduledInvocationV1;runSelection?:typeof runSelectionV1;bootstrap?:typeof createBuildBootstrapCapabilitiesV1;cargoFingerprint?:(...input:Parameters<typeof import("../../🧭️invocation/🗓️schedule/🦀️fingerprint/🟦️.ts").cargoFingerprintInWorkerV1>)=>string|Promise<string>;provisionalCargoReceipt?:(file:string,receipt:import("../🧾️provisional/📮️transport/🟦️.ts").CargoReceiptReplyV1)=>Promise<void>}>;

const ensureWardenV1=():void=>{void import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts").then(module=>module.ensureHostWardenV1()).catch(()=>undefined);};

function testFileSuiteBuildLaunchV1(mode:TestFileRouteV1["mode"],suite?:Pick<ProcessTestSuiteV1,"launches">){
 return mode==="suite"?suite?.launches?.find(launch=>launch.command==="run"):undefined;
}

/** 🧼️ Keeps physical machine state for declared repository builds while removing runner-owned result channels. */
export function testFileChildEnvironmentV1(environment:NodeJS.ProcessEnv,rules:TestFilePolicyV1=policy as TestFilePolicyV1,mode:TestFileRouteV1["mode"]="plain",suite?:Pick<ProcessTestSuiteV1,"launches">):NodeJS.ProcessEnv{
 const opensMachineState=mode==="cargo"||mode==="case"||testFileSuiteBuildLaunchV1(mode,suite)!==undefined;
 return Object.fromEntries(Object.entries(environment).filter(([name])=>name!=="SEMIO_CARGO_RECEIPT_REQUEST"&&name!==CARGO_PHASE_REQUEST_ENVIRONMENT_V1&&name!=="SEMIO_SNAPSHOT_TERMINAL_REQUEST"&&name!=="SEMIO_NATIVE_SOURCE_REQUEST"&&(!(rules.childScrub as readonly string[]).includes(name)||(opensMachineState&&name===MACHINE_STATE_PROTOCOL_V1.environment))));
}

const toolPolicy=policy as TestFilePolicyV1,posix=(path:string)=>path.split(sep).join("/");

/** 🦀️ Funds the Cargo compiler and test child from its own wall-time ceiling. */
export function fundTestFileRouteV1(mode:TestFileRouteV1["mode"],budgetMs:number,rules:TestFilePolicyV1,ratio?:number){
 const funded=stretchedBudgetV1(budgetMs,ratio);
 if(mode!=="cargo")return funded;
 const milliseconds=Math.min(funded.neededMilliseconds,rules.native.cargo.maximumFundedMs);
 return Object.freeze({milliseconds,neededMilliseconds:funded.neededMilliseconds,clamped:milliseconds<funded.neededMilliseconds});
}

function teeOutputV1(json:boolean,keep:number):{text:()=>string;cargoCounts:ReturnType<typeof createTestFileCargoCountStreamV1>["counts"];resetCargoCounts:()=>void;nativeCargoVerdict:(verdict:NativeCargoVerdictV1|undefined)=>void;stop:()=>void}{
 const out=process.stdout.write,err=process.stderr.write,stdout=out.bind(process.stdout),stderr=err.bind(process.stderr);
 let text="",counts=createTestFileCargoCountStreamV1();
 let verdict:NativeCargoVerdictV1|undefined;
 const take=(chunk:unknown)=>{const part=typeof chunk==="string"?chunk:Buffer.from(chunk as Uint8Array).toString("utf8");if(verdict===undefined)counts.write(part);text+=part;if(text.length>keep*2)text=text.slice(text.length-keep);};
 process.stdout.write=((chunk:unknown,...rest:unknown[])=>{take(chunk);return (json?stderr:stdout)(chunk as never,...(rest as never[]));}) as typeof process.stdout.write;
 process.stderr.write=((chunk:unknown,...rest:unknown[])=>{take(chunk);return stderr(chunk as never,...(rest as never[]));}) as typeof process.stderr.write;
 return {text:()=>text,cargoCounts:()=>verdict===undefined?counts.counts():verdict.counts??undefined,
  resetCargoCounts:()=>{if(verdict===undefined)counts=createTestFileCargoCountStreamV1();},
  nativeCargoVerdict:result=>{verdict=result;},stop:()=>{process.stdout.write=out;process.stderr.write=err;}};
}

export async function withCleanEnvironmentV1<T>(rules:TestFilePolicyV1,work:(environment:NodeJS.ProcessEnv)=>Promise<T>):Promise<T>{
 const names=[...rules.strip,...rules.scrub],saved=names.map(name=>[name,process.env[name]] as const);
 for(const name of names)delete process.env[name];
 try{return await work({[reinstall.optOut]:reinstall.optOutValue,...process.env,...rules.environment,SEMIO_BUILD_MODE:process.env.SEMIO_BUILD_MODE??rules.defaultBuildMode});}
 finally{for(const [name,value] of saved)if(value!==undefined)process.env[name]=value;}
}

/** 🧩️ The environment a provider of the policy supplies to the files below its root: the Cargo workspace tests get the repository's preparation custody storage, exactly the declaration the preparation launcher admits.
 * @see ../🧬️schema/🔣️.json */
export async function providedTestEnvironmentV1(provider:TestFilePolicyV1["providers"][number]["provider"],checkout:string):Promise<Readonly<Record<string,string>>>{
 if(provider==="cargo-preparation-storage")return{SEMIO_CARGO_PREPARATION_STORAGE:JSON.stringify((await import("../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts")).repositoryCargoPreparationStorageV1(checkout))};
 return{};
}

/** 🧩️ Runs a file the way its project script runs it, as a child of the admitted Script envelope with the environment its provider supplies and the artifact sandbox of the project's contract targets. */
async function runProvidedFileV1(provider:TestFilePolicyV1["providers"][number]["provider"],invocation:Parameters<typeof runProcessTestSuiteV1>[0]["invocation"],checkout:string,file:string,environment:NodeJS.ProcessEnv,budgetMs:number):Promise<void>{
 const {runRepositoryCommand}=await import("../../../🏃️process/🎛️owned-execution/🟦️.ts"),{repoTestArtifactEnvironment}=await import("../../../🏃️process/🌿️environment/🧪️test-output/🟦️.ts"),{runtimeExecutableV1}=await import("../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts"),{runtimeTestArgumentsV1}=await import("../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🚀️process/🟦️.ts");
 const {pinnedRustToolchainV1}=await import("../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/📌️pinned/🟦️.ts");
 await runRepositoryCommand(invocation,runtimeExecutableV1(),runtimeTestArgumentsV1([resolve(checkout,file)]),checkout,"test-file-"+provider,{version:1,maximumElapsedMilliseconds:budgetMs,output:{maximumBytes:134217728,maximumLines:65536}},{stdout:"stderr",env:{...repoTestArtifactEnvironment(checkout,"test-file-"+provider,environment),...pinnedRustToolchainV1(undefined,environment).environment,...await providedTestEnvironmentV1(provider,checkout)}});
}

/** 📄️ The text of a test file in the checkout, for the needs its source declares; `undefined` when it cannot be read (a missing file is refused by routing, never here). */
export function testFileSourceV1(root:string,file:string):string|undefined{try{return readFileSync(resolve(root,file),"utf8");}catch{return undefined;}}

/** 🧪️ The name of the project a Vitest route belongs to, read from its project file. */
export function testFileVitestProjectNameV1(root:string,route:TestFileRouteV1,rules:TestFilePolicyV1=toolPolicy):string{return (JSON.parse(readFileSync(resolve(root,route.vitestRoot!,rules.vitest.projectFile),"utf8")) as {name:string}).name;}

/** 🎚️ Selects the same effective test level for the Vitest policy and its child. */
export function testFileVitestEnvironmentV1(environment:NodeJS.ProcessEnv):NodeJS.ProcessEnv{return {...environment,SEMIO_TEST_LEVEL:isTestLevel(environment.SEMIO_TEST_LEVEL)?environment.SEMIO_TEST_LEVEL:"long"};}

/** 🧪️ Retains the selected level and issued budget when adding the owner tool environment. */
export function testFileVitestChildEnvironmentV1(effective:NodeJS.ProcessEnv,owner:NodeJS.ProcessEnv):NodeJS.ProcessEnv{return {...effective,...owner,SEMIO_TEST_LEVEL:effective.SEMIO_TEST_LEVEL,SEMIO_TEST_BUDGET_MS:effective.SEMIO_TEST_BUDGET_MS};}

/** 🧪️ Runs one file through the Vitest config its project declares: the project's own policy, its repository tool caches and its config environment, filtered to the file, under the signal of the admitted Script envelope; its standard output goes to the diagnostic stream, as a plain run's does, so a JSON result stays the only standard output.
 * @see ../🧪️vitest/🟦️.ts */
async function runVitestFileV1(invocation:Parameters<typeof runProcessTestSuiteV1>[0]["invocation"],checkout:string,route:TestFileRouteV1,environment:NodeJS.ProcessEnv):Promise<void>{
 const [{repositoryVitestPolicyV1},{vitestRunEnvironmentV1},{runVitestV1}]=await Promise.all([import("../../../🏃️process/📋️context/🔣️policy/🟦️.ts"),import("../../../🧪️testing/🧪️vitest/🟦️.ts"),import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧪️vitest/🟦️.ts")]);
 const effective=testFileVitestEnvironmentV1(environment),project=resolve(checkout,route.vitestRoot!),policy=repositoryVitestPolicyV1(project,effective);
 await runVitestV1(policy,[posix(relative(project,resolve(checkout,route.file)))],route.vitestConfig!,testFileVitestChildEnvironmentV1(effective,vitestRunEnvironmentV1(checkout,policy)),invocation.control.signal,{limitBytes:134217728,onChunk:chunk=>{process.stderr.write(chunk);}});
}

/** 🔮️ Runs one Python oracle as a child of the admitted Script envelope under the interpreter of the locked workspace environment that `repo dependencies ensure` synchronizes, found through the toolchain plan and never by path: with the check arguments its own usage declares, else bare, the exit code being the verdict.
 * @see ../🧬️schema/🔣️.json */
async function runOracleV1(invocation:Parameters<typeof runProcessTestSuiteV1>[0]["invocation"],checkout:string,file:string,environment:NodeJS.ProcessEnv,budgetMs:number,rules:TestFilePolicyV1):Promise<void>{
 const {provisionedPythonV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🧰️toolchains/🟦️.ts"),interpreter=provisionedPythonV1(checkout);
 if(interpreter===null)throw refuseTestFileV1("failed","run.oracle-environment",{file});
 const path=resolve(checkout,file),args=testFileOracleArgumentsV1(checkout,file,readFileSync(path,"utf8"),rules);
 const {runRepositoryCommand}=await import("../../../🏃️process/🎛️owned-execution/🟦️.ts"),{repoTestArtifactEnvironment}=await import("../../../🏃️process/🌿️environment/🧪️test-output/🟦️.ts");
 await runRepositoryCommand(invocation,interpreter,[path,...args],dirname(path),rules.oracle.route,{version:1,maximumElapsedMilliseconds:budgetMs,output:{maximumBytes:134217728,maximumLines:65536}},{stdout:"stderr",env:{...repoTestArtifactEnvironment(checkout,rules.oracle.route,environment),...rules.oracle.environment}});
}

/** 🎟️ Carries only the selected validated suite’s exact declared children into its Original. */
export function testFileDeclareSuiteLaunchesV1<C extends Readonly<{launches:readonly (readonly string[])[]}>>(capabilities:C,suite:ProcessTestSuiteV1,root:string):C{
 const launches=[...capabilities.launches];
 for(const launch of [...processTestSuiteLaunchesV1(suite,root),...processTestSuiteNativeLaunchesV1(suite)])if(!launches.some(owned=>JSON.stringify(owned)===JSON.stringify(launch)))launches.push(launch);
 return launches.length===capabilities.launches.length?capabilities:{...capabilities,launches};
}

/** 🚂️ Runs the native selection of a Rust or Go test file as a child of the admitted Script envelope: a Rust file through the repository's own `repo cargo` ingress gate, a Go file through `go test` of its package; the exit code is the verdict. */
/** 🧾️ Binds the exact nested Cargo or Go selection to the test-file Original. */
export async function testFileDeclareLaunchesV1<C extends Readonly<{launches:readonly (readonly string[])[]}>>(capabilities:C,route:Pick<TestFileRouteV1,"file"|"mode"|"table"|"selection">,checkout:string,environment:NodeJS.ProcessEnv):Promise<C>{
 let launch=nativeGoTestFileLaunchV1(checkout,route,environment);
 if(route.mode==="cargo"&&route.selection?.program==="repo"){
  const {buildOperationArgumentsV1}=await import("../../⚙️operations/🔤️options/🟦️.ts");
  launch=["repo",...buildOperationArgumentsV1([...cargoTestArgumentsV1(route.selection.arguments)])];
 }
 return !launch||capabilities.launches.some(owned=>JSON.stringify(owned)===JSON.stringify(launch))?capabilities:{...capabilities,launches:[...capabilities.launches,launch]};
}

async function runSelectionV1(invocation:Parameters<typeof runProcessTestSuiteV1>[0]["invocation"],checkout:string,route:TestFileRouteV1,environment:NodeJS.ProcessEnv,budgetMs:number,preparationMs:number,onTestStart:()=>void,receive?:(receipt:import("../🧾️provisional/📮️transport/🟦️.ts").CargoReceiptReplyV1)=>void,
 onVerdict:(verdict:NativeCargoVerdictV1|undefined)=>void=()=>{}):Promise<void>{
 const selection=route.selection!,label="test-file-"+route.runner;
 const env=repoTestArtifactEnvironment(checkout,label,environment);
 if(selection.program==="go"){await runGoTestFileV1(invocation,checkout,route,env,budgetMs);return;}
 const {runRepositoryCommand}=await import("../../../🏃️process/🎛️owned-execution/🟦️.ts");
 await advanceScriptInvocation(invocation,"test-file:cargo-prepare","running");
 const transport=receive?await import("../🧾️provisional/📮️transport/🟦️.ts"):undefined,terminal=receive?(await import("../../📸️snapshot/🧾️terminal/🟦️.ts")).snapshotTerminalRequestOfV1(process.env):undefined,request=transport?.cargoReceiptRequestV1({version:1,token:terminal?.token??randomBytes(16).toString("hex")}),directory=env.SEMIO_TEST_ARTIFACT_DIR;
 if(request&&!directory)throw refuseBuildV1("invalid","test-file.owned-cargo-receipt-directory-required");
 const childEnvironment=request?{...env,[transport!.CARGO_RECEIPT_REQUEST_ENV_V1]:JSON.stringify(request)}:env;
 const arguments_=[...cargoTestArgumentsV1(selection.arguments)],phase=new AbortController();
 let progress:Promise<void>=Promise.resolve();
 const started=()=>{onTestStart();progress=advanceScriptInvocation(invocation,"test-file:cargo-test","running");void progress.catch(error=>phase.abort(error));};
 const settle=async (signal:AbortSignal)=>{
  await progress;
  if(request){const reply=await transport!.readCargoReceiptReplyV1(request,directory!,0,signal),{decodeCargoProvenanceV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts"),receipt=decodeCargoProvenanceV1(JSON.stringify(reply.receipt));const {cargoSelectedPackagesV1}=await import("../../../🏃️process/🦀️cargo/🧭️package-owner/🟦️.ts"),head=receipt.args.slice(0,receipt.args.indexOf("--")<0?undefined:receipt.args.indexOf("--")),target=selection.kind==="lib"?head.includes("--lib"):head.some((arg,index)=>arg==="--test"&&head[index+1]===selection.target||arg==="--test="+selection.target);if(receipt.command!=="cargo"||receipt.status!==0||receipt.cancelled||resolve(receipt.cwd)!==resolve(checkout)||receipt.units.length===0||head[0]!=="test"||!cargoSelectedPackagesV1(head).includes(selection.crate)||!target)throw refuseBuildV1("invalid","test-file.cargo-receipt-does-not-match-the-owned");receive!(reply);}
 };
 try{
  await withScriptInvocationSignalV1(invocation,AbortSignal.any([invocation.control.signal,phase.signal]),async child=>{
   if(await runNativeCargoTestFileV1(child,checkout,arguments_,label,childEnvironment,preparationMs,budgetMs,started,onVerdict)){
    await settle(child.control.signal);return;
   }
   const program=(await import("../../🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts")).readyRepoBinaryV1(homedir(),environment);
   if(program===undefined)throw refuseTestFileV1("failed","run.repo-missing",{file:route.file});
   const ceiling=preparationMs*CARGO_PREPARATION_CEILING_FACTOR_V1;
   const deadline=cargoTestDeadlineV1(preparationMs,budgetMs,started,undefined,ceiling);
   try{await withScriptInvocationSignalV1(child,AbortSignal.any([child.control.signal,deadline.signal]),async retained=>{
    await runRepositoryCommand(retained,program,arguments_,checkout,label,{version:1,maximumElapsedMilliseconds:ceiling+budgetMs,output:{maximumBytes:134217728,maximumLines:65536,stream:true}},{stdout:"stderr",env:childEnvironment,outputConsumer:(bytes,stream)=>{if(stream==="stdout")deadline.write(bytes);}});
    deadline.finish();await settle(retained.control.signal);
   });}finally{deadline.dispose();}
  });
 }finally{if(request)await transport!.discardCargoReceiptReplyV1(request,directory!);}
}

function messageV1(error:unknown,language:TestFileLanguageV1,limit:number):string{
 const text=isRepoErrorV1(error)?renderRepoErrorV1(error,language):String(error instanceof Error?error.message:error);
 return text.split("\n",1)[0]!.slice(0,limit);
}

/** 💰️ The budget in milliseconds of the host routes of one file, as its own run is funded: the sum over its routes of the funded budget (suites funded by their row, Cargo with the preparation ceiling) plus the elapsed slack of the policy. */
export function testFileBudgetMsV1(routes:readonly TestFileRouteV1[],file:string,tables:ReadonlyMap<string,ProcessTestTableV1>,rules:TestFilePolicyV1):number{
 return routes.filter(other=>other.file===file&&other.runsOnHost).reduce((sum,other)=>sum+(other.mode==="suite"?processTestSuiteRunBudgetV1(other.table===null?{}:tables.get(other.table)?.suites.find(suite=>suite.id===other.suite)??{},fundTestFileRouteV1(other.mode,other.budgetMs,rules).milliseconds):fundTestFileRouteV1(other.mode,other.budgetMs,rules).milliseconds)+(other.mode==="cargo"?rules.native.cargo.maximumFundedMs:0),0)+rules.elapsedSlackMs;
}

/** ▶️ Runs each route in its own Original process envelope exactly as the suite runner does for its table: the suite row narrowed to the one file (typechecking that file under the suite's strictness), the checkout as working directory, the genuine-birth launchers, the managed Python binding for suites that declare it, a hermetic artifact sandbox and the native caller grant of the suite's own target. No project graph is read. A failing file is a row, not an exception; cancellation ends the process through the envelope; `bail` stops after the first failure. */
export async function runTestFileRoutesV1(root:string,routes:readonly TestFileRouteV1[],options:Readonly<{bail:boolean;json:boolean;language:TestFileLanguageV1;remoteOnly?:boolean;level?:TestFileLevelV1}>,ports:TestFileRunPortsV1={}):Promise<TestFileResultV1>{
 if(ports.provisionalCargoReceipt&&(ports.remote||ports.runSelection||ports.schedule||ports.cargoFingerprint||routes.some(route=>route.mode!=="cargo"||!route.runsOnHost)))throw refuseBuildV1("invalid","test-file.original-local-cargo-receipt-route-required");
 const rules=ports.policy??toolPolicy,now=ports.now??(()=>performance.now()),notice=ports.notice??(line=>{process.stderr.write(line+"\n");}),tables=ports.tables??readTestFileTablesV1(root,rules),started=now(),rows:TestFileRowV1[]=[],seconds=(from:number)=>Math.round((now()-from)/100)/10;
 const lanes={abandoned:false},localBecause=new Map<string,string>();
 try{await withCleanEnvironmentV1(rules,async base=>{
  let stopped=false,teeing=false;
  const announced=new Set<string>(),needed=new Map<string,ReturnType<typeof ensureTestFileNeedsV1>>(),remoted=new Map<string,"ran"|"local"|"refused">(),offers=new Map<string,Promise<TestFileRemoteOutcomeV1>>(),rawError=process.stderr.write.bind(process.stderr),laneNotice=(line:string):void=>{if(teeing)rawError(line+"\n");else notice(line);};
  const settled=new Set<string>(),stays=new Set<string>(),files=[...new Set(routes.filter(route=>route.runsOnHost).map(route=>route.file))],budgetOf=(file:string):number=>testFileBudgetMsV1(routes,file,tables,rules);
  const stops=new Map<string,AbortController>(),stopOf=(file:string):AbortController=>{let stop=stops.get(file);if(stop===undefined){stop=new AbortController();stops.set(file,stop);}return stop;};
  const ask=(file:string):Promise<TestFileRemoteOutcomeV1>=>ports.remote!(file,budgetOf(file),{language:options.language,notice:laneNotice,output:text=>{rawError(text);},tag:files.length>1?`${files.indexOf(file)+1}/${files.length} `:"",signal:stopOf(file).signal});
  const width=ports.remote===undefined||options.bail?1:Math.min(ports.remote.parallel??1,files.length);
  if(ports.remote!==undefined&&width>1){
   const settlers=new Map<string,(outcome:TestFileRemoteOutcomeV1)=>void>();
   for(const file of files){
    const offer=new Promise<TestFileRemoteOutcomeV1>(resolve=>{settlers.set(file,resolve);});
    offers.set(file,offer);
    void offer.then(outcome=>{settled.add(file);if(outcome.kind!=="ran")stays.add(file);});
   }
   let cursor=0;
   const lane=async():Promise<void>=>{for(;;){const file=files[cursor++];if(file===undefined||lanes.abandoned)return;settlers.get(file)!(await ask(file).catch((error:unknown):TestFileRemoteOutcomeV1=>({kind:"local",reason:"remote-failed-local-redo",detail:String(error instanceof Error?error.message:error).slice(0,rules.limits.errorCharacters),attempted:true})));}};
   for(let count=0;count<width;count++)void lane();
  }
  const adopt=(route:TestFileRouteV1,outcome:Extract<TestFileRemoteOutcomeV1,{kind:"ran"}>):void=>{
   remoted.set(route.file,"ran");
     for(let at=rows.length-1;at>=0;at--)if(rows[at]!.file===route.file)rows.splice(at,1);
     if(outcome.output!=="")process.stderr.write(outcome.output.endsWith("\n")?outcome.output:outcome.output+"\n");
     notice(testFileTextV1(options.language,"run.remote-done",{file:route.file,origin:outcome.origin,seconds:outcome.seconds}));
     const remoteRows:TestFileRowV1[]=outcome.result.files.map(row=>{
      if(!options.remoteOnly||row.status==="failed"||row.notRun==="fault"||row.status==="passed"&&!row.unverified?.length)return {...row,ranOn:outcome.origin};
      const reason=row.error??(row.status==="passed"?"unverified remote receipt":`remote receipt ${row.status}`);
      return {...row,status:"failed" as const,error:testFileTextV1(options.language,"run.remote-required",{file:row.file,reason}),ranOn:outcome.origin};
     });
     if(options.remoteOnly)for(const expected of routes.filter(item=>item.file===route.file)){
      if(!remoteRows.some(row=>row.file===expected.file&&row.mode===expected.mode&&row.table===expected.table&&row.suite===expected.suite)){
       const error=testFileTextV1(options.language,"run.remote-required",{file:expected.file,reason:"missing remote receipt"});
       remoteRows.push({file:expected.file,mode:expected.mode,table:expected.table,suite:expected.suite,status:"failed",seconds:0,error,ranOn:outcome.origin});
      }
     }
     rows.push(...remoteRows);
     if((outcome.result.status==="failed"||remoteRows.some(row=>row.status==="failed"))&&options.bail)stopped=true;
  };
  const queue=[...routes.entries()];
  while(queue.length>0){
   let at=0;
   for(;offers.size>0;){
    const stay=queue.findIndex(([,other])=>stays.has(other.file));
    if(stay>=0){at=stay;break;}
    const head=queue[0]![1].file;
    if(!offers.has(head)||settled.has(head)){at=0;break;}
    await Promise.race(queue.map(([,other])=>other.file).filter(file=>offers.has(file)&&!settled.has(file)).map(file=>offers.get(file)!));
   }
   const [index,route]=queue.splice(at,1)[0]!;
   if(remoted.get(route.file)==="ran")continue;
   const identity={file:route.file,mode:route.mode,table:route.table,suite:route.suite};
   if(stopped){rows.push({...identity,status:"not-run",seconds:0});continue;}
   if(!route.runsOnHost){if(options.remoteOnly){const error=testFileTextV1(options.language,"run.remote-required",{file:route.file,reason:"route-not-runnable"});notice(error);rows.push({...identity,status:"failed",seconds:0,error});if(options.bail)stopped=true;}else rows.push({...identity,status:"skipped",seconds:0});continue;}
   if(options.remoteOnly&&(ports.remote===undefined||remoted.get(route.file)==="refused")){
    const reason=localBecause.get(route.file)??"remote-port-unavailable",error=testFileTextV1(options.language,"run.remote-required",{file:route.file,reason});rows.push({...identity,status:"failed",seconds:0,error});if(options.bail)stopped=true;continue;
   }
   let racing:Promise<TestFileRemoteOutcomeV1>|undefined,adopted:Extract<TestFileRemoteOutcomeV1,{kind:"ran"}>|undefined;
   if(ports.remote!==undefined&&!remoted.has(route.file)){
    const offered=offers.get(route.file)??ask(route.file),scheduledRoute=route.mode==="cargo"&&route.selection?.program==="repo";
    let outcome:TestFileRemoteOutcomeV1|undefined;
    if(options.remoteOnly)outcome=await offered.catch((error:unknown):TestFileRemoteOutcomeV1=>({kind:"local",reason:"remote-failed",detail:String(error instanceof Error?error.message:error).slice(0,rules.limits.errorCharacters),attempted:true}));
    else if(scheduledRoute)outcome=await offered;
    else{
     const grace=testFileRemoteGraceMsV1(undefined,rules.remoteGrace),first=await testFileSettleWithinV1(offered,grace);
     if(first.pending){notice(testFileTextV1(options.language,"run.remote-grace",{file:route.file,seconds:Math.round(grace/1000)}));racing=offered;remoted.set(route.file,"local");}
     else outcome=first.value;
    }
    if(outcome!==undefined){
    if(outcome.kind==="cancelled")throw refuseTestFileV1("cancelled","run.cancelled");
    remoted.set(route.file,outcome.kind==="ran"?"ran":"local");
    if(outcome.kind==="ran"){
     adopt(route,outcome);
     continue;
    }
    if(options.remoteOnly){const reason=outcome.reason+(outcome.detail===""?"":": "+outcome.detail.slice(0,rules.limits.errorCharacters));remoted.set(route.file,"refused");localBecause.set(route.file,reason);const error=testFileTextV1(options.language,"run.remote-required",{file:route.file,reason});notice(error);rows.push({...identity,status:"failed",seconds:0,error});if(options.bail)stopped=true;continue;}
    if(outcome.attempted&&outcome.reason==="fleet-store-full")notice(testFileTextV1(options.language,"run.fleet-store-full",{file:route.file}));
    else if(outcome.attempted)notice(testFileTextV1(options.language,"run.remote-local",{file:route.file,reason:outcome.reason+(outcome.detail===""?"":": "+outcome.detail.slice(0,rules.limits.errorCharacters))}));
    if(outcome.attempted)localBecause.set(route.file,outcome.reason+(outcome.detail===""?"":": "+outcome.detail.slice(0,rules.limits.errorCharacters)));
    }
   }
   const owner=route.table===null?undefined:rules.tables.find(row=>row.id===route.table),declared=owner===undefined?undefined:tables.get(owner.id)?.suites.find(suite=>suite.id===route.suite),tableRoot=owner===undefined?resolve(root,route.file,".."):resolve(root,owner.root),module=posix(relative(tableRoot,resolve(root,route.file)));
   const suiteTools=declared===undefined?[]:processTestSuiteToolsV1(testFileNarrowedSuiteV1(declared,module),tableRoot,declared.function?[]:[module]),needKey=route.file+"\0"+suiteTools.join();
   const need=testFileNeedV1(route.file,rules,testFileSourceV1(root,route.file),suiteTools);
   if(need!==undefined){
    if(!needed.has(needKey))needed.set(needKey,(async()=>ensureTestFileNeedsV1(need,ports.needs??(await(await import("../🧰️needs/🟦️.ts")).localTestFileNeedsPortsV1(root,process.env,ports.toolRoot)),ports.capacitySignal??new AbortController().signal,rules,{report:event=>{const key=event.state==="unusable"?"run.needs-unusable":event.state==="no-room"?"run.needs-no-room":event.phase==="verify"?(event.state==="started"?"run.needs-verify":"run.needs-verify-waiting"):(event.state==="started"?"run.needs-provision":"run.needs-provision-waiting");laneNotice(testFileTextV1(options.language,key,{file:route.file,tools:event.tools.join(", "),...event.state==="unusable"||event.state==="no-room"?{detail:event.detail??""}:{}}));}}))());
    const checked=await needed.get(needKey)!;
    if(checked.provisioned.length>0&&!announced.has(route.file)){announced.add(route.file);notice(testFileTextV1(options.language,"run.provisioned",{file:route.file,tools:checked.provisioned.join(", ")}));}
    if(!checked.met){
     const missing=testFileUnmetTextV1(options.language,checked.unmet);
     notice(testFileTextV1(options.language,"run.not-verified",{file:route.file,missing}));
     rows.push({...identity,status:"skipped",seconds:0,error:missing,unverified:checked.unmet});
     continue;
    }
   }
   (ports.ensureWarden??ensureWardenV1)();
   const unowned=route.mode==="oracle"?rules.oracle:route.mode==="vitest"?rules.vitest:route.mode==="case"||route.mode==="cargo"||route.mode==="go"?{...rules.plain,id:route.suite,budgetMs:rules.native.budgetMs}:rules.plain,row:ProcessTestSuiteV1=declared===undefined?{id:unowned.id,budgetMs:unowned.budgetMs,typecheck:"none",files:[module]}:testFileNarrowedSuiteV1(declared,module);
   const table:ProcessTestTableV1={version:1,suites:[row],codeSuites:[],helpers:[]},checkout=processTestCheckoutV1(tableRoot,root),progressFile=base[rules.pool.variables.progress]??resolve(tmpdir(),"semio-test-progress-"+randomBytes(6).toString("hex")),ownsProgress=base[rules.pool.variables.progress]===undefined,environment={...base,SEMIO_WORKSPACE_ROOT:checkout,[rules.pool.variables.progress]:progressFile};
   issueRepositoryScriptProvidersV1(environment);
   const project=owner?.project??rules.plain.project,envelope=route.caseTarget?["run",route.caseTarget.project+":test","--",...route.caseTarget.arguments.slice(3)]:route.mode==="vitest"?Object.freeze(["run",testFileVitestProjectNameV1(root,route,rules)+":test"]):testFileEnvelopeArgumentsV1(project,row.id),launchers=owner?.launchers?genuineBirthLaunchersV1(resolve(root,rules.launcherScript),checkout):undefined;
   notice(testFileTextV1(options.language,"run.start",{index:index+1,total:routes.length,file:route.file,mode:route.mode,suite:route.suite}));
   const funded=fundTestFileRouteV1(route.mode,row.budgetMs,rules),preparationMs=route.mode==="cargo"||route.mode==="case"?rules.native.cargo.maximumFundedMs:0,totalMs=(route.mode==="suite"?processTestSuiteRunBudgetV1(row,funded.milliseconds):funded.milliseconds)+preparationMs*(route.mode==="cargo"?CARGO_PREPARATION_CEILING_FACTOR_V1:1),clamp=describeClampedBudgetV1(row.budgetMs,funded);
   if(clamp!==undefined)notice(clamp);
   const nestedBuild=testFileSuiteBuildLaunchV1(route.mode,row),nestedArguments=route.mode==="cargo"?route.selection?.arguments:nestedBuild===undefined?undefined:[nestedBuild.command,...nestedBuild.arguments];
   const asked=now(),tee=teeOutputV1(options.json,rules.limits.tailCharacters),bound=ports.capacityWaitMs===null?undefined:ports.capacityWaitMs??rules.capacityWaitMs;teeing=true;
   let caseCounts:ReturnType<typeof testFileCaseCountsV1>;
   let ended:Readonly<{status:number|null;signal:string|null}>|undefined,failure:unknown,failed=false,cancelled:AbortSignal|undefined,expired:Error|undefined,admittedAt:number|undefined,begun:number|undefined,schedulerAt=asked,shared=false,scheduled=false,unrun:TestFileCapacityExpiredV1|undefined,provisional:import("../🧾️provisional/📮️transport/🟦️.ts").CargoReceiptReplyV1|undefined;
   try{
    const run=async(signal?:AbortSignal)=>{schedulerAt=now();await (ports.capacity??(<T>(_suite:string,_environment:NodeJS.ProcessEnv,body:(grant:{environment:Readonly<Record<string,string>>;megabytes:number})=>Promise<T>,_cargo?:readonly string[])=>body({environment:{},megabytes:0})))(row.id,environment,async grant=>{
    admittedAt=now();
    Object.assign(environment,grant.environment);
    const capabilities=await testFileDeclareLaunchesV1(testFileDeclareSuiteLaunchesV1(await (ports.bootstrap??createBuildBootstrapCapabilitiesV1)(checkout,envelope,environment),row,tableRoot),route,checkout,environment);
    await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test-file",maximumElapsedMilliseconds:testFileOriginalBudgetMs(totalMs,rules.elapsedSlackMs)},capabilities,Date.now()),original=>{
    begun=now();
    const guard=new AbortController(),timer=setTimeout(()=>{const seconds=Math.ceil((totalMs+rules.elapsedSlackMs)/1000),test=testFileRunningTestV1(progressFile);expired=Error(test===undefined?testFileTextV1(options.language,"run.deadline",{file:route.file,seconds}):testFileTextV1(options.language,"run.deadline-test",{file:route.file,seconds,test}));guard.abort(expired);},totalMs+rules.elapsedSlackMs);
    return withScriptInvocationSignalV1(original,signal?AbortSignal.any([guard.signal,signal]):guard.signal,async invocation=>{
     cancelled=invocation.control.signal;
     await advanceScriptInvocation(invocation,"test-file:"+route.file,"running");
     if(route.mode==="case"){
      const {readyRepoBinaryV1}=await import("../../🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts"),program=readyRepoBinaryV1(homedir(),environment);
      if(!program||!route.caseTarget)throw refuseTestFileV1("failed","run.repo-missing",{file:route.file});
      const {runRepositoryCommand}=await import("../../../🏃️process/🎛️owned-execution/🟦️.ts");
      await runRepositoryCommand(invocation,program,[...testFileCaseArgumentsV1(route.caseTarget.arguments,options.level??"quick")],checkout,"test-file-case",{version:1,maximumElapsedMilliseconds:funded.milliseconds+preparationMs,output:{maximumBytes:134217728,maximumLines:65536}},{stdout:"stderr",env:testFileChildEnvironmentV1(environment,rules,"case"),onLine:(line,stream)=>{if(stream==="stdout")caseCounts=testFileCaseCountsV1(line)??caseCounts;}});
      return;
     }
     if(route.mode==="oracle"){await runOracleV1(invocation,checkout,route.file,environment,funded.milliseconds,rules);return;}
     if(route.mode==="cargo"||route.mode==="go"){if(route.mode==="cargo"&&ports.provisionalCargoReceipt&&ports.runSelection)throw refuseBuildV1("invalid","test-file.original-cargo-selection-required-for-receipt");await (ports.runSelection??runSelectionV1)(invocation,checkout,route,testFileChildEnvironmentV1(environment,rules,route.mode),funded.milliseconds,preparationMs,tee.resetCargoCounts,route.mode==="cargo"&&ports.provisionalCargoReceipt?receipt=>{provisional=receipt;}:undefined,tee.nativeCargoVerdict);return;}
     if(route.mode==="vitest"){await runVitestFileV1(invocation,checkout,route,testFileChildEnvironmentV1(environment,rules));return;}
     let environmentForRun:NodeJS.ProcessEnv=environment;
     if(route.python)try{environmentForRun=await workspaceTestPythonEnvironmentV1(checkout,environment,invocation.control.signal);}catch(error){if(route.mode==="suite"||invocation.control.signal.aborted)throw error;notice(testFileTextV1(options.language,"run.python-unavailable",{reason:messageV1(error,options.language,rules.limits.errorCharacters)}));}
     environmentForRun=testFileChildEnvironmentV1(environmentForRun,rules,route.mode,row);
     const provider=route.mode==="plain"?rules.providers.find(row=>route.file.startsWith(row.root+"/"))?.provider:undefined;
     if(provider!==undefined)await runProvidedFileV1(provider,invocation,checkout,route.file,environmentForRun,funded.milliseconds);
     else await withProcessTestOutputV1(checkout,owner?.route??rules.plain.route,output=>runProcessTestSuiteV1({invocation,root:tableRoot,checkout,table,suite:row.id,owner:owner?.owner??rules.plain.owner,output,environment:environmentForRun,native:suiteNativeBinderV1(checkout),ended:(_file,end)=>{ended=end;},...(launchers?{launchers}:{})}),row.scratch);
    }).finally(()=>{clearTimeout(timer);});
    });
    },nestedArguments,{milliseconds:bound,...ports.capacityQueuedSinceMs===undefined?{}:{queuedSinceMs:ports.capacityQueuedSinceMs},...signal||ports.capacitySignal?{signal:signal&&ports.capacitySignal?AbortSignal.any([signal,ports.capacitySignal]):signal??ports.capacitySignal}:{}});};
    if(route.mode==="cargo"&&route.selection?.program==="repo"){scheduled=true;
     const {runScheduledInvocationV1}=await import("../../🧭️invocation/🗓️schedule/🟦️.ts");
     const {cargoFingerprintInWorkerV1}=await import("../../🧭️invocation/🗓️schedule/🦀️fingerprint/🟦️.ts");
     const {createCapacityControlV1}=await import("../../🌡️host-capacity/🎛️control/🟦️.ts"),waiting=createCapacityControlV1();
     const args=[...route.selection.arguments],measure=ports.cargoFingerprint??cargoFingerprintInWorkerV1;
     const measurementSignal=(signal:AbortSignal)=>ports.capacitySignal?AbortSignal.any([signal,ports.capacitySignal]):signal;
     try{
      const booking=(await import("../🛂️capacity/🟦️.ts")).prepareTestFileCapacityV1(row.id,environment,args);
      const fingerprint=await measure(checkout,checkout,args,environment,measurementSignal(waiting.control.signal));
      const outcome=await (ports.schedule??runScheduledInvocationV1)({args:["test-file",route.file,...args],fingerprint,workspace:checkout,environment,...booking===undefined?{}:{estimate:{class:"test-file:"+row.id,floorMegabytes:booking.request.minimumMegabytes,limitMegabytes:booking.request.fixedMegabytes}},signal:waiting.control.signal,write:notice,work:async context=>{
       if(fingerprint.startsWith("unresolved:")||await measure(checkout,checkout,args,environment,measurementSignal(context.signal))!==fingerprint)throw refuseBuildV1("failed","test-file.cargo-test-file-source-identity-changed-before");
       await run(context.signal);
       const counts=tee.cargoCounts();if(counts===undefined||counts.pass+counts.fail===0)throw Error(testFileTextV1(options.language,"run.no-tests",{file:route.file}));
      }});
      shared=outcome.shared;if(shared)schedulerAt=now();
      if(outcome.exit==="cancelled")throw Object.assign(refuseTestFileV1("cancelled","run.cancelled"),{schedulerCancelled:true});
      if(outcome.exit!=="ok")throw refuseBuildV1("failed","test-file.scheduled-test-file",{exit:String(outcome.exit)});
     }finally{waiting.dispose();}
    }else if(racing===undefined)await run();
    else{
     const stop=new AbortController(),local=run(stop.signal).then(()=>"local" as const),remote=racing.then(outcome=>outcome.kind==="ran"?outcome:new Promise<never>(()=>{}),()=>new Promise<never>(()=>{}));
     void local.catch(()=>undefined);
     try{
      const winner=await Promise.race([local,remote]);
      if(winner!=="local"){adopted=winner;stop.abort();await local.catch(()=>undefined);}
     }finally{if(adopted===undefined)stopOf(route.file).abort();}
    }
   }catch(error){
    if((error as {schedulerCancelled?:boolean}|null)?.schedulerCancelled===true)throw error;
    releaseKilledTestImagesV1(checkout);
    if(admittedAt===undefined&&(error as {code?:unknown}|null)?.code==="capacity-wait-expired")unrun=error as TestFileCapacityExpiredV1;
    else if(admittedAt===undefined&&ports.capacitySignal?.aborted===true)unrun=Object.assign(Error("capacity-wait-cancelled"),{code:"capacity-wait-expired" as const,waitedMs:now()-asked,holder:""}) as TestFileCapacityExpiredV1;
    else{if(cancelled?.aborted&&!(cancelled.reason instanceof Error&&(cancelled.reason===expired||/deadline exhausted/u.test(cancelled.reason.message))))throw error;failed=true;failure=error;}
   }
   finally{tee.stop();teeing=false;if(ownsProgress)rmSync(progressFile,{force:true});}
   if(adopted!==undefined){adopt(route,adopted);continue;}
   if(unrun!==undefined){
    notice(testFileTextV1(options.language,"run.not-run-capacity",{file:route.file,seconds:Math.round(unrun.waitedMs/1000),bound:Math.round((bound??0)/1000),holder:unrun.holder||"-"}));
    rows.push({...identity,status:"not-run",seconds:0,...scheduled?{schedulerWaitedMs:Math.round(schedulerAt-asked)}:{},waitedMs:Math.round(unrun.waitedMs),notRun:"capacity",...unrun.holder===""?{}:{error:unrun.holder.slice(0,rules.limits.errorCharacters)}});
    continue;
   }
   const output=tee.text().replace(/^\[script\] \{.*\}\n/gmu,""),counts=route.mode==="cargo"?tee.cargoCounts():route.mode==="case"?caseCounts:route.mode==="vitest"?testFileVitestCountsV1(output):testFileBunCountsV1(output);
   if(!shared&&!failed&&counts!==undefined&&counts.pass+counts.fail===0&&testFileRanNothingV1(route.mode,counts,(()=>{try{return readFileSync(resolve(checkout,route.file),"utf8");}catch{return "";}})())){failed=true;failure=Error(testFileTextV1(options.language,"run.no-tests",{file:route.file}));}
   if(route.mode==="cargo"&&ports.provisionalCargoReceipt&&!failed){try{if(shared||!provisional||!counts||counts.pass<=0||counts.fail!==0)throw refuseBuildV1("invalid","test-file.successful-unshared-native-cargo-receipt-required");await ports.provisionalCargoReceipt(route.file,provisional);}catch(error){failed=true;failure=error;}}
   const ran=begun??now(),measured={...scheduled?{schedulerWaitedMs:Math.round(schedulerAt-asked)}:{},...shared?{shared:true}:{},runningMs:Math.round(now()-ran),budgetMs:Math.round(totalMs),waitedMs:Math.round(Math.max(0,(admittedAt??schedulerAt)-schedulerAt))};
   const threw=failure as {status?:unknown;exitCode?:unknown;signal?:unknown;outcome?:{status?:unknown;signal?:unknown}}|undefined,thrown=threw?.outcome??threw,exitCode=ended?.status??(typeof thrown?.status==="number"?thrown.status:typeof threw?.exitCode==="number"?threw.exitCode:null),signal=ended?.signal??(typeof thrown?.signal==="string"?thrown.signal:null);
   if(failed&&!shared&&!testFileProgramReportedV1({mode:route.mode,freeform:route.mode==="oracle"||declared?.function!==undefined,counts,output,exitCode,signal,expired:expired!==undefined||/deadline (?:exhausted|refused)/iu.test(messageV1(failure,options.language,rules.limits.errorCharacters))})){
    const fault=Object.freeze({exitCode,signal}),error=testFileTextV1(options.language,"run.program-fault",{file:route.file,end:testFileProgramEndTextV1(options.language,fault),cause:messageV1(failure,options.language,rules.limits.errorCharacters)}).slice(0,rules.limits.errorCharacters);
    notice(error);
    rows.push({...identity,status:"not-run",notRun:"fault",fault,seconds:seconds(ran),...measured,error,tail:testFileTailV1(output,rules.limits.tailCharacters)});
    continue;
   }
   if(failed){notice(testFileTextV1(options.language,"run.failed-cause",{file:route.file,cause:messageV1(failure,options.language,rules.limits.errorCharacters)}));if(output.trim()==="")notice(testFileTextV1(options.language,"run.output-empty",{file:route.file}));}
   rows.push(failed?{...identity,status:"failed",seconds:seconds(ran),...measured,...(!shared?counts??{}:{}),error:messageV1(failure,options.language,rules.limits.errorCharacters),tail:testFileTailV1(output,rules.limits.tailCharacters)}:{...identity,status:"passed",seconds:seconds(ran),...measured,...(!shared?counts??{}:{})});
   if(failed&&options.bail)stopped=true;
  }
  const order=new Map<string,number>();
  for(const [position,route] of routes.entries())if(!order.has(route.file))order.set(route.file,position);
  rows.sort((left,right)=>(order.get(left.file)??0)-(order.get(right.file)??0));
  if(ports.remote?.measure!==undefined){
   const sums=new Map<string,number>();
   for(const row of rows)if(row.ranOn===undefined&&(row.status==="passed"||row.status==="failed"))sums.set(row.file,(sums.get(row.file)??0)+row.seconds);
   await Promise.all([...sums].map(([file,took])=>ports.remote!.measure!(file,took).catch(()=>undefined)));
  }
 });}finally{lanes.abandoned=true;}
 return testFileResultV1(rows.map(row=>row.ranOn===undefined&&row.status!=="skipped"&&localBecause.get(row.file)!==undefined?{...row,ranHere:localBecause.get(row.file)!}:row),seconds(started),options.bail);
}
