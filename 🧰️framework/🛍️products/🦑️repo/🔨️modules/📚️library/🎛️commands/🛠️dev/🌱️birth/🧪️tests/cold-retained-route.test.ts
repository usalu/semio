import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";
import cases from "./cold-retained-route.json" with {type:"json"};
test("retained browser requires an explicit prototype React cut",()=>{const db=new Database(":memory:");try{for(const row of cases){const expected=Boolean((db.query("select ?1 in ('retained','normal-native') as ok").get(row.name) as {ok:number}).ok);expect(row.accepted,row.name).toBe(expected);expect(rootDevPlaygroundRequestV1(row.args)!==null,row.name).toBe(expected)}}finally{db.close()}});
