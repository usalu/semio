/** 🧪 Typechecks the exact in-memory reflected type-preview candidate. */
import ts from "typescript";
import {typePreviewPath,typeReflectionSource} from "./ifc-type-reflection-overlay.ts";
const options:ts.CompilerOptions={target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,strict:true,skipLibCheck:true,noEmit:true};
const host=ts.createCompilerHost(options),read=host.readFile.bind(host),source=typeReflectionSource();
host.readFile=(name)=>name===typePreviewPath?source:read(name);
const program=ts.createProgram([typePreviewPath],options,host),diagnostics=ts.getPreEmitDiagnostics(program);
if(diagnostics.length){console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics,{getCurrentDirectory:host.getCurrentDirectory,getCanonicalFileName:host.getCanonicalFileName,getNewLine:()=>"\n"}));process.exitCode=1}else console.log("Virtual type-preview strict check passed;",program.getSourceFiles().length,"source files");
