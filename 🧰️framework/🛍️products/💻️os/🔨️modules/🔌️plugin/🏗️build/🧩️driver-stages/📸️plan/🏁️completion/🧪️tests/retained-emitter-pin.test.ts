import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./retained-emitter-pin.json" with {type:"json"};
import {unanimousPreparedEmitterPinV1} from "../👓️reading/🧩️pin/🟦️.ts";

test("only unanimous present model pins are candidates",()=>{const db=new Database(":memory:");try{for(const row of fixture.cases){const expected=db.query("select count(*)>0 and count(value)=count(*) and count(distinct value)=1 as accepted from json_each(?1)").get(JSON.stringify(row.members)) as {accepted:number};const pins=row.members.map(name=>name===null?undefined:fixture.pins[name as keyof typeof fixture.pins]);const candidate=unanimousPreparedEmitterPinV1(pins);expect(Boolean(candidate)).toBe(Boolean(expected.accepted));expect(candidate??null).toEqual(row.expected===null?null:fixture.pins[row.expected as keyof typeof fixture.pins]);}}finally{db.close();}});
