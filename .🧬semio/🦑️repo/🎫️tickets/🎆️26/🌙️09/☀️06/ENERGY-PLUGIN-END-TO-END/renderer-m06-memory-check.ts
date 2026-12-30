import ts from "typescript";
import {readFileSync} from "node:fs";
import {resolve, sep} from "node:path";
const root=resolve(import.meta.dir,"../../../../../../..");
const ids=["20261230T022735316Z-79557-eo9sb9","20261230T022801924Z-83127-pb5n62"];
const files=new Map<string,string>();
for(const id of ids){
 const lines=readFileSync(resolve(root,".cache/f/runs",id,"output.log"),"utf8").split("\n");
 const row=JSON.parse(lines.find(line=>line.startsWith('{"ok"'))!);
 for(const entry of row.result.rows)if(entry.base64)files.set(resolve(root,entry.path),Buffer.from(entry.base64,"base64").toString("utf8"));
}
const options:ts.CompilerOptions={noEmit:true,skipLibCheck:true,strict:true,target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,resolveJsonModule:true,jsx:ts.JsxEmit.ReactJSX};
const host=ts.createCompilerHost(options),read=host.readFile.bind(host),exists=host.fileExists.bind(host);
host.readFile=path=>files.get(resolve(path))??read(path);
host.fileExists=path=>files.has(resolve(path))||exists(path);
const directoryExists=host.directoryExists!.bind(host);
host.directoryExists=path=>[...files.keys()].some(file=>file.startsWith(resolve(path)+sep))||directoryExists(path);
const store="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store";
const consumers=["🗄️indexed-db/🟦️.ts","🗄️indexed-db/📥️records/🟦️.ts","📚️library/🟦️.ts"].map(path=>resolve(root,store,path));
const program=ts.createProgram([...files.keys()].filter(path=>path.endsWith(".ts")).concat(consumers),options,host);
const diagnostics=ts.getPreEmitDiagnostics(program).filter(d=>d.file&&(files.has(resolve(d.file.fileName))||consumers.includes(resolve(d.file.fileName))));
for(const d of diagnostics){const pos=d.file!.getLineAndCharacterOfPosition(d.start??0);console.log(`${d.file!.fileName.slice(root.length+1)}:${pos.line+1}:${pos.character+1} TS${d.code}: ${ts.flattenDiagnosticMessageText(d.messageText," ")}`)}
console.log(`candidate files ${files.size}; diagnostics ${diagnostics.length}`);
if(diagnostics.length)process.exitCode=1;
