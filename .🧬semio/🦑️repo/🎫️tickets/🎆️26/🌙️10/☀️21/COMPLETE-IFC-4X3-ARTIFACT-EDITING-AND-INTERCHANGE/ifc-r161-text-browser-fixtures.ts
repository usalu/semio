import assert from "node:assert/strict";
import { mkdir,readFile,writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { join } from "node:path";
import cases from "./ifc-earlier-private-text-cases.json";
import { makeFixture } from "./ifc-earlier-private-label-fixture.ts";
const generated=join(import.meta.dirname,"🗑️generated"),dir=join(generated,"r161-browser");
const compare=process.argv[2]==="--compare",pin=(bytes:Buffer|string)=>createHash("sha256").update(bytes).digest("hex");
const multiline=cases.cases.find(row=>row.id==="multiline");
assert.ok(multiline?.decoded&&multiline.step);
await mkdir(dir,{recursive:true});
const pkg=join(generated,"web-ifc-proof"),web=compare?createRequire(join(pkg,"package.json"))(join(pkg,"web-ifc-api-node.js")):undefined;
const api=web?new web.IfcAPI():undefined;
if (api) await api.Init();
try {
 for(const [index,edition] of (["IFC4","IFC2X3"] as const).entries()){
  for(const variant of ["private","property-shared"]){
   const source=await makeFixture(edition,variant);
   assert.equal(source.split("IFCLABEL('Reference A')").length,2);
   const input=source.replace("IFCLABEL('Reference A')",cases.before);
   const path=join(dir,edition.toLowerCase()+"-text-"+variant+".ifc");
   if(!compare){await writeFile(path,input,{flag:"wx"});console.log(JSON.stringify({path,sha256:pin(input)}));continue;}
   if(variant!=="private")continue;
   const exported=await readFile(process.argv[3+index]!);
   assert.deepEqual(exported,Buffer.from(input.replace(cases.before,multiline.step)));
   const a=api.OpenModel(Buffer.from(input)),b=api.OpenModel(exported);
   try {
    assert.equal(api.GetModelSchema(b),edition);
    assert.equal(api.GetLine(b,9001).NominalValue.value,multiline.decoded);
    const before=api.GetAllLines(a),after=api.GetAllLines(b);
    assert.equal(after.size(),before.size());
    for(let i=0;i<before.size();i++){
     const id=before.get(i);
     assert.equal(after.get(i),id);
     const old=api.GetRawLineData(a,id),next=api.GetRawLineData(b,id);
     if(id===9001){assert.equal(next.arguments[2].typecode,web.IFCTEXT);old.arguments[2]=next.arguments[2];}
     assert.deepEqual(next,old);
    }
    console.log(JSON.stringify({edition,records:after.size(),sha256:pin(exported)}));
   } finally {api.CloseModel(a);api.CloseModel(b);}
  }
 }
} finally {api?.Dispose();}
