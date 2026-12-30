import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
import {retiredCatalogModulesV1} from "../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/📋️index/🟦️.ts";
const cases=[{old:["a","b"],current:["b","c"],expected:["a"]},{old:["a","a","b"],current:["b"],expected:["a"]},{old:["a","b"],current:["a","b","c"],expected:[]},{old:[],current:["a"],expected:[]}];
const db=new Database(":memory:");const q=db.query("select distinct value as digest from json_each(?1) where value not in (select value from json_each(?2)) order by digest");
for(const c of cases){const expected=q.all(JSON.stringify(c.old),JSON.stringify(c.current)).map((r:any)=>r.digest);assert.deepEqual(expected,c.expected);const run=()=>retiredCatalogModulesV1(c.old.map((digest,i)=>({pluginId:String(i),bundleSha256:digest})),new Set(c.current));if(!expected.length)assert.throws(run,/retired module digest/);else {const result=run();assert.deepEqual([...new Set(result.map(row=>row.bundleSha256))].sort(),expected);assert.equal(result.length,c.old.filter(digest=>!c.current.includes(digest)).length)}}db.close();console.log("PASS nonempty exact retired digest set against SQLite");
