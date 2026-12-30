import assert from "node:assert/strict";
import {Line3,Vector3} from "three";
import {gridMeasureRender} from "./ifc-grid-measure-overlay.ts";

const {targets,cases}=await Bun.file(new URL("./ifc-grid-measure-cases.json",import.meta.url)).json();
const source=await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts").text();
const script=new Bun.Transpiler({loader:"ts"}).transformSync(gridMeasureRender(source));
const match=script.match(/function measureReferenceGrid\([\s\S]+?\n\}/u);
assert.ok(match);
const measure=new Function(match[0]+"\nreturn measureReferenceGrid;")();
for(const entry of cases){
 const lines=entry.lines.map((i:number)=>targets[i]);
 assert.deepEqual(measure(lines,...entry.cursor,6),entry.expected??undefined,entry.name);
 if(entry.projection){
  const [target]=lines;
  const a=new Vector3(...target.start), b=new Vector3(...target.end);
  const alpha=new Line3(a,b).closestPointToPointParameter(new Vector3(...entry.cursor,0),true);
  const independent=new Line3(new Vector3(...target.world[0]),new Vector3(...target.world[1])).at(alpha,new Vector3());
  assert.ok(independent.distanceTo(new Vector3(...entry.expected))<1e-10,entry.name);
 }
}
console.log(JSON.stringify({cases:cases.length,independent:cases.filter((entry:any)=>entry.projection).length}));
