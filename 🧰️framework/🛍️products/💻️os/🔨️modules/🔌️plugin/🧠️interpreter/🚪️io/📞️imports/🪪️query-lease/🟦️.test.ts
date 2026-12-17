import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "./🧬️.json";
import fixture from "./🔣️.json";
test("source actor lease admits bounded UTF-8 actor text",()=>{const validate=new Ajv({strict:true}).compile(schema);expect(validate(fixture)).toBe(true);const db=new Database(":memory:");try{const q=db.query("SELECT length(CAST(? AS BLOB)) BETWEEN 1 AND 256 AS accepted");for(const row of fixture.cases)expect(Boolean((q.get(row.actor) as {accepted:number}).accepted)).toBe(row.accepted);expect(Boolean((q.get("🧬".repeat(65)) as {accepted:number}).accepted)).toBe(false);}finally{db.close();}});
