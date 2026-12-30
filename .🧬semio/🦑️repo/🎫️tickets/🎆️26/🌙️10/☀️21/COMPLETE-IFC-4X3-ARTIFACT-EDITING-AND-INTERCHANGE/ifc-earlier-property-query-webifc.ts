import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {makeFixture} from "./ifc-earlier-private-label-fixture.ts";
import {queryEarlierProperties} from "./ifc-earlier-property-query.ts";
import cases from "./ifc-earlier-property-query-cases.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards"),pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();
const specs={IFC4:{dir:"4️⃣4/🪆️subsets/✳️any",prefix:"ifc4",reader:"Ifc4GeometryGraph",product:30n},IFC2X3:{dir:"🔖️2x3/🪆️subsets/🧱️base",prefix:"ifc2x3",reader:"Ifc2x3GeometryGraph",product:17n}} as const;
await api.Init();try{
 for(const edition of ["IFC4","IFC2X3"] as const){const spec=specs[edition],io=await import(resolve(root,spec.dir,"🚪️io/🟦️.ts")),reader=await import(resolve(root,spec.dir,"🧬️schema/📐️geometry/📖️reader/🟦️.ts")),cat=await import(resolve(root,spec.dir,"🧬️schema/📚️catalog/🟦️.ts"));
  const catalog={attributes:cat[spec.prefix+"AttributeDeclarations"],subtype:cat[spec.prefix+"IsSubtype"],selectAccepts:cat[spec.prefix+"SelectAccepts"],resolveType:cat[spec.prefix+"ResolveType"]};
  for(const entry of cases){const source=await makeFixture(edition,entry.variant),model=api.OpenModel(Buffer.from(source));try{
   let setRefs=0,propertyRefs=0;const visit=(v:any):void=>{if(Array.isArray(v)){for(const item of v)visit(item);return;}if(!v||typeof v!=="object")return;if(v.type===web.REF){if(v.value===9002)setRefs++;if(v.value===9001)propertyRefs++;}for(const item of Object.values(v))if(typeof item==="object")visit(item);};
   const ids=api.GetAllLines(model);for(let i=0;i<ids.size();i++)visit(api.GetRawLineData(model,ids.get(i)).arguments);
   const relation=api.GetLine(model,9003),raw=api.GetRawLineData(model,9001),expected=setRefs===1&&propertyRefs===1&&relation.RelatedObjects.length===1&&raw.arguments[2].typecode===web.IFCLABEL;
   const snapshot=edition==="IFC4"?io.decodeIfc4(source):io.decodeIfc2x3(source),graph=Object.assign(new reader[spec.reader](edition==="IFC4"?snapshot:snapshot.document),{header:()=>edition==="IFC4"?snapshot.header:snapshot.document.header}),result=await queryEarlierProperties(graph,catalog,{product:spec.product,requestId:"q",revision:"r"},()=>"r",new AbortController().signal,async()=>{});
   const row=result.rows.find(item=>item.property===9001n&&item.ownership.kind==="occurrence"&&item.ownership.relation===9003n);assert.ok(row);assert.equal(expected,entry.editable);assert.equal(row.editable,false);assert.equal(row.value.kind,entry.kind);if(row.value.kind==="label")assert.equal(row.value.value,api.GetLine(model,9001).NominalValue.value);
   console.log(JSON.stringify({edition,variant:entry.variant,setRefs,propertyRefs,related:relation.RelatedObjects.length,editable:row.editable,kind:row.value.kind}));
  }finally{api.CloseModel(model);}}
 }
}finally{api.Dispose();}
