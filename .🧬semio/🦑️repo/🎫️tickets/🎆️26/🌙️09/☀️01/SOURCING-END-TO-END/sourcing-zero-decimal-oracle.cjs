const {readFileSync}=require("node:fs");
const assert=require("node:assert/strict");
const sortBy=require("lodash/sortBy");
const fixture=JSON.parse(readFileSync("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🔎️search/🧪️tests/🔬️unit/🧫️decimal-sort.json","utf8"));
for(const c of fixture.cases) assert.deepEqual(sortBy(c.input,value=>Number(value.replace(",","."))),c.expected);
console.log(`validated ${fixture.cases.length} decimal ordering cases with lodash`);
