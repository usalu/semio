import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {updates} from "./ifc-revolve-shadow.ts";
const ts:typeof import("typescript")=createRequire(import.meta.url)("typescript");
const options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true};
const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host),exists=host.fileExists.bind(host),readFile=host.readFile.bind(host);
host.fileExists=name=>updates.has(resolve(name))||exists(name);host.readFile=name=>updates.get(resolve(name))??readFile(name);host.getSourceFile=(name,language,onError,createNew)=>{const src=updates.get(resolve(name));return src===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,src,language,true);};
const errors=ts.getPreEmitDiagnostics(ts.createProgram([...updates.keys()],options,host));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:name=>name,getNewLine:()=>"\n"}));console.log(JSON.stringify({kind:"revolve-strict",files:updates.size,errors:0}));
