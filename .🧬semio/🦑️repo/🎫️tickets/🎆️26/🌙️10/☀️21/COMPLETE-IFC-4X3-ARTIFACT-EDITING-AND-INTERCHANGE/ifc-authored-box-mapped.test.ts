/** 🧪 Verifies separate mapped product ownership through WebIFC. */
import {test,expect} from "bun:test";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import Ajv from "ajv";
import {makeMappedAuthoredBox} from "./ifc-authored-box-mapped.ts";
import cases from "./ifc-authored-box-mapped-case.json";
import schema from "./ifc-authored-box-mapped.schema.json";
test("type map and product have distinct representation owners with an identity occurrence",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();expect((await Bun.file(resolve(pkg,"package.json")).json()).version).toBe("0.0.81");await api.Init();const model=api.OpenModel(new TextEncoder().encode(await makeMappedAuthoredBox()));
 try{const product=api.GetLine(model,1001),shape=api.GetLine(model,product.Representation.value),representation=api.GetLine(model,shape.Representations[0].value),mapped=api.GetLine(model,representation.Items[0].value),map=api.GetLine(model,mapped.MappingSource.value),source=api.GetLine(model,map.MappedRepresentation.value),operator=api.GetLine(model,mapped.MappingTarget.value);expect(representation.expressID).toBe(2006);expect(representation.RepresentationType.value).toBe("MappedRepresentation");expect(mapped.expressID).toBe(2007);expect(map.expressID).toBe(44);expect(source.expressID).toBe(46);expect(source.RepresentationType.value).toBe("AdvancedBrep");expect(operator.expressID).toBe(2008);expect(operator.Scale.value).toBe(1);expect(source.Items[0].value).toBe(2000)}finally{api.CloseModel(model);api.Dispose()}
});

test("real type and placed paths preserve mapping and refuse the unsupported solid",async()=>{
 const source=await makeMappedAuthoredBox(),root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),{parseIfc4x3Step,writeIfc4x3Step}=await import(root+"/🚪️io/step.ts"),{resolveIfc4x3TypeRepresentations}=await import(root+"/🚪️io/type-preview.ts"),{extractIfc4x3Triangles}=await import(root+"/🚪️io/geometry.ts"),{inspectCapPanel}=await import(root+"/🧪️prototype/ifc-cap-panel-source.ts"),snapshot=await parseIfc4x3Step(source);
 const type=await resolveIfc4x3TypeRepresentations(snapshot,43n),leaf=type.artifact?.find((x:any)=>x.entityId===2000n);expect(leaf).toBeDefined();const placed=await extractIfc4x3Triangles(snapshot);expect(placed.diagnostics.some((x:any)=>x.code==="geometry.unsupported-item"&&x.entityIds.includes(1001n))).toBe(true);
 await expect(inspectCapPanel(snapshot,new Blob([source]),1001n,new AbortController().signal)).rejects.toThrow();expect(await writeIfc4x3Step(snapshot)).toBe(source);
});

test("mapping changes only product-shape link and appends three entities",async()=>{
 const {makeAuthoredBox}=await import("./ifc-authored-box.ts"),root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),{parseIfc4x3Step}=await import(root+"/🚪️io/step.ts"),a=await parseIfc4x3Step(await makeAuthoredBox()),b=await parseIfc4x3Step(await makeMappedAuthoredBox()),map=new Map<bigint,any>(b.entities.map((e:any)=>[e.id,e]));
 expect(b.entities.length).toBe(a.entities.length+3);for(const entity of a.entities)if(entity.id!==1002n)expect(map.get(entity.id)).toEqual(entity);expect((map.get(1002n)!.args[2] as any).value[0].value).toBe(2006n);
});
