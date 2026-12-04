import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./scheduler-stale-cases.json";
import {runThroughBreaksV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🟦️.ts";
import {staleImplementationV1} from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {GRAPH_PUBLICATION_STALE_MESSAGE_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔄️fresh/🟨️.mjs";

test("only typed stale graph publication returns directly to its snapshot owner",async()=>{
 const db=new Database(":memory:");try{for(const row of fixture.cases){const expected=db.query("select case when ?1 in ('typed','owned79') then 0 else 1 end n").get(row.kind) as {n:number};expect(expected.n,row.name).toBe(row.replans);const failure=row.kind==="typed"?staleImplementationV1(GRAPH_PUBLICATION_STALE_MESSAGE_V1):row.kind.startsWith("owned")?Object.assign(Error("child failed"),{name:"OwnedCommandFailure",outcome:{status:row.kind==="owned79"?79:75}}):Error(row.kind==="diagnostic"?GRAPH_PUBLICATION_STALE_MESSAGE_V1:"ordinary failure");let replans=0,runs=0;const actual=await runThroughBreaksV1({policy:{breakRetries:1,breakDelayMs:0},first:"a",fingerprintOf:x=>x,replan:async()=>{replans++;return"b";},run:async()=>{if(++runs===1)throw failure;return{exit:"ok",shared:false};},language:"en",write:()=>{},sleep:async()=>{}}).catch(error=>error);expect(replans,row.name).toBe(row.replans);if(row.replans===0)expect(actual,row.name).toBe(failure);else expect(actual.exit,row.name).toBe("ok");}}finally{db.close();}
});
