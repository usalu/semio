/** 🕸️ Walks the literal import closure of entry files and lists every bare package specifier with its importer chain.
 * usage: bun self-heal-closure-walk.ts <root> <entry>... */
import{existsSync,readFileSync,statSync}from"node:fs";
import{builtinModules}from"node:module";
import{dirname,join,relative,resolve}from"node:path";
export type Edge={specifier:string;kind:"static"|"dynamic"};
export const scanEdgesV1=(path:string,source:string):Edge[]=>{
 const loader=/\.[cm]?tsx?$/u.test(path)?"ts":"js",scanner=new Bun.Transpiler({loader,target:"node"});
 const rows=/\.c(?:js|ts)$/u.test(path)?scanner.scanImports(source):scanner.scan(source).imports;
 return rows.map(row=>({specifier:row.path,kind:row.kind==="dynamic-import"?"dynamic":"static"}));
};
const builtin=(specifier:string)=>specifier.startsWith("node:")||specifier.startsWith("bun:")||builtinModules.includes(specifier)||builtinModules.includes(specifier.split("/")[0]!);
export const walkClosureV1=(root:string,entries:readonly string[],staticOnly=false)=>{
 const seen=new Set<string>(),packages=new Map<string,string[]>(),via=new Map<string,string>(),queue=[...entries];
 const chain=(file:string)=>{const out:string[]=[];for(let at:string|undefined=file;at&&out.length<6;at=via.get(at))out.push(relative(root,at));return out;};
 while(queue.length){
  const file=resolve(root,queue.pop()!);if(seen.has(file))continue;seen.add(file);
  if(!/\.[cm]?[jt]sx?$/u.test(file))continue;
  for(const edge of scanEdgesV1(file,readFileSync(file,"utf8").replace(/^#![^\r\n]*/u,""))){
   if(staticOnly&&edge.kind==="dynamic")continue;
   const specifier=edge.specifier;if(builtin(specifier))continue;
   if(specifier.startsWith(".")||specifier.startsWith("/")){const base=specifier.startsWith("/")?specifier:resolve(dirname(file),specifier),hit=[base,...[".ts",".mjs",".js",".json","/🟦️.ts"].map(x=>base+x)].find(x=>existsSync(x)&&statSync(x).isFile());if(hit&&!seen.has(hit)){via.set(hit,file);queue.push(hit);}continue;}
   if(/^[a-z][a-z0-9+.-]*:/iu.test(specifier))continue;
   const name=specifier.startsWith("@")?specifier.split("/").slice(0,2).join("/"):specifier.split("/")[0]!;
   if(!packages.has(name))packages.set(name,[specifier+" <- "+chain(file).join(" <- ")]);
  }
 }
 return{files:seen.size,packages:Object.fromEntries([...packages].sort(([a],[b])=>a<b?-1:1))};
};
if(import.meta.main){const[root,...entries]=process.argv.slice(2);for(const staticOnly of[true,false])console.log(staticOnly?"STATIC":"STATIC+DYNAMIC",JSON.stringify(walkClosureV1(root!,entries,staticOnly),null,1));}
