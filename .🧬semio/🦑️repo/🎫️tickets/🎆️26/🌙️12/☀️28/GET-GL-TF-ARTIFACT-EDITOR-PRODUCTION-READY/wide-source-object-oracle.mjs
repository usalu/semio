import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { parse } from "jsonc-parser";

const fixture = parse(await readFile(process.argv[2], "utf8"));
for (const row of fixture) {
  const members = Array.from({ length: row.count }, (_, index) => ["member-" + index, row.firstValue + index]);
  for (let index = 0; index < row.count; index += row.repeatEvery) {
    members.push(["member-" + index, row.count + index]);
  }
  const ordinaryObject = Object.fromEntries(members);
  const orderedMembers = Object.entries(parse(JSON.stringify(ordinaryObject)));
  assert.equal(orderedMembers.length, row.members, row.name);
  for (const [index, [name, value]] of orderedMembers.entries()) {
    assert.equal(name, "member-" + index);
    assert.equal(value, index % row.repeatEvery === 0 ? row.count + index : row.firstValue + index);
  }
}
console.log("Independent ECMAScript object ordering and jsonc-parser matched both bridge cases.");
