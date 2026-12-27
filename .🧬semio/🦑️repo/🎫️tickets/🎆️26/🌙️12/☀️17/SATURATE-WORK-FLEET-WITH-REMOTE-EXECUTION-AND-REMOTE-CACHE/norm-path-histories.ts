/** 📜️ Prints the journal events of the paths listed in a JSON file over all origins. Usage: repo <this> <store> <list.json> */
import {listOriginsV1,readHeadV1,readEventSpansV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
import {readdir} from "node:fs/promises";
import {join} from "node:path";
const [store,list]=process.argv.slice(2);const targets=new Set<string>(JSON.parse(await (await import("node:fs/promises")).readFile(list!,"utf8")));
const rows:any[]=[];
for(const origin of await listOriginsV1(store!)){
 const head=await readHeadV1(store!,origin);if(!head)continue;
 const names=(await readdir(join(store!,"v1","origins",origin,"segments")).catch(()=>[] as string[])).filter(name=>name.endsWith(".jsonl")).map(name=>parseInt(name,10)).sort((a,b)=>a-b);
 const first=names.find(segment=>segment<=head.segment);if(first===undefined)continue;
 for(const event of (await readEventSpansV1(store!,origin,{segment:first,bytes:0},head.segment-first+1,head)).events)if(targets.has(event.path))rows.push({origin,...event});
}
rows.sort((a:any,b:any)=>a.hlc<b.hlc?-1:1);
for(const row of rows)console.log(JSON.stringify(row));
