import{existsSync,readFileSync,statSync}from"node:fs";
import{dirname,join,relative,resolve}from"node:path";
import{closurePackageNameV1,closureLiteralSitesV1,closureSpecifierKindV1}from"../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts";
import{nxAuthorizerWorkspaceIndexV1,nxAuthorizerWorkspaceManifestsV1,resolveNxAuthorizerWorkspaceV1}from"../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/📦️workspace/🟦️.ts";
/** 🌱️ One bare import of an installed package that a module outside the workspace is asked for, with the importer chain that reaches it from an entry. */
export interface EagerInstalledImportV1{readonly package:string;readonly specifier:string;readonly importer:string;readonly chain:readonly string[]}
/** 🌱️ The files an entry set loads eagerly and every installed-package import among them. */
export interface EagerClosureV1{readonly files:readonly string[];readonly installed:readonly EagerInstalledImportV1[]}
/** 🌱️ Walks the eager import closure (static imports and requires; a literal `import()` is lazy and stays out) from entries by source text alone, without any installed package: a bare specifier that is no workspace member is an installed-package import. With `lazy` the literal dynamic imports are followed too, which is the closure a capture takes.
 * @see ../../📥️source/🔏️closure/🟦️.ts the capture that follows lazy edges as well */
export function eagerClosureV1(root:string,entries:readonly string[],options:Readonly<{lazy?:boolean}>={}):EagerClosureV1{
 const base=resolve(root),read=(path:string)=>new Uint8Array(readFileSync(join(base,path))),manifests=new Map<string,Uint8Array>([["package.json",read("package.json")]]);
 for(const manifest of nxAuthorizerWorkspaceManifestsV1(manifests.get("package.json")!))if(existsSync(join(base,manifest)))manifests.set(manifest,read(manifest));
 const index=nxAuthorizerWorkspaceIndexV1(manifests),seen=new Set<string>(),via=new Map<string,string>(),installed=new Map<string,EagerInstalledImportV1>(),queue=entries.map(entry=>entry.replaceAll("\\","/"));
 const chain=(path:string)=>{const out:string[]=[];for(let at:string|undefined=path;at!==undefined&&out.length<64;at=via.get(at))out.push(at);return out.reverse();};
 const enqueue=(path:string,from:string)=>{if(!seen.has(path)&&existsSync(join(base,path))&&statSync(join(base,path)).isFile()){if(!via.has(path))via.set(path,from);queue.push(path);}};
 while(queue.length){
  const path=queue.pop()!;if(seen.has(path))continue;seen.add(path);
  if(!/\.[cm]?[jt]sx?$/u.test(path))continue;
  for(const site of closureLiteralSitesV1(path,readFileSync(join(base,path),"utf8").replace(/^#![^\r\n]*/u,""))){
   if(site.kind==="dynamic"&&options.lazy!==true)continue;
   const kind=closureSpecifierKindV1(site.specifier);
   if(kind==="relative"){enqueue(relative(base,resolve(dirname(join(base,path)),site.specifier)).replaceAll("\\","/"),path);continue;}
   if(kind!=="package"||site.lenient)continue;
   let member:string|undefined;try{member=resolveNxAuthorizerWorkspaceV1(index,site.specifier);}catch{member=index.has(closurePackageNameV1(site.specifier))?"":undefined;}
   if(member===undefined){const name=closurePackageNameV1(site.specifier);if(!installed.has(name+" "+path+" "+site.specifier))installed.set(name+" "+path+" "+site.specifier,{package:name,specifier:site.specifier,importer:path,chain:chain(path)});}
   else if(member)enqueue(member,path);
  }
 }
 return{files:[...seen].sort(),installed:[...installed.values()].sort((a,b)=>a.package<b.package?-1:a.package>b.package?1:a.importer<b.importer?-1:a.importer>b.importer?1:a.specifier<b.specifier?-1:1)};
}
