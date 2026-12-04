/** 🧮️ Measures the memory a replica needs for its state alone (checkpoint + log loaded into the tables, read mode) and for one full walk of the worktree, without opening the daemon. Usage: `bun state-heap-probe.ts <worktree> [walk]`.
 * @see ../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts */
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {heapStats} from "bun:jsc";
import {tablesV1,loadLocal} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {localPathsV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📇️book/🟦️.ts";
import {compileIgnoreV1,scanSharedV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🟦️.ts";
const worktree=process.argv[2]!,mb=(bytes:number)=>Math.round(bytes/1048576);
const report=(stage:string)=>{Bun.gc(true);const usage=process.memoryUsage(),heap=heapStats();console.log(JSON.stringify({stage,rssMB:mb(usage.rss),heapMB:mb(heap.heapSize),extraMB:mb(heap.extraMemorySize),objects:heap.objectCount,arrayBuffersMB:mb(usage.arrayBuffers),top:Object.entries(heap.objectTypeCounts).sort((a,b)=>b[1]-a[1]).slice(0,8)}));};
report("empty");
const tables=tablesV1(),local=await loadLocal(localPathsV1(worktree),tables,"read");
report(`loaded ${local.source} paths=${tables.book.count}`);
if(process.argv[3]==="walk"){
 let scanned=0,changed=0;
 const ignore=compileIgnoreV1(readFileSync(join(worktree,".gitignore"),"utf8"));
 const peak={rss:0};const timer=setInterval(()=>{peak.rss=Math.max(peak.rss,process.memoryUsage().rss);},200);
 await scanSharedV1(worktree,ignore,undefined,entry=>{scanned++;const id=tables.book.find(entry.path);if(id===undefined||tables.files.bytes[id]!==entry.bytes||tables.files.mtime[id]!==entry.mtimeMs)changed++;});
 clearInterval(timer);
 console.log(JSON.stringify({scanned,changed,peakRssMB:mb(peak.rss)}));
 report("walked");
}
