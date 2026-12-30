/** 🧮 Type-check the standalone material token research prototype. */
import {createRequire} from "node:module";
import {resolve} from "node:path";
const ts:typeof import("typescript")=createRequire(import.meta.url)("typescript"),source=resolve(import.meta.dirname,"ifc4-material-numeric-source.ts"),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true},errors=ts.getPreEmitDiagnostics(ts.createProgram([source],options));if(errors.length){console.error(ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:name=>name,getNewLine:()=>"\n"}));process.exit(1)}console.log("strict: 0 diagnostics");
