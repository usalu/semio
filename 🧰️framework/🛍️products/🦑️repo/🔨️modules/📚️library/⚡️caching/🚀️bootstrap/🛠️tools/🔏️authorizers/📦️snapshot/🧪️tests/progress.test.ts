import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createNxAuthorizerProgressV1} from "../🟦️.ts";
import fixture from "./progress.json";

test("authorizer progress is time bounded, yields per file and always completes",async()=>{
 const db=new Database(":memory:"),controller=new AbortController(),events:string[]=[],fail=Error("publication failed");let time=0,yields=0;
 try{const control={signal:controller.signal,remainingMilliseconds:()=>null,publish:async(event:{resource:string})=>{events.push(event.resource);},yieldContinuation:async()=>{yields++;}},progress=createNxAuthorizerProgressV1(control,fixture.times.length,()=>time);for(const [index,value] of fixture.times.entries()){time=value;await progress.file(index+1);}await progress.finish(fixture.times.length);const oracle=db.query("with recursive t(i,last,emit) as (select 0,json_extract(?1,'$[0]'),1 union all select i+1,case when json_extract(?1,'$['||(i+1)||']')-last>=?2 then json_extract(?1,'$['||(i+1)||']') else last end,case when json_extract(?1,'$['||(i+1)||']')-last>=?2 then 1 else 0 end from t where i+1<json_array_length(?1)) select i+1 as n from t where emit=1").all(JSON.stringify(fixture.times),fixture.interval) as {n:number}[];expect([...oracle.map(x=>x.n),fixture.times.length]).toEqual(fixture.reported);expect(events.map(x=>Number(x.split(":").at(-1)!.split("/")[0]))).toEqual(fixture.reported);expect(yields).toBe(fixture.times.length);controller.abort(fail);await expect(progress.file(6)).rejects.toBe(fail);
 const broken=createNxAuthorizerProgressV1({...control,signal:new AbortController().signal,publish:async()=>{throw fail;}},1,()=>0);await expect(broken.file(1)).rejects.toBe(fail);
 }finally{db.close();}
});
