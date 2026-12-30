import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const v=JSON.parse(await readFile(new URL("./ifc-slab-opening-pagination-cases.json",import.meta.url),"utf8"));
const source=await readFile(new URL("./official-slab-openings.ifc",import.meta.url),"utf8");
const ids=new Set([...source.matchAll(/^#(\d+)\s*=/gm)].map(x=>Number(x[1])));
assert.equal(v.schemaVersion,1);assert(ids.has(Number(v.host))&&ids.has(Number(v.ambiguousOpening))&&ids.has(Number(v.existingOpening)));
for(let i=0;i<v.syntheticCount;i++){assert(!ids.has(v.firstSyntheticOpening+i));assert(!ids.has(v.firstSyntheticRelation+i));}
assert(!ids.has(v.duplicateRelation));
const relations=[...source.matchAll(/#\d+\s*=\s*IFCRELVOIDSELEMENT\([^\n]*?,#(\d+),#(\d+)\);/g)].map(x=>[x[1],x[2]]);
for(let i=0;i<v.syntheticCount;i++)relations.push([v.host,String(v.firstSyntheticOpening+i)]);
relations.push([v.host,v.ambiguousOpening]);
const counts=new Map();for(const [host,opening] of relations)if(host===v.host)counts.set(opening,(counts.get(opening)??0)+1);
const visible=[...counts].filter(([,n])=>n===1).map(([id])=>id);
assert(!visible.includes(v.ambiguousOpening));assert(visible.includes(v.existingOpening));assert.equal(visible.length,v.totalVisible);
assert.equal(visible.slice(0,v.pageSize).length,v.pageSize);assert.equal(visible.slice(v.pageSize).length,v.lastPageVisible);
console.log("official slab identity, synthetic ID uniqueness, ambiguity and page counts passed; browser not executed");
