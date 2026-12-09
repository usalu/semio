import {createHash} from "node:crypto";
import {recordHostPhasesV1,updateHostEstimateStoreV1,hostCapacityDirectoryV1,readHostEstimateStoreV1,hostClassBoundV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../🌡️host-capacity/🎛️control/🟦️.ts";
import {jobEstimateV1} from "../../🧱️job-limits/🟦️.ts";
import {schedulerLearnedPeaksV1,SCHEDULER_POLICY_V1} from "../🟦️.ts";
import {createFileSchedulerStoreV1,schedulerDirectoryV1,type SchedulerStoreV1,type SchedulerStorePortsV1} from "../💾️store/🟦️.ts";

/** 📈️ Opens the host-wide scheduler store whose finished jobs teach the learned memory estimates of their class (`schedulerLearnedPeaksV1`), so the next reservation and hard limit of that class follow what the jobs of all agents really peaked at. */
export function openHostSchedulerStoreV1(environment:NodeJS.ProcessEnv=process.env,now:()=>number=Date.now,onWait?:SchedulerStorePortsV1["onWait"]):SchedulerStoreV1{
 const directory=hostCapacityDirectoryV1(environment);
 return createFileSchedulerStoreV1(schedulerDirectoryV1(environment),SCHEDULER_POLICY_V1,{now,...onWait?{onWait}:{},onEvents:(events,state)=>{
  const peaks=schedulerLearnedPeaksV1(events,state);if(peaks.length===0)return;
  void updateHostEstimateStoreV1(directory,BUILD_HOST_CAPACITY_POLICY_V1,store=>peaks.reduce((next,peak)=>recordHostPhasesV1(BUILD_HOST_CAPACITY_POLICY_V1,next,[peak.class],"scheduler",peak.peakMegabytes,{jobs:1,peakMegabytes:peak.peakMegabytes,activeMilliseconds:1000,peakAtMilliseconds:0,endedAtMs:now(),keepPeak:true}),store),{now}).catch(()=>undefined);
 }});
}

/** 📏️ The estimate of a job class: the learned peak of the host when the class has measured one, else the floor. */
export async function scheduledEstimateV1(className:string,floorMegabytes:number,environment:NodeJS.ProcessEnv,now:()=>number=Date.now){
 let learned:number|undefined;
 try{const bound=hostClassBoundV1(BUILD_HOST_CAPACITY_POLICY_V1,readHostEstimateStoreV1(hostCapacityDirectoryV1(environment)),[className],now());if(bound.source==="measured")learned=bound.megabytes;}catch{}
 return jobEstimateV1(className,floorMegabytes,learned);
}

/** 🏷️ The capacity class of the host graph service itself: it holds the fact index, so it learns its own peak and never shares a class with the clients that only execute. */
export const HOST_SERVICE_CLASS_V1="service:graph";

/** 🌐️ Records the peak resident size of the host service, bounded by the resident limit it enforces on itself, so one leak or spike cannot teach a reservation above what the service is allowed to hold. */
export async function recordHostServicePeakV1(environment:NodeJS.ProcessEnv,peakMegabytes:number,boundMegabytes:number,now:()=>number=Date.now):Promise<void>{
 const bounded=Math.max(1,Math.min(Math.round(peakMegabytes),Math.round(boundMegabytes)));
 await updateHostEstimateStoreV1(hostCapacityDirectoryV1(environment),BUILD_HOST_CAPACITY_POLICY_V1,store=>recordHostPhasesV1(BUILD_HOST_CAPACITY_POLICY_V1,store,[HOST_SERVICE_CLASS_V1],"service",bounded,{jobs:1,peakMegabytes:bounded,activeMilliseconds:1000,peakAtMilliseconds:0,endedAtMs:now(),keepPeak:true}),{now});
}

/** 🏷️ The capacity class of one slice load of the host graph service: the only place the peak of a slice is learned (the host estimate store, with its decay, quantile and outlier rules), so no second file can disagree with the gate. */
export const HOST_SLICE_CLASS_V1="slice:graph";

/** 🧭️ The capacity classes of one slice load, general to specific: all slice loads, then the loads of one selection kind (`owners`, `tasks`, ...; whole-workspace reads have none: they are their own scope), then the loads of one scope (its root), so a scope books what it itself was measured to need, a scope never measured books what narrow reads of its kind needed, and a narrow read never inherits the peak of a whole-workspace or ready read.
 * @see ./🧪️tests/🟦️.ts */
export function hostSliceLineageV1(scope?:string,kind?:string):readonly string[]{
 return[HOST_SLICE_CLASS_V1,...kind===undefined||kind==="all"?[]:[`${HOST_SLICE_CLASS_V1}/kind:${kind}`],...scope===undefined?[]:[`${HOST_SLICE_CLASS_V1}/${createHash("sha256").update(scope).digest("hex").slice(0,12)}`]];
}

/** 🎯️ The quantile of its recorded peaks a scope books (p95, linear between ranks): the measured peak without being pinned by the single largest run, to which the pool adds its booking margin. */
export const HOST_SLICE_QUANTILE_BASIS_POINTS_V1=9500;

/** 📐️ The linear-interpolated quantile of `values` (any order, at least one). */
export function percentileV1(values:readonly number[],basisPoints:number):number{
 const sorted=[...values].sort((left,right)=>left-right),rank=(sorted.length-1)*basisPoints/10000,low=Math.floor(rank);
 return sorted[low]!+(sorted[Math.min(low+1,sorted.length-1)]!-sorted[low]!)*(rank-low);
}

/** 📉️ How many of the newest recorded slice peaks cap the booking: the booking never exceeds the highest of them once that many exist, so a measured drop (a fix that makes the read smaller) reaches the next reservation after this many loads, while the quantile of the whole window still governs a rise. */
export const HOST_SLICE_RECENT_SAMPLES_V1=3;

/** 📉️ The highest of the newest `HOST_SLICE_RECENT_SAMPLES_V1` recorded peaks, undefined while fewer are recorded; a pure function of the stored samples.
 * @see ./🧪️tests/🟦️.ts */
export function recentSlicePeakV1(samples:readonly Readonly<{atMs:number;peakMegabytes?:number}>[]):number|undefined{
 const newest=samples.filter(sample=>sample.peakMegabytes!==undefined).sort((left,right)=>right.atMs-left.atMs).slice(0,HOST_SLICE_RECENT_SAMPLES_V1);
 return newest.length<HOST_SLICE_RECENT_SAMPLES_V1?undefined:Math.max(...newest.map(sample=>sample.peakMegabytes!));
}

/** 🍰 The peak a class of slice loads was measured to need: the {@link HOST_SLICE_QUANTILE_BASIS_POINTS_V1} quantile of its newest `estimates.maximumSamples` peaks (loads cut off at `ceilingMegabytes` left out while enough complete ones remain), never above the highest of its newest `HOST_SLICE_RECENT_SAMPLES_V1` peaks nor the ceiling; undefined below `estimates.minimumSamples` recorded peaks. */
export function sliceClassPeakV1(store:Parameters<typeof hostClassBoundV1>[1],className:string,ceilingMegabytes:number):number|undefined{
 const rules=BUILD_HOST_CAPACITY_POLICY_V1.estimates,recent=(store.classes[className]?.samples??[]).filter(sample=>sample.peakMegabytes!==undefined).sort((left,right)=>right.atMs-left.atMs).slice(0,rules.maximumSamples);
 if(recent.length<rules.minimumSamples)return undefined;
 const complete=recent.filter(sample=>sample.peakMegabytes!<ceilingMegabytes),basis=complete.length>=rules.minimumSamples?complete:recent;
 return Math.max(0,Math.min(Math.ceil(percentileV1(basis.map(sample=>sample.peakMegabytes!),HOST_SLICE_QUANTILE_BASIS_POINTS_V1)),recentSlicePeakV1(recent)??Infinity,ceilingMegabytes));
}

/** 🍰 The peak, in megabytes, a slice load of this host was measured to need, never above `ceilingMegabytes` (what the gate can ever grant a slice on this machine) and 0 while nothing is measured or the store cannot be read: a stored history never makes the host unable to start. A load cut off at the ceiling (its recorded peak is the ceiling, bounded by `recordHostSlicePeakV1`) only proves that a plan can need all of it, not what a generation holds: such samples are left out while at least `estimates.minimumSamples` complete ones remain, so two cut loads among sixteen no longer pin the booking of every later generation at the ceiling (7536 MB booked for plans that held 3.1 to 4.9 GB; the plan grows in place when a generation really needs more). For a `scope` that has at least `estimates.minimumSamples` runs it is the {@link HOST_SLICE_QUANTILE_BASIS_POINTS_V1} quantile of its newest `estimates.maximumSamples` recorded peaks; a scope with fewer runs reads the class of its selection `kind` by the same law and, for a narrow kind (anything but `all`) that has too few runs too, answers 0 (unmeasured: the pool books its authored prior, never the history of other kinds); only a whole-workspace or kind-less read falls back to the host-wide class (decayed quantile of the store). The booking also follows a drop at once: once the newest `HOST_SLICE_RECENT_SAMPLES_V1` loads are recorded, the booking never exceeds the highest of their peaks (an unscoped read adds the estimate margin), so a fix that cuts the peak of a read is booked after three loads and not after sixteen; a later larger read grows its grant in place. */
export function learnedHostSlicePeakV1(environment:NodeJS.ProcessEnv,ceilingMegabytes:number,now:()=>number=Date.now,scope?:string,kind?:string,exact:boolean=false):number{
 try{
  const store=readHostEstimateStoreV1(hostCapacityDirectoryV1(environment)),narrow=kind!==undefined&&kind!=="all",leaf=(own?:string)=>hostSliceLineageV1(own,kind).at(-1)!;
  if(scope!==undefined){const own=sliceClassPeakV1(store,leaf(scope),ceilingMegabytes);if(own!==undefined)return own;if(exact)return 0;}
  if(narrow)return sliceClassPeakV1(store,leaf(),ceilingMegabytes)??0;
  if(scope!==undefined)return learnedHostSlicePeakV1(environment,ceilingMegabytes,now);
  const bound=hostClassBoundV1(BUILD_HOST_CAPACITY_POLICY_V1,store,hostSliceLineageV1(),now()),recentPeak=recentSlicePeakV1(store.classes[HOST_SLICE_CLASS_V1]?.samples??[]),margin=BUILD_HOST_CAPACITY_POLICY_V1.estimates.marginBasisPoints;
  return bound.source==="measured"?Math.max(0,Math.min(bound.megabytes,recentPeak===undefined?Infinity:Math.ceil(recentPeak*(10000+margin)/10000),ceilingMegabytes)):0;
 }catch{return 0;}
}

/** 🍰 Records the peak one slice load reached, bounded by `ceilingMegabytes`, so one spike or a killed load cannot teach a booking above what the machine can give. */
export async function recordHostSlicePeakV1(environment:NodeJS.ProcessEnv,peakMegabytes:number,ceilingMegabytes:number,now:()=>number=Date.now,scope?:string,kind?:string):Promise<void>{
 const bounded=Math.max(1,Math.min(Math.round(peakMegabytes),Math.round(ceilingMegabytes)));
 await updateHostEstimateStoreV1(hostCapacityDirectoryV1(environment),BUILD_HOST_CAPACITY_POLICY_V1,store=>recordHostPhasesV1(BUILD_HOST_CAPACITY_POLICY_V1,store,hostSliceLineageV1(scope,kind),"slice",bounded,{jobs:1,peakMegabytes:bounded,activeMilliseconds:1000,peakAtMilliseconds:0,endedAtMs:now(),keepPeak:true}),{now});
}
