import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { parse } from "jsonc-parser";

const fixture = parse(await readFile(process.argv[2], "utf8"));
for (const row of fixture.cases) {
  const lexical = Buffer.byteLength(JSON.stringify(row.unit), "utf8") - 2;
  const literalBytes = lexical * row.repeat;
  let admitted = false;
  if (literalBytes <= fixture.limit) {
    let extras = row.unit.repeat(row.repeat);
    for (let depth = 0; depth < row.depth; depth++) extras = { child: extras };
    const source = JSON.stringify({ schema: "stdio.gltf", document: { asset: { version: "2.0" }, extras }, buffers: [], sourceForm: "json" }, null, 2);
    admitted = Buffer.byteLength(source, "utf8") <= fixture.limit;
    if (admitted) assert.deepEqual(parse(source).document.extras, extras);
  }
  assert.equal(admitted, row.expectEditable, row.name);
}
console.log("Independent pretty JSON and UTF-8 limits matched all nested metadata cases.");
