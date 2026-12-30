import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import isEqual from "lodash/isEqual.js";
import {csvParseRows} from "d3-dsv";
const fixture=JSON.parse(readFileSync(new URL("./stock-import-worker-fixture.json",import.meta.url),"utf8"));
const input=JSON.parse(readFileSync(new URL("./stock-paged-utf8-input.json",import.meta.url),"utf8"));
const decoder=new TextDecoder("utf-8",{fatal:true});let text="";for(const chunk of input.valid.chunks)text+=decoder.decode(Uint8Array.from(chunk),{stream:true});text+=decoder.decode();assert.deepEqual(csvParseRows(text),input.valid.rows);
function reference(row){if(row.action!==fixture.action)return {route:"default",readerMoved:false,pageReturns:0,terminal:"none"};if(row.source===false||row.contract===false)return {route:"owned",readerMoved:false,pageReturns:0,terminal:"refused"};if(!row.current)return {route:"owned",readerMoved:false,pageReturns:0,terminal:row.funded?"fault":"waiting"};if(!row.funded)return {route:"owned",readerMoved:false,pageReturns:0,terminal:"waiting"};return {route:"owned",readerMoved:true,pageReturns:1,terminal:row.cancel?"cancelled":"fault"};}
for(const row of fixture.cases)assert.ok(isEqual(reference(row),row.expected),row.name);
console.log(`lodash and d3-dsv worker expectations: ${fixture.cases.length} cases passed`);
