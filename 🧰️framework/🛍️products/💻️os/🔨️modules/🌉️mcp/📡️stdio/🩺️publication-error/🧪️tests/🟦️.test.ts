import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {publicationAdmissionErrorV1} from "../🟦️.ts";

test("publication errors retain bounded original failures",()=>{
 using db=new Database(":memory:");
 for(const row of fixture.cases){const value=new AggregateError(row.messages.map(x=>Error(x)),"artifact"),actual=publicationAdmissionErrorV1(value);const oracle=db.query("select ?1 || ?2 || ?3 as text").get("AggregateError: artifact <- Error: ",row.messages[0]," <- Error: "+row.messages[1]) as {text:string};expect(actual).toBe(row.expected);expect(actual).toBe(oracle.text);}
 const cycle=new AggregateError([],"cycle");cycle.errors.push(cycle);expect(publicationAdmissionErrorV1(cycle).length).toBeLessThanOrEqual(1024);
});
