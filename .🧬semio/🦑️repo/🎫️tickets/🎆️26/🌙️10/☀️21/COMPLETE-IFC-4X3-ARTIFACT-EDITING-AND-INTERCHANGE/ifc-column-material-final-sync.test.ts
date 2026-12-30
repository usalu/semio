import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {applyMaterialFinalSync} from "./ifc-column-material-final-sync-overlay.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),prototype=resolve(root,"🧪️prototype"),generated=resolve(import.meta.dirname,"🗑️generated"),code=await readFile(resolve(generated,"ifc-r126-source/0.proposed"),"utf8"),next=applyMaterialFinalSync(code);
const moduleUrl=(text:string)=>"data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(text.replace(/from "(\.{1,2}\/[^\"]+)"/g,(_,p)=>"from "+JSON.stringify(pathToFileURL(resolve(prototype,p)).href)))).toString("base64");const before=await import(moduleUrl(code)),after=await import(moduleUrl(next)),{parseIfc4x3Step}=await import(root+"/🚪️io/step.ts");
test("final material proof stays identical without a second await",async()=>{expect(next).not.toContain("(await materialProof).reassignable");const source=await parseIfc4x3Step(await readFile(resolve(generated,"ifc-column-material-after.ifc"),"utf8"));const a=await before.inspectExtrusionDepth(source,39n,36n,{}),b=await after.inspectExtrusionDepth(source,39n,36n,{});expect(b).toEqual(a);expect(b.materialAssignment).toEqual({relation:52n,material:51n});const abort=new AbortController();abort.abort();await expect(after.inspectExtrusionDepth(source,39n,36n,{signal:abort.signal})).rejects.toThrow();});
