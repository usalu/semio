/** 🧰 Strictly typechecks the relocated virtual donor and its dependency closure. */
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {columnQtoDonorPath,columnQtoDonorUpdates} from "./ifc4-column-qto-donor-overlay.ts";
const ts:typeof import("typescript")=createRequire(import.meta.url)("typescript"),updates=columnQtoDonorUpdates();
const options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,strict:true,skipLibCheck:true,noEmit:true},host=ts.createCompilerHost(options),get=host.getSourceFile.bind(host),exists=host.fileExists.bind(host),read=host.readFile.bind(host);
host.fileExists=name=>updates.has(resolve(name))||exists(name);host.readFile=name=>updates.get(resolve(name))??read(name);host.getSourceFile=(name,lang,onError,fresh)=>{const source=updates.get(resolve(name));return source===undefined?get(name,lang,onError,fresh):ts.createSourceFile(name,source,lang,true)};
const diagnostics=ts.getPreEmitDiagnostics(ts.createProgram([columnQtoDonorPath],options,host));assert.equal(diagnostics.length,0,ts.formatDiagnosticsWithColorAndContext(diagnostics,{getCurrentDirectory:process.cwd,getCanonicalFileName:path=>path,getNewLine:()=>"\n"}));console.log(JSON.stringify({strict:true,virtualFiles:updates.size}));
