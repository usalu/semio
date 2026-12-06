import { strict as assert } from "node:assert";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath,pathToFileURL } from "node:url";
import { spawnSync } from "node:child_process";
const [root,actor,ajv]=process.argv.slice(2);
const work=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/📈️learn");
const mod=file=>import(pathToFileURL(file).href);
const load=file=>JSON.parse(readFileSync(file,"utf8"));
const { default:Ajv }=await mod(ajv);
const { scheduledEstimateV1 }=await mod(resolve(work,"🟦️.ts"));
const engine=new Ajv({strict:true});
const schema=load(resolve(work,"🧬️schema/🔣️.json"));
const validator=engine.compile(schema);
const publicCase=engine.compile({definitions:schema.definitions,$ref:"#/definitions/PublicCase"});
for(const row of load(resolve(work,"🧪️tests/public.json"))) assert.equal(publicCase(row),true,JSON.stringify(publicCase.errors));
const rows=load(resolve(work,"🧪️tests/🔣️.json"));
const base=resolve(dirname(fileURLToPath(import.meta.url)),"🗑️generated/art");
mkdirSync(base,{recursive:true});
const scratch=mkdtempSync(resolve(base,"sched-est-"));
const now=3_000_000_000;
const evidence=[];
try{
  for(const [index,row] of rows.entries()){
    assert.equal(validator(row),true,JSON.stringify(validator.errors));
    const directory=resolve(scratch,String(index));
    mkdirSync(directory);
    if(row.mode==="malformed")writeFileSync(resolve(directory,"estimates.json"),"{not-json");
    else if(row.mode!=="missing"){
      const samples=row.samples.map(([age,peak])=>({atMs:now-age,ratioBasisPoints:10000,activeMilliseconds:1000,
        ...(peak===null?{}:{peakMegabytes:peak})}));
      writeFileSync(resolve(directory,"estimates.json"),JSON.stringify({version:1,measure:row.mode,classes:{[row.class]:{samples}}}));
    }
    const expected=await scheduledEstimateV1(row.class,row.floor,{SEMIO_HOST_CAPACITY_DIRECTORY:directory},()=>now);
    const child=spawnSync(actor,["--exact","estimates::tests::scheduler_estimate_actor","--nocapture"],{
      encoding:"utf8",timeout:12000,env:{...process.env,SEMIO_SCHEDULER_ESTIMATE_TEST:JSON.stringify({directory,class:row.class,floor:row.floor})}
    });
    assert.equal(child.status,0,JSON.stringify({status:child.status,out:child.stdout,err:child.stderr}));
    const prefix="estimate=";
    const line=child.stdout.split("\n").find(value=>value.startsWith(prefix));
    assert.ok(line,child.stdout);
    const actual=JSON.parse(line.slice(prefix.length));
    assert.deepEqual(actual,expected,row.name);
    assert.deepEqual([actual.learnedPeakMegabytes??null,actual.limitMegabytes],[row.learned,row.limit],row.name);
    evidence.push({name:row.name,estimate:actual});
  }
  console.log(JSON.stringify({physical:evidence,verified:rows.length}));
}finally{rmSync(scratch,{recursive:true,force:true});}
