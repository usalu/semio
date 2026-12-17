/** 🧪️ Typechecks staged source modules using the live repository interfaces. */
import ts from "typescript";
import {applyPatch,parsePatch} from "diff";
import {resolve} from "node:path";
const overlay=new Map<string,string>();
for(const row of parsePatch(await Bun.file(new URL("clipboard-source-boundary.DRAFT.patch",import.meta.url)).text())) {
 const path=resolve(row.newFileName!.replace(/^b\//,"")); const value=applyPatch(await Bun.file(path).text(),row);
 if(value===false) throw Error(`patch no longer applies: ${path}`); overlay.set(path,value);
}
const config=ts.readConfigFile("tsconfig.json",ts.sys.readFile);
const parsed=ts.parseJsonConfigFileContent(config.config,ts.sys,process.cwd(),{noEmit:true,incremental:false});
const host=ts.createCompilerHost(parsed.options); const original=host.getSourceFile.bind(host);
host.getSourceFile=(path,languageVersion,onError,shouldCreateNewSourceFile)=>{const contents=overlay.get(resolve(path)); return contents===undefined?original(path,languageVersion,onError,shouldCreateNewSourceFile):ts.createSourceFile(path,contents,languageVersion,true);};
const program=ts.createProgram([...overlay.keys()],parsed.options,host);
const diagnostics=[...overlay.keys()].flatMap(path=>{const file=program.getSourceFile(path);if(!file)throw Error(`missing ${path}`);return [...program.getSyntacticDiagnostics(file),...program.getSemanticDiagnostics(file)];});
if(diagnostics.length){console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics,{getCanonicalFileName:path=>path,getCurrentDirectory:()=>process.cwd(),getNewLine:()=>"\n"}));process.exitCode=1;}
console.log(`Checked ${overlay.size} staged source files`);
