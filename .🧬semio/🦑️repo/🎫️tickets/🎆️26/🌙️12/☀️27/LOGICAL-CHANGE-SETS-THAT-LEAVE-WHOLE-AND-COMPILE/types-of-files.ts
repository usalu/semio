/** 🔤️ The type errors of single files, once with live's texts and once with a stage's laid over them in memory; writes nothing. The options are those of the root tsconfig.json. One program per side, over the files and what they import only, so errors elsewhere do not count.
 * Usage: bun types-of-files.ts <live root> <stage folder> <path...> */
import ts from "typescript";
import {existsSync,readFileSync} from "node:fs";
import {join} from "node:path";
const [root,stage,...paths]=process.argv.slice(2) as [string,string,...string[]],tree=stage+"/tree/",config=ts.getParsedCommandLineOfConfigFile(join(root,"tsconfig.json"),{noEmit:true,incremental:false,composite:false},{...ts.sys,onUnRecoverableConfigFileDiagnostic:error=>{throw Error(ts.flattenDiagnosticMessageText(error.messageText," "));}})!;
const seen:Record<string,Set<string>>={};
for(const side of["live","stage"] as const){
 const host=ts.createCompilerHost(config.options),at=(file:string)=>{const inner=file.startsWith(root+"/")?file.slice(root.length+1):undefined;return side==="stage"&&inner!==undefined&&existsSync(tree+inner)?tree+inner:file;},read=host.readFile,exists=host.fileExists;
 host.readFile=file=>read(at(file));host.fileExists=file=>exists(at(file));host.getSourceFile=(file,version)=>{const text=host.readFile(file);return text===undefined?undefined:ts.createSourceFile(file,text,version,true);};
 const program=ts.createProgram(paths.map(path=>join(root,path)),{...config.options,noEmit:true,incremental:false,composite:false,tsBuildInfoFile:undefined},host);
 seen[side]=new Set();
 for(const path of paths){const source=program.getSourceFile(join(root,path));if(!source){console.log(side,"no file",path);continue;}
  for(const row of[...program.getSyntacticDiagnostics(source),...program.getSemanticDiagnostics(source)]){const line=source.getLineAndCharacterOfPosition(row.start!).line+1;seen[side]!.add(path.slice(-48)+" TS"+row.code);console.log(side,path.slice(-48)+":"+line,"TS"+row.code,ts.flattenDiagnosticMessageText(row.messageText," ").replace(/\s+/gu," ").slice(0,260));}}
 console.log(side,"files in the program",program.getSourceFiles().length);
}
