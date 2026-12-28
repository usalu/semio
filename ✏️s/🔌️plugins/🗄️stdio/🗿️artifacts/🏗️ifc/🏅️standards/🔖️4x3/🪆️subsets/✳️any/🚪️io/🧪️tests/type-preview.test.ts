/** 🧪️ A type representation is separate from the placed product scene. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {parseIfc4x3Step} from "../step.ts";
import {extractIfc4x3Triangles,IfcGeometryGraph,ifcIdentity} from "../geometry.ts";
import {IfcTriangulatedFaceWork} from "../geometry/triangulated.ts";
import {runIfcIoSteps} from "../control.ts";
import {previewIfc4x3Type,resolveIfc4x3TypeRepresentations} from "../type-preview.ts";
const source=async()=>parseIfc4x3Step(await readFile(new URL("../../🧪️fixtures/official/tessellation-with-pixel-texture.ifc",import.meta.url),"utf8"));
test("unattached boiler type maps expose local geometry without changing the model scene",async()=>{
 const snapshot=await source(),before=structuredClone(snapshot),placed=await extractIfc4x3Triangles(snapshot),result=await resolveIfc4x3TypeRepresentations(snapshot,43n),preview=await previewIfc4x3Type(snapshot,43n);
 expect(placed.artifact??[]).toHaveLength(0);expect(result.artifact).toHaveLength(1);const leaf=result.artifact![0]!;expect([leaf.typeId,leaf.mapId,leaf.representationId,leaf.entityId]).toEqual([43n,44n,46n,48n]);expect(leaf.entityType).toBe("IFCTRIANGULATEDFACESET");expect(preview.artifact).toHaveLength(1);const mesh=preview.artifact![0]!;expect(mesh.positions).toHaveLength(70);expect(mesh.indices).toHaveLength(192);for(let axis=0;axis<3;axis++){expect(Math.min(...mesh.positions.map(p=>p[axis]!))).toBeCloseTo([-0.6096,-0.6096,0][axis]!,8);expect(Math.max(...mesh.positions.map(p=>p[axis]!))).toBeCloseTo([0.6096,0.6096,1.2192][axis]!,8);}expect(preview.diagnostics[0]!.code).toBe("geometry.type-textures-omitted");expect(snapshot).toEqual(before);
});
test("type preview cancellation is propagated",async()=>{const abort=new AbortController();abort.abort();await expect(previewIfc4x3Type(await source(),43n,{signal:abort.signal})).rejects.toThrow();});

test("the same source remains refused by solid topology validation",async()=>{
 const graph=(await IfcGeometryGraph.capture(await source())).artifact!,item=graph.lookup(48n)!,work=await runIfcIoSteps(IfcTriangulatedFaceWork.captureSteps(graph,item,ifcIdentity(),await graph.lengthScaleAsync(),1000000),{},"capture");
 await runIfcIoSteps(work.verticesSteps(),{},"vertices");await runIfcIoSteps(work.normalsSteps(),{},"normals");await runIfcIoSteps(work.pnSteps(),{},"pn");await runIfcIoSteps(work.trianglesSteps(),{},"triangles");
 await expect(runIfcIoSteps(work.validationSteps(),{},"solid")).rejects.toThrow("boolean-operand-not-closed-manifold");
});
test("type preview refuses malformed face indices",async()=>{
 const snapshot=await source(),item=snapshot.entities.find(row=>row.id===48n)!,triangles=item.args[3];if(triangles?.kind!=="aggregate"||triangles.value[0]?.kind!=="aggregate")throw Error("fixture shape");triangles.value[0].value[0]={kind:"integer",value:0n};const result=await previewIfc4x3Type(snapshot,43n);expect(result.fidelity).toBe("unsupported");expect(result.diagnostics[0]!.severity).toBe("error");
});
