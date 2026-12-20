import ts from "typescript";
import {Glob} from "bun";
import {existsSync,readFileSync,statSync} from "node:fs";
import {dirname,join,relative} from "node:path";

/** 🔎️ Lists relative imports of the repository tooling whose file or named export is missing. */
const root=process.cwd(),roots=["🧰️framework/🔨️modules/🏃️process","🧰️framework/🛍️products/🦑️repo/🔨️modules"];
type Facts={imports:{from:string;names:string[]}[];exports:Set<string>;stars:string[]};
const cache=new Map<string,Facts>();
const facts=(file:string):Facts=>{
 const known=cache.get(file);if(known)return known;
 const result:Facts={imports:[],exports:new Set(),stars:[]};cache.set(file,result);
 const source=ts.createSourceFile(file,readFileSync(file,"utf8"),ts.ScriptTarget.Latest,false);
 const bind=(name:ts.BindingName):void=>{if(ts.isIdentifier(name))result.exports.add(name.text);else for(const item of name.elements)if(!ts.isOmittedExpression(item))bind(item.name);};
 for(const node of source.statements){
  if(ts.isImportDeclaration(node)&&ts.isStringLiteral(node.moduleSpecifier)){const named=node.importClause?.namedBindings;result.imports.push({from:node.moduleSpecifier.text,names:named&&ts.isNamedImports(named)?named.elements.map(item=>(item.propertyName??item.name).text):[]});continue;}
  if(ts.isExportDeclaration(node)){
   const from=node.moduleSpecifier&&ts.isStringLiteral(node.moduleSpecifier)?node.moduleSpecifier.text:undefined;
   if(!node.exportClause){if(from){result.stars.push(from);result.imports.push({from,names:[]});}continue;}
   if(ts.isNamedExports(node.exportClause)){for(const item of node.exportClause.elements)result.exports.add(item.name.text);if(from)result.imports.push({from,names:node.exportClause.elements.map(item=>(item.propertyName??item.name).text)});}
   else result.exports.add(node.exportClause.name.text);
   continue;
  }
  if(!ts.canHaveModifiers(node)||!ts.getModifiers(node)?.some(item=>item.kind===ts.SyntaxKind.ExportKeyword))continue;
  if(ts.isVariableStatement(node))for(const item of node.declarationList.declarations)bind(item.name);
  else{const name=(node as ts.FunctionDeclaration).name;if(name)result.exports.add(name.text);}
 }
 return result;
};
const has=(file:string,name:string,seen=new Set<string>()):boolean=>{
 if(name==="default")return true;if(seen.has(file))return false;seen.add(file);
 const own=facts(file);if(own.exports.has(name))return true;
 return own.stars.some(star=>{if(!star.startsWith("."))return true;const next=join(dirname(file),star);return existsSync(next)&&has(next,name,seen);});
};
let files=0,faults=0;
for(const base of roots)for await(const path of new Glob("**/*.{ts,tsx}").scan({cwd:join(root,base),dot:true})){
 if(path.includes("node_modules")||path.endsWith(".d.ts"))continue;
 const file=join(root,base,path);let own:Facts;try{own=facts(file);}catch{continue;}files++;
 for(const item of own.imports){
  if(!item.from.startsWith("."))continue;
  const target=join(dirname(file),item.from);
  const age=(at:string)=>new Date(statSync(at).mtimeMs).toLocaleTimeString("de-CH");
  if(!existsSync(target)){if(/\.(ts|tsx|json)$/u.test(item.from)){faults++;console.log("MISSING-FILE",age(file),relative(root,file),"->",item.from);}continue;}
  if(!/\.tsx?$/u.test(target))continue;
  for(const name of item.names)if(!has(target,name)){faults++;console.log("MISSING-EXPORT",name,age(file),relative(root,file),"->",age(target),relative(root,target));}
 }
}
console.log("files",files,"faults",faults);
