/** 🧱 A hard memory limit for every slice load: where cgroup v2 is delegated to the user, each load process gets its own leaf cgroup (a sibling of the service's, because a cgroup that holds processes cannot enable controllers for children) with `memory.max` = the service's limit minus its measured usage minus the safety margin, no swap and no `memory.high` (a throttle at 90% made an overrun crawl for the better part of an hour instead of ending as the typed `memory` refusal), and the kernel kills the whole group on an overrun (`memory.oom.group`, `cgroup.kill` on release), so an overrun costs only that load and the service never stalls at its own `memory.high`. Elsewhere (macOS, Windows, no delegation) `sliceLimiterV1` answers undefined and the pool's guard plus the process kill apply: one code path, one capability check.
 * @see ../🟨️.mjs */
import {cgroupPortsV1,createCgroupLimiterV1,detectCgroupV2V1} from "../../../../../🧱️job-limits/🐧️cgroup/🟦️.ts";

const MiB=1048576;
export const SLICE_LIMIT_FLOOR_MEGABYTES_V1=64;
export const SLICE_LIMIT_SOFT_BASIS_POINTS_V1=9000;

/** 🧭 The limiter of this host, or undefined where no cgroup v2 is delegated. */
export function sliceLimiterV1(ports=cgroupPortsV1()){
 const base=detectCgroupV2V1(ports);
 return base===undefined?undefined:createCgroupLimiterV1(base,ports);
}

/** 🧱 The most a learned peak may ever count for on this host: the elasticity maximum and `hostCapBasisPoints` of the physical memory (what the gate can grant a slice at all), so no stored history, however large, books a reservation the machine can never give.
 * @see ../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts */
export function sliceCeilingMegabytesV1({hostMegabytes=0,hostCapBasisPoints=10000,maximumMegabytes=0}){
 return Math.min(maximumMegabytes||Infinity,hostMegabytes>0?Math.floor(hostMegabytes*hostCapBasisPoints/10000):Infinity);
}

/** 📐 The memory one load books and the least it starts with, sized from this machine: what it is declared or learned to need (`declaredMegabytes` when the host's own limit sets it, else the learned peak capped by the elasticity maximum, never below the unlearned guess), capped at `hostCapBasisPoints` of the physical memory (a booking sized for a larger machine than this one is never granted: 8192 MB on a 16 GB host that also runs the replica daemon, three sidecars and the user's applications), but never below `minimumMegabytes`, the least a load starts with, and never above what the service limit still leaves (`serviceLeftMegabytes`, finite where a memory limit applies but no cgroup lends the load its own: a booking above it is cancelled at that limit anyway); a load that cannot get its booking in full starts with what is free once that covers the minimum.
 * @see ../../../../../../🌡️host-capacity/🧪️tests/📉️shrink/🟦️.ts */
export function sliceBookingV1({declaredMegabytes,learnedMegabytes=0,unlearnedMegabytes=0,maximumMegabytes=0,hostMegabytes=0,hostCapBasisPoints=10000,minimumMegabytes=0,serviceLeftMegabytes=Infinity,measuredMegabytes=0,measuredBasisPoints=10000}){
 const asked=declaredMegabytes??Math.max(Math.min(sliceCeilingMegabytesV1({hostMegabytes,hostCapBasisPoints,maximumMegabytes}),learnedMegabytes),unlearnedMegabytes),capped=hostMegabytes>0?Math.floor(hostMegabytes*hostCapBasisPoints/10000):Infinity,reachable=Math.min(capped,Math.max(serviceLeftMegabytes,SLICE_LIMIT_FLOOR_MEGABYTES_V1)),floor=sliceMeasuredFloorV1({measuredMegabytes,basisPoints:measuredBasisPoints,reachableMegabytes:reachable}),wanted=Math.max(floor,Math.max(0,Math.min(asked,Math.max(capped,minimumMegabytes),Math.max(serviceLeftMegabytes,SLICE_LIMIT_FLOOR_MEGABYTES_V1))));
 return{wantedMegabytes:wanted,minimumMegabytes:Math.max(floor,Math.min(minimumMegabytes,wanted))};
}

/** 🧷 The least a load of a measured peak is ever booked at: the peak with `basisPoints` of headroom, never more than `reachableMegabytes` (what the host can ever give a slice), 0 for an unmeasured load. A grant sampled from the free memory of one second never lies below it, so a worker measured at 4490 MB is not admitted again at 1838 MB.
 * @see ../🟨️.mjs
 * @see ../../../../../🧪️tests/🧷️grant-floor/🟦️.ts */
