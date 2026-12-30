import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {measureInspectionUpdates} from "./ifc2x3-positive-measure-inspector-overlay.ts";
const updates=measureInspectionUpdates(),ts:typeof import("typescript")=createRequire(import.meta.url)("typescript"),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true};
const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);host.getSourceFile=(name,lang,onerr,newfile)=>{const text=updates.get(resolve(name));return text===undefined?read(name,lang,onerr,newfile):ts.createSourceFile(name,text,lang,true)};
const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),entries=["app.ts","edition-worker.ts"].map(name=>resolve(base,name));const errors=ts.getPreEmitDiagnostics(ts.createProgram(entries,options,host));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:name=>name,getNewLine:()=> "\n"}));console.log(JSON.stringify({errors:0}));
