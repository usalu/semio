import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import cases from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-spatial-cases.json";
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const api=new web.IfcAPI();await api.Init();
try {
 for(const row of cases.cases){
  const text=await readFile(row.fixture,"utf8"),source=text.replace(/ENDSEC;\s*END-ISO-10303-21;/u,row.additions.join("\n")+"\nENDSEC;\nEND-ISO-10303-21;");
  const model=api.OpenModel(Buffer.from(source));
  try {
   assert.equal(api.GetModelSchema(model),row.edition);
   const relationships=row.edition==="IFC4"?[[3066,web.IFCRELAGGREGATES,3061,3048],[3055,web.IFCRELCONTAINEDINSPATIALSTRUCTURE,3048,30]]:[[102,web.IFCRELAGGREGATES,100,101],[103,web.IFCRELCONTAINEDINSPATIALSTRUCTURE,101,17],[105,web.IFCRELNESTS,17,104]];
   for(const [id,type,parent,child] of relationships){
    const rel=api.GetRawLineData(model,id);assert.equal(rel.type,type);
    const contained=type===web.IFCRELCONTAINEDINSPATIALSTRUCTURE;
    assert.equal(rel.arguments[contained?5:4].value,parent);
    assert.ok(rel.arguments[contained?4:5].some((value:any)=>value.value===child));
   }
   console.log(JSON.stringify({edition:row.edition,relationships:relationships.length,status:"pass"}));
  }finally{api.CloseModel(model);}
 }
}finally{api.Dispose();}
