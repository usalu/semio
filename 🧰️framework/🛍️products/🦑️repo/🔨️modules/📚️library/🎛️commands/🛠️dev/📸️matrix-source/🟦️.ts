import {checkoutSnapshotBaseV1,observeCheckoutSourceDigestV1,withCheckoutSnapshotV1,type CheckoutBindingScopeV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {SCRIPT_PROCESS_INVOCATION_ENV,createIssuedResourceControlV1,createScriptProcessEnvelope,readScriptPolicy,withScriptInvocationCapacityV1,withScriptInvocationSignalV1,withScriptProcessEnvelope,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {hostCapacityDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {hostWardenDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {readDiskWatermarkStateV1,type DiskWatermarkFactsV1} from "../../../🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts";
import {createSnapshotDiskGuardV1} from "../../../🏗️build/🌡️host-capacity/💽️disk/📸️capture/🟦️.ts";
import {admitBuildDiskV1} from "../../../🏗️build/🌡️host-capacity/💽️disk/🟦️.ts";
import birthSchema from "../🌱️birth/🧬️schema/🔣️.json" with {type:"json"};
import readinessSchema from "../../../🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️process-matrix/🚦️readiness/🔣️.json" with {type:"json"};
import fleetFetchSchema from "../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🧬️schema/🔣️.json" with {type:"json"};
import {refuseDevV1} from "../📖️texts/🟦️.ts";
import type {preflightExistingRepositoryCompilerV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📥️preflight.ts";

const matrixProtocol=birthSchema.$defs.ProcessMatrixProtocol.const;
const onMatrixRoute=(argv:readonly string[])=>matrixProtocol.prefix.every((word,index)=>argv[index]===word);
const exactMatrixOption=(argv:readonly string[],flag:string)=>argv.length===matrixProtocol.prefix.length+1&&onMatrixRoute(argv)&&argv[matrixProtocol.prefix.length]===flag;
const forwarded=(environment:NodeJS.ProcessEnv)=>environment[SCRIPT_PROCESS_INVOCATION_ENV]!==undefined||environment.SEMIO_SCRIPT_CAPABILITIES!==undefined;

/** 🔎️ Whether the argv is exactly the read-only source digest observation of the Process matrix. */
export const isProcessMatrixSourceDigestV1=(argv:readonly string[]):boolean=>exactMatrixOption(argv,matrixProtocol.sourceDigestFlag);

/** 🩺️ Whether the argv is exactly the worker readiness publication of the Process matrix. */
export const isProcessMatrixWorkerReadinessV1=(argv:readonly string[]):boolean=>exactMatrixOption(argv,matrixProtocol.workerReadinessFlag);

/** 🎯️ Selects the capture of the Process matrix: `{}` captures freshly, `{expectedDigest}` must reproduce one digest, `undefined` leaves the argv alone, an unscoped, noncanonical or conflicting capture option is refused. */
export function processMatrixCaptureRequestV1(argv:readonly string[]):Readonly<{expectedDigest?:string}>|undefined{
  const {prefix,captureCutFlag}=matrixProtocol;
  if(!onMatrixRoute(argv))return;
  if(argv.length===prefix.length)return {};
  const option=argv[prefix.length]!,scoped=captureCutFlag+"=";
  if(option!==captureCutFlag&&!option.startsWith(scoped))return;
  const digest=option.slice(scoped.length);
  if(argv.length!==prefix.length+1||!option.startsWith(scoped)||!/^[a-f0-9]{64}$/u.test(digest))throw refuseDevV1("invalid","matrix.capture-cut-digest");
  return {expectedDigest:digest};
}

/** 🧮️ Budgets staged and in-flight source bytes against fresh physical space. */
export function processMatrixSnapshotDiskGuardV1(workspace:string,base:string,ports:Readonly<{measure?:(path:string)=>DiskWatermarkFactsV1|undefined;now?:()=>number;hostHard?:()=>boolean}>={}):(copiedBytes:number,pendingBytes:number)=>void {
  return createSnapshotDiskGuardV1(workspace,base,(kind,path)=>{throw kind==="volume-unreadable"?refuseDevV1("refused","matrix.capture-volume-unreadable",{path:path!}):refuseDevV1("refused","matrix.capture-hard-watermark");},ports);
}

/** 🔎️ Borrows existing compiler storage before a fresh capture without issuing a Hub launch grant. */
export async function preflightProcessMatrixCaptureCompilerV1(workspace:string,argv:readonly string[],environment:NodeJS.ProcessEnv,capacityEnvironment:Readonly<Record<string,string>>,signal:AbortSignal,inspect?:typeof preflightExistingRepositoryCompilerV1):Promise<void>{
  if(processMatrixCaptureRequestV1(argv)===undefined)throw refuseDevV1("invalid","matrix.capture-requires-fresh-invocation");
  signal.throwIfAborted();
  const profile=matrixProtocol.profile;
  if(environment.SEMIO_BUILD_MODE!==undefined&&environment.SEMIO_BUILD_MODE!==profile)throw refuseDevV1("invalid","matrix.capture-requires-release");
  const [{createNativeBuildCallerCapabilitiesV1},{parseBuildInvocationV1}]=await Promise.all([
    import("../../../🏗️build/📥️caller/🟦️.ts"),
    import("../../../🏗️build/🧭️invocation/🟦️.ts"),
  ]);
  const effective={...environment,SEMIO_BUILD_MODE:profile},{tool}=parseBuildInvocationV1([],effective);
  const original=createNativeBuildCallerCapabilitiesV1(workspace,argv,tool,effective);
  const check=inspect??(await import("../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📥️preflight.ts")).preflightExistingRepositoryCompilerV1;
  const policy=readScriptPolicy({version:1,owner:"dev:process-matrix:compiler-preflight",maximumElapsedMilliseconds:0});
  await withScriptProcessEnvelope(createScriptProcessEnvelope(policy,original,Date.now()),invocation=>
    withScriptInvocationCapacityV1(invocation,capacityEnvironment,()=>
      withScriptInvocationSignalV1(invocation,signal,issued=>check(workspace,issued,createIssuedResourceControlV1(issued,policy.owner,0))),
    ),
  );
}

/** 🔗️ Holds the issued JavaScript dependency bindings while observing or capturing source. */
async function withMatrixBindingsV1<T>(workspace:string,environment:NodeJS.ProcessEnv,capacityEnvironment:Readonly<Record<string,string>>,signal:AbortSignal,body:(bindings:ReadonlyMap<string,string>,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
  if(environment.SEMIO_BUILD_MODE!==undefined&&environment.SEMIO_BUILD_MODE!==matrixProtocol.profile)throw refuseDevV1("invalid","matrix.capture-requires-release");
  const [{createNativeBuildCallerCapabilitiesV1},{parseBuildInvocationV1},{withJavascriptDependencyCaptureBindingsV1}]=await Promise.all([
    import("../../../🏗️build/📥️caller/🟦️.ts"),
    import("../../../🏗️build/🧭️invocation/🟦️.ts"),
    import("../../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts"),
  ]);
  const effective={...environment,SEMIO_BUILD_MODE:matrixProtocol.profile},{tool}=parseBuildInvocationV1([],effective);
  const original=createNativeBuildCallerCapabilitiesV1(workspace,matrixProtocol.prefix,tool,effective),policy=readScriptPolicy({version:1,owner:"dev:process-matrix:source-bindings",maximumElapsedMilliseconds:0});
  return withScriptProcessEnvelope(createScriptProcessEnvelope(policy,original,Date.now()),(invocation:ScriptInvocation)=>
    withScriptInvocationCapacityV1(invocation,capacityEnvironment,()=>
      withScriptInvocationSignalV1(invocation,signal,issued=>withJavascriptDependencyCaptureBindingsV1(workspace,issued,createIssuedResourceControlV1(issued,policy.owner,0),body)),
    ),
  );
}

/** 🧭️ Selects portable bindings for fleet captures and exact reproductions. */
export function captureUsesPortableBindingsV1(request:Readonly<{expectedDigest?:string}>,environment:NodeJS.ProcessEnv):boolean{
  return request.expectedDigest!==undefined||environment[fleetFetchSchema.definitions.Policy.const.offEnvironment]!=="off";
}

/** 📸️ Holds one newly admitted or exactly reproduced source generation across matrix birth and settlement. */
export async function withFreshProcessMatrixArgumentsV1<T>(workspace:string,argv:readonly string[],environment:NodeJS.ProcessEnv,run:(selected:readonly string[])=>Promise<T>,capacityEnvironment:Readonly<Record<string,string>>={}):Promise<T>{
  const request=processMatrixCaptureRequestV1(argv);
  if(request===undefined)return run(argv);
  if(forwarded(environment))throw refuseDevV1("invalid","matrix.capture-requires-fresh-invocation");
  return withCancellation(async stop=>{
    const base=checkoutSnapshotBaseV1(workspace,environment),warden=hostWardenDirectoryV1(hostCapacityDirectoryV1(environment));
    const guardWrite=processMatrixSnapshotDiskGuardV1(workspace,base,{hostHard:()=>{
      const state=readDiskWatermarkStateV1(warden);
      return state?.enabled===true&&state.mode==="enforce"&&state.level==="hard";
    }});
    guardWrite(0,0);
    await preflightProcessMatrixCaptureCompilerV1(workspace,argv,environment,capacityEnvironment,stop.signal);
    const [{ensureRootDependenciesV1},{rootCommandRegistryV1}]=await Promise.all([
      import("../../🗂️registry/🥾️provision/🟦️.ts"),
      import("../../🗂️registry/🟦️.ts"),
    ]);
    const {offEnvironment,installReadValue}=fleetFetchSchema.definitions.Policy.const;
    await ensureRootDependenciesV1(workspace,rootCommandRegistryV1(),"dev",stop.signal,{...environment,[offEnvironment]:environment[offEnvironment]??installReadValue});
    const relief=await admitBuildDiskV1(environment,{workspace,signal:stop.signal,heavy:true});
    try{
      const scope:CheckoutBindingScopeV1|undefined=captureUsesPortableBindingsV1(request,environment)
        ? capture=>withMatrixBindingsV1(workspace,environment,capacityEnvironment,stop.signal,(bindings,control)=>capture(bindings,control.signal))
        : undefined;
      return await withCheckoutSnapshotV1({workspace,environment,signal:stop.signal,omitGeneratedOutputs:true,guardWrite,...request,onProgress:progress=>process.stderr.write(progress.text+"\n")},async snapshot=>{
        stop.signal.throwIfAborted();
        return run([...matrixProtocol.prefix,birthSchema.$defs.HubProtocol.const.sourceCutFlag+"="+snapshot.digest]);
      },scope);
    }finally{await relief();}
  });
}

async function withCancellation<T>(body:(stop:AbortController)=>Promise<T>):Promise<T>{
  const stop=new AbortController(),cancel=()=>stop.abort(refuseDevV1("cancelled","matrix.capture-cancelled"));
  process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
  try{return await body(stop);}finally{process.off("SIGINT",cancel);process.off("SIGTERM",cancel);}
}

/** 🔭️ Observes the digest a fresh capture would seal by hashing the live files in place, creating nothing. */
export async function readProcessMatrixSourceDigestV1(workspace:string,environment:NodeJS.ProcessEnv,capacityEnvironment:Readonly<Record<string,string>>={}):Promise<string>{
  if(forwarded(environment))throw refuseDevV1("invalid","matrix.capture-requires-fresh-invocation");
  return withCancellation(stop=>withMatrixBindingsV1(workspace,environment,capacityEnvironment,stop.signal,(bindings,control)=>observeCheckoutSourceDigestV1({workspace,environment,signal:control.signal,portableDependencyBindings:bindings,omitGeneratedOutputs:true})));
}

/** 🩺️ Publishes the signed worker readiness observation under one freshly issued native invocation. */
export async function publishProcessMatrixWorkerReadinessCommandV1(workspace:string,environment:NodeJS.ProcessEnv,capacityEnvironment:Readonly<Record<string,string>>={}):Promise<void>{
  if(forwarded(environment))throw refuseDevV1("invalid","matrix.capture-requires-fresh-invocation");
  const argv=[...matrixProtocol.prefix,matrixProtocol.workerReadinessFlag],profile=matrixProtocol.profile,effective={...environment,SEMIO_BUILD_MODE:profile};
  const [{createNativeBuildCallerCapabilitiesV1},{parseBuildInvocationV1},{publishProcessMatrixReadinessV1}]=await Promise.all([
    import("../../../🏗️build/📥️caller/🟦️.ts"),
    import("../../../🏗️build/🧭️invocation/🟦️.ts"),
    import("../../../🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️process-matrix/🚦️readiness/🏠️local.ts"),
  ]);
  const {tool}=parseBuildInvocationV1([],effective),original=createNativeBuildCallerCapabilitiesV1(workspace,argv,tool,effective);
  const policy=readScriptPolicy({version:1,owner:"dev:process-matrix:worker-readiness",maximumElapsedMilliseconds:0});
  await withCancellation(stop=>withScriptProcessEnvelope(createScriptProcessEnvelope(policy,original,Date.now()),invocation=>
    withScriptInvocationCapacityV1(invocation,capacityEnvironment,()=>
      withScriptInvocationSignalV1(invocation,stop.signal,issued=>publishProcessMatrixReadinessV1(workspace,issued,createIssuedResourceControlV1(issued,policy.owner,readinessSchema.policy.commandMaximumMilliseconds),effective)),
    ),
  ));
}
