import {readPrivateNativeRecordsV1} from "./📄️records/🟦️.ts";
import {readPrivateNativeFundingV1} from "./📏️limits/🟦️.ts";
import {lstatSync,realpathSync} from "node:fs";
import {mkdir,mkdtemp,readdir,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {createNativeBuildCallerCapabilitiesV1} from "../../../🏗️build/📥️caller/🟦️.ts";
import {readNativeCallerAuthorityV1,nativeCallerPhaseV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {canonicalArchitectureEnvironment} from "../../../⚡️caching/🦀️cargo/🌿️environment/🟦️.ts";
import {withRepositoryCompilerRuntimeEntriesV1} from "../../../🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts";
import {privateRepositoryParentsV1,privateRepositoryDeepestV1,requirePrivateRepositoryWorkspaceV1,testCheckoutRootV1} from "../../🧫️private-repository/📥️invocation/🟦️.ts";
import {retirePrivateRepositoryRootV1} from "../../🧫️private-repository/🪦️retirement/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {captureOwnedCommandResultV1,writeOwnedCommandOutputV1,type OwnedCommandCaptureV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/📥️capture/🟦️.ts";
import {SCRIPT_PROCESS_INVOCATION_ENV,readIssuedScriptProcessEnvelopeV1,readScriptProcessEnvelope,scriptProcessEnvironment,scriptResourceProcessEnvironmentV1,requireIssuedResourceControlInvocationV1,withIssuedResourceOperationV1,withRequestedIssuedResourceControlV1,receiveScriptProcessInvocation,createIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseTestingV1 } from "../../📖️texts/🟦️.ts";

const protocol=schema.definitions.Protocol.const,purposes=schema.definitions.Purposes.const;
/** 🎯️ The fixed native test processes this issuer may birth. */
export type PrivateNativeTestPurposeV1=keyof typeof purposes;
/** 🏠️ Explicit immutable Source identity and mutable private Native identity of an actual child. */
export interface PrivateNativeTestContextV1{readonly original:ScriptInvocation;readonly control:ResourceLeaseControl;readonly codeRoot:string;readonly workspace:string;readonly output:string}
/** 📤️ A fixed-purpose OS child observed through the original caller's bounded capture. */
export interface PrivateNativeTestProcessRequestV1{readonly original:ScriptInvocation;readonly control:ResourceLeaseControl;readonly codeRoot:string;readonly purpose:PrivateNativeTestPurposeV1}

/** 🔒️ Admits only the defining checkout and one closed native test purpose. */
function privateNativeSelectionV1(codeRoot:string,purpose:PrivateNativeTestPurposeV1):Readonly<{codeRoot:string;target:string;entry:string;parents:readonly string[]}>{
 if(!Object.hasOwn(purposes,purpose)||realpathSync(resolve(codeRoot))!==realpathSync(testCheckoutRootV1()))throw refuseTestingV1("invalid","genuine-birth.defining-checkout-and-closed-private-native-test");
 const selected=purposes[purpose];return Object.freeze({codeRoot:realpathSync(codeRoot),target:selected.target,parents:selected.allowedParentTargets,entry:resolve(codeRoot,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library",selected.entry)});
}


/** 🧷️ Observes the allocated directory itself, including a dangling replacement link. */
function privateRootIdentityV1(root:string):Readonly<{device:string;inode:string}>|undefined{try{const value=lstatSync(root,{bigint:true});if(!value.isDirectory()||value.isSymbolicLink())throw refuseTestingV1("invalid","genuine-birth.actual-private-native-directory-required");return{device:String(value.dev),inode:String(value.ino)};}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return;throw error;}}
/** 🧹️ Disposes only a same-directory fresh birth containing no Native store or test output. */
async function disposeFreshPrivateBirthV1(root:string,identity:Readonly<{device:string;inode:string}>):Promise<void>{
 const actual=privateRootIdentityV1(root);if(actual===undefined)return;if(actual.device!==identity.device||actual.inode!==identity.inode)throw refuseTestingV1("failed","genuine-birth.allocated-private-native-directory-identity-changed");
 const names=await readdir(root);if(names.some(name=>name!==protocol.ownerFile&&name!==protocol.metadataFile))return;
 for(const name of names){const stat=lstatSync(join(root,name));if(!stat.isFile()||stat.isSymbolicLink()||stat.size>protocol.maximumMetadataBytes)throw refuseTestingV1("invalid","genuine-birth.owned-bounded-fresh-native-metadata-required");}
 await rm(root,{recursive:true,force:false});
}

/** 🐣️ Issues exactly one fresh private Native OS process beneath its actual caller and unchanged phase. */
export function runPrivateNativeTestProcessV1(request:PrivateNativeTestProcessRequestV1):Promise<OwnedCommandCaptureV1>{
 const {original,control:callerControl,purpose}=request;requireIssuedResourceControlInvocationV1(callerControl,original);
 return withIssuedResourceOperationV1(callerControl,async()=>{
  checkResourceLeaseControl(callerControl);const selected=privateNativeSelectionV1(request.codeRoot,purpose),parent=readNativeCallerAuthorityV1(original.capabilities),before=readIssuedScriptProcessEnvelopeV1(original);
  if(realpathSync(parent.codeRoot)!==selected.codeRoot||resolve(parent.repositoryRoot)!==selected.codeRoot||parent.role!=="build-orchestration")throw refuseTestingV1("invalid","genuine-birth.actual-defining-checkout-native-parent-required");
  const selection=(parent.original as {selection:readonly string[]}).selection;if(validateJsonSchemaSubset(schema.definitions.ParentSelectionHeader,selection.slice(0,3)).length||!selected.parents.some(target=>[target,target+":prototype",target+":release"].includes(selection[2]!)))throw refuseTestingV1("invalid","genuine-birth.private-native-purpose-not-selected-by-actual");const funding=readPrivateNativeFundingV1({remainingMilliseconds:callerControl.remainingMilliseconds(),maximumChildMilliseconds:parent.child.maximumElapsedMilliseconds,maximumBytes:parent.transport.maximumBytes,maximumLines:parent.transport.maximumLines}),phase=nativeCallerPhaseV1(original,selected.codeRoot,callerControl);return withRequestedIssuedResourceControlV1(phase.leaseControl,funding.maximumMilliseconds,async control=>{await phase.advance("test:private-native:allocating");
  const parents=privateRepositoryParentsV1(selected.codeRoot,"graph").sort((a,b)=>a.length-b.length),base=parents.find(parent=>privateRepositoryDeepestV1(join(parent,"r000000"),"graph")<=256);if(base===undefined)throw refuseTestingV1("invalid","genuine-birth.bounded-private-native-test-root-required");
  await mkdir(base,{recursive:true});checkResourceLeaseControl(control);const workspace=realpathSync(await mkdtemp(join(base,"r"))),identity=privateRootIdentityV1(workspace)!;let primary:unknown,failed=false;try{const metadata={version:1,purpose,codeRoot:selected.codeRoot,parentProcessId:process.pid,rootDevice:identity.device,rootInode:identity.inode};
  requirePrivateRepositoryWorkspaceV1(workspace);if(validateJsonSchemaSubset(schema.definitions.Metadata,metadata).length)throw refuseTestingV1("invalid","genuine-birth.closed-private-native-birth-metadata-required");
  const text=JSON.stringify(metadata)+"\n";if(Buffer.byteLength(text)>protocol.maximumMetadataBytes)throw refuseTestingV1("invalid","genuine-birth.bounded-private-native-birth-metadata-required");await writeFile(join(workspace,protocol.ownerFile),String(process.pid));await writeFile(join(workspace,protocol.metadataFile),text);
  const environment:NodeJS.ProcessEnv={...process.env,SEMIO_WORKSPACE_ROOT:workspace,SEMIO_BUILD_MODE:parent.original.buildMode,CARGO_NET_OFFLINE:String(parent.network.offline)};
  delete environment.CARGO_TARGET_DIR;delete environment.CARGO_BUILD_BUILD_DIR;delete environment.SEMIO_SCRIPT_CAPABILITIES;delete environment.SEMIO_PRIVATE_REPOSITORY;delete environment.SEMIO_TEST_ARTIFACT_DIR;
  const declared=createNativeBuildCallerCapabilitiesV1(workspace,["run",selected.target],"bazel",environment),capabilities={...declared,codeRoot:selected.codeRoot,native:{artifactDirectory:declared.native.artifactDirectory,transport:{maximumBytes:Math.min(declared.native.transport.maximumBytes,funding.maximumBytes),maximumLines:Math.min(declared.native.transport.maximumLines,funding.maximumLines)},child:{maximumElapsedMilliseconds:Math.min(declared.native.child.maximumElapsedMilliseconds,parent.child.maximumElapsedMilliseconds),...(parent.child.idleMilliseconds===undefined?{}:{idleMilliseconds:parent.child.idleMilliseconds})},network:{offline:parent.network.offline}}};
  const actualRemaining=control.remainingMilliseconds();if(actualRemaining===null||actualRemaining>funding.maximumMilliseconds)throw refuseTestingV1("invalid","genuine-birth.actual-private-native-phase-exceeds-its-inherited");await phase.advance("test:private-native:launching");const issued=scriptProcessEnvironment({...before,capabilities},canonicalArchitectureEnvironment(workspace,environment)),env=scriptResourceProcessEnvironmentV1(control,issued);
  checkResourceLeaseControl(control);let processId=0;const projected=readScriptProcessEnvelope(JSON.parse(env[SCRIPT_PROCESS_INVOCATION_ENV]!),Date.now());if(projected.deadlineEpochMilliseconds===null||projected.deadlineEpochMilliseconds<=Date.now())throw refuseTestingV1("invalid","genuine-birth.finite-actual-private-native-deadline-required-before");const result=await captureOwnedCommandResultV1(process.execPath,[selected.entry],workspace,{control,env,output:capabilities.native.transport,onSpawn:pid=>{processId=pid;}});
  await phase.advance("test:private-native:settled");if(result.status===0&&result.signal===null){const lines=result.stdout.split("\n").filter(line=>line.startsWith(protocol.receiptPrefix));if(lines.length!==1)throw refuseTestingV1("invalid","genuine-birth.one-actual-private-native-completion-data-record");const receipt=JSON.parse(lines[0]!.slice(protocol.receiptPrefix.length)) as {purpose:string;codeRoot:string;workspace:string;parentProcessId:number;processId:number;deadlineEpochMilliseconds:number;transport:{maximumBytes:number;maximumLines:number};child:{maximumElapsedMilliseconds:number};network:{offline:boolean}};if(validateJsonSchemaSubset(schema.definitions.Receipt,receipt,schema).length||receipt.purpose!==purpose||receipt.codeRoot!==selected.codeRoot||receipt.workspace!==workspace||receipt.parentProcessId!==process.pid||receipt.processId!==processId||projected.deadlineEpochMilliseconds===null||receipt.deadlineEpochMilliseconds>projected.deadlineEpochMilliseconds||JSON.stringify(receipt.transport)!==JSON.stringify(capabilities.native.transport)||JSON.stringify(receipt.child)!==JSON.stringify(capabilities.native.child)||JSON.stringify(receipt.network)!==JSON.stringify(capabilities.native.network)||privateRootIdentityV1(workspace)!==undefined)throw refuseTestingV1("invalid","genuine-birth.exact-actual-private-native-process-deadline-limits");}
  if(result.status!==0||result.signal!==null)throw refuseTestingV1("failed","genuine-birth.private-native-test-process-failed-status-signal",{purpose:String(purpose),status:String(result.status),signal:String(result.signal),stderr:String(result.stderr.slice(-8000))});
  return result;
  }catch(error){primary=error;failed=true;throw error;}finally{try{await disposeFreshPrivateBirthV1(workspace,identity);}catch(error){if(failed)throw new AggregateError([primary,error],"Private Native launch and fresh-root cleanup failed");throw error;}}
  });
 });
}

/** 📬️ Receives a fixed-purpose private Native birth; every resource is retired inside this actual child's Original. */
export function receivePrivateNativeTestProcessV1(purpose:PrivateNativeTestPurposeV1,body:(context:PrivateNativeTestContextV1)=>Promise<void>):Promise<void>{
 return receiveScriptProcessInvocation(process.env,async original=>{
  const authority=readNativeCallerAuthorityV1(original.capabilities),selected=privateNativeSelectionV1(authority.codeRoot,purpose),workspace=requirePrivateRepositoryWorkspaceV1(authority.repositoryRoot),control=createIssuedResourceControlV1(original,"test:private-native",0),wire=readIssuedScriptProcessEnvelopeV1(original);
  if(wire.deadlineEpochMilliseconds===null||wire.deadlineEpochMilliseconds<=Date.now()||control.remainingMilliseconds()===null)throw refuseTestingV1("invalid","genuine-birth.finite-actual-private-native-receiver-deadline-required");
  if(authority.role!=="build-orchestration"||realpathSync(process.cwd())!==workspace||realpathSync(process.argv[1]!)!==realpathSync(selected.entry)||workspace===selected.codeRoot||JSON.stringify((authority.original as {arguments:readonly string[]}).arguments)!==JSON.stringify(["repo","run",selected.target]))throw refuseTestingV1("invalid","genuine-birth.actual-selected-private-native-receiver-required");
  const records=readPrivateNativeRecordsV1(workspace),metadata=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(records.metadata)) as {version:number;purpose:string;codeRoot:string;parentProcessId:number;rootDevice:string;rootInode:string};
  if(validateJsonSchemaSubset(schema.definitions.Metadata,metadata).length||metadata.purpose!==purpose||metadata.codeRoot!==selected.codeRoot||metadata.parentProcessId!==process.ppid||new TextDecoder("utf-8",{fatal:true}).decode(records.owner)!==String(process.ppid))throw refuseTestingV1("invalid","genuine-birth.actual-private-native-issuer-ownership-required");
  const identity=privateRootIdentityV1(workspace)!;if(identity.device!==metadata.rootDevice||identity.inode!==metadata.rootInode)throw refuseTestingV1("invalid","genuine-birth.actual-allocated-private-native-receiver-directory-requi");
  const canonical=createNativeBuildCallerCapabilitiesV1(workspace,["run",selected.target],"bazel",{SEMIO_BUILD_MODE:authority.original.buildMode,CARGO_NET_OFFLINE:String(authority.network.offline)});if(authority.artifactDirectory!==canonical.native.artifactDirectory)throw refuseTestingV1("invalid","genuine-birth.canonical-private-native-artifact-authority-required");
  let admissionPrimary:{error:unknown}|undefined;try{await withRepositoryCompilerRuntimeEntriesV1(selected.codeRoot,original,control,async()=>{
   let primary:unknown,failed=false;try{const output=join(workspace,protocol.outputDirectory);await mkdir(output,{recursive:true});await body(Object.freeze({original,control,codeRoot:selected.codeRoot,workspace,output}));}catch(error){primary=error;failed=true;}finally{try{const current=privateRootIdentityV1(workspace);if(current?.device!==identity.device||current.inode!==identity.inode)throw refuseTestingV1("failed","genuine-birth.allocated-private-native-cleanup-directory-changed");await retirePrivateRepositoryRootV1(workspace,original,control);}catch(error){if(!failed){primary=error;failed=true;}else primary=new AggregateError([primary,error],"Private Native test and cleanup failed");}finally{process.chdir(selected.codeRoot);}}
   if(failed)throw primary;
   const receipt={version:1,purpose,codeRoot:selected.codeRoot,workspace,parentProcessId:metadata.parentProcessId,processId:process.pid,deadlineEpochMilliseconds:wire.deadlineEpochMilliseconds,transport:authority.transport,child:authority.child,network:authority.network,retired:true};
   if(validateJsonSchemaSubset(schema.definitions.Receipt,receipt,schema).length)throw refuseTestingV1("invalid","genuine-birth.closed-private-native-completion-data-required");const line=protocol.receiptPrefix+JSON.stringify(receipt)+"\n";if(Buffer.byteLength(line)>protocol.maximumObservationBytes)throw refuseTestingV1("invalid","genuine-birth.bounded-private-native-completion-data-required");await writeOwnedCommandOutputV1(process.stdout,line,control);
  });}catch(error){admissionPrimary={error};throw error;}finally{try{await disposeFreshPrivateBirthV1(workspace,identity);}catch(error){if(admissionPrimary)throw new AggregateError([admissionPrimary.error,error],"Private Native Source admission and fresh-root cleanup failed");throw error;}}
 });
}
