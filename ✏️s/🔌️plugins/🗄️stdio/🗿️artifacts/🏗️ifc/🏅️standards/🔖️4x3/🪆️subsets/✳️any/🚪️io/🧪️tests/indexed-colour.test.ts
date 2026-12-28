/** 🎨️ Original indexed face colors preserve triangle ownership and reject ambiguous data. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import Ajv from "ajv/dist/2020";
import schema from "./indexed-colour.schema.json";
import row from "./indexed-colour-cases.json";
import {parseIfc4x3Step,ifcReal} from "../step.ts";
import {extractIfc4x3Triangles,IfcGeometryGraph} from "../geometry.ts";
import {ifcIndexedFaceColoursSteps} from "../geometry/indexed-colour.ts";
import {runIfcIoSteps} from "../control.ts";
const source=async()=>parseIfc4x3Step(await readFile(new URL("../../🧪️fixtures/official/"+row.file,import.meta.url),"utf8"),{batchSize:128});
test("neutral face-color contract is closed",()=>{const valid=new Ajv({strict:true}).compile(schema);expect(valid(row)).toBe(true);expect(valid({...row,extra:1})).toBe(false);});
test("original face colors correspond to original triangle order",async()=>{const model=await source(),before=structuredClone(model),out=await extractIfc4x3Triangles(model,{batchSize:128}),mesh=out.artifact!.find(m=>m.entityId===BigInt(row.item))!;expect(mesh.faceRgba).toEqual(row.indices.map(i=>[...row.palette[i-1]!,row.opacity]));expect(out.diagnostics).toEqual([]);expect(model).toEqual(before);});
test("duplicate map and invalid index refuse colors with diagnostic",async()=>{for(const kind of ["duplicate","index"]){const model=await source(),map=model.entities.find(e=>e.id===BigInt(row.map))!;if(kind==="duplicate")model.entities.push({...structuredClone(map),id:9999n});else (map.args[3] as any).value[0].value=999n;const out=await extractIfc4x3Triangles(model,{batchSize:128});expect(out.artifact![0]!.faceRgba).toBeUndefined();expect(out.diagnostics.some(d=>d.code==="geometry.indexed-colour-unsupported")).toBe(true);}});

test("opacity and malformed palettes and cardinality are enforced",async()=>{
 for(const kind of ["opacity","range","short","wrong-palette"]){const model=await source(),map=model.entities.find(e=>e.id===203n)!,palette=model.entities.find(e=>e.id===202n)!;if(kind==="opacity")map.args[1]=ifcReal(0.25);if(kind==="range")(palette.args[0] as any).value[0].value[0]=ifcReal(1.5);if(kind==="short")(map.args[3] as any).value.pop();if(kind==="wrong-palette")map.args[2]={kind:"reference",value:201n};const out=await extractIfc4x3Triangles(model,{batchSize:128}),mesh=out.artifact![0]!;if(kind==="opacity"){expect(mesh.faceRgba?.every(c=>c[3]===0.25)).toBe(true);expect(out.diagnostics).toEqual([]);}else{expect(mesh.faceRgba).toBeUndefined();expect(out.diagnostics.some(d=>d.code==="geometry.indexed-colour-unsupported")).toBe(true);}}
});
test("caller cancellation during indexed-color evaluation publishes nothing",async()=>{const model=await source(),before=structuredClone(model),controller=new AbortController();let reached=false;await expect(extractIfc4x3Triangles(model,{batchSize:1,signal:controller.signal,progress:event=>{if(event.phase==="indexed-colours"){reached=true;controller.abort();}}})).rejects.toThrow();expect(reached).toBe(true);expect(model).toEqual(before);});

test("the retained evaluator refuses an insufficient value grant and forbidden combination",async()=>{const graph=(await IfcGeometryGraph.capture(await source())).artifact!,item=graph.lookup(BigInt(row.item))!;for(const [budget,allowed] of [[0,true],[1000,false]] as const){const out=await runIfcIoSteps(ifcIndexedFaceColoursSteps(graph,item,row.indices.length,budget,allowed),{batchSize:1},"indexed-colours");expect(out.kind).toBe("unsupported");}});
