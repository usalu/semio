import {expect, test} from "bun:test";
import Ajv from "ajv";
import schema from "../../../../🧬️schema/🚪️admission.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {readBuildGraphSelectionV1} from "../../🟦️.ts";

test("owner closure trace has the declared bounded format",()=>{
 const trace=(schema.$defs as Record<string,any>).ownerClosureTrace;
 expect(trace.properties.top.maxItems).toBe(fixture.limits.top);
 expect(trace.properties.top.items.properties.via.maxItems).toBe(fixture.limits.via);
 expect(trace.properties.top.items.properties.via.items.maxLength).toBe(fixture.limits.path);
 const validate=new Ajv({strict:false}).compile(trace);
 expect(validate(fixture.valid)).toBe(true);
 for(const value of fixture.invalid)expect(validate(value)).toBe(false);
 const top=(via:string[])=>({owner:"a",admitted:1,via});
 const value=(rows:unknown[])=>({owners:1,pass:0,kinds:{},top:rows});
 expect(validate(value(Array.from({length:fixture.limits.top},()=>top([]))))).toBe(true);
 expect(validate(value(Array.from({length:fixture.limits.top+1},()=>top([]))))).toBe(false);
 expect(validate(value([top(Array.from({length:fixture.limits.via},(_,i)=>String(i)))]))).toBe(true);
 expect(validate(value([top(Array.from({length:fixture.limits.via+1},(_,i)=>String(i)))]))).toBe(false);
 expect(validate(value([top(["x".repeat(fixture.limits.path)])]))).toBe(true);
 expect(validate(value([top(["x".repeat(fixture.limits.path+1)])]))).toBe(false);
 expect(readBuildGraphSelectionV1({kind:"all"}).kind).toBe("all");
});
