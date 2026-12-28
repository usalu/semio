import { test, expect } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { createLostGesturesV1, drawsOnDragV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type:"json" };
import schema from "./🧬️.json" with { type:"json" };

test("drawing release notices follow the bounded neutral cases",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try{for(const row of fixture){let now=0,id=0,notices=0;const jobs=new Map<number,{at:number;run:()=>void}>(), clock={setTimer:(run:()=>void,delayMs:number)=>{jobs.set(++id,{at:now+delayMs,run});return id;},clearTimer:(handle:unknown)=>{jobs.delete(handle as number);}}, gestures=createLostGesturesV1(clock);gestures.subscribe(()=>notices++);const watch=gestures.watch();
  for(const step of row.steps){if(step.startsWith("advance:")){const target=now+Number(step.slice(8));for(;;){const next=[...jobs].filter(([,job])=>job.at<=target).sort((a,b)=>a[1].at-b[1].at)[0];if(!next)break;jobs.delete(next[0]);now=next[1].at;next[1].run();}now=target;}else if(step==="kept")watch.kept();else if(step==="lost")watch.lost();else watch.answered(()=>step==="answered-present");}
  const independent=db.query("select case when exists(select 1 from json_each(?1) where value in ('lost','answered-absent')) or not exists(select 1 from json_each(?1) where value in ('kept','answered-present')) then 1 else 0 end missing").get(JSON.stringify(row.steps)) as {missing:number};expect(notices,row.id).toBe(row.missing);expect(notices,row.id).toBe(independent.missing);
 }}finally{db.close();}
 expect(drawsOnDragV1("pencil")).toBe(true);expect(drawsOnDragV1("shape-rect")).toBe(true);expect(drawsOnDragV1("pan")).toBe(false);
});

test("an answer restarts the bound of another pending stroke",()=>{
 let now=0,id=0,notices=0;const jobs=new Map<number,{at:number;run:()=>void}>(), clock={setTimer:(run:()=>void,delayMs:number)=>{jobs.set(++id,{at:now+delayMs,run});return id;},clearTimer:(handle:unknown)=>{jobs.delete(handle as number);}},g=createLostGesturesV1(clock);g.subscribe(()=>notices++);const first=g.watch();now=10_000;g.watch();now=20_000;first.kept();expect([...jobs.values()].map(job=>job.at)).toEqual([50_000]);expect(notices).toBe(0);
});
