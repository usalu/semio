import {checkoutSnapshotBaseV1,withCheckoutSnapshotV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {SCRIPT_PROCESS_INVOCATION_ENV,createIssuedResourceControlV1,createScriptProcessEnvelope,readScriptPolicy,withScriptInvocationCapacityV1,withScriptInvocationSignalV1,withScriptProcessEnvelope} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {hostCapacityDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {hostWardenDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1,diskFactsInodeMarksV1,readDiskWatermarkStateV1,resolveDiskWatermarksV1,type DiskWatermarkFactsV1} from "../../../🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts";
import {createDiskWatermarkOverrideReaderV1,measureDiskPartitionFactsV1} from "../../../🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts";
import {admitBuildDiskV1} from "../../../🏗️build/🌡️host-capacity/💽️disk/🟦️.ts";
import birthSchema from "../🌱️birth/🧬️schema/🔣️.json" with {type:"json"};
import {refuseDevV1} from "../📖️texts/🟦️.ts";
import type {preflightExistingRepositoryCompilerV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📥️preflight.ts";

type CaptureVolumeV1=Readonly<{headroom:number;filesAvailable:boolean}>;
const matrixProtocol=birthSchema.$defs.ProcessMatrixProtocol.const;
const freshMatrix=(argv:readonly string[])=>argv.length===matrixProtocol.prefix.length&&matrixProtocol.prefix.every((word,index)=>argv[index]===word);

/** 🧮️ Budgets staged and in-flight source bytes against fresh physical space. */
export function processMatrixSnapshotDiskGuardV1(workspace:string,base:string,ports:Readonly<{measure?:(path:string)=>DiskWatermarkFactsV1|undefined;now?:()=>number;hostHard?:()=>boolean}>={}):(copiedBytes:number,pendingBytes:number)=>void {
  const override=createDiskWatermarkOverrideReaderV1({workspace}),policy=DISK_WATERMARK_POLICY_V1;
  const {measure=measureDiskPartitionFactsV1,now=Date.now,hostHard}=ports;
  const paths=[...new Set([workspace,base])];
  let reading:Readonly<{at:number;copied:number;headroom:number;filesAvailable:boolean}>|undefined;
  const volume=(path:string):CaptureVolumeV1=>{
    const facts=measure(path);
    if(!facts)throw refuseDevV1("refused","matrix.capture-volume-unreadable",{path});
    const configured=override().value,marks=resolveDiskWatermarksV1({platform:process.platform,totalBytes:facts.totalBytes,override:configured});
    const inodes=diskFactsInodeMarksV1(facts,policy);
    return {headroom:facts.freeBytes-marks.hardBytes,filesAvailable:inodes===undefined||facts.freeFiles!>=inodes.hardFiles};
  };
  return(copiedBytes,pendingBytes)=>{
    const at=now();
    if(!reading||at-reading.at>=policy.admission.pollMilliseconds||copiedBytes-reading.copied>=policy.usefulBytes||copiedBytes-reading.copied+pendingBytes>reading.headroom){
      if(hostHard?.())throw refuseDevV1("refused","matrix.capture-hard-watermark");
      const volumes=paths.map(volume);
      reading={at,copied:copiedBytes,headroom:Math.min(...volumes.map(row=>row.headroom)),filesAvailable:volumes.every(row=>row.filesAvailable)};
    }
    if(!reading.filesAvailable||copiedBytes-reading.copied+pendingBytes>reading.headroom)throw refuseDevV1("refused","matrix.capture-hard-watermark");
  };
}

/** 🔎️ Borrows existing compiler storage before a fresh capture without issuing a Hub launch grant. */
export async function preflightProcessMatrixCaptureCompilerV1(workspace:string,argv:readonly string[],environment:NodeJS.ProcessEnv,capacityEnvironment:Readonly<Record<string,string>>,signal:AbortSignal,inspect?:typeof preflightExistingRepositoryCompilerV1):Promise<void>{
  if(!freshMatrix(argv))throw refuseDevV1("invalid","matrix.capture-requires-fresh-invocation");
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

/** 📸️ Holds one newly admitted source generation across exact matrix birth and settlement. */
export async function withFreshProcessMatrixArgumentsV1<T>(workspace:string,argv:readonly string[],environment:NodeJS.ProcessEnv,run:(selected:readonly string[])=>Promise<T>,capacityEnvironment:Readonly<Record<string,string>>={}):Promise<T>{
  if(!freshMatrix(argv))return run(argv);
  if(environment[SCRIPT_PROCESS_INVOCATION_ENV]!==undefined||environment.SEMIO_SCRIPT_CAPABILITIES!==undefined)throw refuseDevV1("invalid","matrix.capture-requires-fresh-invocation");
  const stop=new AbortController(),cancel=()=>stop.abort(refuseDevV1("cancelled","matrix.capture-cancelled"));
  const unlisten=()=>{process.off("SIGINT",cancel);process.off("SIGTERM",cancel);};
  process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
  try{
    const base=checkoutSnapshotBaseV1(workspace,environment),warden=hostWardenDirectoryV1(hostCapacityDirectoryV1(environment));
    const guardWrite=processMatrixSnapshotDiskGuardV1(workspace,base,{hostHard:()=>{
      const state=readDiskWatermarkStateV1(warden);
      return state?.enabled===true&&state.mode==="enforce"&&state.level==="hard";
    }});
    guardWrite(0,0);
    await preflightProcessMatrixCaptureCompilerV1(workspace,argv,environment,capacityEnvironment,stop.signal);
    const relief=await admitBuildDiskV1(environment,{workspace,signal:stop.signal,heavy:true});
    try{
      return await withCheckoutSnapshotV1({workspace,environment,signal:stop.signal,omitGeneratedOutputs:true,guardWrite,onProgress:progress=>process.stderr.write(progress.text+"\n")},async snapshot=>{
        stop.signal.throwIfAborted();
        unlisten();
        return run([...argv,"--source-cut="+snapshot.digest]);
      });
    }finally{await relief();}
  }finally{unlisten();}
}
