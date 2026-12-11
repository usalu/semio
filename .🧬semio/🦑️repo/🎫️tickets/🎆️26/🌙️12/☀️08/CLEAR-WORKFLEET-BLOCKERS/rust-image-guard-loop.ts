const L="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/",U=L+"🧹️gc/🌱️incremental/🟦️.ts";
import{statfsSync,appendFileSync}from"node:fs";
const m=await import(U),pool=await import(L+"🧵️lane/🏊️pool/🟦️.ts"),store="/Users/ueli/Documents/semio/.cache/b/r/m",root=store+"/u",log=process.argv[2]!,belowGiB=Number(process.argv[3]??16),laneBelowGiB=Number(process.argv[4]??10);
const free=()=>{const s=statfsSync(store);return Number(s.bavail)*s.bsize;};
for(;;){
 const before=free();let freed=0,removed=0,lanes:string[]=[];
 try{
  if(before<belowGiB*2**30){const r=await m.collectIncrementalV1(store,{dryRun:false,volumeBytes:42948624384,needBytes:()=>Math.max(0,belowGiB*2**30-free()),satisfied:()=>free()>=belowGiB*2**30});freed=r.freedBytes;removed=r.removed.length;}
  if(free()<laneBelowGiB*2**30){
   const idle=pool.readPoolV1(root,Date.now()).filter((l:any)=>!l.claimed&&l.held!==true&&l.product!==true).sort((a:any,b:any)=>a.lastUsedMs-b.lastUsedMs);
   for(const lane of idle){if(free()>=laneBelowGiB*2**30)break;if(pool.removeIdleLaneV1(root,lane.id,Date.now()))lanes.push(lane.id);}
  }
 }catch(error){appendFileSync(log,JSON.stringify({at:new Date().toISOString(),error:String(error).slice(0,200)})+"\n");}
 appendFileSync(log,JSON.stringify({at:new Date().toISOString(),freeGiB:+(before/2**30).toFixed(2),afterGiB:+(free()/2**30).toFixed(2),removed,freedGiB:+(freed/2**30).toFixed(2),lanes})+"\n");
 await new Promise(r=>setTimeout(r,10000));
}
