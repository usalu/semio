/** 🔭️ Read-only run of the not-live finding on the real log and journals of this checkout; `argv[2]` is the root that holds the module, `argv[3]` a scratch file for the input of the Python oracle. */
import {statSync,writeFileSync} from "node:fs";
import {join} from "node:path";

const [module,input]=[process.argv[2]!,process.argv[3]!],root=process.cwd(),base="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️not-live";
const own=await import(join(module,base,"🟦️.ts"));
const log=join(root,".cache","f","held-stale.jsonl"),store=JSON.parse(await Bun.file(join(root,".cache","f","machine.json")).text()).storeRoot as string;
const at=performance.now(),now=Date.now(),seen=new Map<string,string|null>(),live=(path:string)=>{if(!seen.has(path))seen.set(path,own.liveDigestV1(root,path));return seen.get(path)!;};
const rows=own.parseHeldRowsV1(own.readTailV1(log)),ever=own.notLiveV1(rows,live,now,[],new Set(rows.map((row:{path:string})=>row.path))),young=own.notLiveV1(rows,live,now),puts=await own.laterPutsV1(store,young),entries=own.notLiveV1(rows,live,now,puts);
console.log({bytes:statSync(log).size,rows:rows.length,notLive:ever.length,young:young.length,reported:entries.length,machines:new Set(entries.map((entry:{origin:string})=>entry.origin)).size,winnerIsLive:entries.filter((entry:{winnerIsLive:boolean})=>entry.winnerIsLive).length,milliseconds:Math.round(performance.now()-at)});
console.log(Object.fromEntries([...Map.groupBy(entries,(entry:{origin:string})=>entry.origin)].map(([origin,list])=>[origin,list.length])));
for(const entry of entries)console.log(entry.origin,new Date(entry.sinceMs).toISOString(),entry.winnerIsLive,entry.path);
writeFileSync(input,JSON.stringify({rows:rows.filter((row:{path:string})=>seen.has(row.path)),live:Object.fromEntries(seen),puts,nowMs:now,expected:entries}));
