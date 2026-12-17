import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {preservationOwnershipProgressV1} from "../../🟦️.ts";
import fixture from "./ownership.json";

test("preservation ownership progress is paced while every batch yields and keeps custody",async()=>{
 const db=new Database(":memory:"),reported:number[]=[];let now=0,checks=0,yields=0;
 try{const control={publish:async(event:{resource:string})=>reported.push(Number(event.resource.split(":").at(-1))),yieldContinuation:async()=>{yields++;}},progress=preservationOwnershipProgressV1(control as never,()=>{checks++;},()=>now);for(const row of fixture.events){now=row.time;await progress.advance({completedOperations:row.count});}await progress.finish();
 const sql="with recursive a(i,last,emit) as (select 0,json_extract(?1,'$[0].time'),1 union all select i+1,case when json_extract(?1,'$['||(i+1)||'].time')-last>=?2 then json_extract(?1,'$['||(i+1)||'].time') else last end,case when json_extract(?1,'$['||(i+1)||'].time')-last>=?2 then 1 else 0 end from a where i+1<json_array_length(?1)) select json_extract(?1,'$['||i||'].count') n from a where emit=1";const oracle=(db.query(sql).all(JSON.stringify(fixture.events),fixture.interval) as {n:number}[]).map(row=>row.n);oracle.push(fixture.events.at(-1)!.count);expect(oracle).toEqual(fixture.reported);expect(reported).toEqual(fixture.reported);expect(yields).toBe(fixture.yields);expect(checks).toBe(fixture.checks);
 const failure=Error("publish failed"),broken=preservationOwnershipProgressV1({...control,publish:async()=>{throw failure;}} as never,()=>{},()=>0);await expect(broken.advance({completedOperations:64})).rejects.toBe(failure);
 }finally{db.close();}
});
