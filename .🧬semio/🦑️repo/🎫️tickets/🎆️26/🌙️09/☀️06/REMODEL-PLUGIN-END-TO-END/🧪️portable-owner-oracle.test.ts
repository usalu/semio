import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/📦️portable/🧪️tests";
test("portable page owner cases agree with SQLite", async()=>{
 const fixture=await Bun.file(`${root}/🧫️owner.json`).json(),schema=await Bun.file(`${root}/🧬️owner.json`).json();expect(new Ajv().validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:"),q=db.query("select (?1 and ?2 and not ?3) as advance");
 for(const row of fixture.cases)expect((q.get(+row.currentBefore,+row.currentAfter,+row.aborted) as {advance:number}).advance===1).toBe(row.advance);
 db.close();
});
