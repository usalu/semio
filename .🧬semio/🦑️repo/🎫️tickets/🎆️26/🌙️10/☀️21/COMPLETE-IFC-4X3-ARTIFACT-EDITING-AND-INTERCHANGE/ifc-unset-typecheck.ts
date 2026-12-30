import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {axislessUnsetUpdates} from "./ifc-unset-app-overlay.ts";
const updates=axislessUnsetUpdates(),ts:typeof import("typescript")=createRequire(import.meta.url)("typescript"),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true};
const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);host.getSourceFile=(name,language,onError,createNew)=>{const source=updates.get(resolve(name));return source===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,source,language,true)};
const roots=[...updates.keys()].filter(x=>x.endsWith(".ts"));const errors=ts.getPreEmitDiagnostics(ts.createProgram(roots,options,host));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:n=>n,getNewLine:()=> "\n"}));console.log(JSON.stringify({roots:roots.length,errors:0}));
