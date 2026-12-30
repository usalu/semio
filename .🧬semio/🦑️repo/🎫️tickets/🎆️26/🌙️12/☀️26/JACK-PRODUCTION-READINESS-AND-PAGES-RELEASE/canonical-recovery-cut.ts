import assert from "node:assert/strict";
import {releaseRunId} from "./release-run-cut";
const marker="[jack-canonical-lock-recovery] ";
type Times=Readonly<{startedAtMs:number;finishedAtMs:number}>;
/** 🧾 Reads exactly one canonical recovery identity, bound to its failed and online predecessors. */
export function parseCanonicalRecoveryCutV1(log:string,failed:string,online:string){
 const lines=log.split(/\r?\n/u).filter(line=>line.startsWith(marker));assert.equal(lines.length,1);
 const row=JSON.parse(lines[0]!.slice(marker.length));assert.deepEqual(Object.keys(row).sort(),["canonical","failed","online"]);assert.equal(row.failed,failed);assert.equal(row.online,online);assert.match(row.canonical,releaseRunId);assert.equal(new Set([row.failed,row.online,row.canonical]).size,3);return row.canonical as string;
}
/** 🔗 Requires the exact child start and successful finish inside the recorded recovery scope. */
export function requireCanonicalRecoveryCutV1(log:string,parent:Times,online:Times,child:Times,failed:string,onlineId:string){
 const id=parseCanonicalRecoveryCutV1(log,failed,onlineId),lines=log.split(/\r?\n/u),start=lines.flatMap((v,i)=>v.startsWith("Run "+id+": output and log ")?[i]:[]),end=lines.flatMap((v,i)=>v.startsWith("Run "+id+" ended with exit code 0:")?[i]:[]),receipt=lines.findIndex(v=>v.startsWith(marker));
 assert.equal(start.length,1);assert.equal(end.length,1);assert(start[0]!<end[0]!&&end[0]!<receipt);
 for(const row of [parent,online,child])assert(Number.isSafeInteger(row.startedAtMs)&&Number.isSafeInteger(row.finishedAtMs)&&row.startedAtMs<=row.finishedAtMs);
 assert(parent.startedAtMs<=child.startedAtMs&&child.finishedAtMs<=parent.finishedAtMs&&online.finishedAtMs<=child.startedAtMs);return id;
}
