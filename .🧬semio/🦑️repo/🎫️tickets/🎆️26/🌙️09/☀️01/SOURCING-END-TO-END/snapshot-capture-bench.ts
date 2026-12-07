import {mkdirSync,writeFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
const {captureCheckoutSnapshotV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const root=resolve(process.argv[2]!), live=join(root,"live"), state=join(root,"state");
rmSync(root,{recursive:true,force:true}); mkdirSync(live,{recursive:true});
for(let d=0;d<12;d++){const dir=join(live,"src",String(d));mkdirSync(dir,{recursive:true});for(let i=0;i<250;i++)writeFileSync(join(dir,String(i)),"content "+d+" "+i);}
if(process.argv[3]==="wide-directories")for(let d=0;d<1200;d++)mkdirSync(join(live,"src","empty",String(d),"a","b"),{recursive:true});
const start=performance.now(); const result=await captureCheckoutSnapshotV1({workspace:live,state,entries:["src"],environment:{SEMIO_LANGUAGE:"en",SEMIO_LAND_CACHE:join(root,"base")},fresh:true,settle:false,readOnly:false,retention:{minimumFreeBytes:0},observation:{now:()=>Date.now()+60000,sleep:async()=>{},sleepSync:()=>{}}});
console.log(JSON.stringify({ms:performance.now()-start,files:result.files,digest:result.digest})); rmSync(root,{recursive:true,force:true});
