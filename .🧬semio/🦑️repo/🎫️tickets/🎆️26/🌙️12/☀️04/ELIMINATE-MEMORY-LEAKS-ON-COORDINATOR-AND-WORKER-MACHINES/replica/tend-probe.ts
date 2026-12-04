/** 🫗️ Compares the blob-holder search of the tend before and after the fix on the real local state: the old per-want scan (an id array, two buffers per row) against `CompactTableV1.holdersOf`, for the wants the fleet announces right now. Usage: `bun tend-probe.ts <worktree>`. */
import {heapStats} from "bun:jsc";
import {tablesV1,loadLocal} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {localPathsV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📇️book/🟦️.ts";
import {readOthersWantsV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🩹️blobs/🟦️.ts";
const worktree=process.argv[2]!,tables=tablesV1(),local=await loadLocal(localPathsV1(worktree),tables,"read"),{manifest}=tables;
const machine=JSON.parse(await Bun.file(`${worktree}/.cache/f/machine.json`).text()) as {storeRoot:string;originId:string};
const wants=[...new Set((await readOthersWantsV1(machine.storeRoot,machine.originId)).flatMap(record=>record.wants.map(want=>want.sha256)))];
const measure=(name:string,work:()=>unknown)=>{Bun.gc(true);const before=heapStats().objectCount,rss=process.memoryUsage().rss,started=performance.now();const result=work();const ms=performance.now()-started,peak=process.memoryUsage().rss;console.log(JSON.stringify({name,wants:wants.length,ms:Math.round(ms),objectsAllocatedBeforeGc:heapStats().objectCount-before,rssGrowthMB:Math.round((peak-rss)/1048576),result}));};
measure("old per-want scan",()=>wants.map(sha=>{for(const id of manifest.ids())if(manifest.operationAt(id)==="put"&&Buffer.from(manifest.sha.buffer,manifest.sha.byteOffset+id*32,32).equals(Buffer.from(sha,"hex")))return id;return -1;}));
measure("holdersOf one pass",()=>[...manifest.holdersOf(wants)]);
console.log(JSON.stringify({source:local.source,paths:tables.book.count}));
