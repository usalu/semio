import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import isEqual from "lodash/isEqual.js";
import {csvParseRows} from "d3-dsv";
const fixture=JSON.parse(readFileSync(new URL("./stock-recorded-row.json",import.meta.url),"utf8"));const rows=csvParseRows(fixture.csv);
assert.ok(isEqual({kind:"cell",row:0,column:0,value:rows[0][0]},fixture.firstEvent));
assert.ok(isEqual({id:rows[0].indexOf("id"),availability:rows[0].indexOf("availability")},fixture.headerSlots));
function expected(row){if(row.action==="observe")return row.sameOwner?"cell":"hidden";if(row.action==="close")return row.funded?"retired":"waiting";if(!row.funded)return "waiting";return row.action==="advanceAgain"?"refuse":"cell";}
for(const row of fixture.cases)assert.equal(expected(row),row.expected,row.name);
console.log(`d3-dsv and lodash row-event expectations: ${fixture.cases.length} cases passed`);
