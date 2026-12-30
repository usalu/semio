import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv/dist/2020";
import {ShapeUtils,Vector2,Vector3} from "three";
import {sweptDiskFixture} from "./ifc-straight-swept-disk-fixture.ts";
import cases from "./ifc-straight-swept-disk-cases.json";
import schema from "./ifc-straight-swept-disk.schema.json";
import type {IfcTriangleMesh} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io");
const overlay=process.env.IFC_STRAIGHT_SWEPT_DISK_OVERLAY;
if(overlay)(await import(resolve(overlay))).register();
const {parseIfc4x3Step}=await import(resolve(root,"step.ts"));
const {extractIfc4x3Triangles}=await import(resolve(root,"geometry.ts"));
const {previewIfc4x3Type}=await import(resolve(root,"type-preview.ts"));
const curveSampling={relativeChordError:.035,maxSegments:cases.segments};
const polygon=(radius:number)=>Array.from({length:cases.segments},(_,i)=>{
 const angle=2*Math.PI*i/cases.segments;
 return new Vector2(radius*Math.cos(angle),radius*Math.sin(angle));
});
function signedVolume(mesh:IfcTriangleMesh):number {
  const vertices=mesh.positions.map(p=>new Vector3(...p));
  let volume=0;
  for(let i=0;i<mesh.indices.length;i+=3) {
    const [a,b,c]=mesh.indices.slice(i,i+3).map(index=>vertices[index]!);
    volume+=a!.dot(b!.clone().cross(c!))/6;
  }
  return volume;
}
function closedOrientedEdges(mesh:IfcTriangleMesh):boolean {
  const edges=new Map<string,[number,number]>();
  const position=(index:number)=>mesh.positions[index]!.map(value=>Number(value.toFixed(9))).join(",");
  for(let i=0;i<mesh.indices.length;i+=3){
    for(let edge=0;edge<3;edge++){
      const a=position(mesh.indices[i+edge]!),b=position(mesh.indices[i+(edge+1)%3]!);
      const forward=a<b,key=forward?a+"|"+b:b+"|"+a;
      const item=edges.get(key)??[0,0];
      item[forward?0:1]++;
      edges.set(key,item);
    }
  }
  return edges.size>0&&[...edges.values()].every(([forward,reverse])=>forward===1&&reverse===1);
}
for(const row of cases.cases)test(row.name+" type and placed agree on closed metric geometry",async()=>{
  const snapshot=await parseIfc4x3Step(sweptDiskFixture(row.inner>0,row.axis==="vertical"?"vertical":"oblique"));
  const before=structuredClone(snapshot);
  const typePreview=await previewIfc4x3Type(snapshot,4003n,{curveSampling});
  expect(typePreview.artifact).toHaveLength(1);
  const mesh=typePreview.artifact![0]!;
  expect(mesh.entityId).toBe(1021n);
  expect(mesh.mapId).toBe(4002n);
  const expected=cases.length*(ShapeUtils.area(polygon(cases.outer))-ShapeUtils.area(polygon(row.inner)));
  expect(signedVolume(mesh)).toBeCloseTo(expected,7);
  expect(closedOrientedEdges(mesh)).toBe(true);
  const placed=await extractIfc4x3Triangles(snapshot,{curveSampling});
  const occurrence=placed.artifact?.find((body:IfcTriangleMesh)=>body.entityId===1021n&&body.productId===1000n);
  expect(occurrence).toBeDefined();
  expect(signedVolume(occurrence!)).toBeCloseTo(expected,7);
  expect(closedOrientedEdges(occurrence!)).toBe(true);
  expect(snapshot).toEqual(before);
});
test("unsupported limit and invalid inner radius publish no type mesh",async()=>{
  const source=sweptDiskFixture(true);
  for(const text of [source.replace("500.,250.,$,$);","500.,250.,0.,1.);"),source.replace("500.,250.,$,$);","500.,600.,$,$);")]){
    expect(text).not.toBe(source);
    const out=await previewIfc4x3Type(await parseIfc4x3Step(text),4003n,{curveSampling});
    expect(out.artifact?.length??0).toBe(0);
    expect(out.diagnostics.length).toBeGreaterThan(0);
  }
});
test("swept disk is cancellable and shares representation admission",async()=>{
  const snapshot=await parseIfc4x3Step(sweptDiskFixture(true));
  const limited=await previewIfc4x3Type(snapshot,4003n,{curveSampling,maxValues:16});
  expect(limited.artifact?.length??0).toBe(0);
  const controller=new AbortController();
  controller.abort();
  await expect(previewIfc4x3Type(snapshot,4003n,{curveSampling,signal:controller.signal})).rejects.toThrow();
});
test("portable swept-disk vectors conform to their schema",()=>{
  expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
});

