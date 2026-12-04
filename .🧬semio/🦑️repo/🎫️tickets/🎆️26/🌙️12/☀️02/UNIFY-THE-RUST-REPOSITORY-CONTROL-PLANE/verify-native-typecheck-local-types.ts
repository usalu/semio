import {createRequire} from "node:module";
import {resolve} from "node:path";
const load=createRequire(resolve("package.json")),ts=load("typescript") as typeof import("typescript");
const path=resolve(process.argv[2]!), files=process.argv.slice(3).map(name=>resolve(name));
const inherited=ts.readConfigFile(path,ts.sys.readFile);
if(inherited.error)throw Error(ts.flattenDiagnosticMessageText(inherited.error.messageText,"\n"));
const parsed=ts.parseJsonConfigFileContent(inherited.config,ts.sys,ts.getDirectoryPath(path),{},path);
const program=ts.createProgram(files,{...parsed.options,noEmit:true,incremental:false});
const rows=files.flatMap(path=>{
 const file=program.getSourceFile(path);
 if(!file)throw Error("Compiler did not load "+path);
 return [...program.getSyntacticDiagnostics(file),...program.getSemanticDiagnostics(file)];
});
if(rows.length){
 process.stdout.write(ts.formatDiagnosticsWithColorAndContext(rows,{getCurrentDirectory:()=>process.cwd(),getCanonicalFileName:name=>name,getNewLine:()=>"\n"}));
 process.exitCode=1;
}else process.stdout.write("TypeScript checked "+files.length+" changed files.\n");
