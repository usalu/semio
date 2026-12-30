/** 🔎 Inspects actual bounded product geometry in retained IFC4.3 certification sources. */
import {readFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any'),{parseIfc4x3Step}=await import(resolve(root,'🚪️io/step.ts')),{extractIfc4x3Triangles}=await import(resolve(root,'🚪️io/geometry.ts'));
for(const name of process.argv.slice(2)){const bytes=await readFile(resolve(root,'🧪️fixtures/official-cert',name)),snapshot=await parseIfc4x3Step(new TextDecoder().decode(bytes),{batchSize:4096}),result=await extractIfc4x3Triangles(snapshot,{batchSize:4096}),counts=new Map<string,number>();for(const d of result.diagnostics)counts.set(d.code,(counts.get(d.code)??0)+1);console.log(JSON.stringify({name,sha256:createHash('sha256').update(bytes).digest('hex'),entities:snapshot.entities.length,meshes:result.artifact?.length,diagnostics:[...counts],examples:result.diagnostics.filter((x:any)=>x.severity==='error').slice(0,12)},(_,v)=>typeof v==='bigint'?String(v):v))}
