import {expect,test} from "bun:test";
import ts from "typescript";
import {resolve} from "node:path";

test("captured revision exports are declared for TypeScript callers",()=>{
 const file=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🟨️.d.mts"),virtual=resolve(import.meta.dir,"🗑️generated","revision-caller.ts");
 const text="import {captureMatchingSourceRevisionV1,capturedPhysicalSourceRootV1} from \"fixture\"; void captureMatchingSourceRevisionV1; void capturedPhysicalSourceRootV1;";
 const options={noEmit:true,noLib:true,module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ESNext},host=ts.createCompilerHost(options),read=host.readFile.bind(host),exists=host.fileExists.bind(host);
 host.readFile=path=>path===virtual?text:read(path);host.fileExists=path=>path===virtual||exists(path);
 host.resolveModuleNames=names=>names.map(name=>name==="fixture"?{resolvedFileName:file,extension:ts.Extension.Dmts}:undefined);
 const program=ts.createProgram([virtual],options,host),errors=ts.getPreEmitDiagnostics(program).filter(error=>[2305,2724].includes(error.code)).map(error=>ts.flattenDiagnosticMessageText(error.messageText," "));
 expect(errors).toEqual([]);
});
