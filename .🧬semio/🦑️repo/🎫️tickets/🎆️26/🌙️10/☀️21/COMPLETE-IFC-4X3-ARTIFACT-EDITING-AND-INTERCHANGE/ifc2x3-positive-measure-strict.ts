import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
const ts:typeof import("typescript")=createRequire(import.meta.url)("typescript"),o={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true},files=["ifc2x3-positive-measure-proof.ts","ifc2x3-positive-decimal.ts","ifc2x3-positive-measure-owner.ts"].map(f=>resolve(import.meta.dirname,f)),errors=ts.getPreEmitDiagnostics(ts.createProgram(files,o));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:x=>x,getNewLine:()=> "\n"}));console.log(JSON.stringify({errors:0}));
