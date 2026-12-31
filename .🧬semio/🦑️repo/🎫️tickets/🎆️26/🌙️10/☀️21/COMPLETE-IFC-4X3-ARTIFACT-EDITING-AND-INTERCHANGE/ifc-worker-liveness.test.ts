/** 🧪 Neutral liveness vectors exercise deadlines with a deterministic clock. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./ifc-worker-liveness-cases.json";
import schema from "./ifc-worker-liveness-cases.schema.json";
import {IfcLivenessDeadline} from "./ifc-worker-liveness";
test("bounded worker liveness honors progress, cancellation and stale timers",()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 for(const row of cases){
  let now=0,id=0,expired=0;const timers=new Map<number,{at:number;run:()=>void}>(),old:(()=>void)[]=[];
  const clock={schedule(delay:number,run:()=>void){const key=++id;timers.set(key,{at:now+delay,run});old.push(run);return()=>{timers.delete(key)}}};
  const guard=new IfcLivenessDeadline(clock,()=>expired++,120,300,5);
  for(const [kind,value] of row.events){
   if(kind==="advance"){now+=Number(value);for(const [key,timer] of [...timers])if(timer.at<=now){timers.delete(key);timer.run()}}
   else if(kind==="ready")guard.ready();else if(kind==="progress")guard.progress();else guard.close();
  }
  expect(expired).toBe(row.expired);guard.close();for(const run of old)run();expect(expired).toBe(row.expired);
 }
});
