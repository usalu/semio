export function planGuardVerdictV1(input:{treeMegabytes:number;limitMegabytes:number;ceilingMegabytes:number;availableMegabytes?:number;reserveMegabytes:number;pressure?:string;settled:boolean}):{action:"continue"|"settle"|"refuse";reason?:"ceiling"|"pressure"|"unknown"|"memory"};
/** 🚦️ Whether one more slice read may start beside the running ones: nothing runs, or the count stays below `maximum` and the need fits the memory the host can give above the floor. */
export function sliceAdmitsV1(input:{hostMegabytes?:number;floorMegabytes?:number;availableMegabytes?:number;heldMegabytes?:number;runningMegabytes?:number;runningLoads?:number;needMegabytes?:number;maximum?:number}):boolean;
/** 🧮️ The most slice reads one host may run at once, from its cores and memory, between `lowest` and `highest`. */
export function sliceWorkerCapV1(input:{hostMegabytes?:number;cores?:number;megabytesPerRead?:number;coresPerRead?:number;lowest?:number;highest?:number}):number;
export const SLICE_LIMIT_FLOOR_MEGABYTES_V1:number;
export const SLICE_LIMIT_SOFT_BASIS_POINTS_V1:number;
export function sliceLimiterV1(ports?:ReturnType<typeof import("../../../../../🧱️job-limits/🐧️cgroup/🟦️.ts").cgroupPortsV1>):ReturnType<typeof import("../../../../../🧱️job-limits/🐧️cgroup/🟦️.ts").createCgroupLimiterV1>|undefined;
export function sliceCeilingMegabytesV1(input:{hostMegabytes?:number;hostCapBasisPoints?:number;maximumMegabytes?:number}):number;
export function sliceBookingV1(input:{declaredMegabytes?:number;learnedMegabytes?:number;unlearnedMegabytes?:number;maximumMegabytes?:number;hostMegabytes?:number;hostCapBasisPoints?:number;minimumMegabytes?:number;serviceLeftMegabytes?:number;measuredMegabytes?:number;measuredBasisPoints?:number}):{wantedMegabytes:number;minimumMegabytes:number};
export function sliceMeasuredFloorV1(input:{measuredMegabytes?:number;basisPoints?:number;reachableMegabytes?:number}):number;
export function sliceLeanMegabytesV1(input:{bookedMegabytes:number;floorMegabytes?:number;leanBasisPoints?:number}):number;
export function slicePlanCeilingMegabytesV1(input:{hostMegabytes?:number;ceilingBasisPoints?:number;planLimitMegabytes?:number}):number;
export function sliceLimitPolicyV1(service:{limitBytes:number;currentBytes:number;availableBytes?:number},marginMegabytes?:number,elasticity?:{maximumMegabytes?:number;hostShareBasisPoints?:number;hostFloorMegabytes?:number;hostMegabytes?:number;hostCapBasisPoints?:number;planCeilingMegabytes?:number},learnedMegabytes?:number):{kind:"job";memoryMegabytes:number;swapMegabytes:number;cpuShares:number;pids:number;softRatioBasisPoints:number;enforcement:"hard"}|undefined;
export function sliceAdmissionV1(input:{requestedMegabytes:number;availableMegabytes:number;floorMegabytes?:number;shareBasisPoints?:number;minimumMegabytes?:number;minimumWaveBasisPoints?:number}):{megabytes:number;reduced:boolean;waveBasisPoints:number};
export function sliceConcurrencyV1(input?:{hostMegabytes?:number;floorMegabytes?:number;peakMegabytes?:number;unlearnedMegabytes?:number;minimumMegabytes?:number;maximum?:number;availableMegabytes?:number;heldMegabytes?:number;largestMegabytes?:number}):number;
export function sliceRunAloneV1(input:{peakMegabytes?:number;hostMegabytes?:number;runningLoads?:number;reserveMegabytes?:number;ceilingBasisPoints?:number;headroomBasisPoints?:number}):{alone:boolean;reason:"unmeasured"|"busy"|"above-ceiling"|"alone";ceilingMegabytes:number;wantedMegabytes:number};
export function sliceClosureMegabytesV1(input:{projects?:number;baseMegabytes?:number;megabytesPerProject?:number;floorMegabytes?:number;fallbackMegabytes?:number}):number;
/** 📐️ The up-front booking of a load never measured and of unknown size: the guess or the share of the measured available memory beyond the reserve, whichever is larger. */
export function sliceUnmeasuredShareV1(input:{unmeasuredMegabytes:number;availableMegabytes?:number;reserveMegabytes?:number;shareBasisPoints?:number}):number;
export const SLICE_WARM_SCOPE_SUFFIX_V1:string;
export function sliceWarmBookingV1(input:{coldMegabytes?:number;warmMegabytes?:number}):{warm:boolean;measuredMegabytes:number};
export function sliceShrinkVerdictV1(input:{needMegabytes?:number;reachableMegabytes?:number;headroomBasisPoints?:number;level?:number;levels?:number}):Readonly<{shrink:boolean;level:number}>;

/** ✂️ The booking of a cut level. */
export function sliceCutBookingV1(input:{megabytes?:number;level?:number;from?:number;floorMegabytes?:number}):number;

export function sliceShrinkKeepV1(input:{keepMegabytes:number;learnedPeakMegabytes?:number;grantedMegabytes:number;minimumGivenMegabytes?:number;capMegabytes?:number;elapsedMilliseconds?:number;preludeMilliseconds?:number}):number|undefined;
