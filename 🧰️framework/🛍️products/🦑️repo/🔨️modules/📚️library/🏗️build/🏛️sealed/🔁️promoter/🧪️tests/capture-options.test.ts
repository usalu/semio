import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {sealedCaptureOptionsV1} from "../🟦️.ts";
import rows from "./capture-options.json" with {type:"json"};

test("workspace source admission never consumes the ordinary installed memo",()=>{
 const db=new Database(":memory:");
 try{for(const row of rows){const actual=sealedCaptureOptionsV1(row.workspaceSources,row.memo),oracle=db.query("select case when ? then 0 else 1 end as memo").get(row.workspaceSources?1:0) as {memo:number};expect<unknown>(actual).toEqual(row.expected);expect(Object.hasOwn(actual,"memo")).toBe(Boolean(oracle.memo));}}finally{db.close();}
});
