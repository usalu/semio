
import assert from "node:assert/strict";
import difference from "lodash/difference.js";
import intersection from "lodash/intersection.js";
import isEqual from "lodash/isEqual.js";
const json=await Bun.file(new URL("dwg-scene-order-cases.json",import.meta.url)).json();
const csv=await Bun.file(new URL("dwg-scene-order-cases.csv",import.meta.url)).text();
const cases=csv.trim().split("\n").slice(1).map(row=>{const [name,before,after,reuse]=row.split(",");const parse=text=>text?text.split("|").map(Number):[];return {name,before:parse(before),after:parse(after),reuse:reuse==="true"}});
assert(isEqual(cases,json),"neutral CSV and JSON differ");
function candidate(before,after){
  if(isEqual(before,after))return true;
  const old=new Set(before),now=new Set(after);
  const keep=before.filter(value=>now.has(value));
  let at=0,appended=false,last;
  for(const value of after){
    if(old.has(value)){if(appended||keep[at++]!==value)return false;}
    else{appended=true;if(last!==undefined&&last>=value)return false;last=value;}
  }
  return at===keep.length;
}
for(const c of cases){
 const retained=intersection(c.before,c.after);
 const added=difference(c.after,c.before).sort((a,b)=>a-b);
 const independent=isEqual([...retained,...added],c.after);
 assert.equal(candidate(c.before,c.after),c.reuse,c.name);
 assert.equal(independent,c.reuse,c.name);
}
console.log(JSON.stringify({cases:cases.length,oracle:"lodash intersection/difference/isEqual",productWrites:0}));
