/** 🧮 Owner-bound original material decimals survive revision changes. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import schema from "./ifc4-material-numeric-cases.schema.json";
import cases from "./ifc4-material-numeric-cases.json";
if(process.env.IFC4_MATERIAL_CAPTURE_OVERLAY==="1")(await import("./ifc4-material-capture-overlay.ts")).register();
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io"),{Ifc4NameOwner}=await import(root+"/name-owner.ts"),file=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🔲️ceilings/🔲️ceilings.ifc"),original=await Bun.file(file).text(),control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
test("the original IFC4 type layer reads exact source tokens, not projected floats",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);for(const c of cases){const source=original.replace("#38=IFCMATERIALLAYER(#8,0.0125,",`#38=IFCMATERIALLAYER(#8,${c.token},`),{owner}=Ifc4NameOwner.openSource(source),request=owner.inspectTypeLayerDisplay(owner.revision,37n,"type",control);if(!c.accept){await expect(request,c.id).rejects.toThrow();continue}const result=await request;expect(result.set.layers[0],c.id).toMatchObject({id:38n,thickness:c.token,precision:"source"});expect(owner.canUndo).toBe(false)}
});
test("offset, positive underflow extent and revision history preserve source precision",async()=>{
 const source=original.replace("#100=IFCMATERIALLAYERSETUSAGE(#40,.AXIS3.,.NEGATIVE.,0.0625,$);","#100=IFCMATERIALLAYERSETUSAGE(#40,.AXIS3.,.NEGATIVE.,-1.E-400,1.E-400);"),{owner}=Ifc4NameOwner.openSource(source),read=()=>owner.inspectOccurrenceMaterial(owner.revision,99n,"occurrence",control);let result=await read();expect(result.layerUsage).toMatchObject({offset:"-1.E-400",offsetPrecision:"source",extent:"1.E-400",extentPrecision:"source"});owner.setName(owner.revision,99n,"Temporary");result=await read();expect(result.layerUsage.layers[0]).toMatchObject({thickness:"0.0125",precision:"source"});owner.undo(owner.revision);result=await read();expect(result.layerUsage.offset).toBe("-1.E-400");owner.redo(owner.revision);result=await read();expect(result.layerUsage.extent).toBe("1.E-400");
});
test("the public decode is unchanged and the capture cannot bind a different source",async()=>{
 const {decodeIfc4}=await import(root+"/🟦️.ts"),plain=decodeIfc4(original),opened=Ifc4NameOwner.openSource(original);expect(opened.model).toEqual(plain);
 const {requestOwnedMaterialTokens}=await import(root+"/owned-material-tokens.ts"),request=requestOwnedMaterialTokens(original,{});expect(()=>decodeIfc4(original+" ",request.options)).toThrow("ifc.material-capture.source");expect(()=>request.take()).toThrow("ifc.material-capture.uncommitted");
});
test("bounded capture degrades to binary64 without retaining a partial exact index",async()=>{
 const records=Array.from({length:4097},(_,i)=>`#${100000+i}=IFCMATERIALLAYER(#8,0.0125,$,$,$,$,$);`).join("\n"),source=original.replace("ENDSEC;\nEND-ISO-10303-21;",`${records}\nENDSEC;\nEND-ISO-10303-21;`);expect(source).not.toBe(original);const {owner}=Ifc4NameOwner.openSource(source),result=await owner.inspectTypeLayerDisplay(owner.revision,37n,"type",control);expect(result.set.layers[0]).toMatchObject({thickness:"0.0125",precision:"binary64"});
});
test("cancelled and stale owner requests never publish captured values",async()=>{
 const {owner}=Ifc4NameOwner.openSource(original),controller=new AbortController();controller.abort();await expect(owner.inspectTypeLayerDisplay(owner.revision,37n,"aborted",{...control,signal:controller.signal})).rejects.toThrow();const old=owner.revision;owner.setName(old,99n,"A later revision");await expect(owner.inspectTypeLayerDisplay(old,37n,"stale",control)).rejects.toThrow();
});
