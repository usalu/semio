import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {updates} from "./ifc-shell-surface-overlay.ts";
const map=updates(),ts:typeof import("typescript")=createRequire(import.meta.url)("typescript"),o={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true},h=ts.createCompilerHost(o),read=h.getSourceFile.bind(h);
h.getSourceFile=(n,l,e,c)=>{const s=map.get(resolve(n));return s===undefined?read(n,l,e,c):ts.createSourceFile(n,s,l,true)};
const errors=ts.getPreEmitDiagnostics(ts.createProgram([...map.keys()],o,h));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:n=>n,getNewLine:()=> "\n"}));console.log(JSON.stringify({postimages:[...map].map(([p,s])=>[p,createHash("sha256").update(s).digest("hex")]),errors:0}));
