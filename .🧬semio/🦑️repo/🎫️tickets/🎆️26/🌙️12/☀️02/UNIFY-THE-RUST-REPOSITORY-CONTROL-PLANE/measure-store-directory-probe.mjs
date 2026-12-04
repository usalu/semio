/** 📂️ Compare two store probe implementations against the same physical directory. */
import assert from "node:assert/strict";
import {closeSync,mkdtempSync,openSync,rmSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const [reference,subject]=process.argv.slice(2);
const implementations=await Promise.all([reference,subject].map(path=>import(pathToFileURL(resolve(path)).href)));
const scratch=mkdtempSync(join(dirname(fileURLToPath(import.meta.url)),"🗑️generated","probe-"));
const times=[[],[]];
try{
 for(let index=0;index<8192;index++)closeSync(openSync(join(scratch,String(index)),"wx"));
 for(let sample=0;sample<23;sample++){
  for(const index of sample%2?[1,0]:[0,1]){
   const start=performance.now();
   assert.equal(await implementations[index].probeStoreAccessV1(scratch,5000),"ok");
   if(sample>1)times[index].push(performance.now()-start);
  }
 }
 console.log(JSON.stringify({entries:8192,samples:21,medianMs:times.map(rows=>rows.toSorted((a,b)=>a-b)[10])}));
}finally{rmSync(scratch,{recursive:true,force:true});}
