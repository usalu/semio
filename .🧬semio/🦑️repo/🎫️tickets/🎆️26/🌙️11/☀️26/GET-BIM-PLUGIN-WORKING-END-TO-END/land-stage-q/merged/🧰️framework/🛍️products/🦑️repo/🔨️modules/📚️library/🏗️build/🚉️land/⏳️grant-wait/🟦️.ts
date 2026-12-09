import type {LandPolicyV1} from "../🟦️.ts";

/** ⏳️ The rule of the capacity wait: the policy rule with an optional `deadlineMilliseconds`. The policy sets none, a queued check waits until it is admitted or cancelled; a seam of a test may set one. */
export type LandGrantRuleV1=Omit<LandPolicyV1["gates"]["grantWait"],"deadlineMilliseconds">&Readonly<{deadlineMilliseconds?:number}>;

/** ⏳️ What the capacity wait of one gate run looks at: the milliseconds its finished waits took, when the wait of the current file began (absent while nothing waits), the clock, whether the fleet was already asked for the current file and when the last progress line was said. */
export type LandGrantWaitInputV1=Readonly<{finishedMs:number;waitingSinceMs?:number;nowMs:number;offloaded:boolean;progressedAtMs?:number}>;

/** ⏳️ What a gate does now: the time it has waited in total, what is left of its capacity deadline (unbounded without one), whether that is spent, whether to ask the fleet to run the waiting file and whether to say where the wait stands. */
export type LandGrantWaitV1=Readonly<{waitedMs:number;remainingMs:number;expired:boolean;offload:boolean;progress:boolean}>;

/** ⏳️ Judges the capacity wait of the test files of one gate run: they wait together, so the time of every finished wait and of the current one counts against one deadline (the time a file runs never does), and the gate asks the fleet to take a file that waited past `offloadAfterMilliseconds` once and says every `progressMilliseconds` where it stands. A pure function.
 * @see ../🔣️.json */
export function landGrantWaitV1(rule:LandGrantRuleV1,input:LandGrantWaitInputV1):LandGrantWaitV1{
 const current=input.waitingSinceMs===undefined?0:Math.max(0,input.nowMs-input.waitingSinceMs),waitedMs=input.finishedMs+current,remainingMs=rule.deadlineMilliseconds===undefined?Number.POSITIVE_INFINITY:Math.max(0,rule.deadlineMilliseconds-waitedMs);
 return Object.freeze({waitedMs,remainingMs,expired:remainingMs===0,offload:!input.offloaded&&input.waitingSinceMs!==undefined&&current>=rule.offloadAfterMilliseconds,progress:input.waitingSinceMs!==undefined&&input.nowMs-Math.max(input.progressedAtMs??input.waitingSinceMs,input.waitingSinceMs)>=rule.progressMilliseconds});
}