test("nested reflected nonuniform map keeps positive signed volume",async()=>{
  const base=sweptDiskFixture(true);
  const old="#1020=IFCSHAPEREPRESENTATION(#202,'Body','AdvancedSweptSolid',(#1021));";
  const reflected=base.replace(old,"#1020=IFCSHAPEREPRESENTATION(#202,'Body','MappedRepresentation',(#4020));")
    .replace(/ENDSEC;\s*END-ISO-10303-21;/,
      "#4013=IFCSHAPEREPRESENTATION(#202,'Body','AdvancedSweptSolid',(#1021));\n"+
      "#4014=IFCREPRESENTATIONMAP(#4001,#4013);\n"+
      "#4015=IFCDIRECTION((-1.,0.,0.));\n"+
      "#4016=IFCDIRECTION((0.,1.,0.));\n"+
      "#4017=IFCDIRECTION((0.,0.,1.));\n"+
      "#4018=IFCCARTESIANTRANSFORMATIONOPERATOR3DNONUNIFORM(#4015,#4016,#4000,2.,#4017,3.,0.5);\n"+
      "#4020=IFCMAPPEDITEM(#4014,#4018);\nENDSEC;\nEND-ISO-10303-21;");
  expect(reflected).not.toBe(base);
  const snapshot=await parseIfc4x3Step(reflected),out=await previewIfc4x3Type(snapshot,4003n,{curveSampling});
  expect(out.artifact).toHaveLength(1);
  const expected=3*cases.length*(ShapeUtils.area(polygon(cases.outer))-ShapeUtils.area(polygon(.25)));
  expect(signedVolume(out.artifact![0]!)).toBeCloseTo(expected,6);
  expect(closedOrientedEdges(out.artifact![0]!)).toBe(true);
  const placed=await extractIfc4x3Triangles(snapshot,{curveSampling});
  const occurrence=placed.artifact?.find((body:IfcTriangleMesh)=>body.entityId===1021n&&body.productId===1000n);
  expect(occurrence).toBeDefined();
  expect(signedVolume(occurrence!)).toBeCloseTo(expected,6);
});
test("distinct swept bodies cannot publish a sequence beyond the shared value budget",async()=>{
  const single=sweptDiskFixture(true),target="#1020=IFCSHAPEREPRESENTATION(#202,'Body','AdvancedSweptSolid',(#1021));";
  const paired=single.replace(target,target.replace("(#1021)","(#1021,#4030)"))
    .replace(/ENDSEC;\s*END-ISO-10303-21;/,"#4030=IFCSWEPTDISKSOLID(#4012,500.,250.,$,$);\nENDSEC;\nEND-ISO-10303-21;");
  const control={curveSampling,maxValues:600};
  expect((await previewIfc4x3Type(await parseIfc4x3Step(single),4003n,control)).artifact).toHaveLength(1);
  const out=await previewIfc4x3Type(await parseIfc4x3Step(paired),4003n,control);
  expect(out.artifact?.length??0).toBe(0);
  expect(out.fidelity).toBe("unsupported");
});
test("cancellation during the swept shell prevents type publication",async()=>{
  const snapshot=await parseIfc4x3Step(sweptDiskFixture(true)),controller=new AbortController();
  let started=false;
  await expect(previewIfc4x3Type(snapshot,4003n,{curveSampling,batchSize:1,signal:controller.signal,progress:(entry:any)=>{
    if(entry.phase==="type-swept-disk"&&entry.completed>0){started=true;controller.abort();}
  }})).rejects.toThrow();
  expect(started).toBe(true);
});

test("unsupported and degenerate directrices refuse both preview paths",async()=>{
  const base=sweptDiskFixture(true);
  const old="#4012=IFCPOLYLINE((#4010,#4011));";
  const inputs=[
    base.replace("#4011=IFCCARTESIANPOINT((3000.,4000.,0.));","#4011=IFCCARTESIANPOINT((0.,0.,0.));"),
    base.replace(old,"#4012=IFCPOLYLINE((#4010,#4013,#4011));\n#4013=IFCCARTESIANPOINT((1500.,2000.,0.));"),
    base.replace("#4010=IFCCARTESIANPOINT((0.,0.,0.));","#4010=IFCCARTESIANPOINT((0.,0.));").replace("#4011=IFCCARTESIANPOINT((3000.,4000.,0.));","#4011=IFCCARTESIANPOINT((3000.,4000.));"),
    base.replace(old,"#4012=IFCLINE(#4010,#4014);\n#4013=IFCDIRECTION((0.,0.,1.));\n#4014=IFCVECTOR(#4013,1.);"),
  ];
  for(const text of inputs) {
    expect(text).not.toBe(base);
    const snapshot=await parseIfc4x3Step(text);
    const preview=await previewIfc4x3Type(snapshot,4003n,{curveSampling});
    expect(preview.artifact?.length??0).toBe(0);
    expect(preview.diagnostics.length).toBeGreaterThan(0);
    const placed=await extractIfc4x3Triangles(snapshot,{curveSampling});
    expect(placed.artifact?.some((mesh:IfcTriangleMesh)=>mesh.entityId===1021n)??false).toBe(false);
    expect(placed.diagnostics.length).toBeGreaterThan(0);
  }
});
