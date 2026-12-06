import {mock} from "bun:test";
import * as fsPromises from "node:fs/promises";
import {join,dirname,relative} from "node:path";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
const ticket=import.meta.dir,g=join(ticket,"🗑️generated"),r=join(g,"routes"),work=mkdtempSync(join(g,"cx-")),live=join(work,"w"),state=join(work,"b");
const label=process.argv[2];if(label!=="retained"&&label!=="candidate")throw Error("label");
const owner=label==="candidate"?process.cwd():join(process.cwd(),".cache/s/3fb83682cc83");
const real={...fsPromises},counts:Record<string,number>={mkdir:0,rm:0,copyFile:0};
const replacements:any={...real};for(const kind of Object.keys(counts)){
 const method=real[kind as keyof typeof real] as Function;
 replacements[kind]=(...args:any[])=>{const target=kind==="copyFile"?args[1]:args[0];if(typeof target==="string"&&target.startsWith(join(state,"s",".t")))counts[kind]++;return method(...args);};
}
mock.module("node:fs/promises",()=>replacements);
const {captureCheckoutSnapshotV1}=await import(pathToFileURL(join(owner,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
try{
 for(let i=0;i<96;i++){const path=join(live,"tree",String(i%4),"file-"+i);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,String(i)+"\n");}
 const result=await captureCheckoutSnapshotV1({workspace:live,state,entries:["tree"],fresh:true,readOnly:true,observation:{settleMilliseconds:0},environment:{SEMIO_LANGUAGE:"en"}});
 if(result.files!==96||counts.copyFile!==96)throw Error(JSON.stringify({counts,files:result.files}));
 const report={label,files:result.files,digest:result.digest,counts};console.log(JSON.stringify(report));writeFileSync(join(r,"registered-checkout-calls-"+label+".json"),JSON.stringify(report));
}finally{rmSync(work,{force:true,recursive:true});}
