import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {coerceTurnResult} from "./🟦️.ts";

test("preserves the shared unsigned actor wake identity",()=>{
 const path=resolve("🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🧪️tests/🧫️fixtures/🔣️.json"),fixture=JSON.parse(readFileSync(path,"utf8"));
 const db=new Database(":memory:");
 try{for(const row of fixture.wakeValues){const wake=BigInt(row.wire);const oracle=db.query("select case when ? not glob '*[^0-9]*' and (length(?) < 20 or (length(?) = 20 and ? <= '18446744073709551615')) then 1 else 0 end as valid").get(row.wire,row.wire,row.wire,row.wire) as {valid:number};expect(Boolean(oracle.valid)).toBe(row.valid);expect(coerceTurnResult({nextWake:wake}).nextWake).toBe(oracle.valid?wake:null)}}finally{db.close()}
});
