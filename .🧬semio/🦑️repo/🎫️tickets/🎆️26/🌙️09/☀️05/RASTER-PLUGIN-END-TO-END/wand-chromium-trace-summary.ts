import {readFile} from "node:fs/promises";
import assert from "node:assert/strict";
type Event={name:string;ph:string;pid:number;tid:number;ts:number;dur?:number;id?:string;id2?:{local?:string;global?:string};args?:any};
type Frame={functionName?:string;url?:string;lineNumber?:number;columnNumber?:number;codeType?:string};
type Node={id:number;parent?:number;callFrame:Frame};
type Profile={pid:number;tid:number;id:string;time:number;nodes:Map<number,Node>;samples:number;micros:number;leaf:Map<string,number>;inclusive:Map<string,number>;phase:Map<string,number>;missing:number;negativeDeltas:number};
const path=process.argv[2];assert(path,"Pass Chromium trace JSON path");
const raw=JSON.parse(await readFile(path,"utf8")),events:Event[]=Array.isArray(raw)?raw:raw.traceEvents;assert(Array.isArray(events),"traceEvents required");
const start=events.find(e=>e.name==="raster.profile.wandStart")?.ts,end=events.find(e=>e.name==="raster.profile.wandEnd")?.ts;
assert(start!==undefined&&end!==undefined&&end>start,"paired wandStart/wandEnd marks required");
const namesByUrl=new Map<string,Map<number,string>>(),inputs=[];
const args=process.argv.slice(3);
for(let i=0;i<args.length;i+=4){
 assert.equal(args[i],"--wasm","Use --wasm EXACT_TRACE_URL SHA256 FILE");const url=args[i+1],sha=args[i+2],file=args[i+3];
 assert(url&&sha&&file&&/^[0-9a-f]{64}$/.test(sha),"exact URL, lowercase SHA-256 and path required");
 assert(!namesByUrl.has(url),"duplicate Wasm URL");
 const bytes=new Uint8Array(await readFile(file)),digest=new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
 assert.equal(digest,sha,"Wasm file hash differs from explicitly supplied served-file hash");
 assert(bytes.length>=8&&bytes[0]===0&&bytes[1]===97&&bytes[2]===115&&bytes[3]===109&&bytes[4]===1&&bytes[5]===0&&bytes[6]===0&&bytes[7]===0,"core Wasm v1 required");
 const readLeb=(cursor:{at:number},end:number)=>{let value=0,shift=0;for(let i=0;i<5;i++){assert(cursor.at<end,"truncated LEB");const b=bytes[cursor.at++]!;value+=(b&127)*2**shift;if(!(b&128)){assert(Number.isSafeInteger(value),"LEB overflow");return value}shift+=7}throw Error("oversized LEB")};
 const readText=(cursor:{at:number},end:number)=>{const len=readLeb(cursor,end),stop=cursor.at+len;assert(stop<=end,"truncated name");const value=new TextDecoder("utf-8",{fatal:true}).decode(bytes.subarray(cursor.at,stop));cursor.at=stop;return value};
 const cursor={at:8},names=new Map<number,string>();let sections=0;
 while(cursor.at<bytes.length){const id=bytes[cursor.at++]!,size=readLeb(cursor,bytes.length),end=cursor.at+size;assert(end<=bytes.length,"truncated section");
  if(id===0){const sectionName=readText(cursor,end);if(sectionName==="name"){sections++;while(cursor.at<end){const sub=bytes[cursor.at++]!,length=readLeb(cursor,end),subEnd=cursor.at+length;assert(subEnd<=end,"truncated name subsection");if(sub===1){const count=readLeb(cursor,subEnd);for(let n=0;n<count;n++){const index=readLeb(cursor,subEnd),name=readText(cursor,subEnd);assert(!names.has(index),"duplicate function name index");names.set(index,name);}assert.equal(cursor.at,subEnd,"name subsection trailing bytes");}cursor.at=subEnd;}}}
  cursor.at=end;
 }
 assert(sections<=1,"ambiguous multiple name sections");namesByUrl.set(url,names);inputs.push({url,file,sha256:digest,functionNames:names.size,nameSections:sections});
}
const names=new Map(events.filter(e=>e.name==="thread_name").map(e=>[e.pid+":"+e.tid,e.args?.name]));
const phaseEvents=events.filter(e=>e.name.startsWith("semio.hop.")&&["b","e","X"].includes(e.ph)).sort((a,b)=>a.ts-b.ts);
const pending=new Map<string,Event>(),intervals:{name:string;pid:number;tid:number;start:number;end:number;detail?:string}[]=[];
for(const e of phaseEvents){
 const key=[e.pid,e.tid,e.name,e.id2?.local??e.id2?.global??e.id??""].join(":");
 if(e.ph==="b")pending.set(key,e);
 else if(e.ph==="e"){const b=pending.get(key);if(b){pending.delete(key);if(e.ts>b.ts&&e.ts>start&&b.ts<end)intervals.push({name:e.name,pid:e.pid,tid:e.tid,start:Math.max(start,b.ts),end:Math.min(end,e.ts),detail:b.args?.detail});}}
 else if(e.dur&&e.ts+e.dur>start&&e.ts<end)intervals.push({name:e.name,pid:e.pid,tid:e.tid,start:Math.max(start,e.ts),end:Math.min(end,e.ts),detail:e.args?.detail});
}
const frameLabels=new WeakMap<object,string>();
const profiles=new Map<string,Profile>(),key=(e:Event)=>[e.pid,e.id??""].join(":");
for(const e of events)if(e.name==="Profile")profiles.set(key(e),{pid:e.pid,tid:e.tid,id:e.id??"",time:e.args?.data?.startTime??e.ts,nodes:new Map(),samples:0,micros:0,leaf:new Map(),inclusive:new Map(),phase:new Map(),missing:0,negativeDeltas:0});
const add=(m:Map<string,number>,k:string,v:number)=>m.set(k,(m.get(k)??0)+v);
const label=(f:Frame)=>{const cached=frameLabels.get(f);if(cached!==undefined)return cached;let url=f.url??"";try{url=decodeURIComponent(url)}catch{};url=url.replace(/^.*\/@fs\/Users\/[^/]+\/Documents\/semio\//,"").split("?")[0]??"";const match=/^wasm-function\[(\d+)\]$/.exec(f.functionName??""),resolved=match?namesByUrl.get(f.url??"")?.get(Number(match[1])):undefined;const value=(f.functionName||"(anonymous)")+(resolved?" ["+resolved+"]":"")+" | "+(f.codeType??"unknown")+" | "+url+":"+((f.lineNumber??-1)+1);frameLabels.set(f,value);return value};
for(const e of events){
 if(e.name!=="ProfileChunk")continue;const p=profiles.get(key(e));if(!p)continue;
 const data=e.args?.data??{},cpu=data.cpuProfile??{};
 for(const n of cpu.nodes??[])p.nodes.set(n.id,n);
 const samples:number[]=cpu.samples??[],deltas:number[]=data.timeDeltas??[];assert.equal(samples.length,deltas.length,"profile sample/timeDelta mismatch");
 for(let i=0;i<samples.length;i++){
  const delta=deltas[i]!,previous=p.time;if(delta<0)p.negativeDeltas++;p.time+=delta;
  const weight=Math.max(0,Math.min(p.time,end)-Math.max(previous,start));if(!weight)continue;
  p.samples++;p.micros+=weight;const node=p.nodes.get(samples[i]!);if(!node){p.missing++;continue;}
  add(p.leaf,label(node.callFrame),weight);let cur:Node|undefined=node;const visited=new Set<number>(),labels=new Set<string>();
  while(cur&&!visited.has(cur.id)){visited.add(cur.id);labels.add(label(cur.callFrame));cur=cur.parent===undefined?undefined:p.nodes.get(cur.parent);}
  for(const name of labels)add(p.inclusive,name,weight);
  for(const phase of intervals)if(phase.pid===p.pid&&phase.tid===p.tid&&p.time>phase.start&&previous<phase.end)add(p.phase,phase.name,Math.max(0,Math.min(p.time,end,phase.end)-Math.max(previous,start,phase.start)));
 }
}
const top=(m:Map<string,number>,limit=20)=>[...m].sort((a,b)=>b[1]-a[1]).slice(0,limit).map(([name,us])=>({name,ms:Math.round(us/1000*1000)/1000}));
const summary=new Map<string,{count:number;us:number;max:number}>();
for(const i of intervals){const row=summary.get(i.name)??{count:0,us:0,max:0},duration=i.end-i.start;row.count++;row.us+=duration;row.max=Math.max(row.max,duration);summary.set(i.name,row);}
console.log(JSON.stringify({trace:path,wasmNameInputs:inputs,wandWallMs:(end-start)/1000,phaseNote:"Wall durations overlap and are not additive. CPU phase attribution requires profile and mark on the same thread; unmarked time is not classified. Negative time deltas can cause overlapping weights; sample durations are approximate.",phaseSpans:[...summary].sort((a,b)=>b[1].us-a[1].us).map(([name,v])=>({name,count:v.count,wallMs:v.us/1000,maxMs:v.max/1000})),profiles:[...profiles.values()].map(p=>({pid:p.pid,tid:p.tid,thread:names.get(p.pid+":"+p.tid)??"unknown",id:p.id,samples:p.samples,sampledMs:p.micros/1000,missingNodes:p.missing,negativeDeltas:p.negativeDeltas,leaf:top(p.leaf),inclusive:top(p.inclusive),sameThreadPhaseCpu:top(p.phase)})).filter(p=>p.samples>0)},null,2));
