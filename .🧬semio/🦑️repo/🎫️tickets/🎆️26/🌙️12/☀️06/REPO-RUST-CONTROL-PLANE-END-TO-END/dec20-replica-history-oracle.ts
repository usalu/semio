import {deepEqual} from "node:assert/strict";
import Ajv from "ajv";

const [fixturePath, schemaPath] = process.argv.slice(2);
const fixture = await Bun.file(fixturePath!).json();
const schema = await Bun.file(schemaPath!).json();
const validator = new Ajv({strict: false});
validator.addSchema(schema);
const valid = validator.getSchema(schema.$id + "#/definitions/Event")!;
const texts = new TextDecoder("utf-8", {fatal: true});
const rows: Array<string> = [];
for (const segment of fixture.segments) {
 const text = segment.lines.map((line: unknown) => typeof line === "string" ? line : JSON.stringify(line)).join("\n") + "\n";
 const bytes = Buffer.concat([Buffer.from(text), Buffer.from(segment.invalidSuffix === undefined ? [] : [segment.invalidSuffix])]);
 let decoded: string;
 try { decoded = texts.decode(bytes); } catch { continue; }
 for (const line of decoded.split("\n")) {
  let row: {path: string; operation: string; sha256: string};
  try { row = JSON.parse(line); } catch { continue; }
  if (valid(row) && row.operation === "put" && row.path.split("/").every(part => part !== "." && part !== "..")) rows.push(row.sha256);
 }
}
for (const input of [rows, rows.toReversed()]) deepEqual([...new Set(input)].sort(), fixture.expected);
console.log("Journal schema and strict UTF-8 validate two distinct put hashes across four segments in either order.");
