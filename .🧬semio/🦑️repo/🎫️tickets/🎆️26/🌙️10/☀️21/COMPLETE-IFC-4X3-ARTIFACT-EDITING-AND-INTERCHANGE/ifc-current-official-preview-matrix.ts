/** 🔬 Measures the current ordinary IFC4.3 preview coverage over the official source corpus. */
import { createHash } from "node:crypto";
import { readdir, readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const fixtureRoot = resolve(root,"🧪️fixtures/official");
const { parseIfc4x3Step } = await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const { extractIfc4x3Triangles } = await import(pathToFileURL(resolve(root,"🚪️io/geometry.ts")).href);
const files=process.argv.slice(2);
for(const file of (await readdir(fixtureRoot)).filter(name=>name.endsWith(".ifc")&&(!files.length||files.includes(name))).sort()){
  const data=await readFile(resolve(fixtureRoot,file));
  const started=performance.now();
  try{
    const snapshot=await parseIfc4x3Step(new TextDecoder().decode(data),{batchSize:4096});
    const result=await extractIfc4x3Triangles(snapshot,{batchSize:4096});
    const diagnostics=new Map<string,number>();
    for(const entry of result.diagnostics) diagnostics.set(entry.code,(diagnostics.get(entry.code)??0)+1);
    console.log(JSON.stringify({file,bytes:data.length,sourceSha256:createHash("sha256").update(data).digest("hex"),
      ms:Math.round(performance.now()-started),entities:snapshot.entities.length,status:result.status,fidelity:result.fidelity,
      products:[...new Set(result.artifact?.map((mesh:{productId:number})=>mesh.productId))].length,
      triangles:result.artifact?.reduce((total:number,mesh:{indices:Uint32Array})=>total+mesh.indices.length/3,0),
      diagnostics:[...diagnostics],examples:result.diagnostics.filter((entry:{severity:string})=>entry.severity==="error").slice(0,3),
    },(_,value)=>typeof value==="bigint"?String(value):value));
  }catch(error){console.log(JSON.stringify({file,error:String(error)}));}
}
