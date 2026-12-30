import assert from "node:assert/strict";
import {expect,test} from "bun:test";
import {resolve,dirname} from "node:path";
import {readFileSync} from "node:fs";
import {Line3,Vector3} from "three";
import cases from "./ifc-grid-pick-cases.json";
import {gridPickRenderer} from "./ifc-grid-pick-overlay.ts";
const renderer=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts");
if(process.env.IFC_GRID_PICK_OVERLAY==="1")Bun.plugin({name:"grid-line-pick",setup(builder){
 builder.onLoad({filter:/render[.]ts$/u},({path})=>path===renderer?{contents:gridPickRenderer(readFileSync(path,"utf8")),loader:"ts",resolveDir:dirname(path)}:undefined);
}});
const {pickReferenceGrid}=await import(renderer);
for(const row of cases)test(row.name,()=>{
 const candidates=row.targets.flatMap(({id,start,end})=>{
  const line=new Line3(new Vector3(...start),new Vector3(...end)),point=new Vector3(...row.point,0);
  return line.distanceSq()>0?[{id,distance:line.closestPointToPoint(point,true,new Vector3()).distanceToSquared(point)}]:[];
 }).filter(({distance})=>distance<row.tolerance**2).sort((a,b)=>a.distance-b.distance);
 const tied=candidates.filter(x=>x.distance===candidates[0]?.distance);
 const expected=new Set(tied.map(x=>x.id)).size===1?tied[0]?.id:undefined;
 assert.equal(expected,row.expected??undefined);
 expect(pickReferenceGrid(row.targets,row.point[0],row.point[1],row.tolerance)).toBe(expected);
});
