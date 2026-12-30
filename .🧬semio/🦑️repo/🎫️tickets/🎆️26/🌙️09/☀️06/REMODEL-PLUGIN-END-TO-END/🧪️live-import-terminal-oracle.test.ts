import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🏁️import-terminal";
test("schema and SQLite agree on exact terminal and completion join", async () => {
 const corpus=await Bun.file(`${root}/🧫️.json`).json(), schema=await Bun.file(`${root}/🧬️.json`).json();
 expect(new Ajv().validate(schema,corpus)).toBe(true);
 const db=new Database(":memory:");
 const query=db.query(`select case when ?1=64 and ?2=64 then case when ?3="fault" then "fault" else "settled" end else "pending" end as outcome`);
 for(const row of corpus.cases) expect((query.get(row.completion,row.terminal,row.kind) as {outcome:string}).outcome).toBe(row.outcome);
 db.close();
});
