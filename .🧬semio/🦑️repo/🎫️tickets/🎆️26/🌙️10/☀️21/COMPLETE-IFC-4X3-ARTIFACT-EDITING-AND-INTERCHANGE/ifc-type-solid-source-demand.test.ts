/** 🧪 Verifies bounded demand for exact STEP in the Type preview. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import vectors from "./ifc-distinct-solid-cases.json";
import {makeDistinctSolidFixture} from "./ifc-distinct-solid-fixture.ts";

const geometry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const {addCertifiedIfcTypeSolids}=await import(pathToFileURL(resolve(geometry,"certified-type-solid.ts")).href);
const {previewIfc4x3Type}=await import(pathToFileURL(resolve(geometry,"../type-preview.ts")).href);
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(geometry,"../step.ts")).href);

test("only selected unsupported AdvancedBreps start the lazy STEP read",async()=>{
 const source=await makeDistinctSolidFixture(),snapshot=await parseIfc4x3Step(source),type=BigInt(vectors.type);
 const baseline=await previewIfc4x3Type(snapshot,type);
 let reads=0;
 const read=async()=>{reads++;return source;};
 const wrong={...baseline,diagnostics:[{code:"geometry.type-unsupported-item",entityIds:[type,100n,47n],severity:"warning",message:"non-solid"}]};
 expect(await addCertifiedIfcTypeSolids(snapshot,type,read,wrong)).toBe(wrong);
 expect(reads).toBe(0);
 const actual=await addCertifiedIfcTypeSolids(snapshot,type,read,baseline);
 expect(actual.artifact?.map(mesh=>Number(mesh.entityId))).toEqual(vectors.items);
 expect(reads).toBe(1);
});

test("cancelled Type admission stops before reading the native source",async()=>{
 const source=await makeDistinctSolidFixture(),snapshot=await parseIfc4x3Step(source),type=BigInt(vectors.type);
 const baseline=await previewIfc4x3Type(snapshot,type),controller=new AbortController(),reason=Error("type demand cancelled");
 let reads=0;
 await expect(addCertifiedIfcTypeSolids(snapshot,type,async()=>{reads++;return source;},baseline,{
  signal:controller.signal,progress:event=>{if(event.phase==="type-solid-source-demand")controller.abort(reason);},
 })).rejects.toMatchObject({code:"io.cancelled"});
 expect(reads).toBe(0);
});
