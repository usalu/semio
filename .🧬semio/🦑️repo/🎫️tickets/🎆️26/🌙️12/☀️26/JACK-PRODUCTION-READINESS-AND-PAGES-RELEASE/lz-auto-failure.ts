import assert from "node:assert/strict";
import {isAbsolute} from "node:path";
import {releaseRunId} from "./release-run-cut";
/** 🧭 Selects the unique last failed workspace and its Cargo child from a complete lock log. */
export function parseLockRegistryFailureV1(log:string){
 const lines=log.split(/\r?\n/u),overlay=lines.filter(line=>/^\[stage\] overlay .+ \(refreshed\)$/u.test(line));assert.equal(overlay.length,1);const root=overlay[0]!.slice("[stage] overlay ".length,-" (refreshed)".length);assert(isAbsolute(root));
 const progress=lines.flatMap((line,index)=>{const m=/^\[stage\] \((\d+)\/(\d+)\) locking (.+)$/u.exec(line);return m?[{index,n:Number(m[1]),total:Number(m[2]),workspace:m[3]!}]:[]});assert(progress.length>0);const last=progress.at(-1)!;assert(Number.isSafeInteger(last.n)&&Number.isSafeInteger(last.total)&&last.n>=1&&last.n<=last.total);assert.equal(progress.filter(row=>row.n===last.n).length,1);assert(!isAbsolute(last.workspace)&&last.workspace.split("/").every(part=>part!==""&&part!=="."&&part!==".."&&!part.includes("\\")&&!part.includes(":")));const failures=lines.filter((line,index)=>index>last.index&&line.startsWith(last.workspace+": cargo ended with status 101:"));assert.equal(failures.length,1);const refs=[...failures[0]!.matchAll(/Run (\S+) ended with exit code (?:101(?::|$)|10$)/gu)];assert.equal(refs.length,1);assert.match(refs[0]![1]!,releaseRunId);assert.equal(lines.filter(line=>/^stage lock failed in [0-9]+(?:\.[0-9]+)? s$/u.test(line)).length,1);return {workspace:last.workspace,overlay:root,child:refs[0]![1]!};
}
