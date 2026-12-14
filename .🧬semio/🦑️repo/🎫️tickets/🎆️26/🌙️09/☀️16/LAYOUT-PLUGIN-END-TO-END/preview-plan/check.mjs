import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { planPreviews } from "./plan.mjs";
const require=createRequire(import.meta.url), Ajv=require("ajv"), {createCanvas}=require("@napi-rs/canvas");
const schema=JSON.parse(readFileSync(new URL("./schema.json",import.meta.url),"utf8"));
const cases=JSON.parse(readFileSync(new URL("./cases.json",import.meta.url),"utf8")).cases;
const validate=new Ajv({allErrors:true}).compile(schema);
function check(request){
  assert.ok(validate(request),JSON.stringify(validate.errors));
  const out=planPreviews(request);
  if(out.kind==="insufficient"){assert.ok(request.budgetBytes<4*request.images.length);return out}
  const sizes=new Map(request.images.map(r=>[r.id,r]));
  let used=0;
  for(const row of out.images){const source=sizes.get(row.id);assert.ok(source);assert.ok(row.width>=1&&row.height>=1&&row.width<=source.width&&row.height<=source.height);used+=row.width*row.height*4;const canvas=createCanvas(row.width,row.height);assert.equal(canvas.width*canvas.height*4,row.width*row.height*4)}
  assert.ok(used<=request.budgetBytes);
  if(request.images.reduce((n,r)=>n+4*r.width*r.height,0)<=request.budgetBytes)for(const row of out.images){const source=sizes.get(row.id);assert.equal(row.width,source.width);assert.equal(row.height,source.height)}
  assert.deepEqual(out,planPreviews({...request,images:[...request.images].reverse()}));
  return out;
}
for(const c of cases){const request={budgetBytes:c.budgetBytes,images:c.images},out=check(request);if(c.insufficient)assert.equal(out.kind,"insufficient");if(c.expected)assert.deepEqual(out.images.map(r=>[r.id,r.width,r.height]),c.expected)}
let checks=0;
for(let w=1;w<=4;w++)for(let h=1;h<=4;h++)for(let weight=1;weight<=3;weight++)for(let budget=2;budget<=w*h+6;budget++){
 const images=[{id:"a",width:w,height:h,visiblePixels:weight},{id:"b",width:3,height:2,visiblePixels:2}],request={budgetBytes:budget*4,images};
 const actual=check(request);if(actual.kind!=="ready")continue;
 const thresholds=[0];for(const r of images){const ratio=r.width*r.height/Math.max(1,r.visiblePixels);for(let n=1;n<=r.width;n++)thresholds.push(ratio*(n/r.width)**2);for(let n=1;n<=r.height;n++)thresholds.push(ratio*(n/r.height)**2)}
 thresholds.sort((a,b)=>a-b);const candidates=thresholds.flatMap((v,i)=>[v,(v+(thresholds[i+1]??v+1))/2]);
 for(const level of candidates){const rows=images.map(r=>{const scale=Math.min(1,Math.sqrt(level*Math.max(1,r.visiblePixels)/(r.width*r.height)));return [Math.max(1,Math.floor(r.width*scale)),Math.max(1,Math.floor(r.height*scale))]});if(rows.reduce((n,[x,y])=>n+x*y,0)>budget)continue;const strictlyDominates=rows.every(([x,y],i)=>x>=actual.images[i].width&&y>=actual.images[i].height)&&rows.some(([x,y],i)=>x>actual.images[i].width||y>actual.images[i].height);assert.ok(!strictlyDominates,"independent discrete oracle found a higher feasible water level")}checks++;
}
assert.throws(()=>planPreviews({budgetBytes:100,images:[{id:"a",width:1,height:1,visiblePixels:1},{id:"a",width:1,height:1,visiblePixels:1}]}));
console.log("schema, third-party canvas and discrete fairness oracle passed:",checks,"pressure scenarios");
