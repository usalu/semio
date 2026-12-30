import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {geometryFile,typeFile,csgFile,sweptDiskGeometrySource,sweptDiskTypeSource,sweptDiskCsgSource} from "./ifc-swept-disk-overlay.ts";
const sources=new Map([[geometryFile,sweptDiskGeometrySource(readFileSync(geometryFile,"utf8"))],[typeFile,sweptDiskTypeSource(readFileSync(typeFile,"utf8"))],[csgFile,sweptDiskCsgSource(readFileSync(csgFile,"utf8"))]]);
const ts:typeof import("typescript")=createRequire(import.meta.url)("typescript"),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true};
const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);host.getSourceFile=(name,language,onError,createNew)=>{const src=sources.get(resolve(name));return src===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,src,language,true);};
const errors=ts.getPreEmitDiagnostics(ts.createProgram([...sources.keys()],options,host));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:n=>n,getNewLine:()=>"\n"}));console.log(JSON.stringify({kind:"swept-disk-strict",errors:0}));
