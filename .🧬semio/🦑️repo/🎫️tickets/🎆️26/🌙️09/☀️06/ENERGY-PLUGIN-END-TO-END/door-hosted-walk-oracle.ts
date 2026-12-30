import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
import _ from "lodash";
const input=JSON.parse(readFileSync(new URL("./door-hosted-walk-fixture.json",import.meta.url),"utf8"));
const ordered=_.flatMap([[false,input.windows],[true,input.doors]],([door,rows]:any)=>_.flatMap(rows,(row:any,rank:number)=>row.host===input.host?[{door,rank,id:row.id}]:[]));
const actual=ordered.map((row:any,bay:number)=>{const index=_.findIndex(input.payload,{door:row.door,id:row.id});return {door:row.door,rank:row.rank,bay,selected:index<0?null:index}});
assert.deepEqual(actual,input.expected);
assert.deepEqual(actual.slice(2),input.expected.slice(2));
console.log(`Lodash checked ${actual.length} hosted rows and suffix ordering`);
