/** 🧪 Strictly checks both in-memory native occurrence overlays together. */
import ts from "typescript";
import {resolve} from "node:path";
import {mappingPath,occurrenceMappingSource,occurrenceGeometrySource} from "./ifc-native-occurrence-overlay.ts";
const geometry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts");
const options:ts.CompilerOptions={target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,strict:true,skipLibCheck:true,noEmit:true};
const host=ts.createCompilerHost(options),read=host.readFile.bind(host),sources=new Map([[geometry,occurrenceGeometrySource()],[mappingPath,occurrenceMappingSource()]]);
host.readFile=name=>sources.get(name)??read(name);
const program=ts.createProgram([geometry],options,host),diagnostics=ts.getPreEmitDiagnostics(program);
if(diagnostics.length){console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics,{getCurrentDirectory:host.getCurrentDirectory,getCanonicalFileName:host.getCanonicalFileName,getNewLine:()=>"\n"}));process.exitCode=1}else console.log("Virtual native geometry and cursor strict check passed;",program.getSourceFiles().length,"source files");
