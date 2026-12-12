/** 🪫️ The declared retention budget of the graph worker.
 * @see ./🧬️schema/🔣️.json */
export type RetentionPolicyV1=Readonly<{version:1;belowBasisPoints:number;afterMilliseconds:number;marginBasisPoints:number;floorMegabytes:number;minimumGivenMegabytes:number;maximumShrinks:number;coldLoadPeakTargetMegabytes:number;preludeMilliseconds:number;idleShareBasisPoints:number;idleMinimumMegabytes:number;idleMaximumMegabytes:number}>;
export const RETENTION_POLICY_V1:RetentionPolicyV1;
/** 🪫️ The megabytes an idle resident process may keep on a host of `hostMegabytes` of physical memory. */
export function idleBudgetMegabytesV1(hostMegabytes:number,policy?:RetentionPolicyV1):number;
/** 🎯️ Whether the charged peak of a cold load meets the declared target. */
export function coldLoadWithinTargetV1(peakMegabytes:number,policy?:RetentionPolicyV1):boolean;
/** 🪫️ The state of a reservation watch between two looks. */
export type ReservationWatchStateV1=Readonly<{sinceMs:number;peakMegabytes:number}>;
/** 🪫️ One look at a held reservation: the state for the next look and, when it is to be cut, the megabytes it keeps. */
export function reservationWatchV1(previous:ReservationWatchStateV1|undefined,look:Readonly<{grantedMegabytes:number;observedMegabytes:number;nowMs:number;shrinks?:number}>,policy?:RetentionPolicyV1):Readonly<{state:ReservationWatchStateV1|undefined;keepMegabytes?:number}>;
