/** 📦 Traverses the generated edition worker module graph. */
import {basename,resolve} from "node:path";

/** 🔎 Returns eagerly loaded and deferred JavaScript asset identities and lengths. */
export async function inspectIfcWorkerDependencies(root:string){
 const scan=new Bun.Transpiler({loader:"js"}),staticModules=new Set<string>(),dynamicModules=new Set<string>();
 async function visit(name:string){
  if(staticModules.has(name))return;
  staticModules.add(name);
  for(const entry of scan.scanImports(await Bun.file(resolve(root,name)).text())){
   if(!entry.path.startsWith("./")||!entry.path.endsWith(".js"))continue;
   if(entry.kind==="import-statement")await visit(basename(entry.path));
   else if(entry.kind==="dynamic-import")dynamicModules.add(basename(entry.path));
  }
 }
 await visit("edition-worker.js");
 const bytes=(files:Set<string>)=>[...files].reduce((sum,name)=>sum+Bun.file(resolve(root,name)).size,0);
 return {staticModules,dynamicModules,staticBytes:bytes(staticModules),dynamicBytes:bytes(dynamicModules)};
}
