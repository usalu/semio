import {closeSync,openSync,readdirSync,readFileSync,readSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const ROOT="/Users/ueli/Documents/semio",STORE="/Volumes/semio-store";
const M=join(ROOT,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree");
const OUT=join(ROOT,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END/🗑️generated");
const J=await import(join(M,"📒️journal/🟦️.ts"));
const [needle,fromMs,toMs]=[process.argv[2]!,Number(process.argv[3]),Number(process.argv[4])];
const hits:any[]=[];
for(const origin of await J.listOriginsV1(STORE)){
 const head=await J.readHeadV1(STORE,origin);if(!head)continue;
 const dir=join(STORE,"v1","origins",origin,"segments");
 const segs=readdirSync(dir).filter(n=>/^[0-9]+\.jsonl$/.test(n)).map(n=>parseInt(n,10)).sort((a,b)=>b-a);
 for(const seg of segs){
  const file=join(dir,String(seg).padStart(12,"0")+".jsonl");
  const fd=openSync(file,"r"),buf=Buffer.alloc(160);readSync(fd,buf,0,160,0);closeSync(fd);
  const firstMs=Number(/"hlc":"(\d+)-/.exec(buf.toString("utf8"))?.[1]??0);
  if(firstMs>toMs)continue;
  if(statSync(file).mtimeMs<fromMs)break;
  const lines=readFileSync(file,"utf8").split("\n");
  let first:number|undefined;
  for(const line of lines){if(line==="")continue;let ev:any;try{ev=JSON.parse(line);}catch{continue;}
   const ms=Number(String(ev.hlc).split("-")[0]);first??=ms;
   if(ms>=fromMs&&ms<=toMs&&ev.path.includes(needle))hits.push({origin,seg,hlc:ev.hlc,op:ev.operation,path:ev.path,sha:ev.sha256?.slice(0,12),bytes:ev.bytes,base:ev.base?.slice(0,12)});}
  if(first!==undefined&&first<fromMs-3600_000)break;
 }
}
console.error("scanned origins done");hits.sort((a,b)=>a.hlc<b.hlc?-1:1);
writeFileSync(join(OUT,`history-${process.argv[5]??"x"}.json`),JSON.stringify(hits,null,1));
for(const h of hits.slice(0,400))console.log(new Date(Number(h.hlc.split("-")[0])).toISOString(),h.origin,h.op,h.sha,h.bytes,"base="+h.base,h.path.slice(-60));
