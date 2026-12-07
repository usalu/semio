import { strict as assert } from "node:assert";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),root=join(generated,"ob"),live=join(root,"w"),state=join(root,"s");
const held=JSON.parse(readFileSync(join(generated,"sourcing-retained-serve-settled.log"),"utf8").trim().split("\n").at(-1)!).root;
const relative="🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
const current=await import(join(process.cwd(),relative)),previous=await import(join(held,relative));
mkdirSync(root);
try {
  for(let d=0;d<120;d++){
    const directory=join(live,"src",String(d));
    mkdirSync(directory,{recursive:true});
    for(let i=0;i<20;i++)writeFileSync(join(directory,String(i)), ("content "+d+" "+i+"\n").repeat(128));
  }
  const captured=await current.captureCheckoutSnapshotV1({workspace:live,state,entries:["src"],environment:{SEMIO_LAND_CACHE:join(root,"b")},settle:false,readOnly:false,retention:{minimumFreeBytes:0},observation:{now:()=>Date.now()+60_000}});
  for(let i=0;i<12;i++){
    const mode=i%2===0?"control":"optimized",api=mode==="control"?previous:current;
    const start=performance.now(),cpu=process.cpuUsage();
    const verified=await api.verifyCheckoutSnapshotV1(captured.root,{strictLinks:true});
    const usage=process.cpuUsage(cpu);
    assert.deepEqual(verified,{ok:true,digest:captured.digest,changed:[],extra:[]});
    console.log(JSON.stringify({mode,ms:performance.now()-start,cpuMs:(usage.user+usage.system)/1000,files:captured.files}));
  }
} finally { rmSync(root,{recursive:true,force:true}); }
