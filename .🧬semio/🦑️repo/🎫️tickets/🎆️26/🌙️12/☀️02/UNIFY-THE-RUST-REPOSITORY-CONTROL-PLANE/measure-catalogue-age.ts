import assert from "node:assert/strict";
import {mkdir,mkdtemp,rm,utimes,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {generationAgeSecondsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🔌️load/🟨️.mjs";
import {GENERATION_POLICY_V1,createNodeFilePortV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🟨️.mjs";
import {runToolSyncV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";

const root=await mkdtemp(join(process.argv[2]!,"catalogue-age-"));
try{
 const count=1024,port=createNodeFilePortV1(),directory=join(root,GENERATION_POLICY_V1.manifests),digest="a".repeat(64),filename=digest+".json",manifest=join(directory,filename);
 await mkdir(directory);
 for(let begin=0;begin<count;begin+=32)await Promise.all(Array.from({length:32},(_,index)=>writeFile(join(directory,(begin+index).toString(16).padStart(64,"0")+".json"),"{}")));
 await writeFile(manifest,"{}");
 await utimes(manifest,1700000000,1700000000);
 const now=1700000075000,independent=runToolSyncV1("python",["-I","-c","import os,sys; print(os.lstat(sys.argv[1]).st_mtime_ns // 10**6)",manifest],{cwd:process.cwd(),encoding:"utf8"});
 assert.equal(independent.status,0,independent.stderr);
 const expected=(now-Number(independent.stdout))/1000;
 const exact=()=>generationAgeSecondsV1(port,root,digest,now);
 const listed=async()=>{const row=(await port.list(directory)).find(row=>row.name===filename);return Math.round((now-row!.modifiedMs)/1000);};
 const exactMs:number[]=[],listedMs:number[]=[];
 for(let sample=0;sample<5;sample++)for(const [query,samples] of sample%2?[[listed,listedMs],[exact,exactMs]] as const:[[exact,exactMs],[listed,listedMs]] as const){
  const start=performance.now();assert.equal(await query(),expected);samples.push(performance.now()-start);
 }
 const median=(samples:number[])=>samples.sort((a,b)=>a-b)[samples.length>>1];
 console.log(JSON.stringify({version:1,manifests:count+1,expected,exactMedianMs:median(exactMs),listedMedianMs:median(listedMs)}));
}finally{await rm(root,{recursive:true,force:true});}
