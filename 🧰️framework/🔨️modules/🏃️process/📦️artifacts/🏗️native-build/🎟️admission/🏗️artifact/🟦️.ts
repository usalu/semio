import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../🔒️leases/🟦️.ts";
import {withContainedIssuedResourceControlV1,withRequestedIssuedResourceControlV1} from "../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {memoryCountersV1,startTelemetrySamplerV1} from "../../📈️telemetry/🟦️.ts";
import {createCargoOverheadSamplerV1} from "../../../../🏗️build/🌡️host-capacity/📡️sampling/📈️overhead/🟦️.ts";
import {readHostCapacityPlanV1,readLiveHostGrantV1} from "../../../../🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import {readHostCapacityPolicyV1} from "../../../../🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {requestHostCapacityUpgradeV1} from "../../../../🏗️build/🌡️host-capacity/🔼️upgrade/🟦️.ts";
import {availableParallelism} from "node:os";
import {setTimeout as delay} from "node:timers/promises";
import {existsSync,readdirSync,statSync} from "node:fs";
import {dirname,join} from "node:path";
import {ADMISSION_POLICY_V1,admissionBoundsV1,admissionMemoryBytesV1,appendUnitHistoryV1,parentCompilerMemoryAllowanceBytesV1,localUnitHistoryPathV1,readUnitHistoryV1,startAdmissionBrokerV1,unitHistoryPathV1,unitHistoryProfileV1,unitObservationV1,unitOutputBytesV1,type UnitRecordV1} from "../🟦️.ts";
import {createUnitWaitPublisherV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⏳️unit-waits/🟦️.ts";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import {grantGrowthPortV1} from "../🌱️growth-port/🟦️.ts";
import { sayNativeBuildV1 } from "../../📖️texts/🟦️.ts";

type Environment=Readonly<Record<string,string|undefined>>;
const hostPolicy=readHostCapacityPolicyV1(buildPolicy.hostCapacity);

/** 🪃️ Waits for the holder to activate or restore a verified reservation during compiler preparation. */
export async function awaitArtifactParentCompilerMemoryV1(environment:Environment,control:ResourceLeaseControl,sleep:(milliseconds:number,signal:AbortSignal)=>Promise<void>=(milliseconds,signal)=>delay(milliseconds,undefined,{signal})):Promise<number|undefined>{
 checkResourceLeaseControl(control);
 const allowance=parentCompilerMemoryAllowanceBytesV1(environment);
 if(allowance!==0)return allowance;
 const plan=readHostCapacityPlanV1(environment),claim=environment.SEMIO_HOST_CAPACITY_GRANT;
 if(plan===undefined||claim!==undefined&&claim!==plan.id)return allowance;
 const read=()=>readLiveHostGrantV1(environment,plan.id,hostPolicy);
 if(read()?.quiet===true)await requestHostCapacityUpgradeV1(environment,control);
 const deadline=Date.now()+hostPolicy.wait.heartbeatMilliseconds;
 if(read()?.lentSinceMs!==undefined)await control.publish({resource:"compiler:parent-reservation",mode:"shared",elapsedMs:0});
 while(read()?.lentSinceMs!==undefined){
  const remaining=Math.min(deadline-Date.now(),checkResourceLeaseControl(control)??Infinity);
  if(remaining<=0)break;
  try{await sleep(Math.min(hostPolicy.wait.pollMilliseconds,remaining),control.signal);}
  catch(error){throw control.signal.aborted?control.signal.reason:error;}
 }
 checkResourceLeaseControl(control);
 return parentCompilerMemoryAllowanceBytesV1(environment);
}

/** 🧩️ Chains the existing unit cache through the authoritative scheduler. */
export function artifactCompilerEnvironmentV1(environment:Environment,scheduler:string,broker:string,pass:string):Record<string,string|undefined>{
 const cached=environment.SEMIO_UNIT_CACHE!=="off"&&Boolean(environment.SEMIO_UNIT_CACHE_ROOT&&environment.SEMIO_UNIT_CACHE_WRAPPER);
 return {...environment,RUSTC_WRAPPER:cached?environment.SEMIO_UNIT_CACHE_WRAPPER:scheduler,...cached?{SEMIO_UNIT_CACHE_INNER:JSON.stringify([scheduler,environment.RUSTC??"rustc"]),SEMIO_UNIT_CACHE_BROKER_REPLAY:"on"}:{},[ADMISSION_POLICY_V1.brokerEnvironment]:broker,[ADMISSION_POLICY_V1.passEnvironment]:pass};
}

/** 🎟️ Holds the admission broker throughout the compiler child lifetime. */
export async function withArtifactCompilerAdmissionV1<T>(input:Readonly<{scheduler:string;environment:Environment;parallelism:number;profile:string;target:string;leaseDirectory:string;control:ResourceLeaseControl;historyRoot?:string}>,body:(environment:Environment,control:ResourceLeaseControl,readCompletedUnits:()=>readonly UnitRecordV1[])=>Promise<T>):Promise<T>{
 const physical=admissionMemoryBytesV1(),parallelism=availableParallelism(),parent=await awaitArtifactParentCompilerMemoryV1(input.environment,input.control),pass="artifact";
 const root=input.environment.SEMIO_UNIT_CACHE_ROOT,historyRoot=input.historyRoot??(root?join(dirname(root),"components"):undefined);
 const [history,localHistory]=historyRoot?await Promise.all([readUnitHistoryV1(unitHistoryPathV1(historyRoot)),readUnitHistoryV1(localUnitHistoryPathV1(historyRoot))]):[new Map(),new Map()];
 const revoked=new AbortController();
 let finishCompiler!:()=>void;
 const compilerSettled=new Promise<void>(resolve=>{finishCompiler=resolve;});
 const onGrowthRevoked=(reason:unknown):Promise<void>=>{revoked.abort(reason);return compilerSettled;};
 let historyWrites=Promise.resolve();
 const completed:UnitRecordV1[]=[];
 const onCompleted=(unit:UnitRecordV1):void=>{completed.push(unit);if(!historyRoot||input.control.signal.aborted||unit.cache||unit.peakRssBytes<=0)return;const directory=dirname(unit.artifact);if(!existsSync(directory))return;const row=unitObservationV1(unit,Math.max(0,unit.endMs-unit.startMs),unitOutputBytesV1(unit.artifact,readdirSync(directory),name=>statSync(join(directory,name)).size));if(row)historyWrites=historyWrites.then(()=>appendUnitHistoryV1(unitHistoryPathV1(historyRoot),[row],{leaseDirectory:input.leaseDirectory,control:input.control})).catch(error=>{sayNativeBuildV1("admission.admission-unit-history-append-failed",{String:String(error instanceof Error?error.message:String(error))});});};
 const bounds=admissionBoundsV1(physical,Math.min(input.parallelism,parallelism),parallelism,parent!==undefined),broker=await startAdmissionBrokerV1({hintDirectory:input.environment.SEMIO_HOST_CAPACITY_DIRECTORY,physicalBytes:bounds.physicalBytes,reserveBytes:bounds.reserveBytes,strictFinals:true,parentMemoryAllowanceBytes:parent,liveParentMemoryAllowanceBytes:()=>parentCompilerMemoryAllowanceBytesV1(input.environment),growth:await grantGrowthPortV1(input.environment),onGrowthRevoked,history,localHistory,onCompleted,onWaits:createUnitWaitPublisherV1(input.environment),log:line=>process.stderr.write(line+"\n")});
 let sampler:ReturnType<typeof startTelemetrySamplerV1>|undefined,previous:Readonly<{atMs:number;bytes:number}>|undefined;
 let failed=false;
 try{broker.registerPass({id:pass,profile:unitHistoryProfileV1(input.profile,false),target:input.target});const overhead=parent===undefined?undefined:createCargoOverheadSamplerV1();broker.observe({nonRustcBytes:overhead?process.memoryUsage.rss():0,swapOutBytesPerSecond:null});sampler=startTelemetrySamplerV1(input.control,async control=>{const counters=await memoryCountersV1(control),atMs=Date.now(),rate=previous&&counters.swappedOutBytes!==null?Math.max(0,(counters.swappedOutBytes-previous.bytes)*1000/Math.max(1,atMs-previous.atMs)):null;if(counters.swappedOutBytes!==null)previous={atMs,bytes:counters.swappedOutBytes};broker.observe({nonRustcBytes:overhead?await overhead(broker.runningSchedulerPids()):0,swapOutBytesPerSecond:rate});});const attempt=await withContainedIssuedResourceControlV1(input.control,scope=>withRequestedIssuedResourceControlV1(scope,0,control=>body(artifactCompilerEnvironmentV1(input.environment,input.scheduler,broker.endpoint,pass),control,()=>completed),revoked.signal));if(attempt.status==="failed")throw attempt.error;return attempt.value;}catch(error){failed=true;throw error;}finally{finishCompiler();try{await sampler?.stop();}finally{try{await broker.close();}finally{await historyWrites;if(!failed)checkResourceLeaseControl(input.control);}}}
}
