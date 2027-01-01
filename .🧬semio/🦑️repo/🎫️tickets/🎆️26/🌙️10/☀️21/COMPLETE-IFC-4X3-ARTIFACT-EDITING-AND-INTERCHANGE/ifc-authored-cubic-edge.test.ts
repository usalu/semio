/** 🧪 Exercises a source-authored 3D cubic edge on a clamped surface boundary. */
import {test,expect} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import {CubicBezierCurve3,Vector3,Vector4} from "three";
import {NURBSSurface} from "three/addons/curves/NURBSSurface.js";
import {parseIfc4x3Step,ifcNumber} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {verifyAuthoredCubicEdge} from "./ifc-authored-cubic-edge.ts";
import cases from "./ifc-authored-cubic-edge-case.json";
import schema from "./ifc-authored-cubic-edge.schema.json";
const source=await Bun.file(resolve(import.meta.dirname,"ifc-authored-cubic-edge.ifc")).text();
test("one explicit 3D cubic trim is identical to its actual face surface boundary",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const graph=new Map((await parseIfc4x3Step(source)).entities.map(e=>[e.id,e]));
 const found=verifyAuthoredCubicEdge(id=>graph.get(id),BigInt(cases.face),BigInt(cases.oriented));
 expect(String(found.status)).toBe(cases.status);expect(found.edge).toBe(BigInt(cases.edge));expect(found.curve).toBe(BigInt(cases.curve));expect(found.surface).toBe(BigInt(cases.surface));expect(found.column).toBe(cases.column);expect(found.controls.map(String)).toEqual(cases.controls.map(String));expect(found.orientedForward).toBe(false);expect(found.boundForward).toBe(true);const other=verifyAuthoredCubicEdge(id=>graph.get(id),72n,61n);expect(other.column).toBe(1);expect(other.curve).toBe(31n);expect(other.orientedForward).toBe(true);
 const point=(id:number)=>{const a=graph.get(BigInt(id))!.args[0];if(a?.kind!=="aggregate")throw Error("point");return a.value.map(ifcNumber) as [number,number,number]};
 const controls=cases.controls.map(id=>new Vector3(...point(id))),curve=new CubicBezierCurve3(...controls as [Vector3,Vector3,Vector3,Vector3]);
 const net=[[1,2],[3,4],[5,6],[7,8]].map(row=>row.map(id=>new Vector4(...point(id),1)));const surface=new NURBSSurface(3,1,[0,0,0,0,1,1,1,1],[0,0,1,1],net);
 for(let i=0;i<cases.samples;i++){const t=i/(cases.samples-1),expected=curve.getPoint(t),actual=new Vector3();surface.getPoint(t,0,actual);expect(expected.distanceTo(actual)).toBeLessThan(1e-14)}
 expect(curve.getPoint(.5).x).toBeGreaterThan(0);
});
test("unsupported source, nonmembership, identity mismatch and declared self-intersection refuse",async()=>{
 for(const [a,b] of [
  ["#63=IFCORIENTEDEDGE(*,*,#53,.F.);","#63=IFCORIENTEDEDGE(*,*,#50,.F.);"],
  ["#30=IFCBSPLINECURVEWITHKNOTS(3,(#1,#3,#5,#7),.UNSPECIFIED.,.F.,.F.,(4,4),(0.,1.),.UNSPECIFIED.);","#30=IFCBSPLINECURVEWITHKNOTS(3,(#1,#4,#5,#7),.UNSPECIFIED.,.F.,.F.,(4,4),(0.,1.),.UNSPECIFIED.);"],
  [".UNSPECIFIED.,.F.,.F.,(4,4),(0.,1.),.UNSPECIFIED.);",".UNSPECIFIED.,.F.,.T.,(4,4),(0.,1.),.UNSPECIFIED.);"],
  ["#53=IFCEDGECURVE(#20,#22,#30,.T.);","#53=IFCEDGECURVE(#20,#22,#30,.F.);"]
 ]){const changed=source.replace(a!,b!);expect(changed).not.toBe(source);const graph=new Map((await parseIfc4x3Step(changed)).entities.map(e=>[e.id,e]));expect(()=>verifyAuthoredCubicEdge(id=>graph.get(id),72n,63n)).toThrow()}
 const graph=new Map((await parseIfc4x3Step(source)).entities.map(e=>[e.id,e]));expect(()=>verifyAuthoredCubicEdge(id=>graph.get(id),72n,999n)).toThrow();
 const sameCoordinates=source.replace("#30=IFCBSPLINECURVEWITHKNOTS(3,(#1,#3,#5,#7)","#99=IFCCARTESIANPOINT((0.2,0.,0.3));\n#30=IFCBSPLINECURVEWITHKNOTS(3,(#1,#99,#5,#7)");
 const copied=new Map((await parseIfc4x3Step(sameCoordinates)).entities.map(e=>[e.id,e]));expect(()=>verifyAuthoredCubicEdge(id=>copied.get(id),72n,63n)).toThrow("edge.boundary");
 const nonclamped=source.replace("#30=IFCBSPLINECURVEWITHKNOTS(3,(#1,#3,#5,#7),.UNSPECIFIED.,.F.,.F.,(4,4)","#30=IFCBSPLINECURVEWITHKNOTS(3,(#1,#3,#5,#7),.UNSPECIFIED.,.F.,.F.,(3,4)");
 const invalid=new Map((await parseIfc4x3Step(nonclamped)).entities.map(e=>[e.id,e]));expect(()=>verifyAuthoredCubicEdge(id=>invalid.get(id),72n,63n)).toThrow("edge.curve");
 const remapped=source.replace(/#(\d+)/gu,(_,n)=>"#"+(Number(n)+1000)),renumbered=new Map((await parseIfc4x3Step(remapped)).entities.map(e=>[e.id,e]));expect(verifyAuthoredCubicEdge(id=>renumbered.get(id),1072n,1063n).curve).toBe(1030n);
});

test("different valid clamped curve parameter domains retain the same normalized locus",async()=>{
 const changed=source.replace("#30=IFCBSPLINECURVEWITHKNOTS(3,(#1,#3,#5,#7),.UNSPECIFIED.,.F.,.F.,(4,4),(0.,1.),.UNSPECIFIED.);","#30=IFCBSPLINECURVEWITHKNOTS(3,(#1,#3,#5,#7),.UNSPECIFIED.,.F.,.F.,(4,4),(4.,6.),.UNSPECIFIED.);");
 const graph=new Map((await parseIfc4x3Step(changed)).entities.map(e=>[e.id,e])),found=verifyAuthoredCubicEdge(id=>graph.get(id),72n,63n);
 expect(found.curveDomain).toEqual([4,6]);expect(found.surfaceDomain).toEqual([0,1]);
});
test("authentic cube and basin stay refused by this narrow owner and the ordinary extractor",async()=>{
 const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
 const {extractIfc4x3Triangles}=await import(root+"/🚪️io/geometry.ts");
 for(const [name,face,oriented,item] of [["cube-advanced-brep.ifc",131n,116n,180n],["basin-advanced-brep.ifc",565n,543n,612n]] as const){
  const input=await Bun.file(root+"/🧪️fixtures/official/"+name).text(),snapshot=await parseIfc4x3Step(input),graph=new Map(snapshot.entities.map(e=>[e.id,e]));
  expect(()=>verifyAuthoredCubicEdge(id=>graph.get(id),face,oriented)).toThrow();
  const outcome=await extractIfc4x3Triangles(snapshot);expect(outcome.artifact).toHaveLength(0);expect(outcome.diagnostics.some((d:{code:string;entityIds:readonly bigint[]})=>d.code==="geometry.unsupported-item"&&d.entityIds.includes(item))).toBe(true);
 }
});
