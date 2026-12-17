/** 🔎️ Replays the sealed named-export check for specific live TypeScript importers. */
import {readFileSync} from "node:fs";
import {posix,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.cwd();
const {missingExportRowsOfSnapshotV1}=await import(pathToFileURL(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts")).href);
const paths=process.argv.slice(2);
const scanner=new Bun.Transpiler({loader:"ts"});
const files=new Map<string,{path:string;base64:string}>();
function read(path:string):string|null{
 try{
  const bytes=readFileSync(resolve(root,path));
  files.set(path,{path,base64:bytes.toString("base64")});
  return bytes.toString("utf8");
 }catch{return null;}
}
for(const path of paths){
 const source=read(path);
 if(source===null)throw new Error(`Missing requested importer ${path}`);
 for(const imported of scanner.scanImports(source)){
  if(imported.path.startsWith("./")||imported.path.startsWith("../")){
   const target=posix.normalize(posix.join(posix.dirname(path),imported.path));
   if(!files.has(target))read(target);
  }
 }
}
const rows=missingExportRowsOfSnapshotV1([...files.values()],undefined,paths.map(path=>({path})));
console.log(JSON.stringify({checked:paths.length,rows},null,2));
process.exitCode=Number(rows.length>0);
