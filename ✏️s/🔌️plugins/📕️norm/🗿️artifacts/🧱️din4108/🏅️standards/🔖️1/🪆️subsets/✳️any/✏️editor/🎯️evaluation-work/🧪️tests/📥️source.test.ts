import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./📥️source.json";

test("Norm binds both original receiving outcomes explicitly",()=>{
 const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),count=(value:string)=>source.split(value).length-1;
 using db=new Database(":memory:");
 expect(db.query("select ?1 = ?2 and ?3 = ?2 as valid").get(count(fixture.variant),fixture.expectedScopes,count(fixture.oldQualifiedType))).toEqual({valid:1});
});
