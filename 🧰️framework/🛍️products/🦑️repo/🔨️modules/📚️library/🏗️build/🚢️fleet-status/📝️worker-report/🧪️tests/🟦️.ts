import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {filterFleetReportV1,formatFleetReportV1,selectFleetSectionsV1,summarizeFleetV1,type FleetFactsV1} from "../../🟦️.ts";
import {runFleetCliV1} from "../../⌨️command/🟦️.ts";

const worker=process.env.SEMIO_TEST_FLEET_REPORT_WORKER;
const facts=fixture as FleetFactsV1;

test("the public origin command refuses local sections and returns only matching worker rows",async()=>{
 const output:string[]=[];
 const ports={now:()=>facts.atMs,readers:{workers:async()=>({workers:facts.workers}),memory:async()=>({memory:facts.memory})}};
 await expect(runFleetCliV1(facts.workspace,["status","--origin=g1-m02","--section=storage","--json","--language=en"],{},line=>output.push(line),ports)).rejects.toThrow("no origin-scoped observation");
 expect(output).toEqual([]);
 const exit=await runFleetCliV1(facts.workspace,["status","--origin=g1-m02","--section=workers","--json","--language=en"],{},line=>output.push(line),ports);
 expect(exit).toBe(0);
 const body=JSON.parse(output[0]!);
 expect(Object.keys(body.sections)).toEqual(["workers"]);
 expect(body.sections.workers.rows.map((row:{origin:string})=>row.origin)).toEqual(["g1-m02"]);
});

test.skipIf(!worker)("the native worker report preserves canonical detailed JSON, localized lines and verified boundaries",async()=>{
 const ajv=new Ajv({strict:false});
 const validate=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/NativeWorkerReportFrame"});
 const db=new Database(":memory:");
 db.exec("create table workers(origin text primary key, liveness text not null)");
 for(const row of fixture.workers.rows)db.query("insert into workers values (?,?)").run(row.origin,row.liveness);
 const counts=Object.fromEntries(db.query("select liveness, count(*) as count from workers group by liveness").values());
 const order=db.query("select origin from workers order by origin").values().flat();
 db.close();

 const run=async(body:unknown)=>{
  const child=Bun.spawn([worker!,"--read-fleet","worker-report",facts.workspace,String(facts.atMs)],{stdin:new TextEncoder().encode(JSON.stringify(body)),stdout:"pipe",stderr:"pipe"});
  const [stdout,stderr,exit]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
  const frames=stdout.trim().split("\n").filter(Boolean).map(line=>JSON.parse(line));
  for(const frame of frames)expect(validate(frame),JSON.stringify(validate.errors)).toBe(true);
  return {exit,stderr,frames,output:frames.filter(frame=>frame.type==="line").map(frame=>frame.line).join("\n")};
 };
 const observe={version:1,language:"en",format:"json",origin:null,workers:fixture.workers,memory:fixture.memory.origins};
 for(const language of ["en","de"] as const){
  const report=summarizeFleetV1(facts,language);
  for(const origin of [undefined,"g1-m02"]){
   const initial=origin===undefined?report:filterFleetReportV1(report,origin);
   const expected=selectFleetSectionsV1(initial,["workers"],origin);
   const json=await run({...observe,language,origin:origin??null});
   expect([json.exit,json.stderr,json.frames.at(-1)]).toEqual([0,"",{type:"complete",complete:true}]);
   expect(json.output).toBe(JSON.stringify(expected,null,2));
   const section=JSON.parse(json.output).sections.workers;
   expect(section.counts).toEqual(counts);
   expect(section.rows.map((row:{origin:string})=>row.origin)).toEqual(origin===undefined?order:[origin]);
   const text=await run({...observe,language,origin:origin??null,format:"text"});
   expect([text.exit,text.stderr,text.frames.at(-1)]).toEqual([0,"",{type:"complete",complete:true}]);
   expect(text.output).toBe(formatFleetReportV1(language,initial,20,new Set(["workers"])).join("\n"));
  }
 }
 const empty=await run({...observe,workers:null});
 expect(JSON.parse(empty.output).sections).toEqual({});
 const invalid=await run({...observe,memory:{"g1-m02":{...fixture.memory.origins["g1-m02"],origin:"unrelated-worker"}}});
 expect([invalid.exit,invalid.frames]).toEqual([2,[]]);
 const malformed=await run({...observe,workers:{...fixture.workers,rows:[{...fixture.workers.rows[0],unexpected:true}]}});
 expect([malformed.exit,malformed.frames]).toEqual([2,[]]);
});

test.skipIf(!worker)("the public command retains partial observations and the absent-source exit",async()=>{
 for(const partial of [true,false]){
  const run=async(native:boolean)=>{
   const output:string[]=[],diagnostics:string[]=[];
   const environment=native?{SEMIO_FLEET_NATIVE_READER:worker,SEMIO_FLEET_NATIVE_WORKER_REPORT:"1"}:{};
   const code=await runFleetCliV1(facts.workspace,["status","--section=workers","--json","--language=de"],environment,line=>output.push(line),{
    now:()=>facts.atMs,refuse:line=>diagnostics.push(line),
    readers:{workers:async context=>{
     if(partial)context.publish?.({workers:facts.workers});
     throw Error("fixture worker observation incomplete");
    },memory:async()=>({memory:facts.memory})},
   });
   return {output,diagnostics,code};
  };
  const reference=await run(false),actual=await run(true);
  expect(actual).toEqual(reference);
  expect(actual.code).toBe(partial?0:1);
  expect(actual.diagnostics[0]).toContain("fixture worker observation incomplete");
 }
});

test.skipIf(!worker)("an incomplete input stream ends at the published fleet deadline",async()=>{
 const child=Bun.spawn([worker!,"--read-fleet","worker-report",facts.workspace,String(facts.atMs)],{stdin:"pipe",stdout:"pipe",stderr:"pipe"});
 child.stdin.write('{"version":1');
 const [stdout,stderr,exit]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
 expect([exit,stdout,stderr]).toEqual([124,"",""]);
},12_000);
