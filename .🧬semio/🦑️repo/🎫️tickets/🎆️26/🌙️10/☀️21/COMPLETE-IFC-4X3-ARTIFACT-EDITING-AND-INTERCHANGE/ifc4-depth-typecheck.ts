import {createRequire} from "node:module";
import {resolve} from "node:path";
import {depthTransportUpdates} from "./ifc4-depth-integration-overlay.ts";
const updates=depthTransportUpdates(),ts:typeof import("typescript")=createRequire(import.meta.url)("typescript"),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true};
const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host),exists=host.fileExists.bind(host);host.fileExists=name=>updates.has(resolve(name))||exists(name);host.getSourceFile=(name,lang,onerr,newfile)=>{const text=updates.get(resolve(name));return text===undefined?read(name,lang,onerr,newfile):ts.createSourceFile(name,text,lang,true)};
const errors=ts.getPreEmitDiagnostics(ts.createProgram([...updates.keys()],options,host));if(errors.length){console.error(ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:name=>name,getNewLine:()=>"\n"}));process.exit(1)}console.log("depth overlay: zero diagnostics");
