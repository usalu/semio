import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./playground-capacity.json" with {type:"json"};
import {rootPlaygroundDefersCapacityV1} from "../🟦️.ts";

test("only ordinary React playgrounds defer root admission",()=>{
 const db=new Database(":memory:");
 try {for(const row of fixture.cases){const a=row.argv,oracle=db.query("select ?1='dev' and ?2='playground' and ?3='react' and ?4 not in ('--serve-existing','--source-cut') deferred").get(a[0],a[1],a[3]??"",a[5]??"") as {deferred:number};expect(Boolean(oracle.deferred)).toBe(row.deferred);expect(rootPlaygroundDefersCapacityV1(a)).toBe(row.deferred);}}finally{db.close();}
});