export function sliceMeasuredFloorV1({measuredMegabytes=0,basisPoints=10000,reachableMegabytes=Infinity}){
 return measuredMegabytes>0?Math.min(Math.ceil(measuredMegabytes*basisPoints/10000),reachableMegabytes):0;
}

/** 🪶 The least a load of a measured booking starts with, derived from that measurement and not from a constant: `leanBasisPoints` of what it is booked at, never below `floorMegabytes` (the least a load starts with at all) and never above the booking. A host that cannot give the full booking admits the load at this size and the worker cuts its waves to the grant (`SEMIO_SLICE_WAVE_BASIS_POINTS`), so a 16 GB host reads the slice in smaller waves instead of waiting for the whole peak of a bigger machine.
 * @see ../🟨️.mjs */
export function sliceLeanMegabytesV1({bookedMegabytes,floorMegabytes=0,leanBasisPoints=10000}){
 return Math.min(bookedMegabytes,Math.max(floorMegabytes,Math.ceil(bookedMegabytes*leanBasisPoints/10000)));
}

/** 🏃 Whether a load that is already minimal and measured (`peakMegabytes`) runs alone when the capacity broker cannot fund it: the run-alone rule of the compiler broker, so that a load smaller than the machine is never refused because other processes hold the memory the broker would lend. It runs when nothing else of the plan runs (`runningLoads` is 0) and what it will take (the peak with `headroomBasisPoints`) fits the hard ceiling, the lesser of `ceilingBasisPoints` of the physical memory and the physical memory less `reserveMegabytes`; a load above it, an unmeasured one or a machine of unknown memory is not admitted, so an impossible load still fails typed. The memory warden keeps guarding it.
 * @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts
 * @see ../../../../🧬️schema/🔣️.json `sliceRunAlone` */
export function sliceRunAloneV1({peakMegabytes=0,hostMegabytes=0,runningLoads=0,reserveMegabytes=0,ceilingBasisPoints=10000,headroomBasisPoints=10000}){
 const ceilingMegabytes=hostMegabytes>0?Math.max(0,Math.min(Math.floor(hostMegabytes*ceilingBasisPoints/10000),hostMegabytes-reserveMegabytes)):0,wantedMegabytes=peakMegabytes>0?Math.ceil(peakMegabytes*headroomBasisPoints/10000):0;
 const reason=!(peakMegabytes>0)?"unmeasured":runningLoads>0?"busy":wantedMegabytes>ceilingMegabytes?"above-ceiling":"alone";
 return{alone:reason==="alone",reason,ceilingMegabytes,wantedMegabytes};
}

/** 🏔️ The most one load may take before the plan guard refuses it (`planGuardVerdictV1`): the larger of the ceiling share of the physical memory and the plan limit, 0 where the guard is off or the memory unknown, so the kernel limit of a load never lies below the point where the guard settles and judges it.
 * @see ../🟨️.mjs */
export function slicePlanCeilingMegabytesV1({hostMegabytes=0,ceilingBasisPoints=0,planLimitMegabytes=Infinity}){
 const ceiling=hostMegabytes>0?Math.max(Math.floor(hostMegabytes*ceilingBasisPoints/10000),planLimitMegabytes):Infinity;
 return Number.isFinite(ceiling)?ceiling:0;
}

/** 📏 The policy of one load, which never reserves less than the peak earlier loads of this host were seen to need (`learnedMegabytes`, capped by the elasticity maximum), so builds that start while a plan runs queue behind the real use of the plan instead of shrinking the limit the next plan is given: given the service's own limit and usage, or undefined where the service has no limit. A host with more memory available than the service limit leaves is let lend the load `hostShareBasisPoints` of it (above `hostFloorMegabytes`), never beyond `maximumMegabytes` and never below what the service limit leaves. The kernel limit never lies below the plan ceiling plus the safety margin (`planCeilingMegabytes`): the kernel kills at `memory.max` without a settle, so a limit below the guard ceiling would make the kernel refuse a plan the guard (settle first, refuse only when memory, pressure or the ceiling say so) would let through. */
export function sliceLimitPolicyV1({limitBytes,currentBytes,availableBytes},marginMegabytes=0,{maximumMegabytes=0,hostShareBasisPoints=0,hostFloorMegabytes=0,hostMegabytes=0,hostCapBasisPoints=10000,planCeilingMegabytes=0}={},learnedMegabytes=0){
 if(!Number.isFinite(limitBytes))return undefined;
 const declared=Math.floor((limitBytes-currentBytes)/MiB)-marginMegabytes,lent=Number.isFinite(availableBytes)?Math.min(maximumMegabytes,Math.floor(availableBytes*hostShareBasisPoints/10000/MiB)-hostFloorMegabytes):0;
 const guarded=planCeilingMegabytes>0?planCeilingMegabytes+marginMegabytes:0,megabytes=Math.max(SLICE_LIMIT_FLOOR_MEGABYTES_V1,declared,lent,guarded,Math.min(sliceCeilingMegabytesV1({hostMegabytes,hostCapBasisPoints,maximumMegabytes}),learnedMegabytes));
 return{kind:"job",memoryMegabytes:megabytes,swapMegabytes:0,cpuShares:100,pids:0,softRatioBasisPoints:SLICE_LIMIT_SOFT_BASIS_POINTS_V1,enforcement:"hard"};
}

