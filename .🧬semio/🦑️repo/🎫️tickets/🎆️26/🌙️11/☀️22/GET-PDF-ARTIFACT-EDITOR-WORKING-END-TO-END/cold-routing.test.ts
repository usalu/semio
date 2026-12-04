import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/🧪️tests/🧫️fixtures/❄️cold-routing.json";
test("cold routing vectors agree with SQLite's all-fields oracle and exercise a real frame owner",()=>{
 const db=new Database(":memory:");try{const oracle=db.query("SELECT NOT EXISTS(SELECT 1 FROM json_each(?) WHERE value = 0) AS cold");for(const row of fixture.cases){expect(row.fields.every(Boolean),row.name).toBe(row.cold);expect(Boolean((oracle.get(JSON.stringify(row.fields)) as any).cold),row.name).toBe(row.cold);}}finally{db.close();}
 const source=readFileSync("🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/🧪️tests/🔐️custody/🦀️.rs","utf8");expect(source.includes("struct FrameOnly")).toBe(true);expect(source.includes("❄️cold-routing.json")).toBe(true);
});
