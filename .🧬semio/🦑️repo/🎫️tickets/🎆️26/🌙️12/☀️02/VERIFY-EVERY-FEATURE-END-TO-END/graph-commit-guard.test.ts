import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./graph-commit-guard.json";
import * as publication from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/📤️publication/📦️transaction/🟦️.ts";

test("graph commit requires source proof and retains owner checks",async()=>{
 const db=new Database(":memory:");try{for(const row of fixture.cases){let checks=0;const events:string[]=[],check=()=>{events.push(++checks===1?"before":"after");if(checks===2&&!row.owner)throw Error("owner expired");},verify=async()=>{events.push("verify");if(!row.valid)throw Error("selected source changed");};let message:string|null=null;try{await (publication as any).guardGraphCommitV1(check,verify);}catch(error){message=(error as Error).message;}const expected=db.query("select case when not ?1 then 'selected source changed' when not ?2 then 'owner expired' else null end as message").get(row.valid?1:0,row.owner?1:0) as {message:string|null};expect(message,row.id).toBe(expected.message);expect(message,row.id).toBe(row.message);expect(events,row.id).toEqual(row.events);}}finally{db.close();}
});
