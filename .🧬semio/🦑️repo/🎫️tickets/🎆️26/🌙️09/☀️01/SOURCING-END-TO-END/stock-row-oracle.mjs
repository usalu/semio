import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dsvFormat } from "d3-dsv";
const cases = JSON.parse(readFileSync(new URL("stock-row-neutral.json", import.meta.url), "utf8"));
const canonical = JSON.parse(readFileSync('✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📤️transfer/🔣️.json', 'utf8')).stockPairQuote;
const shared = cases.find(row => row.name === 'spreadsheet plus');
assert.equal(shared.id, canonical.id); assert.equal(shared.availability, canonical.after); shared.text = canonical.text;
const restored = text => text.trim().replace(/^'(?=[=+\-@\t\r])/, "");
for (const row of cases) {
  const delimiter = row.name === "spreadsheet plus" ? ";" : ",";
  const records = dsvFormat(delimiter).parseRows(row.text.replace(/^\uFEFF/, ""));
  const id = restored(records[1][0]);
  const value = restored(records[1][1]);
  const numeric = /^\+?[0-9]+$/.test(value) ? BigInt(value) : null;
  const availability = value === "" ? null : numeric !== null && numeric <= 4294967295n ? Number(numeric) : "invalid";
  assert.equal(id, row.id, row.name);
  assert.equal(availability, row.availability, row.name);
  const stock = [{id:"beam\nA",version:3,availability:9},{id:"beam",version:7,availability:10},{id:"ä".repeat(129),version:11,availability:5}];
  const index = id === "" ? -1 : stock.findIndex(item => item.id === id);
  const match = index < 0 ? null : {row:index, version:stock[index].version, availability:stock[index].availability};
  assert.deepEqual(match, row.stockMatch, row.name);
}
console.log(`d3-dsv stock row oracle: ${cases.length} neutral rows passed`);

const duplicate = dsvFormat(",").parseRows("Id,Availability,Id,Availability\nalpha,4,other,7\nbeta,8,alpha,3");
const identityColumn = duplicate[0].indexOf("Id");
const availabilityColumn = duplicate[0].indexOf("Availability");
assert.deepEqual(duplicate.slice(1).map(row => [row[identityColumn], Number(row[availabilityColumn])]), [["alpha",4],["beta",8]]);
console.log("d3-dsv scope oracle: first duplicate headers and same-row pairs passed");

for (const [text, expected] of [
  ["Other,Id,Extra,Availability,Id,Availability\na,x,z,2,y,9", [1,3]],
  ["Other,Availability\na,2", null],
  ["Id,Other\nx,a", null],
]) {
  const header = dsvFormat(",").parseRows(text)[0];
  const id = header.indexOf("Id"), availability = header.indexOf("Availability");
  assert.deepEqual(id < 0 || availability < 0 ? null : [id,availability], expected);
}
console.log("d3-dsv header oracle: unknown, duplicates and missing headers passed");

const reorderedRows = dsvFormat(",").parseRows("Availability,Id\n4,beam");
assert.deepEqual({id: reorderedRows[1][reorderedRows[0].indexOf("Id")], availability: Number(reorderedRows[1][reorderedRows[0].indexOf("Availability")])}, {id:"beam",availability:4});
console.log("d3-dsv reordered availability/identity case passed");

for (const [before, after, curated, expected] of [
  [10,4,8,{kind:"reduceFirst",from:8,to:4}],
  [10,4,3,{kind:"ready",curatedCount:3}],
  [10,4,null,{kind:"ready",curatedCount:null}],
  [10,10,8,{kind:"unchanged"}],
]) {
  const result = before === after ? {kind:"unchanged"} : curated !== null && curated > after ? {kind:"reduceFirst",from:curated,to:after} : {kind:"ready",curatedCount:curated};
  assert.deepEqual(result, expected);
}
console.log("stock curated predecessor oracle: four neutral cases passed");

const canonicalAvailability = (id, before, after, curated) => before === after ? [] : curated !== null && curated > after ? [{mutation:"changeCuratedItemCount",objectId:id,newCount:after},{mutation:"changeObjectAvailability",objectId:id,availability:after}] : [{mutation:"changeObjectAvailability",objectId:id,availability:after}];
assert.deepEqual(canonicalAvailability("beam",10,4,3), [{mutation:"changeObjectAvailability",objectId:"beam",availability:4}]);
assert.deepEqual(canonicalAvailability("beam",10,4,8), [{mutation:"changeCuratedItemCount",objectId:"beam",newCount:4},{mutation:"changeObjectAvailability",objectId:"beam",availability:4}]);
assert.deepEqual(canonicalAvailability("beam",10,10,8), []);
console.log("stock canonical availability and predecessor oracle: three cases passed");
