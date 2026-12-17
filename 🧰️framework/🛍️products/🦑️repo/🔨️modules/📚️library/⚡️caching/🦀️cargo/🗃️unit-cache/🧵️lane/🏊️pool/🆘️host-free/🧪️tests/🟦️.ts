/** 🆘️ Contract: the summary of a targeted reclaim sums what was freed and ranks the biggest consumers, equal to the vectors and an independent SQL computation; the refusal names the deficit and the consumers in both languages.
 * @see ../🟦️.ts
 * @see ./🧫️fixtures/🔣️.json */
import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import cases from"./🧫️fixtures/🔣️.json";
import{laneImageHostKeepBytesV1}from"../../🧩️image/🟦️.ts";
import{laneHostFreeDeficitBytesV1}from"../../📍️placement/🟦️.ts";
import{laneMessageV1}from"../../../../🚪️launch/🟦️.ts";
import{hostFreeReliefPortV1,hostFreeShortTextV1,summarizeHostFreeReliefV1}from"../🟦️.ts";

test("the reclaim summary equals the vectors and an independent SQL computation",()=>{
 const db=new Database(":memory:");
 try{
  for(const row of cases.cases){
   const got=summarizeHostFreeReliefV1(row.plans as never);
   expect(got,row.name).toEqual(row.expected);
   const json=JSON.stringify(row.plans),freed=db.query("select coalesce(sum(json_extract(r.value,'$.bytes')),0) as n from json_each(?1) p, json_each(p.value,'$.removals') r").get(json) as {n:number},top=db.query("select json_extract(p.value,'$.id') as id, json_extract(p.value,'$.totalBytes') as bytes from json_each(?1) p where json_extract(p.value,'$.totalBytes')>0 order by bytes desc, id limit 3").all(json);
   expect({freedBytes:freed.n,consumers:top},row.name).toEqual(row.expected);
  }
 }finally{db.close();}
});

test("the port runs one targeted gc for the deficit and summarizes its plans, a failing gc throws",async()=>{
 const requests:unknown[]=[],plans=cases.cases[1]!.plans,port=hostFreeReliefPortV1({workspace:"/w",run:async request=>{requests.push({args:request.args,environment:request.environment});request.onOutput(JSON.stringify({plans}),()=>{});return{code:0};}});
 expect(await port({deficitBytes:cases.reclaimRequest.deficitBytes})).toEqual(cases.cases[1]!.expected);
 expect(requests[0]).toEqual({args:cases.reclaimRequest.args,environment:cases.reclaimRequest.environment});
 await expect(hostFreeReliefPortV1({run:async()=>({code:2})})({deficitBytes:1})).rejects.toThrow("exited with 2");
});

test("the refusal names the deficit in GiB and the biggest consumers in English and German",()=>{
 const facts={lane:"p1",seconds:600,needBytes:8*2**30,keepBytes:22*2**30,freeBytes:20*2**30,deficitBytes:10*2**30,relief:{freedBytes:0,consumers:[{id:"rust-target",bytes:30*2**30}]}};
 for(const language of["en","de"]as const){const text=hostFreeShortTextV1(language,facts);expect(text).toContain("10.0 GiB");expect(text).toContain("rust-target (30.0 GiB)");expect(text).toContain("--reclaim="+10*2**30);expect(text).not.toContain("{");}
 expect(hostFreeShortTextV1("de",facts)).toContain("Größte Verbraucher");
 expect(hostFreeShortTextV1("en",{...facts,relief:{freedBytes:0,consumers:[]}})).toContain("none known");
});

test("reclaim progress preserves the measured shortage in both languages",()=>{
 const {parameters,expectedFacts}=cases.reclaimDiagnostic;
 for(const language of["en","de"]as const){
  const text=laneMessageV1("poolBirthReclaiming",parameters,language);
  for(const fact of expectedFacts)expect(text).toContain(fact);
  expect(text).not.toContain("{");
 }
});

test("recovery keeps the greater of the machine and shard reserves",()=>{
 const db=new Database(":memory:");
 try{
  for(const row of cases.reserveCases){
   const {machineKeepBytes,shardKeepBytes,volumeBytes,needBytes,hostFreeBytes}=row;
   const keepBytes=laneImageHostKeepBytesV1(machineKeepBytes,volumeBytes);
   const deficitBytes=laneHostFreeDeficitBytesV1({needBytes,hostFreeBytes,hostKeepBytes:keepBytes});
   const oracle=db.query("select max(?1,?2) as keepBytes,max(0,?3+max(?1,?2)-?4) as deficitBytes").get(machineKeepBytes,shardKeepBytes,needBytes,hostFreeBytes);
   expect(oracle).toEqual(row.expected);
   expect({keepBytes,deficitBytes}).toEqual(row.expected);
  }
 }finally{db.close();}
});
