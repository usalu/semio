import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️closure.json" with {type:"json"};
import {playgroundRetainedEntriesMatchV1} from "../🔤️entries/🟦️.ts";

test("retained membership matches either authored closure or complete source",()=>{
 expect(new Ajv().compile(fixture.schema)(fixture.cases)).toBe(true);
 using db=new Database(":memory:");
 const query=db.query(`select not exists(select value from json_each(?1) except select value from json_each(?2)) and not exists(select value from json_each(?2) except select value from json_each(?1)) or not exists(select value from json_each(?3) where value in (select value from json_each(?1)) except select value from json_each(?2)) and not exists(select value from json_each(?2) except select value from json_each(?3) where value in (select value from json_each(?1))) as accepted`);
 for(const row of fixture.cases){const observed=playgroundRetainedEntriesMatchV1(row.live,row.held,new Set(row.closure)),oracle=query.get(JSON.stringify(row.live),JSON.stringify(row.held),JSON.stringify(row.closure)) as {accepted:number};expect(observed).toBe(row.accepted);expect(observed).toBe(Boolean(oracle.accepted));}
});
