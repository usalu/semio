const {readFileSync}=require("node:fs");
const assert=require("node:assert/strict");
const findIndex=require("lodash/findIndex");
const path="✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📤️transfer/stock-value-lookup.json";
const fixture=JSON.parse(readFileSync(path,"utf8"));
for(const c of fixture.cases){
 const index=findIndex(c.names,name=>name===c.target);
 assert.equal(index<0?null:index,c.index);
 let steps=0; const target=Buffer.from(c.target);
 for(const name of c.names){const bytes=Buffer.from(name); if(bytes.length!==target.length){steps++;continue;} let i=0;while(i<bytes.length && bytes[i]===target[i]){steps++;i++;} if(i===bytes.length){if(i===0)steps++;break;}steps++;}
 if(index<0)steps++;
 assert.ok(steps>=c.minimumSteps);
}
console.log(`validated ${fixture.cases.length} lookup cases with lodash and Node Buffer`);
