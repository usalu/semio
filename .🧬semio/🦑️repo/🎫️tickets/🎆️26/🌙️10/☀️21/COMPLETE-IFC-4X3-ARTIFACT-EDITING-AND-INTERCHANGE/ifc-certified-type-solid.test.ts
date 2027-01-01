/** 🧪 Exercises a certified AdvancedBrep through the existing IFC type-map projection. */
import {expect,test} from "bun:test";
import {makeMappedAuthoredBox} from "./ifc-authored-box-mapped.ts";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {previewIfc4x3Type} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts";
import {addCertifiedIfcTypeSolids} from "./ifc-certified-type-solid.ts";

test("the native type-map result adds the complete verified solid while retaining its map identity",async()=>{
 const source=await makeMappedAuthoredBox(),current=await parseIfc4x3Step(source);
 const original=await previewIfc4x3Type(current,43n);
 expect(original.artifact).toEqual([]);
 const qualified=await addCertifiedIfcTypeSolids(current,43n,source,original);
 expect(qualified.artifact).toHaveLength(1);
 const mesh=qualified.artifact![0]!;
 expect([mesh.typeId,mesh.mapId,mesh.entityId]).toEqual([43n,44n,2000n]);
 expect(mesh.positions).toHaveLength(8);
 expect(mesh.indices).toHaveLength(36);
 expect(qualified.diagnostics.map(({code})=>code)).toEqual(["geometry.type-textures-omitted"]);
});

test("a stale source, unrelated type and incomplete shell retain the ordinary result",async()=>{
 const source=await makeMappedAuthoredBox(),current=await parseIfc4x3Step(source);
 const original=await previewIfc4x3Type(current,43n);
 const invalid=source.replace("IFCCLOSEDSHELL((#172,#700,#701,#702,#703,#704))","IFCCLOSEDSHELL((#172,#700,#701,#702,#704))");
 expect(invalid).not.toBe(source);
 expect(await addCertifiedIfcTypeSolids(current,43n,invalid,original)).toBe(original);
 expect(await addCertifiedIfcTypeSolids(current,1001n,source,original)).toBe(original);
 const changed=await parseIfc4x3Step(invalid),prior=await previewIfc4x3Type(changed,43n);
 expect(await addCertifiedIfcTypeSolids(changed,43n,invalid,prior)).toBe(prior);
});

test("the native type preview honors a nested map's translation and scale",async()=>{
 const original=await makeMappedAuthoredBox(),baseSnapshot=await parseIfc4x3Step(original);
 const base=await addCertifiedIfcTypeSolids(baseSnapshot,43n,original,await previewIfc4x3Type(baseSnapshot,43n));
 const rows=[
  "#2010=IFCSHAPEREPRESENTATION(#2,'Body','MappedRepresentation',(#2011));",
  "#2011=IFCMAPPEDITEM(#2012,#2013);",
  "#2012=IFCREPRESENTATIONMAP(#45,#46);",
  "#2013=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#2014,2.,$);",
  "#2014=IFCCARTESIANPOINT((12.,0.,0.));",
 ];
 const anchor="#44=IFCREPRESENTATIONMAP(#45,#46);";
 expect(original.split(anchor)).toHaveLength(2);
 const changed=original.replace(anchor,()=>["#44=IFCREPRESENTATIONMAP(#45,#2010);",...rows].join("\n"));
 const snapshot=await parseIfc4x3Step(changed);
 const result=await addCertifiedIfcTypeSolids(snapshot,43n,changed,await previewIfc4x3Type(snapshot,43n));
 const mesh=result.artifact?.[0],local=base.artifact?.[0];
 expect(mesh?.mapId).toBe(44n);
 expect(mesh?.indices).toEqual(local?.indices);
 expect(original).toContain("#24=IFCMEASUREWITHUNIT(IFCLENGTHMEASURE(0.0254),#37);");
 const delta=12*.0254;
 for(const [i,[x,y,z]] of local!.positions.entries()){
  const actual=mesh!.positions[i];
  expect(actual?.[0]).toBeCloseTo(delta+2*x,12);
  expect(actual?.slice(1)).toEqual([2*y,2*z]);
 }
});

test("a mirrored nested type map preserves outward winding and reflects exact positions",async()=>{
 const source=await makeMappedAuthoredBox(),current=await parseIfc4x3Step(source);
 const original=await addCertifiedIfcTypeSolids(current,43n,source,await previewIfc4x3Type(current,43n));
 const anchor="#44=IFCREPRESENTATIONMAP(#45,#46);";
 const rows=[
  "#44=IFCREPRESENTATIONMAP(#45,#2010);",
  "#2010=IFCSHAPEREPRESENTATION(#2,'Body','MappedRepresentation',(#2011));",
  "#2011=IFCMAPPEDITEM(#2012,#2013);",
  "#2012=IFCREPRESENTATIONMAP(#45,#46);",
  "#2013=IFCCARTESIANTRANSFORMATIONOPERATOR3D(#2014,$,#47,1.,$);",
  "#2014=IFCDIRECTION((-1.,0.,0.));",
 ];
 expect(source.split(anchor)).toHaveLength(2);
 const changed=source.replace(anchor,()=>rows.join("\n"));
 const mapped=await parseIfc4x3Step(changed);
 const mirrored=await addCertifiedIfcTypeSolids(mapped,43n,changed,await previewIfc4x3Type(mapped,43n));
 const normal=original.artifact?.[0],flipped=mirrored.artifact?.[0];
 expect(normal).toBeDefined();
 expect(flipped).toBeDefined();
 expect(flipped!.mapId).toBe(44n);
 for(const [index,[x,y,z]] of normal!.positions.entries()){
  const point=flipped!.positions[index]!;
  expect(point[0]).toBeCloseTo(-x,12);
  expect(point.slice(1)).toEqual([y,z]);
 }
 for(let index=0;index<normal!.indices.length;index+=3){
  const [a,b,c]=normal!.indices.slice(index,index+3);
  expect(flipped!.indices.slice(index,index+3)).toEqual([a,c,b]);
 }
});
