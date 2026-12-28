import {lstatSync, readdirSync, rmdirSync} from "node:fs";
import {join} from "node:path";

/** 🧹️ Removes only empty unknown directory trees under the caller’s exclusive custody. */
export function removeUnknownEmptyDirectoriesV1(root:string, known:ReadonlySet<string>, guard:()=>void):void {
 const stat=lstatSync(root);
 if(!stat.isDirectory()||stat.isSymbolicLink()) throw Error("Actual compiler child root required");
 const visit=(path:string):void=>{
  const entry=lstatSync(path,{throwIfNoEntry:false});
  if(!entry||!entry.isDirectory()||entry.isSymbolicLink()) return;
  for(const name of readdirSync(path)) visit(join(path,name));
  if(readdirSync(path).length!==0) return;
  guard();
  try {rmdirSync(path);} catch(error) {
   const code=(error as NodeJS.ErrnoException).code;
   if(code!=="ENOENT"&&code!=="ENOTEMPTY"&&code!=="EEXIST") throw error;
  }
 };
 for(const name of readdirSync(root)) if(!known.has(name)) visit(join(root,name));
}
