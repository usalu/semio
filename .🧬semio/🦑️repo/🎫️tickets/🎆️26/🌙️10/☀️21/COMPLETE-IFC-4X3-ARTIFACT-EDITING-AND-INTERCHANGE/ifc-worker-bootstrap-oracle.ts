import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
const root=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(root,"package.json"))(resolve(root,"web-ifc-api-node.js")),api=new web.IfcAPI();
const source=await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📚️examples/🎬️demo/🏗️.ifc")),output=await readFile(resolve(import.meta.dirname,"🗑️generated/ifc-worker-fallback-export.ifc"));assert.deepEqual(output,source);
await api.Init();const before=api.OpenModel(source),after=api.OpenModel(output);
try {const a=api.GetAllLines(before),b=api.GetAllLines(after);assert.equal(a.size(),b.size());for(let i=0;i<a.size();i++){const id=a.get(i);assert.deepEqual(api.GetRawLineData(after,id),api.GetRawLineData(before,id));}console.log(JSON.stringify({schema:api.GetModelSchema(after),records:a.size(),exact:true}));}finally{api.CloseModel(before);api.CloseModel(after);api.Dispose();}
