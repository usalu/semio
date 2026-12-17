import ts from "typescript";
import {resolve} from "node:path";

const overlay=new Map(Object.entries(await Bun.file(process.argv[2]).json()));
const tsconfig=resolve("tsconfig.json");
const config=ts.readConfigFile(tsconfig,ts.sys.readFile);
if(config.error) throw new Error(ts.flattenDiagnosticMessageText(config.error.messageText,"\n"));
const parsed=ts.parseJsonConfigFileContent(config.config,ts.sys,process.cwd(),{noEmit:true,incremental:false});
const compiler=ts.createCompilerHost(parsed.options);
const read=compiler.readFile.bind(compiler);
const get=compiler.getSourceFile.bind(compiler);
compiler.readFile=path=>overlay.get(resolve(path))??read(path);
compiler.getSourceFile=(path,languageVersion,onError,shouldCreateNewSourceFile)=>{
  const updated=overlay.get(resolve(path));
  if(updated!==undefined) return ts.createSourceFile(path,updated,languageVersion,true);
  return get(path,languageVersion,onError,shouldCreateNewSourceFile);
};
const selected=[...overlay.keys()].filter(file=>file.endsWith(".ts")||file.endsWith(".tsx"));
const program=ts.createProgram([...selected,...process.argv.slice(3).map(path=>resolve(path))],parsed.options,compiler);
const diagnostics=ts.getPreEmitDiagnostics(program);
if(diagnostics.length){
  console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics,{getCanonicalFileName:path=>path,getCurrentDirectory:()=>process.cwd(),getNewLine:()=>"\n"}));
  process.exitCode=1;
}
console.log("TypeScript staged inputs "+selected.length);
