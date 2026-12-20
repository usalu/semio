import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./📥️source.json";

test("paged archive binds both original receiving outcomes explicitly",()=>{
 const source=readFileSync(new URL("../📥️paged-parent.rs",import.meta.url),"utf8");
 const occurrences=(value:string)=>source.split(value).length-1;
 using db=new Database(":memory:");
 const actual={scopes:occurrences(fixture.failureVariant),obsolete:occurrences(fixture.oldQualifiedType)};
 expect(db.query("select ?1 = ?2 and ?3 = ?2 as valid").get(actual.scopes,fixture.expectedScopes,actual.obsolete)).toEqual({valid:1});
});
