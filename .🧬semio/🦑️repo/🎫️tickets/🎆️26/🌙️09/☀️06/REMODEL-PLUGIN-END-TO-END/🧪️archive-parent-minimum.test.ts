import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { Writer } from "protobufjs/minimal";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪆️children/📥️staging/🧵️instance-root";
test("exact archive minimum and actual SPR extent agree with protobuf and SQLite", async () => {
 const fixture = await Bun.file(`${root}/🧫️archive-parent-minimum.json`).json();
 const schema = await Bun.file(`${root}/🧫️archive-parent-minimum.schema.json`).json();
 expect(new Ajv().validate(schema, fixture)).toBe(true);
 const size = (pack:number, spr:number, members:number) => { const writer=Writer.create().uint32(1).bytes(new Uint8Array(pack)).bytes(new Uint8Array(spr)).uint32(members); for(let i=0;i<members;i++){writer.uint32(0);for(let n=0;n<10;n++)writer.string("");writer.bytes(new Uint8Array());}return writer.finish().length; };
 const db=new Database(":memory:");
 for (const row of fixture.cases) {
  const minimum=size(row.pack,0,row.members), actual=size(row.pack,row.spr,row.members);
  expect(minimum).toBe(row.minimum); expect(actual).toBeGreaterThanOrEqual(minimum);
  expect((db.query("select ?1 <= ?2 as fits").get(minimum,row.maximum) as {fits:number}).fits===1).toBe(row.mayFit);
 }
 db.close();
});
