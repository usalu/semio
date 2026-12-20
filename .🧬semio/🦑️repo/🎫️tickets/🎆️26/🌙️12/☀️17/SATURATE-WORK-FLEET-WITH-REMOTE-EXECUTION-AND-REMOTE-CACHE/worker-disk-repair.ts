/** 🩹️ Answers the differences of `worker-disk-sweep.ts` through the supported authority republish: for every path whose coordinator file is the content of the newest journal event of the path (a put), one request `{path, sha256: coordinator, base: stale content of a worker}` into the drop directory of the authority. Workers that are retired or lag far behind (`--skip=g1-m04,g1-m05,g1-m18`) are not asked. A path that is absent on a worker is reported only.
 * Usage: bun worker-disk-repair.ts <worktree> <store> <sweep.jsonl>... [--skip=a,b] [--apply] */
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {createHash} from "node:crypto";
import {writeAuthorityBatchV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏛️authority/🟨️.mjs";
import {heldRestoreHistoryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🩹️held-release/↩️restore/🟨️.mjs";
import {heldReleaseHlcCompareV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🩹️held-release/🟨️.mjs";
const args=process.argv.slice(2),apply=args.includes("--apply"),skip=new Set((args.find(arg=>arg.startsWith("--skip="))??"--skip=").slice(7).split(",").filter(Boolean));
const [worktree,store,...files]=args.filter(arg=>!arg.startsWith("--"));
const rows=files.flatMap(file=>readFileSync(file,"utf8").split("\n").filter(Boolean).map(line=>JSON.parse(line))).filter(row=>row.error===undefined&&!skip.has(row.origin));
const byPath=new Map<string,typeof rows>();for(const row of rows)byPath.set(row.path,[...byPath.get(row.path)??[],row]);
const history=heldRestoreHistoryV1(store!,[...byPath.keys()]);
const requests:any[]=[],report:any[]=[];
for(const [path,list] of byPath){
 const disk=createHash("sha256").update(readFileSync(join(worktree!,path))).digest("hex");
 const newest=(history.get(path)??[]).reduce((best:any,row:any)=>best===undefined||heldReleaseHlcCompareV1(row.hlc,best.hlc)>0?row:best,undefined);
 const head=newest?.operation==="put"?newest.sha256:null,stale=list.filter(row=>!row.absent&&row.worker!==null&&row.worker!==disk&&row.coordinator===disk);
 const entry={path,workers:list.map(row=>`${row.origin}:${row.absent?"absent":row.worker.slice(0,8)}`),coordinator:disk.slice(0,8),head:head?.slice(0,8)??null,newestOrigin:newest?.origin};
 if(head!==disk){report.push({...entry,verdict:"coordinator-is-not-head"});continue;}
 if(stale.length===0){report.push({...entry,verdict:list.every(row=>row.absent)?"absent-only":"converged-meanwhile"});continue;}
 requests.push({version:1,path,sha256:disk,base:stale[0].worker,hlc:newest.hlc,origin:stale[0].origin,atMs:Date.now()});
 report.push({...entry,verdict:"republish"});
}
for(const row of report)console.log(JSON.stringify(row));
console.log(JSON.stringify({apply,requests:requests.length,paths:byPath.size}));
if(apply&&requests.length>0)console.log("batch",writeAuthorityBatchV1(worktree!,requests));
