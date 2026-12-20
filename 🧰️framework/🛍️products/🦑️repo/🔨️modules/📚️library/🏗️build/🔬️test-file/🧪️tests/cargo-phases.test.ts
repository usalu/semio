import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import vectors from "./cargo-phase-vectors.json" with {type:"json"};
import {cargoTestArgumentsV1,cargoTestDeadlineV1,observeCargoTestStartV1} from "../🏃️run/🦀️cargo-phases/🟦️.ts";

const bytes=(text:string)=>new TextEncoder().encode(text);

test("one Cargo test preserves the selected target and harness arguments",()=>{
 const db=new Database(":memory:");
 try{for(const row of vectors.cases){
  const oracle=db.query("select json_group_array(value) as value from json_each(?1)").get(JSON.stringify(row.expected)) as {value:string};
  expect(cargoTestArgumentsV1(row.arguments),row.name).toEqual(JSON.parse(oracle.value));
 }}finally{db.close();}
});

test("only the exact successful Cargo event starts the runtime budget",()=>{
 const db=new Database(":memory:");
 try{for(const row of vectors.events){
  let starts=0;const phase=cargoTestDeadlineV1(10000,10000,()=>starts++);
  try{const verdict=db.query("select json_extract(?1,'$.reason') = 'build-finished' and json_extract(?1,'$.success') = 1 as accepted").get(row.line) as {accepted:number};
   const event=bytes(row.line+"\n");phase.write(event.subarray(0,7));phase.write(event.subarray(7));
   expect(starts,row.name).toBe(row.starts);expect(starts,row.name).toBe(verdict.accepted);
  }finally{phase.dispose();}
 }}finally{db.close();}
});

test("missing, failed, duplicate, and late events cannot pass",()=>{
 for(const [text,at,expected] of [["",0,"missing"],["{\"reason\":\"build-finished\",\"success\":false}\n",0,"not successful"],["{\"reason\":\"build-finished\",\"success\":true}\n".repeat(2),0,"Duplicate"],["{\"reason\":\"build-finished\",\"success\":true}\n",100,"preparation deadline"]] as const){
  let now=0;const phase=cargoTestDeadlineV1(100,50,()=>{},()=>now);
  try{now=at;phase.write(bytes(text));expect(()=>phase.finish()).toThrow(expected);}finally{phase.dispose();}
 }
 let now=0;const phase=cargoTestDeadlineV1(100,50,()=>{},()=>now);
 try{phase.write(bytes('{"reason":"build-finished","success":true}\n'));now=50;expect(()=>phase.finish()).toThrow("execution deadline");}finally{phase.dispose();}
});

test("the live phase deadline aborts and does not accept a partial event",async()=>{
 const phase=cargoTestDeadlineV1(20,100,()=>{});
 try{phase.write(bytes('{"reason":"build-finished","success":true}'));await new Promise<void>(resolve=>phase.signal.addEventListener("abort",()=>resolve(),{once:true}));expect(phase.signal.reason.message).toContain("preparation deadline");}finally{phase.dispose();}
});

test("failed build events leave retries and wrapper retirement under the preparation deadline",()=>{
 const db=new Database(":memory:");
 try{for(const row of vectors.retryCases){
  let starts=0;const phase=cargoTestDeadlineV1(10000,10000,()=>starts++);
  try{for(const success of row.events){const line=JSON.stringify({reason:"build-finished",success});const oracle=db.query("select json_type(?1,'$.success') as type, json_extract(?1,'$.success') as value").get(line) as {type:string;value:number};expect(oracle.type).toBe(success?"true":"false");expect(oracle.value).toBe(Number(success));phase.write(bytes(line+"\n"));}
   expect(starts,row.name).toBe(row.starts);expect(phase.signal.aborted,row.name).toBe(row.aborted);
   if(!row.aborted&&row.starts===0)expect(()=>phase.finish()).toThrow("not successful");
  }finally{phase.dispose();}
 }}finally{db.close();}
});