/** 🛟 What one slice load may reserve in the machine-wide gate: never more than the host can hand out, so a request can never wait for memory the host will never have (a host whose desktop holds half of its memory never has the 8 GB a learned peak asked for: the reservation waited for ever). `availableMegabytes` above `floorMegabytes` is what the gate can give while nothing of ours runs; `shareBasisPoints` of it is reserved (the rest is the margin against the sample moving), never below `minimumMegabytes` (the sane minimum a load starts with) and never more than requested. The load then runs with a narrower owner wave, `waveBasisPoints` of the usual one (the granted share of the request, between `minimumWaveBasisPoints` and 10000): slower, never never. Unknown availability changes nothing.
 * @see ../🟨️.mjs */
export function sliceAdmissionV1({requestedMegabytes,availableMegabytes,floorMegabytes=0,shareBasisPoints=10000,minimumMegabytes=1,minimumWaveBasisPoints=500}){
 const obtainable=Number.isFinite(availableMegabytes)?Math.max(minimumMegabytes,Math.floor(Math.max(0,availableMegabytes-floorMegabytes)*shareBasisPoints/10000)):Infinity,megabytes=Math.min(requestedMegabytes,obtainable);
 return{megabytes,reduced:megabytes<requestedMegabytes,waveBasisPoints:requestedMegabytes>0?Math.max(minimumWaveBasisPoints,Math.min(10000,Math.floor(megabytes*10000/requestedMegabytes))):10000};
}

/**
 * 🛡️ Decides what to do with a slice worker whose process tree passes the memory a plan may take: `continue` while the tree is within `limitMegabytes`, `refuse` at once above `ceilingMegabytes` (the absolute ceiling that nothing excuses), `settle` once when the tree is above the limit and the worker has not yet given back what it can (collect and shrink), and after the settle `refuse` only when the host is really endangered: the memory it can still give out is below `reserveMegabytes` (`memory`), unknown (`unknown`) or the memory pressure is `critical` (`pressure`; `warn` alone is the normal state of a busy 16 GB machine and refuses nothing while the reserve is there); otherwise `continue`.
 * @see ../../../../../🧠️memory/🧽️settle/🟨️.mjs
 */
export function planGuardVerdictV1({treeMegabytes,limitMegabytes,ceilingMegabytes,availableMegabytes,reserveMegabytes,pressure,settled}){
 if(treeMegabytes>ceilingMegabytes)return{action:"refuse",reason:"ceiling"};
 if(!(treeMegabytes>limitMegabytes))return{action:"continue"};
 if(!settled)return{action:"settle"};
 if(pressure==="critical")return{action:"refuse",reason:"pressure"};
 if(availableMegabytes===undefined)return{action:"refuse",reason:"unknown"};
 return availableMegabytes<reserveMegabytes?{action:"refuse",reason:"memory"}:{action:"continue"};
}

/** 🧮️ How many slice reads the host can carry at the same time: the memory the host can give them (what is available now plus what the running reads already hold, above the floor; the whole memory above the floor where `availableMegabytes` is not given) divided by the largest of the learned peak of a read, the largest reservation a running read holds, the unlearned size and the least a read is booked with, at least one and at most `maximum`; a host that cannot say its memory runs one read. A second read beside a first one asks the gate for memory that only the first one needs (the 08:45 deadlock: two plans of 6357 and 2850 MB reserved on a host with 3.9 GB available).
 * @see ../../../../../🧪️tests/🧮️slice-concurrency/🟦️.ts */
