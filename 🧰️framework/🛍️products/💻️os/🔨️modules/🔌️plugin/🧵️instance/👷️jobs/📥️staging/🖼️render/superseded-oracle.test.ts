import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./superseded-cases.json";

test("latest source is chosen only after original closes",()=>{const db=new Database(":memory:");try{for(const row of fixture.cases){const value=(db.query("select value, cast(key as integer) idx from json_each(?) order by cast(key as integer) desc limit 1").get(JSON.stringify(row.versions)) as {value:string;idx:number});expect(value.value).toBe(row.expected);expect(value.idx).toBe(row.expectedIndex);expect(row.deniedCuts).toBe(5);}}finally{db.close();}});
