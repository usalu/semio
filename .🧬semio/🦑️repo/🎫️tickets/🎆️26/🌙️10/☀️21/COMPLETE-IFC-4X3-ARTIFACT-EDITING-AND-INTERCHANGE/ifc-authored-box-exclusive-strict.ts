/** 🧪 Typechecks the virtual planar world bridge with its signed source overlay. */
import ts from "typescript";
import {worldPath} from "./ifc-authored-planar-world-overlay.ts";
import {exclusivePlanarWorldSource} from "./ifc-authored-box-exclusive-overlay.ts";
import {rectanglePath,signedRectangleSource} from "./ifc-authored-signed-overlay.ts";
const options:ts.CompilerOptions={target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,strict:true,skipLibCheck:true,noEmit:true};
const host=ts.createCompilerHost(options),read=host.readFile.bind(host),sources=new Map([[worldPath,exclusivePlanarWorldSource()],[rectanglePath,signedRectangleSource()]]);
host.readFile=name=>sources.get(name)??read(name);const program=ts.createProgram([worldPath],options,host),diagnostics=ts.getPreEmitDiagnostics(program);
if(diagnostics.length){console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics,{getCurrentDirectory:host.getCurrentDirectory,getCanonicalFileName:host.getCanonicalFileName,getNewLine:()=>"\n"}));process.exitCode=1}else console.log("Virtual planar world strict check passed;",program.getSourceFiles().length,"files");