export function sliceConcurrencyV1({hostMegabytes=0,floorMegabytes=0,peakMegabytes=0,unlearnedMegabytes=0,minimumMegabytes=1,maximum=2,availableMegabytes=undefined,heldMegabytes=0,largestMegabytes=0}){
 if(!(hostMegabytes>0))return 1;
 const each=Math.max(peakMegabytes>0?peakMegabytes:unlearnedMegabytes,largestMegabytes,minimumMegabytes,1),give=availableMegabytes===undefined?hostMegabytes:Math.min(hostMegabytes,availableMegabytes+heldMegabytes),carry=Math.floor(Math.max(0,give-floorMegabytes)/each);
 return Math.max(1,Math.min(maximum,carry));
}

/** 🚦️ Whether one more slice read may start beside the running ones: nothing runs, or the reads run stay below `maximum` and what the running reads hold (`runningMegabytes`: for each the larger of its grant and its measured tree) plus what this read needs (`needMegabytes`: its own learned peak, never the largest peak of any scope) fits in the memory the host can give them above the floor (what is available now plus what the running reads hold, the whole memory where `availableMegabytes` is not given). A small read (a single project) therefore runs beside a large one (the whole closure) that a count by the largest peak would have kept waiting; equal reads are admitted exactly as `sliceConcurrencyV1` counts them. A host that cannot say its memory runs one read.
 * @see sliceConcurrencyV1
 * @see ../../../../../🧪️tests/🧮️slice-admission/🟦️.ts */
export function sliceAdmitsV1({hostMegabytes=0,floorMegabytes=0,availableMegabytes=undefined,heldMegabytes=0,runningMegabytes=0,runningLoads=0,needMegabytes=0,maximum=2}){
 if(runningLoads<=0)return true;
 if(!(hostMegabytes>0)||runningLoads>=maximum)return false;
 const give=availableMegabytes===undefined?hostMegabytes:Math.min(hostMegabytes,availableMegabytes+heldMegabytes);
 return runningMegabytes+Math.max(0,needMegabytes)<=Math.max(0,give-floorMegabytes);
}

/** 🧮️ The most slice reads one host may run at once, from its cores and memory: a read keeps about `coresPerRead` cores busy and a read of the host's own scale holds `megabytesPerRead`, so the cap is the smaller share, at least `lowest` and at most `highest`. The memory still decides per read (`sliceAdmitsV1`); the cap only bounds how many processes a host with room for many small reads starts.
 * @see ../../../../../🧪️tests/🧮️slice-admission/🟦️.ts */
export function sliceWorkerCapV1({hostMegabytes=0,cores=0,megabytesPerRead=4096,coresPerRead=2,lowest=2,highest=8}){
 if(!(hostMegabytes>0))return 1;
 const byMemory=Math.floor(hostMegabytes/megabytesPerRead),byCores=cores>0?Math.floor(cores/coresPerRead):highest;
 return Math.max(lowest,Math.min(highest,byMemory,byCores));
}

/** 📏 What a load of a scope never measured books, sized by the projects of its closure instead of one constant: a base for the worker plus `megabytesPerProject` for each project, never below `floorMegabytes`; a closure of unknown size books the flat `fallbackMegabytes`. The rate is calibrated on the measured peaks of whole-closure reads (1143 projects held 5393 to 6526 MB, a closure of tens of projects 355 to 617 MB).
 * @see ../🟨️.mjs
 * @see ../../../../../🧬️schema/🔣️.json `sliceHostElasticity` */
export function sliceClosureMegabytesV1({projects,baseMegabytes=0,megabytesPerProject=0,floorMegabytes=0,fallbackMegabytes=0}){
 return Number.isFinite(projects)&&projects>0&&megabytesPerProject>0?Math.max(floorMegabytes,Math.ceil(baseMegabytes+projects*megabytesPerProject)):fallbackMegabytes;
}

/** 🪶️ What a load of a scope never measured books up front: its prior (the closure estimate or the configured guess) raised to `floorMegabytes` (`hostFloorMegabytes` of the schema, the least a slice is ever booked at) and capped at the share of the headroom the host measurably has beyond the plan reserve, never below zero, so a first read never books what the machine cannot give (the cap wins where the headroom lies below the floor); unknown available memory books the prior at least at the floor.
 * @see ../../../../../🧬️schema/🔣️.json `sliceHostElasticity`
 * @see ./🧪️tests/🪶️unmeasured/🔣️.json */
