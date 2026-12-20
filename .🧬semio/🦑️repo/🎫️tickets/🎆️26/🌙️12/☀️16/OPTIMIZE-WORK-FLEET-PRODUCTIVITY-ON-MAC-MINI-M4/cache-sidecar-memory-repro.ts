import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {RemoteCacheStoreV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/💾️store/🟦️.ts";
import {openTreeDigestsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🏷️retention/🍂️staleness/🟦️.ts";
import {createCasStoreV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🗃️store/🟦️.ts";
import {heapSize,heapStats} from "bun:jsc";
const rows=Number(process.argv[2]??100000),mode=(process.argv[3]??"dry-run") as "off"|"dry-run"|"enforce",source=process.argv[4]??"/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server/v1/.retention/index.snapshot.jsonl";
const mb=(n:number)=>(n/1048576).toFixed(0)+"MB";
const say=(label:string)=>{const before=heapSize();Bun.gc(true);const stats=heapStats();console.log(label.padEnd(22),"heap",mb(before),"-> after gc",mb(heapSize()),"extra",mb(stats.extraMemorySize),"strings",stats.objectTypeCounts.string,"objects",stats.objectCount,"rss",mb(process.memoryUsage.rss()));};
const base=mkdtempSync(join(tmpdir(),"rcache-mem-")),dir=join(base,"cache");
const lines=readFileSync(source,"utf8").split("\n").filter(line=>line.startsWith("[")).slice(0,rows);
mkdirSync(join(dir,".retention"),{recursive:true});
const kept:string[]=[];
for(const line of lines){const [key,size]=JSON.parse(line) as [string,number];const path=join(dir,"v1",...key.split("/"));mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,new Uint8Array(Math.min(size,4096)));kept.push(line);}
writeFileSync(join(dir,".retention","index.snapshot.jsonl"),[JSON.stringify({version:1,savedAt:Date.now()}),...kept,JSON.stringify({end:kept.length})].join("\n")+"\n");
console.log("prepared",kept.length,"rows");say("baseline");
const tree=await openTreeDigestsV1("/Users/ueli/Documents/semio",join(base,"tree.jsonl"));
const store=await RemoteCacheStoreV1.open({directory:dir,identity:"mem",host:createCasStoreV1({root:join(base,"cas"),refuseOverCap:true}),maximumBytes:2**36,maximumEntryBytes:2**28,maximumAgeMilliseconds:0,graceMilliseconds:600000,blobBoundBytes:()=>2**36,retention:{minimumAgeMilliseconds:3600000,targetHours:48,consistencyBatch:1000,dropLogBytes:1048576},indexBytes:Math.floor(34359738368*0.12*0.21),startupScan:"await",...mode==="off"?{}:{staleness:{mode,tree,examples:5,recheckMilliseconds:1000,manifestNames:["input-manifest"]}}});
store.observeHeap(()=>heapSize());
console.log("opened",store.usage().entries,"rows");say("after open");
for(let round=0;round<3;round++){await store.collect();say("after collect "+round);}
await store.pinLive();say("after pinLive");
console.log(JSON.stringify(store.phases()));
await store.close();say("closed");
rmSync(base,{recursive:true,force:true});
