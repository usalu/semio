import {heapStats} from "bun:jsc";
import {createPackedRowStoreV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🗜️packed-rows/🟨️.mjs";
import {workspace} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🗜️packed-rows/🧪️tests/🧰️synthetic/🟦️.ts";
const snap=()=>{Bun.gc(true);Bun.gc(true);const s=heapStats();return {heap:s.heapSize,extra:s.extraMemorySize,objs:s.objectCount,rss:process.memoryUsage().rss,ab:process.memoryUsage().arrayBuffers};};
const a=snap();const table=createPackedRowStoreV1();
for(const o of workspace(200,100,20))for(const r of o.rows)table.put(r.kind,r.path,r.fact);
const b=snap(),n=table.size();
console.log(JSON.stringify({rows:n,heapPerRow:(b.heap-a.heap)/n,extraPerRow:(b.extra-a.extra)/n,objs:b.objs-a.objs,abPerRow:(b.ab-a.ab)/n,estimate:table.stats().bytes/n,stats:table.stats()}));
