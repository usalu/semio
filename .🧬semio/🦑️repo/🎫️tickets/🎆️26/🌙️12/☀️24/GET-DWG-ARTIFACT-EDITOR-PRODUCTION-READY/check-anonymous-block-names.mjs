import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import assert from "node:assert/strict";

const db = new Database(":memory:");
const nativeName = db.query(`
  WITH input(base,native,owner,headers,slot,earlier,anonymous) AS (VALUES(?1,?2,?3,?4,?5,?6,?7)),
       suffix(text) AS (SELECT substr(native,length(base)+1) FROM input)
  SELECT CASE WHEN anonymous=1 AND headers=1 AND (owner IS NULL OR owner=20)
    AND substr(native,1,length(base))=base AND text<>'' AND text NOT GLOB '*[^0-9]*'
    AND coalesce(earlier,slot)=cast(text AS INTEGER) THEN native ELSE base END AS name
  FROM input,suffix`);
for (const row of readFileSync(process.argv[2],"utf8").trimEnd().split("\n").slice(1)) {
  const [id, base, native, owner, headers, slot, earlier, anonymous, expected] = row.split("\t");
  const numberOrNull = text => text === "" ? null : Number(text);
  const actual = nativeName.get(base,native,...[owner,headers,slot,earlier,anonymous].map(numberOrNull));
  assert.equal(actual.name, expected, id);
}
console.log("9 anonymous-block fixtures agree with SQLite");
db.close();
