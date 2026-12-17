import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./retained-closure.json" with {type:"json"};
import {retainedPlaygroundClosureCoveredV1} from "../🟦️.ts";
test("retained checkout covers each declared source root",()=>{using db=new Database(":memory:");for(const row of cases){const oracle=db.query("select json_array_length(?2)>0 and not exists(select 1 from json_each(?2) r where not exists(select 1 from json_each(?1) n where n.value=r.value)) as ok").get(JSON.stringify(row.names),JSON.stringify(row.required)) as {ok:number};expect(retainedPlaygroundClosureCoveredV1(row.names,row.required)).toBe(row.accepted);expect(Boolean(oracle.ok)).toBe(row.accepted);}});
