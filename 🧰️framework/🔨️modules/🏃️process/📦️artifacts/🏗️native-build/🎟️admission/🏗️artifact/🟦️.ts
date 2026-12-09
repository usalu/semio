import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../🔒️leases/🟦️.ts";
import {withContainedIssuedResourceControlV1,withRequestedIssuedResourceControlV1} from "../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {memoryCountersV1,startTelemetrySamplerV1} from "../../📈️telemetry/🟦️.ts";
import {createCargoOverheadSamplerV1} from "../../../../🏗️build/🌡️host-capacity/📡️sampling/📈️overhead/🟦️.ts";
import {availableParallelism} from "node:os";
import {existsSync,readdirSync,statSync} from "node:fs";
import {dirname,join} from "node:path";
import {ADMISSION_POLICY_V1,admissionMemoryBytesV1,admissionMemoryShareV1,admissionReserveBytesV1,appendUnitHistoryV1,parentCompilerMemoryAllowanceBytesV1,localUnitHistoryPathV1,readUnitHistoryV1,startAdmissionBrokerV1,unitHistoryPathV1,unitHistoryProfileV1,unitObservationV1,unitOutputBytesV1,type UnitRecordV1} from "../🟦️.ts";
import {createUnitWaitPublisherV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⏳️unit-waits/🟦️.ts";
import {grantGrowthPortV1} from "../🌱️growth-port/🟦️.ts";
import { sayNativeBuildV1 } from "../../📖️texts/🟦️.ts";

type Environment=Readonly<Record<string,string|undefined>>;

/** 🧩️ Chains the existing unit cache through the authoritative scheduler. */
export function artifactCompilerEnvironmentV1(environment:Environment,scheduler:string,broker:string,pass:string):Record<string,string|undefined>{
 const cached=environment.SEMIO_UNIT_CACHE!=="off"&&Boolean(environment.SEMIO_UNIT_CACHE_ROOT&&environment.SEMIO_UNIT_CACHE_WRAPPER);
 return {...environment,RUSTC_WRAPPER:cached?environment.SEMIO_UNIT_CACHE_WRAPPER:scheduler,...cached?{SEMIO_UNIT_CACHE_INNER:JSON.stringify([scheduler,environment.RUSTC??"rustc"]),SEMIO_UNIT_CACHE_BROKER_REPLAY:"on"}:{},[ADMISSION_POLICY_V1.brokerEnvironment]:broker,[ADMISSION_POLICY_V1.passEnvironment]:pass};
}

/** 🎟️ Holds the admission broker throughout the compiler child lifetime. */
export async function withArtifactCompilerAdmissionV1<T>(input:Readonly<{scheduler:string;environment:Environment;parallelism:number;profile:string;target:string;leaseDirectory:string;control:ResourceLeaseControl;historyRoot?:string}>,body:(environment:Environment,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const physical=admissionMemoryBytesV1(),parallelism=availableParallelism(),parent=parentCompilerMemoryAllowanceBytesV1(input.environment),pass="artifact";
 const root=input.environment.SEMIO_UNIT_CACHE_ROOT,historyRoot=input.historyRoot??(root?join(dirname(root),"components"):undefined);
 const [history,localHistory]=historyRoot?await Promise.all([readUnitHistoryV1(unitHistoryPathV1(historyRoot)),readUnitHistoryV1(localUnitHistoryPathV1(historyRoot))]):[new Map(),new Map()];
 const revoked=new AbortController();
 let finishCompiler!:()=>void;
 const compilerSettled=new Promise<void>(resolve=>{finishCompiler=resolve;});
 const onGrowthRevoked=(reason:unknown):Promise<void>=>{revoked.abort(reason);return compilerSettled;};
 let historyWrites=Promise.resolve();
 const onCompleted=(unit:UnitRecordV1):void=>{if(!historyRoot||input.control.signal.aborted||unit.cache||unit.peakRssBytes<=0)return;const directory=dirname(unit.artifact);if(!existsSync(directory))return;const row=unitObservationV1(unit,Math.max(0,unit.endMs-unit.startMs),unitOutputBytesV1(unit.artifact,readdirSync(directory),name=>statSync(join(directory,name)).size));if(row)historyWrites=historyWrites.then(()=>appendUnitHistoryV1(unitHistoryPathV1(historyRoot),[row],{leaseDirectory:input.leaseDirectory,control:input.control})).catch(error=>{sayNativeBuildV1("admission.admission-unit-history-append-failed",{String:String(error instanceof Error?error.message:String(error))});});};
 const broker=await startAdmissionBrokerV1({hintDirectory:input.environment.SEMIO_HOST_CAPACITY_DIRECTORY,physicalBytes:admissionMemoryShareV1(physical,Math.min(input.parallelism,parallelism),parallelism),reserveBytes:admissionReserveBytesV1(physical),strictFinals:true,parentMemoryAllowanceBytes:parent,liveParentMemoryAllowanceBytes:()=>parentCompilerMemoryAllowanceBytesV1(input.environment),growth:await grantGrowthPortV1(input.environment),onGrowthRevoked,history,localHistory,onCompleted,onWaits:createUnitWaitPublisherV1(input.environment),log:line=>process.stderr.write(line+"\n")});
 let sampler:ReturnType<typeof startTelemetrySamplerV1>|undefined,previous:Readonly<{atMs:number;bytes:number}>|undefined;
 let failed=false;
 try{broker.registerPass({id:pass,profile:unitHistoryProfileV1(input.profile,false),target:input.target});const overhead=parent===undefined?undefined:createCargoOverheadSamplerV1();broker.observe({nonRustcBytes:overhead?process.memoryUsage.rss():0,swapOutBytesPerSecond:null});sampler=startTelemetrySamplerV1(input.control,async control=>{const counters=await memoryCountersV1(control),atMs=Date.now(),rate=previous&&counters.swappedOutBytes!==null?Math.max(0,(counters.swappedOutBytes-previous.bytes)*1000/Math.max(1,atMs-previous.atMs)):null;if(counters.swappedOutBytes!==null)previous={atMs,bytes:counters.swappedOutBytes};broker.observe({nonRustcBytes:overhead?await overhead(broker.runningSchedulerPids()):0,swapOutBytesPerSecond:rate});});const attempt=await withContainedIssuedResourceControlV1(input.control,scope=>withRequestedIssuedResourceControlV1(scope,0,control=>body(artifactCompilerEnvironmentV1(input.environment,input.scheduler,broker.endpoint,pass),control),revoked.signal));if(attempt.status==="failed")throw attempt.error;return attempt.value;}catch(error){failed=true;throw error;}finally{finishCompiler();try{await sampler?.stop();}finally{try{await broker.close();}finally{await historyWrites;if(!failed)checkResourceLeaseControl(input.control);}}}
}
