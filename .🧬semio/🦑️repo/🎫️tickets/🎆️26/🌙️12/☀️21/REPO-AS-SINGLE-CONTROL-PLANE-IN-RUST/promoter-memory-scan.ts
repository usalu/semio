import{readdirSync,statSync}from"node:fs";
import{join}from"node:path";
import{namedContentsOfFileV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🌳️state/🟦️.ts";
const store=process.argv[2]!,named=new Set<string>(),mb=()=>Math.round(process.memoryUsage().rss/1048576);let kept=0,keptBytes=0,count=0,read=0,peak=mb(),stopped=false;const t=Date.now();
outer:for(const d of readdirSync(store)){if(d==="contents")continue;let n:string[];try{n=readdirSync(join(store,d));}catch{continue;}for(const f of n)if(/^[0-9a-f]{64}\.json$/.test(f)){const p=join(store,d,f);try{const size=statSync(p).size,before=named.size;read+=size;namedContentsOfFileV1(p,named);if(named.size>before){kept++;keptBytes+=size;}}catch{continue;}count++;peak=Math.max(peak,mb());if(peak>280){stopped=true;break outer;}}}
console.log(JSON.stringify({manifests:count,readMB:Math.round(read/1e6),names:named.size,manifestsAddingNames:kept,theirMB:Math.round(keptBytes/1e6),peakRssMB:peak,stopped,seconds:(Date.now()-t)/1000}));
