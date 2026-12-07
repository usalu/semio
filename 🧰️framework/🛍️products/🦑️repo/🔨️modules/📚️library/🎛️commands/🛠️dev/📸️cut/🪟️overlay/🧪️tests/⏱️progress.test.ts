import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️progress.json" with {type:"json"};
import {playgroundOverlayProgressV1} from "../⏱️progress/🟦️.ts";

test("overlay phases coalesce intermediate progress and always report boundaries",async()=>{
 using db=new Database(":memory:");const oracle=db.query(`with recursive points(i,t) as (select cast(key as integer),value from json_each(?1)), ticks(i,t,last,emit) as (select -1,?2,?2,0 union all select points.i,points.t,case when points.t-ticks.last>=?3 then points.t else ticks.last end,points.t-ticks.last>=?3 from ticks join points on points.i=ticks.i+1) select t-?2 as elapsed from ticks where emit`);
 for(const row of fixture.cases){let now=row.start;const events:{resource:string;mode:string;elapsedMs:number}[]=[],report=playgroundOverlayProgressV1({publish:event=>{events.push(event);}},"playground:overlay-copy",fixture.intervalMilliseconds,()=>now);await report("start");for(const at of row.steps){now=at;await report("progress");}now=row.finish;await report("finish");const actual=events.map(event=>event.elapsedMs),expected=[0,...(oracle.all(JSON.stringify(row.steps),row.start,fixture.intervalMilliseconds) as {elapsed:number}[]).map(event=>event.elapsed),row.finish-row.start];expect(actual).toEqual(row.elapsed);expect(actual).toEqual(expected);expect(events.every(event=>event.resource==="playground:overlay-copy"&&event.mode==="shared")).toBe(true);}
});
