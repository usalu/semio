import {expect,test} from "bun:test";
import {runRemoteOperationV1} from "../🔌️client/🟦️.ts";
import {Database} from "bun:sqlite";
import fixture from "./no-room.json";
import schema from "../🧬️schema/🔣️.json";

test("insufficient worker headroom returns both declared translations without dispatch",async()=>{
 const row=(origin:string,freeMegabytes:number)=>({origin,headroom:true,ageSeconds:1,worker:{state:"idle"},freeMegabytes,availableMegabytes:9000});
 const ports={replica:{origin:"requester",cut:async()=>({}),peers:async()=>fixture.workers.map(w=>w.origin)},load:async()=>({expireSeconds:30,machines:fixture.workers.map(w=>row(w.origin,w.room))}),openSession:async()=>{throw Error("no worker may be asked");},demand:async()=>{}};
 const outcome=await runRemoteOperationV1({root:"/nonexistent",memoRoot:"/nonexistent",environment:{},id:"test-file",arguments:{paths:["a.ts"]},target:{kind:"any",capability:"test",headroomMegabytes:fixture.need},budget:{seconds:30,memoryMegabytes:fixture.need},language:"en",ports:ports as never});
 expect(outcome).toMatchObject({kind:"fault",fault:{code:"unavailable",en:fixture.en,de:fixture.de}});
 const db=new Database(":memory:");
 try{for(const language of ["en","de"] as const){const expected=db.query("select replace(replace(?1, '{need}', ?2), '{rows}', ?3) as text").get(schema.messages[language]["why.no-room"],String(fixture.need),fixture.workers.map(w=>`${w.origin} ${w.room}`).join(", ")) as {text:string};expect(fixture[language]).toBe(schema.messages[language]["fault.unavailable"].replace("{detail}",expected.text));}}finally{db.close();}
});
