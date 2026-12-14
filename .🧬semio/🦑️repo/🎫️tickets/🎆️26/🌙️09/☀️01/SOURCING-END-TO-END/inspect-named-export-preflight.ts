import ts from "typescript";
import {readFileSync,realpathSync} from "node:fs";
import {dirname,join,relative} from "node:path";
const root=process.cwd(),os=join(root,"🧰️framework/🛍️products/💻️os/🔨️modules"),activation=join(os,"🧑‍💻dev/♻️activation"),plugin=join(os,"🔌️plugin");
const seeds=[join(import.meta.dir,"await-managed-sourcing.ts"),...["🟦️.ts","🔍️freshness/🟦️.ts","🔖️identity/🟦️.ts","🪪️instance/🟦️.ts"].map(x=>join(activation,x)),...["📇️registry/📦️deployment/🟦️.ts","📇️registry/📖️catalog-view/🟦️.ts"].map(x=>join(plugin,x)),join(os,"🏃️run/🏗️bootstrap/🟦️.ts"),join(root,"🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts"),join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts")];
const modules=new Map(),unresolved=new Set(),pending=[...seeds];
const eligible=f=>f.startsWith(root+"/")&&!f.includes("/node_modules/")&&/\.[cm]?[jt]sx?$/.test(f);
for(const seed of process.argv.slice(2)){const file=realpathSync(seed);if(!eligible(file))throw Error("First-party runtime source required: "+seed);pending.push(file);}
function resolve(from,spec){try{const f=realpathSync(Bun.resolveSync(spec,dirname(from)));return eligible(f)?f:undefined}catch{if(spec.startsWith(".")||spec.startsWith("@semio-tech/"))unresolved.add(relative(root,from)+" -> "+spec);return undefined}}
function names(binding,out){if(ts.isIdentifier(binding))out.push(binding.text);else for(const e of binding.elements||[])if(e.name)names(e.name,out)}
while(pending.length){const file=pending.pop();if(modules.has(file))continue;let source;try{source=readFileSync(file,"utf8")}catch{continue}const ast=ts.createSourceFile(file,source,ts.ScriptTarget.Latest,true,/tsx$/.test(file)?ts.ScriptKind.TSX:ts.ScriptKind.TS);
 const row={own:new Set(),locals:new Set(),named:new Map(),stars:[],imports:new Map(),checks:[]};modules.set(file,row);
 function edge(spec){const f=resolve(file,spec);if(f&&!modules.has(f))pending.push(f);return f}
 for(const n of ast.statements){
  if(ts.isImportDeclaration(n)&&ts.isStringLiteral(n.moduleSpecifier)){if(n.importClause?.isTypeOnly)continue;const dest=edge(n.moduleSpecifier.text),bindings=n.importClause?.namedBindings;if(dest&&bindings&&ts.isNamedImports(bindings))for(const e of bindings.elements)if(!e.isTypeOnly)row.imports.set(e.name.text,{dest,name:(e.propertyName||e.name).text});}
  if(ts.isExportDeclaration(n)&&!n.isTypeOnly){const dest=n.moduleSpecifier&&ts.isStringLiteral(n.moduleSpecifier)?edge(n.moduleSpecifier.text):undefined;if(!n.exportClause&&dest)row.stars.push(dest);else if(n.exportClause&&ts.isNamedExports(n.exportClause))for(const e of n.exportClause.elements){if(e.isTypeOnly)continue;const name=(e.propertyName||e.name).text,out=e.name.text;if(dest){row.named.set(out,{dest,name});row.checks.push({dest,name,line:ast.getLineAndCharacterOfPosition(e.getStart()).line+1});}else if(n.moduleSpecifier)row.own.add(out);else row.named.set(out,{local:name});}else if(n.exportClause&&ts.isNamespaceExport(n.exportClause))row.own.add(n.exportClause.name.text);}
  const mods=ts.canHaveModifiers(n)?ts.getModifiers(n)||[]:[],exported=mods.some(m=>m.kind===ts.SyntaxKind.ExportKeyword),def=mods.some(m=>m.kind===ts.SyntaxKind.DefaultKeyword);
  if(ts.isFunctionDeclaration(n)||ts.isClassDeclaration(n)||ts.isEnumDeclaration(n)){if(n.name){row.locals.add(n.name.text);if(exported)row.own.add(n.name.text)}if(exported&&def)row.own.add("default")}
  if(ts.isVariableStatement(n))for(const d of n.declarationList.declarations){let a=[];names(d.name,a);for(const x of a){row.locals.add(x);if(exported)row.own.add(x)}}
  if(ts.isExportAssignment(n))row.own.add("default");
 }
 const emitted=ts.createSourceFile(file,ts.transpileModule(source,{compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ESNext}}).outputText,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
 for(const n of emitted.statements)if(ts.isImportDeclaration(n)&&ts.isStringLiteral(n.moduleSpecifier)){const dest=resolve(file,n.moduleSpecifier.text),binding=n.importClause?.namedBindings;if(dest&&binding&&ts.isNamedImports(binding))for(const e of binding.elements)row.checks.push({dest,name:(e.propertyName||e.name).text,line:0,kind:'runtime import'});}
}
function exported(file,name,seen=new Set()){const key=file+"\0"+name;if(seen.has(key))return false;seen=new Set(seen);seen.add(key);const r=modules.get(file);if(!r)return undefined;if(r.own.has(name))return true;const n=r.named.get(name);if(n){if(n.dest)return exported(n.dest,n.name,seen);if(r.locals.has(n.local))return true;const imp=r.imports.get(n.local);return imp?exported(imp.dest,imp.name,seen):false}if(name==="default")return false;let unknown=false;for(const s of r.stars){let v=exported(s,name,seen);if(v===true)return true;if(v===undefined)unknown=true}return unknown?undefined:false}
const candidates=[];for(const[file,r]of modules)for(const c of r.checks)if(exported(c.dest,c.name)===false)candidates.push({file:relative(root,file),line:c.line,name:c.name,target:relative(root,c.dest)});
console.log(JSON.stringify({files:modules.size,unresolved:[...unresolved],candidates},null,2));
