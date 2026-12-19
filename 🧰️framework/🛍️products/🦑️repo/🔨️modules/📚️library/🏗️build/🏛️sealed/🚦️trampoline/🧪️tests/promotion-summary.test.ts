import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./promotion-summary.json" with {type:"json"};
import {promotionSummaryV1} from "../🟦️.ts";

test("promotion retains only the status and pointer needed by the batch",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){const pointer={digest:row.digest},large="payload".repeat(20000),received={status:row.status,pointer,text:large,loader:large,rows:[large]},result=promotionSummaryV1(received);const expected=db.query("select ? status, ? digest").get(row.status,row.digest) as {status:string;digest:string};expect(result).toEqual({status:expected.status,pointer:{digest:expected.digest}});expect(result.pointer).toBe(pointer);expect(Object.keys(result).sort()).toEqual(["pointer","status"]);}}
 finally{db.close();}
});
