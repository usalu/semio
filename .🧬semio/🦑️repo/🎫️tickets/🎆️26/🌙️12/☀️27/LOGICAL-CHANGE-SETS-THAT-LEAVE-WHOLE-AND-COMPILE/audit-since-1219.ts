/** 📊️ Runs the lost-lines audit over the live store (read only) since 19 December 00:00 local time and writes `lost-lines-since-1219.md` and `.tsv` beside itself. Argument: the folder that holds `📇️journal-index` and `🪦️lost-lines`. */
import {writeFileSync} from "node:fs";
import {join} from "node:path";

const [module]=process.argv.slice(2) as [string];
const {journalIndexV1}=await import(join(module,"📇️journal-index","🟦️.ts"));
const {auditLostLinesV1,storeBlobReaderV1,reclaimedJournalsV1}=await import(join(module,"🪦️lost-lines","🟦️.ts"));
const store="/Users/Shared/semio-store",since=new Date(2026,11,19).getTime();
let peak=0;
const sample=()=>{peak=Math.max(peak,process.memoryUsage.rss());},timer=setInterval(sample,50);
const index=journalIndexV1(store,{horizonMs:Number.MAX_SAFE_INTEGER});
let mark=performance.now();
const first=await index.refresh(),firstMs=performance.now()-mark;sample();
mark=performance.now();
const second=await index.refresh(),secondMs=performance.now()-mark;sample();
const indexMiB=process.memoryUsage.rss()/1048576;
mark=performance.now();
const rows=await auditLostLinesV1(index,storeBlobReaderV1(store),{sinceMs:since,reclaimed:await reclaimedJournalsV1(store)}),auditMs=performance.now()-mark;sample();
clearInterval(timer);

const ms=(hlc:string)=>Number(hlc.slice(0,13));
const day=(at:number)=>{const date=new Date(at);return `${String(date.getMonth()+1).padStart(2,"0")}-${String(date.getDate()).padStart(2,"0")}`;};
const clock=(at:number)=>`${day(at)} ${new Date(at).toTimeString().slice(0,8)}`;
const oldest=new Map<string,number>();
let puts=0;
for(const path of index.paths(0))for(const put of index.history(path)){
 oldest.set(put.origin,Math.min(oldest.get(put.origin)??Infinity,ms(put.hlc)));
 if(put.operation==="put"&&ms(put.hlc)>=since)puts++;
}
type Cell={files:Set<string>;writes:number;lines:number;still:number;stillFiles:Set<string>};
const kinds=["clean","conflict","unknown"] as const;
const table=(key:(row:any)=>string)=>{
 const out=new Map<string,Record<typeof kinds[number],Cell>>();
 for(const row of rows){
  const {verdict}=row;
  const kind=verdict.kind==="unknown"?"unknown":verdict.kind==="none"||verdict.dropped===0?undefined:verdict.merge as "clean"|"conflict";
  if(!kind)continue;
  const name=key(row),cells=out.get(name)??Object.fromEntries(kinds.map(k=>[k,{files:new Set(),writes:0,lines:0,still:0,stillFiles:new Set()}])) as Record<typeof kinds[number],Cell>;
  out.set(name,cells);
  const cell=cells[kind];
  cell.files.add(row.path);cell.writes++;
  if(verdict.kind!=="unknown")cell.lines+=verdict.dropped;
  if(verdict.kind==="lost"){cell.still+=verdict.lines.length;cell.stillFiles.add(row.path);}
 }
 return out;
};
const render=(title:string,key:(row:any)=>string)=>{
 const out=table(key),head=`| ${title} | clean: files / lines | clean: still missing files / lines | conflict: files / lines | conflict: still missing files / lines | unknown: files (writes) |\n|---|---|---|---|---|---|`;
 const line=(name:string,c:Record<typeof kinds[number],Cell>)=>`| ${name} | ${c.clean.files.size} / ${c.clean.lines} | ${c.clean.stillFiles.size} / ${c.clean.still} | ${c.conflict.files.size} / ${c.conflict.lines} | ${c.conflict.stillFiles.size} / ${c.conflict.still} | ${c.unknown.files.size} (${c.unknown.writes}) |`;
 return [head,...[...out].sort(([a],[b])=>a<b?-1:1).map(([name,cells])=>line(name,cells))].join("\n");
};
const totals=table(()=>"all");
const count=(kind:string)=>rows.filter((row:any)=>row.verdict.kind===kind).length;
const dropped=rows.filter((row:any)=>row.verdict.kind!=="unknown"&&row.verdict.kind!=="none"&&row.verdict.dropped>0);
const lost=rows.filter((row:any)=>row.verdict.kind==="lost");
const sum=(list:any[],pick:(row:any)=>number)=>list.reduce((total,row)=>total+pick(row),0);
const reasons=new Map<string,number>();
for(const row of rows)if(row.verdict.kind==="unknown")reasons.set(row.verdict.reason,(reasons.get(row.verdict.reason)??0)+1);
const self=lost.filter((row:any)=>row.put.origin===row.prior.origin).length,gone=lost.filter((row:any)=>row.head.operation!=="put");
const files=new Set(lost.map((row:any)=>row.path)).size;

