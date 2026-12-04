import * as fs from "node:fs";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
const owner=resolve(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🟨️.mjs");
const {captureObservedSourceInputsV1,inferenceCacheSizesV1,observedSourceAnalysisV1,registerSourceAnalysisV1,withObservedWorldV1}=await import(owner);
const mode=process.argv[2],directory=process.argv[3];
if(!["direct","settled"].includes(mode)||!directory)throw Error("Expected direct or settled and a private fixture root");
const root=fs.mkdtempSync(join(directory,"semantics-")),count=16,owners=625,perOwner=4,tail="x".repeat(131072);
const actual=createHash("sha256"), expected=createHash("sha256");
let directReads=0;
try{
 const paths=Array.from({length:count},(_,index)=>join(root,index+".ts"));
 paths.forEach((path,index)=>fs.writeFileSync(path,"import './"+index+".ts';\n//"+tail));
 await Bun.sleep(2200);
 const provider=registerSourceAnalysisV1({id:"test:semantic-cache-measurement",revision:"a".repeat(64),analyze:(_path:string,bytes:Buffer)=>bytes.toString("utf8",0,32).split(";")[0]});
 const elapsedAt=performance.now(),capture=()=>captureObservedSourceInputsV1(async()=>{
  for(let owner=0;owner<owners;owner++)for(let at=0;at<perOwner;at++){
   const index=(owner+at)%count;
   actual.update(JSON.stringify(observedSourceAnalysisV1(provider,paths[index]))+"\n");
   expected.update(JSON.stringify("import './"+index+".ts'")+"\n");
  }
 },undefined,false);
 const result=await(mode==="direct"?withObservedWorldV1({...fs,readFileSync(path:fs.PathOrFileDescriptor){directReads++;return fs.readFileSync(path);}},capture):capture());
 const digest=actual.digest("hex");
 if(result.observations.length!==count||digest!==expected.digest("hex"))throw Error("The observation and result oracle diverged");
 console.log(JSON.stringify({mode,owners,requests:owners*perOwner,observations:result.observations.length,directReads,settledEntries:inferenceCacheSizesV1().settledReads,digest,ms:Math.round(performance.now()-elapsedAt)}));
}finally{fs.rmSync(root,{recursive:true,force:true});}
