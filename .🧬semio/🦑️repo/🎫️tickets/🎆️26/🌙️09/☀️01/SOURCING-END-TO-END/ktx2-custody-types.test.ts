import {test,expect} from "bun:test";
import ts from "typescript";
import {resolve} from "node:path";
import {staged} from "./ktx2-batch-syntax.test.ts";
const [name,source]=Object.entries(staged).find(([p])=>p.endsWith("🌐️http-mesh-transfer/🧩️gltf/🫙️custody.ts"))!;
test("staged custody owner passes isolated strict TypeScript checking",()=>{const file=resolve(name);const options:ts.CompilerOptions={target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,strict:true,skipLibCheck:true,noEmit:true,types:[],lib:["lib.esnext.d.ts","lib.dom.d.ts"]};const host=ts.createCompilerHost(options),read=host.readFile.bind(host),exists=host.fileExists.bind(host),get=host.getSourceFile.bind(host);host.readFile=p=>resolve(p)===file?source:read(p);host.fileExists=p=>resolve(p)===file||exists(p);host.getSourceFile=(p,v,onError,create)=>resolve(p)===file?ts.createSourceFile(file,source,v,true):get(p,v,onError,create);const program=ts.createProgram([file],options,host);const errors=ts.getPreEmitDiagnostics(program).map(d=>ts.flattenDiagnosticMessageText(d.messageText,"\n"));expect(errors).toEqual([]);});