writeFileSync(join(import.meta.dir,"lost-lines-since-1219.md"),`# Lost lines since 19 December 00:00 (local time), all origins

Run ${clock(Date.now())}, read only. A row counts a put whose base was not the content of its predecessor and whose content lacks lines the predecessor had added over that base. Lines are trimmed, at least 4 characters, distinct per write. **Missing lines can also have been removed on purpose**; nothing here was restored.

## Totals

| | writes | files | lines |
|---|---|---|---|
| Lines lacking in the overwriting write | ${dropped.length} | ${new Set(dropped.map((r:any)=>r.path)).size} | ${sum(dropped,r=>r.verdict.dropped)} |
| of these, a clean three-way merge would have saved | ${dropped.filter((r:any)=>r.verdict.merge==="clean").length} | ${new Set(dropped.filter((r:any)=>r.verdict.merge==="clean").map((r:any)=>r.path)).size} | ${sum(dropped.filter((r:any)=>r.verdict.merge==="clean"),r=>r.verdict.dropped)} |
| of these, conflict | ${dropped.filter((r:any)=>r.verdict.merge==="conflict").length} | ${new Set(dropped.filter((r:any)=>r.verdict.merge==="conflict").map((r:any)=>r.path)).size} | ${sum(dropped.filter((r:any)=>r.verdict.merge==="conflict"),r=>r.verdict.dropped)} |
| **Still missing at the current head** | ${lost.length} | ${files} | ${sum(lost,r=>r.verdict.lines.length)} |
| Unknown (cannot be judged: ${[...reasons].map(([k,v])=>`${k} ${v}`).join(", ")||"none"}) | ${count("unknown")} | ${new Set(rows.filter((r:any)=>r.verdict.kind==="unknown").map((r:any)=>r.path)).size} | |

${puts} puts in the window, ${rows.length} on an outdated base. Of the still-missing writes, ${gone.length} are on files that no longer exist at head (${sum(gone,r=>r.verdict.lines.length)} lines, probably deliberate) and ${self} overwrote the writer's own earlier version.

## Per overwriting machine and day

${render("machine day",row=>`${row.put.origin} ${day(ms(row.put.hlc))}`)}

## Per overwriting machine

${render("machine",row=>row.put.origin)}

## Per losing machine and day (day of the overwriting write)

${render("machine day",row=>`${row.prior.origin} ${day(ms(row.put.hlc))}`)}

## Per losing machine

${render("machine",row=>row.prior.origin)}

## Coverage and cost

- First refresh ${(firstMs/1000).toFixed(1)} s (${first.events} events, complete=${first.complete}), second ${secondMs.toFixed(0)} ms (${second.events} new events), audit ${(auditMs/1000).toFixed(1)} s, peak memory ${(peak/1048576).toFixed(0)} MiB (${indexMiB.toFixed(0)} MiB after indexing).
- Every stored segment was indexed, so each predecessor is the newest stored event before the write. A write whose base is in no stored event of the path while older segments are gone is \`base-unjournaled\` (unknown), not an overwrite.
- Journals are reclaimed: what lies before an origin's oldest stored event cannot be checked. Oldest stored event per origin: ${[...oldest].sort().map(([o,at])=>`${o} ${clock(at)}`).join("; ")}.
- Rows: \`lost-lines-since-1219.tsv\` (one per write with lacking lines or unknown).
`);
writeFileSync(join(import.meta.dir,"lost-lines-since-1219.tsv"),["path\tkind\tmerge\tdropped\tstill_missing\toverwriting_origin\toverwriting_time\toverwriting_hlc\tlosing_origin\tlosing_hlc\tbase\tlosing_sha256\toverwriting_sha256\thead_operation\thead_sha256\tfirst_missing_line",
 ...rows.filter((row:any)=>row.verdict.kind==="unknown"||row.verdict.kind==="lost"||row.verdict.kind==="merged"&&row.verdict.dropped>0).map((row:any)=>{const v=row.verdict;return [row.path,v.kind,v.merge??v.reason,v.dropped??"",v.kind==="lost"?v.lines.length:v.kind==="merged"?0:"",row.put.origin,clock(ms(row.put.hlc)),row.put.hlc,row.prior.origin,row.prior.hlc,row.put.base,row.prior.sha256,row.put.sha256,row.head.operation,row.head.sha256,v.kind==="lost"?v.lines[0].replace(/\t/gu," ").slice(0,160):""].join("\t");})].join("\n")+"\n");
console.log(JSON.stringify({indexMiB,reasons:[...reasons],firstMs,secondMs,auditMs,peakMiB:peak/1048576,first,second,puts,suspects:rows.length,lost:lost.length,unknown:count("unknown"),files}));
