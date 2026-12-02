const { readFileSync } = require("node:fs");
const { SaxesParser } = require("saxes");
const assert = require("node:assert/strict");
const f = JSON.parse(readFileSync(__dirname + "/xml-retained-coordinate-case.json", "utf8"));
function rows(xml) { const result = []; let depth = 0, row; const parser = new SaxesParser(); parser.on("opentag", tag => { if (++depth === 2) { row = { name: tag.name, text: "" }; result.push(row); } }); parser.on("text", text => { if (depth === 2) row.text += text; }); parser.on("closetag", () => depth--); parser.write(xml).close(); return result; }
const actual = rows(f.source);
for (const index of [...f.removed].sort((a,b) => b-a)) actual.splice(index, 1);
for (const addition of [...f.added].sort((a,b) => a.index-b.index)) actual.splice(addition.index, 0, { name: addition.name, text: addition.text });
for (const modified of f.modified) actual[modified.index].text = modified.text;
assert.notDeepEqual(actual, rows(f.expected));
const staged = rows(f.source);
for (const modified of f.modified) staged[modified.index].text = modified.text;
for (const index of [...f.removed].sort((a,b) => b-a)) staged.splice(index, 1);
for (const addition of [...f.added].sort((a,b) => a.index-b.index)) staged.splice(addition.index, 0, { name: addition.name, text: addition.text });
assert.deepEqual(staged, rows(f.expected));
console.log("authored-base staging matches SAX oracle; structural-first staging diverges");
