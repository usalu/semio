import { expect, test } from "bun:test";
import Ajv from "ajv";
import { resolve } from "node:path";
import { Buffer } from "node:buffer";
import { Database } from "bun:sqlite";
const root = resolve("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📥️source");
const { readVdiSource } = await import(resolve(root, "🟦️.ts"));
const fixture = await Bun.file(new URL("./vdi-source-vectors.json", import.meta.url)).json();
const schema = await Bun.file(resolve(root, "🔣️.json")).json();
const validate = new Ajv({strict:true}).compile(schema);
test("bounded byte envelope retains records, field spans and source bytes", () => {
 for (const row of fixture.cases) {
  const source = Uint8Array.from(Buffer.from(row.hex, "hex")); const limits = row.limits ?? fixture.limits;
  if (row.error) { expect(() => readVdiSource(source, limits)).toThrow(row.error); continue; }
  const envelope = readVdiSource(source, limits); const index = envelope.index; expect(validate(index)).toBe(true);
  const hex = (span: {start:number;end:number}) => Buffer.from(envelope.read(span)).toString("hex");
  expect(hex(index.header.sheet)).toBe(row.sheet); expect(hex(index.header.edition)).toBe(row.edition); expect(hex(index.header.supplier)).toBe(row.supplier);
  expect(index.records.map((record: {start:number;end:number}) => hex(record))).toEqual(row.rows);
  expect(Buffer.concat(index.records.map((record: {start:number;end:number}) => Buffer.from(envelope.read(record)))).toString("hex")).toBe(row.hex);
  source.fill(0); expect(hex(index.header.sheet)).toBe(row.sheet);
 }
});
test("cancellation and foreign spans refuse", () => {
 const source = Uint8Array.from(Buffer.from(fixture.cases[0].hex, "hex"));
 expect(() => readVdiSource(source, fixture.limits, () => true)).toThrow("cancelled");
 const envelope = readVdiSource(source, fixture.limits);
 expect(() => envelope.read({start:0,end:source.length+1})).toThrow("span");
});


test("SQLite independently reconstructs ordered physical source windows", () => {
 using db = new Database(":memory:");
 db.exec("CREATE TABLE source (data BLOB NOT NULL); CREATE TABLE spans (ordinal INTEGER PRIMARY KEY, start INTEGER NOT NULL, end INTEGER NOT NULL)");
 for (const row of fixture.cases.filter((entry: {error?: string}) => !entry.error)) {
  const bytes = Uint8Array.from(Buffer.from(row.hex, "hex")); const envelope = readVdiSource(bytes, fixture.limits);
  db.exec("DELETE FROM source; DELETE FROM spans"); db.query("INSERT INTO source VALUES (?)").run(bytes);
  const insert = db.query("INSERT INTO spans VALUES (?,?,?)");
  envelope.index.records.forEach((span: {start:number;end:number}, i: number) => insert.run(i, span.start, span.end));
  const rows = db.query("SELECT lower(hex(substr(source.data, spans.start+1, spans.end-spans.start))) AS value FROM source CROSS JOIN spans ORDER BY spans.ordinal").all() as {value:string}[];
  expect(rows.map(item => item.value)).toEqual(row.rows); expect(rows.map(item => item.value).join("")).toBe(row.hex);
 }
});
