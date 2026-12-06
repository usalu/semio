import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️encoded.json" with {type:"json"};
import {encodedAdministrativeRootV1,playgroundSourceEntriesV1} from "../🔤️entries/🟦️.ts";
import retained from "./🔣️retained-entries.json" with {type:"json"};

test("only an encoded spelling of the administrative root is excluded",()=>{
 using db=new Database(":memory:");const oracle=db.query("select ? = ? as expected");
 for(const item of fixture.cases){expect(encodedAdministrativeRootV1(item.name)).toBe(item.excluded);expect(Boolean((oracle.get(Number(encodedAdministrativeRootV1(item.name)),Number(item.excluded)) as {expected:number}).expected)).toBe(true);}
});

test("retained checkout ignores generated root entries but refuses changed source membership",()=>{
 using db=new Database(":memory:");
 const oracle=db.query("select value from json_each(?1) where value not in (select value from json_each(?2)) order by value");
 const excluded=new Set(retained.excluded),metadata=new Set(retained.metadata);
 for(const row of retained.cases){
  const live=playgroundSourceEntriesV1(row.live,excluded),held=playgroundSourceEntriesV1(row.held,excluded,metadata);
  const independent=(names:string[],ignored:string[])=>oracle.all(JSON.stringify(names),JSON.stringify(ignored)).map((item:any)=>item.value);
  expect(live).toEqual(independent(row.live,[...retained.excluded,...retained.encodedExcluded]));
  expect(held).toEqual(independent(row.held,[...retained.excluded,...retained.encodedExcluded,...retained.metadata]));
  expect(JSON.stringify(live)===JSON.stringify(held),row.name).toBe(row.equal);
 }
});
