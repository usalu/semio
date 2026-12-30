import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { parse } from "jsonc-parser";

const fixture = parse(await readFile(process.argv[2], "utf8"));
const payload = [null, true, 7, -4, 2.5, fixture.text, Buffer.from(fixture.bytes).toString("base64"), { nest: ["deep"] }];
assert.equal(JSON.stringify({ payload }, null, 2), fixture.expected);
assert.deepEqual(parse(fixture.expected), { payload });
console.log("Independent pretty JSON and Base64 matched the owned Source bridge fixture.");