test("an unsuccessful build cannot extend preparation and an invalid success field aborts",()=>{
 let now=0;const phase=cargoTestDeadlineV1(100,50,()=>{},()=>now);
 try{now=99;phase.write(bytes('{"reason":"build-finished","success":false}\n'));expect(phase.signal.aborted).toBe(false);now=100;expect(()=>phase.finish()).toThrow("preparation deadline");}finally{phase.dispose();}
 now=0;const late=cargoTestDeadlineV1(100,50,()=>{},()=>now);
 try{now=100;late.write(bytes('{"reason":"build-finished","success":false}\n'));expect(late.signal.reason.message).toContain("preparation deadline");}finally{late.dispose();}
 const invalid=cargoTestDeadlineV1(10000,10000,()=>{});
 try{invalid.write(bytes('{"reason":"build-finished","success":"false"}\n'));expect(invalid.signal.aborted).toBe(true);}finally{invalid.dispose();}
});

test("a progressing cold build renews the preparation window up to its ceiling while a stalled one is still refused",()=>{
 const artifact=bytes('{"reason":"compiler-artifact"}\n'),finished=bytes('{"reason":"build-finished","success":true}\n');
 let now=0,starts=0;const progressing=cargoTestDeadlineV1(100,50,()=>starts++,()=>now,400);
 try{for(const at of [90,180,270,360]){now=at;progressing.write(artifact);expect(progressing.signal.aborted,String(at)).toBe(false);}now=390;progressing.write(finished);expect(starts).toBe(1);expect(()=>progressing.finish()).not.toThrow();}finally{progressing.dispose();}
 now=0;const stalled=cargoTestDeadlineV1(100,50,()=>{},()=>now,400);
 try{now=90;stalled.write(artifact);now=191;stalled.write(finished);expect(()=>stalled.finish()).toThrow("preparation deadline");}finally{stalled.dispose();}
 now=0;const capped=cargoTestDeadlineV1(100,50,()=>{},()=>now,250);
 try{for(const at of [90,180,240])now=at,capped.write(artifact);now=251;capped.write(finished);expect(()=>capped.finish()).toThrow("preparation deadline");}finally{capped.dispose();}
 expect(()=>cargoTestDeadlineV1(100,50,()=>{},()=>0,50)).toThrow("invalid build.test-file.finite-cargo-phase-budgets-required");
});

test("Cargo phase timelines match the cross-language contract",()=>{
 const artifact='{"reason":"compiler-artifact"}\n',finish='{"reason":"build-finished","success":true}\n';
 const events:Record<string,string>={artifact,finish,failed:'{"reason":"build-finished","success":false}\n',
  invalid:'{"reason":"build-finished","success":"true"}\n',partial:finish.slice(0,-1),oversized:" ".repeat(65537)+finish};
 for(const row of vectors.timelines){
  let now=0,started=false;
  const phase=cargoTestDeadlineV1(100,50,()=>{started=true;},()=>now,400);
  try{
   for(const [at,event] of row.events){now=Number(at);const chunk=bytes(events[String(event)]!);phase.write(chunk.subarray(0,7));phase.write(chunk.subarray(7));}
   now=row.settle;
   expect(started,row.name).toBe(row.started);
   if(row.error===null)expect(()=>phase.finish(),row.name).not.toThrow();
   else expect(()=>phase.finish(),row.name).toThrow(row.error);
  }finally{phase.dispose();}
 }
});

test("the native reporting port observes one successful complete boundary",()=>{
 let starts=0;
 const observe=observeCargoTestStartV1(()=>{starts++;});
 const event='{"reason":"build-finished","success":true}';
 observe(bytes('{"reason":"build-finished","success":false}\n'));
 observe(bytes(event));
 expect(starts).toBe(0);
 observe(bytes("\n"));
 observe(bytes(event+"\n"));
 expect(starts).toBe(1);
});
