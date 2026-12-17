# Draft (not applied): refuse an unadmitted-run claim for a tree an ancestor grant already covers

Target file: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts`, function `admitUnadmittedTreeV1` (about line 307). Nothing below has been applied or run.

## Why here
`unadmittedWardenRootsV1` decides on the warden's own view (`listed` grants and `rows` of one tick, one tick of grace). When that view lacks the ancestor grant for two ticks, the claim goes to the gate. The gate then reads the grants itself (`readGrants`, passed to `review`) and has the authoritative list under its lock, but `review` only looks for an earlier unadmitted-run of the same pid. The gate-side check makes the claim safe whatever made the warden's view blind.

## Change 1: type of the options (add one injected port, default = real ancestry)
```diff
-export async function admitUnadmittedTreeV1(request:HostWardenAdmitRequestV1,options:Pick<HostCapacityPortsV1,"sample">&Readonly<{hostPolicy:HostCapacityPolicyV1;directory?:string;sleep?:(milliseconds:number)=>Promise<void>}>):Promise<"granted"|"refused">{
+export async function admitUnadmittedTreeV1(request:HostWardenAdmitRequestV1,options:Pick<HostCapacityPortsV1,"sample">&Readonly<{hostPolicy:HostCapacityPolicyV1;directory?:string;sleep?:(milliseconds:number)=>Promise<void>;ancestry?:(pid:number)=>readonly number[]}>):Promise<"granted"|"refused">{
```

## Change 2: the `review` callback (first statement of its body)
```diff
-   review:(host,grants)=>{const held=grants.find(
+   review:(host,grants)=>{const above=new Set((options.ancestry??coveringAncestryV1)(request.pid));if(grants.some(row=>row.pid!==request.pid&&row.operation!=="unadmitted-run"&&above.has(row.pid)))return"occupied";const held=grants.find(
```
(the rest of the line is unchanged)

## Change 3: the default ancestry, next to the function (docstring must start with an emoji, no comments inside definitions)
```ts
/** 🧬️ The pids above `pid` (nearest first, `pid` excluded), read from the platform process table; empty where the platform cannot tell.
 * @see ../../../../🪪️agent-sessions/🧭️ancestry/🟦️.ts */
const coveringAncestryV1=(pid:number):readonly number[]=>{try{return systemAncestryV1(process.platform,pid,32).map(row=>row.pid).filter(at=>at!==pid);}catch{return[];}};
```
plus the import `import {systemAncestryV1} from "../../../../🪪️agent-sessions/🧭️ancestry/🟦️.ts";` (path checked against the loop file imports: `../../../../🔖️identity/🟦️.ts` resolves to the same process-module root, the gate uses `../../../` from one level up).

## Effect
- `refused` is the existing answer; the claim stays a root only while the warden still believes it, and the next tick re-evaluates with a fresh view. No grant is written for a covered descendant, so the budget books the tree once (4000 MB), not 4000 + 2246.
- Open follow-up (not in this draft): a grant that was adopted before the guard exists stays until its holder exits. A release path (end the `unadmitted-run` grant when an ancestor holds a live non-claim grant) is a second, separate change. Schema-first purist note: a dedicated reason "covered" in `🧬️schema/🔣️.json` (`Reason` enum) and `HostReasonV1` would be cleaner than reusing "occupied".
