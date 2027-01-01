/** 🧰 Places two independently authored planar solids in a single native Body item set. */
import assert from "node:assert/strict";
import {makeDistinctSolidFixture} from "./ifc-distinct-solid-fixture.ts";

export async function makeMultiItemBodyFixture(openSecond=false){
 let source=await makeDistinctSolidFixture();
 const body="#1002=IFCPRODUCTDEFINITIONSHAPE($,$,(#2006));";
 assert.equal(source.split(body).length,2);
 source=source.replace(body,body.replace("#2006","#9100"));
 let points=0;
 source=source.replace(/^(#(?:87\d\d|9200)=IFCCARTESIANPOINT\(\()(-?\d+)\./gmu,(_,start,x)=>{
  points++;
  return start+(Number(x)+10)+".";
 });
 assert.equal(points,5);

 const origins:string[]=[];
 source=source.replace(/^(#88\d\d=IFCLINE\()#(31\d\d),/gmu,(_,start,original)=>{
  const placement=source.match(new RegExp("^#"+original+"=IFCCARTESIANPOINT\\(\\(([^,]+),([^\\n]+)$","mu"));
  assert.ok(placement);
  const x=Number(placement[1])+10,id=9300+origins.length;
  assert.ok(Number.isFinite(x));
  origins.push("#"+id+"=IFCCARTESIANPOINT(("+x+(Number.isInteger(x)?".":"")+","+placement[2]);
  return start+"#"+id+",";
 });
 assert.equal(origins.length,6);
 if(openSecond){
  const before=source.match(/^#8601=IFCCLOSEDSHELL\(\((#[0-9]+),/mu);
  assert.ok(before);
  source=source.replace(before[0],"#8601=IFCCLOSEDSHELL((");
 }
 const at=source.lastIndexOf("ENDSEC;");
 assert.ok(at>0);
 return source.slice(0,at)+origins.join("\n")+"\n#9100=IFCSHAPEREPRESENTATION(#2,'Body','AdvancedBrep',(#2600,#8600));\n"+source.slice(at);
}
