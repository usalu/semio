import{readdirSync,readFileSync,statSync}from"node:fs";
import{join}from"node:path";
import{heapStats}from"bun:jsc";
const live=async()=>{Bun.gc(true);await Bun.sleep(100);Bun.gc(true);const h=heapStats();return Math.round((h.heapSize+h.extraMemorySize)/1048576);};
const[store,mode]=process.argv.slice(2),files=[];
for(const d of readdirSync(store)){if(d==="contents")continue;let n;try{n=readdirSync(join(store,d));}catch{continue;}for(const f of n)if(/^[0-9a-f]{64}\.json$/.test(f)){const p=join(store,d,f),s=statSync(p).size;if(s>1e6&&s<5e6)files.push([p,s]);}}
let named=new Set(),mb=()=>Math.round(process.memoryUsage().rss/1048576);
Bun.gc(true);const base=mb();let read=0,peak=base,count=0;const t=Date.now();
for(const[p,s]of files){if(read+s>60e6)break;read+=s;count++;
 if(mode==="current")for(const m of readFileSync(p,"utf8").matchAll(/"(?:sha256|proven)":"([0-9a-f]{64})"/g))named.add(m[1]);
 else for(const m of readFileSync(p).toString("latin1").matchAll(/"(?:sha256|proven)":"([0-9a-f]{64})"/g))named.add(Buffer.from(m[1],"latin1").toString("latin1"));
 peak=Math.max(peak,mb());if(peak>250)break;}
const size=named.size,withSet=await live(),rssHeld=mb();named=null;const without=await live();
console.log(JSON.stringify({mode,files:count,readMB:Math.round(read/1e6),names:size,peakRssMB:peak,liveHeapWithNamesMB:withSet,liveHeapAfterDropMB:without,rssMB:rssHeld,ms:Date.now()-t}));
