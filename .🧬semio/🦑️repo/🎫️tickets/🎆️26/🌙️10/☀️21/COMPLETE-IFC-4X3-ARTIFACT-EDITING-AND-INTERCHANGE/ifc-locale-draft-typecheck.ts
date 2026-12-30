import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {appFile,panelFile,localeDraftSource,localePanelSource} from "./ifc-locale-draft-overlay.ts";
const sources=new Map([[appFile,localeDraftSource(readFileSync(appFile,"utf8"))],[panelFile,localePanelSource(readFileSync(panelFile,"utf8"))]]);
const ts:typeof import("typescript")=createRequire(import.meta.url)("typescript"),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true};
const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);host.getSourceFile=(name,language,onError,createNew)=>{const src=sources.get(resolve(name));return src===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,src,language,true);};
const errors=ts.getPreEmitDiagnostics(ts.createProgram([...sources.keys()],options,host));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:n=>n,getNewLine:()=>"\n"}));console.log(JSON.stringify({kind:"locale-draft-strict",errors:0}));
