/** 🧰 Authors a second independent IFC BRep and map for the existing placed occurrence. */
import assert from "node:assert/strict";
import {makeSharedSolidFixture} from "./ifc-batched-solid-fixture.ts";

export async function makeDistinctSolidFixture(){
 let rows=(await makeSharedSolidFixture()).split("\n");
 const source=rows.filter(row=>/^#(?:46|2[6-9][0-9]{2}|320[0-4]|42[01][0-9])=/u.test(row));
 const ids=new Map(source.map(row=>Number(/^#([0-9]+)/u.exec(row)![1])).map(id=>[id,id===46?5046:id+6000]));
 assert.ok(ids.has(2600)&&ids.has(46)&&source.length>50);
 rows=rows.map(row=>{
  if(row.startsWith("#5007="))return "#5007=IFCMAPPEDITEM(#5044,#5008);";
  if(row.startsWith("#43="))return row.replace("(#44)","(#44,#5044)");
  return row;
 });
 const at=rows.findLastIndex(row=>row==="ENDSEC;");
 rows.splice(at,0,"#5044=IFCREPRESENTATIONMAP(#45,#5046);",...source.map(row=>row.replace(/#([0-9]+)/gu,(ref,id)=>{const copy=ids.get(Number(id));return copy===undefined?ref:"#"+copy;})));
 return rows.join("\n");
}
