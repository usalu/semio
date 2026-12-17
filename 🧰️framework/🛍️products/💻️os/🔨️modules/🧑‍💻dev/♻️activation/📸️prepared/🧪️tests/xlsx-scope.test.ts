import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./xlsx-scope.json" with {type:"json"};
import {preparedActivationCompleteV1} from "../📋️held-policy.ts";
test("held XLSX activation requires every selected current component",()=>{const db=new Database(":memory:");try{for(const row of fixture.cases){const oracle=db.query("select (select count(*) from json_each(?1))=(select count(*) from json_each(?2)) and not exists(select value from json_each(?1) except select value from json_each(?2)) and not exists(select value from json_each(?3) where value!='current') ok").get(JSON.stringify(fixture.selected),JSON.stringify(row.prepared),JSON.stringify(row.sources)) as {ok:number};expect(Boolean(oracle.ok)).toBe(row.accepted);expect(preparedActivationCompleteV1("s",fixture.selected,row.session,row.prepared,row.sources,true)).toBe(row.accepted);}}finally{db.close();}});
