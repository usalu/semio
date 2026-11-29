import {join,relative,sep} from "node:path";
import {laneLiveV1,lanePathsV1} from "./m70.ts";
/** 🫀️ The evidence that a build directory (a unit, a profile, a lane) has a live holder, gathered by the collector that wants to remove it: `lane` a live marker of a process that entered the lane, `lease` a compiler holding the build lease of the profile, `lock` the compiler's own lock file of the unit probed without waiting (`held` by a running compiler, `free` taken by us, `missing` no lock file, `unsupported` no lock backend on this platform) and `idleMilliseconds` the time since anything in it changed. */
export type BuildHolderEvidenceV1=Readonly<{lane:boolean;lease:boolean;lock:"held"|"free"|"missing"|"unsupported";idleMilliseconds:number}>;

/** 🫀️ Whether a build directory has a live holder and so is never removed, however old, superseded or over budget: any one proof suffices, because Cargo reuses a fresh unit without taking its lock or touching its time (`fingerprint/invoked.timestamp` vanishes under a running build), so only the lease of the profile or the marker of the lane covers a unit the build has planned but not yet started. Without a lock backend only the age speaks: a directory that changed within the grace counts as held. Pure; the one predicate of every collector that removes build directories (the stale unit collector and, through its lane marker, the lane removal).
 * @see ../🧱️units/🟦️.ts */
export function buildHolderLiveV1(evidence:BuildHolderEvidenceV1,graceMilliseconds:number):boolean{
 return evidence.lane||evidence.lease||evidence.lock==="held"||evidence.lock==="unsupported"&&evidence.idleMilliseconds<graceMilliseconds;
}

/** 🧭️ The lane a path below the unit-cache root `u` of a cache store belongs to (`<store>/u/l/<id>/...`), `undefined` for any other path. Pure. */
export function laneIdOfPathV1(store:string,path:string):string|undefined{
 const parts=relative(join(store,"u"),path).split(sep);
 return parts[0]==="l"&&parts.length>=2&&/^[a-z0-9]{1,12}$/u.test(parts[1]!)?parts[1]:undefined;
}

/** 🫀️ Whether the lane of a path has a live holder, probed anew at every call and never cached: a marker of the lane names a process by pid and start time, so a reused pid is no holder. Every directory below such a lane (a unit cargo prepared when its build started and fills hours later, an incremental session, a target) counts as held, whatever its last use; the one rule of every collector that removes below a lane. `live` is injectable for tests. @see ../🧱️units/🟦️.ts */
export function lanePathLivePortV1(store:string,nowMs:number,live:typeof laneLiveV1=laneLiveV1):(path:string)=>boolean{
 const root=join(store,"u");
 return path=>{const id=laneIdOfPathV1(store,path);return id!==undefined&&live(lanePathsV1(root,id),nowMs);};
}
