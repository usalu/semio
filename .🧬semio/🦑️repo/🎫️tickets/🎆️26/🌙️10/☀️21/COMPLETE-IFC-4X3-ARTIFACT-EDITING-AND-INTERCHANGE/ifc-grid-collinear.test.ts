import {test,expect} from "bun:test";
import Ajv from "ajv/dist/2020";
import {Vector2} from "three";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {extractIfc4x3Triangles} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts";
import {inspectAxisLines} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/axis-preview.ts";
import spec from "./ifc-grid-collinear-cases.json";
import schema from "./ifc-grid-collinear-cases.schema.json";

const original=await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc").text();

test("native collinear grid polyline retains placements, authored line and source direction",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(spec)).toBe(true);
 const snapshot=await parseIfc4x3Step(original);
 const base=await extractIfc4x3Triangles(snapshot);
 const axes=await inspectAxisLines(snapshot);
 expect(base.artifact?.length).toBe(35);
 expect(axes.lines.find(line=>line.itemId===111n)?.points).toEqual(spec.projectedMetres);
 for(const entry of spec.cases){
  const vectors=entry.order.map(id=>new Vector2(...(id===103?[0,0]:id===107?[23000,0]:entry.point as [number,number])));
  const a=vectors[0]!,b=vectors[1]!,c=vectors[2]!,start=b.clone().sub(a),end=c.clone().sub(b);
  expect(start.cross(end)===0&&start.dot(end)>0).toBe(entry.admit);
  const record=spec.originalPolyline.replace("#103,#107",entry.order.map(id=>"#"+id).join(","));
  const text=original.replace(spec.originalPolyline,record+"\r\n#"+spec.additionalPointId+"= IFCCARTESIANPOINT(("+entry.point.map(v=>v+".").join(",")+"));");
  const source=await parseIfc4x3Step(text);
  const preview=await inspectAxisLines(source);
  const geometry=await extractIfc4x3Triangles(source);
  if(entry.admit){
   expect(preview.lines.length).toBe(axes.lines.length);
   expect(preview.lines.every((line,index)=>JSON.stringify(line.points)===JSON.stringify(axes.lines[index]?.points))).toBe(true);
   const bodies=(view:typeof base)=>view.artifact?.map(mesh=>mesh.positions.map(point=>point.join(","))).flat().join("|");
   expect(bodies(geometry)===bodies(base)).toBe(true);
  }else{
   expect(preview.lines.some(line=>line.itemId===111n)).toBe(false);
   expect(geometry.artifact?.length??0).toBeLessThan(35);
  }
 }
},120000);

test("oblique grid polyline admission distinguishes exact collinearity from a rounded near miss",async()=>{
 const rotated=original.replace("#107= IFCCARTESIANPOINT((23000.,0.));","#107= IFCCARTESIANPOINT((23000.,1000.));");
 expect(rotated!==original).toBe(true);
 const split=(x:string)=>rotated.replace(spec.originalPolyline,"#111= IFCPOLYLINE((#103,#3000,#107));\r\n#3000= IFCCARTESIANPOINT(("+x+",500.));");
 const base=await inspectAxisLines(await parseIfc4x3Step(rotated));
 const exact=await inspectAxisLines(await parseIfc4x3Step(split("11500.")));
 const near=await inspectAxisLines(await parseIfc4x3Step(split("11500.000000000002")));
 expect(base.lines).toHaveLength(10);
 expect(exact.lines).toEqual(base.lines);
 expect(near.lines.some(line=>line.itemId===111n)).toBe(false);
});
