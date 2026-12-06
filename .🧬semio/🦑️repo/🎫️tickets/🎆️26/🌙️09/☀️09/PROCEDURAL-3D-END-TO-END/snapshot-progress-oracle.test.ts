import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { observeSnapshotProgressV1, snapshotProgressProtocolV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📈️progress/🟦️.ts";

test("closed progress records agree with SQLite JSON validation", () => {
 const db = new Database(":memory:");
 const query = db.query(`select case when json_valid(?1) then json_type(?1)='object' and (select count(*) from json_each(?1))=2 and json_extract(?1,'$.version')=1 and json_type(?1,'$.completed')='integer' and json_extract(?1,'$.completed') between 1 and 9007199254740991 else 0 end as ok`);
 const samples = ['{"version":1,"completed":128}','{"version":1,"completed":127}','{"version":2,"completed":400}','{"version":1,"completed":401,"extra":true}','{"version":1,"completed":1.25}','invalid'];
 try { for (const sample of samples) { const result=query.get(sample) as {ok:number}; const expected=result.ok ? Math.max(128, JSON.parse(sample).completed) : 128; expect(observeSnapshotProgressV1([snapshotProgressProtocolV1.prefix+sample],128)).toBe(expected); } } finally { db.close(); }
});
