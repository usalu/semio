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

await store.collect();
const index=(store as unknown as {index:any}).index;{let n=0,m=0,a=0;for(const row of index.rows()){n++;if(index.alive(row))a++;if(index.hasMeta(row))m++;}console.log("index rows",n,"alive",a,"meta",m,"usage",store.usage().entries);}const CAS="/Users/ueli/.cache/semio/cas/v1/o",{lstatSync}=await import("node:fs");
const sizeOf=(hex:string):number=>{try{return lstatSync(`${CAS}/${hex.slice(0,2)}/${hex.slice(2)}`).size;}catch{return 0;}};
type Row={key:string;slot:string;storedAt:number;accessed:number;state:string;refs:string[]};
const list:Row[]=[];
for(const row of index.rows()){if(!index.alive(row)||index.keyspaceOf(row)==="cas")continue;const verdict=index.verdictOf(row),slot=index.slotOf(row);if(slot===undefined)continue;list.push({key:index.key(row),slot,storedAt:index.storedAtOf(row)??0,accessed:index.accessedOf(row),state:verdict?.state??"none",refs:Array.from(index.refIds(row) as ArrayLike<number>,(id:number)=>index.digests.hex(id))});}
const bySlot=new Map<string,Row[]>();for(const row of list)(bySlot.get(row.slot)??bySlot.set(row.slot,[]).get(row.slot)!).push(row);
const states:Record<string,number>={};for(const row of list)states[row.state]=(states[row.state]??0)+1;
console.log("list with slot",list.length,"slots",bySlot.size,"states",JSON.stringify(states));
let history=0,laggingWins=0,liveOlderOnly=0,twoLive=0;const dropTime=new Map<number,Set<string>>(),keepBy=(rule:(rs:Row[])=>Row[])=>{const keep=new Set<string>();for(const rs of bySlot.values())for(const row of rule(rs))keep.add(row.key);return keep;};
for(const rs of bySlot.values()){if(rs.length<2)continue;history++;rs.sort((a,b)=>a.storedAt-b.storedAt);const newest=rs[rs.length-1]!,live=rs.filter(row=>row.state==="live"||row.state==="grace");if(live.length>=2)twoLive++;if(newest.state!=="live"&&newest.state!=="grace"&&live.length>0){laggingWins++;if(live.length>0)liveOlderOnly++;}}
console.log("slots with history",history,"newest-by-time is not live but an older entry is (a lagging write won)",laggingWins,"slots with two or more live entries",twoLive);
const all=new Set<string>();for(const row of list)for(const hex of row.refs)all.add(hex);
const bytesOf=new Map<string,number>();const size=(hex:string)=>{let s=bytesOf.get(hex);if(s===undefined){s=sizeOf(hex);bytesOf.set(hex,s);}return s;};
const report=(label:string,keep:Set<string>)=>{const kept=new Set<string>();for(const row of list)if(keep.has(row.key))for(const hex of row.refs)kept.add(hex);let freed=0,n=0;for(const hex of all)if(!kept.has(hex)){freed+=size(hex);n++;}console.log(label.padEnd(34),"entries kept",keep.size,"of",list.length,"freed GB",(freed/1e9).toFixed(2),"blobs",n);};
report("latest by write time (K=1)",keepBy(rs=>rs.slice(-1)));
report("latest 2 by write time (K=2)",keepBy(rs=>rs.slice(-2)));
report("current by tree: live or grace (K=1)",keepBy(rs=>rs.filter(row=>row.state==="live"||row.state==="grace"||row.state==="undeclared")));
report("tree-current, else latest by time",keepBy(rs=>{const cur=rs.filter(row=>row.state==="live"||row.state==="grace");return cur.length>0?cur:rs.slice(-1);}));
report("tree-current + latest by time",keepBy(rs=>{const cur=rs.filter(row=>row.state==="live"||row.state==="grace"),set=new Set(cur.map(row=>row.key));set.add(rs[rs.length-1]!.key);return rs.filter(row=>set.has(row.key));}));
const day=Date.now()-86_400_000;let supersededReread=0,superseded=0;
for(const rs of bySlot.values()){rs.sort((a,b)=>a.storedAt-b.storedAt);for(let at=0;at<rs.length-2;at++){superseded++;const row=rs[at]!,pusher=rs[at+2]!;if(row.accessed>pusher.storedAt&&row.accessed>day)supersededReread++;}}
console.log("K=2 would drop",superseded,"entries; read again after the dropping entry was stored and within a day:",supersededReread);
await store.close();rmSync(base,{recursive:true,force:true});
