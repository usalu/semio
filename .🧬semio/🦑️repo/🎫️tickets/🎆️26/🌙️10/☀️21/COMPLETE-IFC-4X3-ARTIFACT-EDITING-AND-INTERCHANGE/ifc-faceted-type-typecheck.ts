import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {sourceFile,facetedTypeSource} from "./ifc-faceted-type-overlay.ts";
const source=facetedTypeSource(readFileSync(sourceFile,"utf8")),ts:typeof import("typescript")=createRequire(import.meta.url)("typescript"),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true};
const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);host.getSourceFile=(name,language,onError,createNew)=>resolve(name)===sourceFile?ts.createSourceFile(name,source,language,true):read(name,language,onError,createNew);
const errors=ts.getPreEmitDiagnostics(ts.createProgram([sourceFile],options,host));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:n=>n,getNewLine:()=>"\n"}));console.log(JSON.stringify({kind:"faceted-type-strict",errors:0}));