export function sliceUnmeasuredBookingV1({unmeasuredMegabytes,availableMegabytes,floorMegabytes=0,reserveMegabytes=0,shareBasisPoints=0}){
 const wanted=Math.max(floorMegabytes,unmeasuredMegabytes);
 return Number.isFinite(availableMegabytes)?Math.min(wanted,Math.max(0,Math.floor((availableMegabytes-reserveMegabytes)*shareBasisPoints/10000))):wanted;
}

/** 🔒️ What a reservation is cut to while the plan runs: the cut the idle watch proposed, but during the prelude window of the load (`elapsedMilliseconds` below `preludeMilliseconds`) never below the peak this scope has been measured to need before, capped at `capMegabytes` (what the host can ever book a slice at: a stored peak above it never held a grant) so a long quiet prelude such as the tree inventory does not hand the memory back and make the owner phase wait to regrow it; after the prelude the learned peak no longer holds the grant (a load quiet for a long tail at 2.5 to 4 GB held 7546 MB for an hour and starved every cargo) and the cut goes down to what the watch proposed, the grow request regrows it; `undefined` when nothing worth giving back is left above the floor.
 * @see ../🟨️.mjs `relieve`
 * @see ../../../../../🧪️tests/🔒️shrink-keep/🟦️.ts */
export function sliceShrinkKeepV1({keepMegabytes,learnedPeakMegabytes=0,grantedMegabytes,minimumGivenMegabytes=0,capMegabytes=Infinity,elapsedMilliseconds=0,preludeMilliseconds=Infinity}){
 const peak=Number.isFinite(learnedPeakMegabytes)&&elapsedMilliseconds<preludeMilliseconds?Math.ceil(Math.min(learnedPeakMegabytes,capMegabytes)):0,keep=Math.max(keepMegabytes,peak);
 return grantedMegabytes-keep>=Math.max(1,minimumGivenMegabytes)?keep:undefined;
}

/** 🔥 The scope under which the peaks of loads that started from a warm memo are learned: the plain scope and a suffix, so a warm peak never mixes with the cold one.
 * @see ../🟨️.mjs */
export const SLICE_WARM_SCOPE_SUFFIX_V1="\u0000warm";

/** 🔥 What a load books when an earlier load of the same scope finished: that load sealed its memo and owner checkpoints, so this one restores them and reads only what changed. It books the peak measured for such warm loads (the memo restore plus the delta); until one is measured it books the cold peak, never a guess. A scope without a finished load is cold.
 * @see ../../../../../🧪️tests/🔥️warm-booking/🟦️.ts */
export function sliceWarmBookingV1({coldMegabytes=0,warmMegabytes=0}){
 const warm=coldMegabytes>0;
 return{warm,measuredMegabytes:warm&&warmMegabytes>0?warmMegabytes:coldMegabytes};
}

/** 📉 What a load does when its measured need outgrows its grant: shrink when the need (with `headroomBasisPoints`) is above what the host can ever give tracked work (`reachableMegabytes`), by one cut level per doubling it is over and never past the last level, instead of waiting for memory that will not be free; a host of unknown size or the last level never shrinks. The finished owners survive the restart in the owner checkpoint.
 * @see ../../../../../🧪️tests/📉️shrink-verdict/🟦️.ts */
export function sliceShrinkVerdictV1({needMegabytes=0,reachableMegabytes=Infinity,headroomBasisPoints=10000,level=0,levels=0}){
 const wanted=Math.ceil(needMegabytes*headroomBasisPoints/10000);
 if(!Number.isFinite(reachableMegabytes)||!(reachableMegabytes>0)||level>=levels||!(wanted>reachableMegabytes))return Object.freeze({shrink:false,level});
 return Object.freeze({shrink:true,level:Math.min(levels,level+Math.max(1,Math.ceil(Math.log2(wanted/reachableMegabytes))))});
}

/** ✂️ What a booking of `megabytes` made at cut level `from` needs once the work is cut to level `level`: each level halves the projects read at once, so it halves the heap (rounded up), never below `floorMegabytes` (one owner per batch) and never above the uncut booking; a level at or below `from` leaves it alone. A replacement worker carries the heap that ended its predecessor and the learned peak of the scope: both name the need of the cut they were measured at, so a refusal of the gate that cuts deeper must lower both, or the next booking asks the gate for the same megabytes again.
 * @see ./🧪️tests/✂️cut-booking */
export function sliceCutBookingV1({megabytes=0,level=0,from=0,floorMegabytes=0}){
 if(!(megabytes>0)||!(level>from))return megabytes;
 return Math.min(megabytes,Math.max(floorMegabytes,Math.ceil(megabytes/2**(level-from))));
}
