import {spawnSync} from "node:child_process";
import {existsSync, readFileSync, statSync} from "node:fs";
import {dirname, resolve, relative} from "node:path";
import ts from "typescript";
const [after, ...roots]=process.argv.slice(2);
const scan=spawnSync("rg",["--files","--glob","*.ts","--glob","*.tsx",...roots],{encoding:"utf8",maxBuffer:8*1024**2});
if(scan.status!==0)throw Error(scan.stderr||"Source enumeration failed");
const documents=new Map();
const load=file=>{
 if(!documents.has(file))documents.set(file,ts.createSourceFile(file,readFileSync(file,"utf8"),ts.ScriptTarget.Latest,true));
 return documents.get(file);
};
const provider=(file,specifier)=>{
 if(!specifier?.startsWith("."))return;
 const requested=resolve(dirname(file),specifier);
 return [requested,requested+".ts",requested+".tsx",resolve(requested,"index.ts")]
 .find(path=>/\.(?:tsx?|mts|cts|mjs|js)$/.test(path)&&existsSync(path)&&statSync(path).isFile());
};
const declaredNames=name=>ts.isIdentifier(name)?[name.text]:name.elements.flatMap(element=>ts.isBindingElement(element)?declaredNames(element.name):[]);
const exportsName=(file,name,visited=new Set())=>{
 if(visited.has(file))return false;
 visited.add(file);
 for(const statement of load(file).statements){
  if(ts.isExportDeclaration(statement)){
   if(statement.exportClause&&ts.isNamedExports(statement.exportClause)&&statement.exportClause.elements.some(element=>element.name.text===name))return true;
   if(statement.exportClause&&ts.isNamespaceExport(statement.exportClause)&&statement.exportClause.name.text===name)return true;
   if(!statement.exportClause&&statement.moduleSpecifier&&ts.isStringLiteral(statement.moduleSpecifier)){
    const target=provider(file,statement.moduleSpecifier.text);
    if(target&&exportsName(target,name,visited))return true;
   }
  }
  if(!(ts.canHaveModifiers(statement)&&ts.getModifiers(statement)?.some(modifier=>modifier.kind===ts.SyntaxKind.ExportKeyword)))continue;
  if(ts.isVariableStatement(statement)&&statement.declarationList.declarations.some(declaration=>declaredNames(declaration.name).includes(name)))return true;
  if("name" in statement&&statement.name&&ts.isIdentifier(statement.name)&&statement.name.text===name)return true;
 }
 return false;
};
const sources=scan.stdout.split("\n").filter(Boolean).filter(file=>!/(?:^|\/)(?:🧪[^/]*|test|tests)(?:\/|$)|\.(?:spec|test)\.tsx?$/.test(file)).map(file=>resolve(file)).filter(file=>existsSync(file)&&statSync(file).mtimeMs>=Number(after));
let checked=0;
for(const file of sources){
 const tree=load(file);
 for(const statement of tree.statements){
  if(!ts.isImportDeclaration(statement)||!ts.isStringLiteral(statement.moduleSpecifier))continue;
  const clause=statement.importClause;
  if(!clause||clause.isTypeOnly||!clause.namedBindings||!ts.isNamedImports(clause.namedBindings))continue;
  const target=provider(file,statement.moduleSpecifier.text);
  if(!target)continue;
  for(const item of clause.namedBindings.elements){
   if(item.isTypeOnly)continue;
   const name=item.propertyName?.text??item.name.text;
   checked++;
   if(!exportsName(target,name)){
    const line=tree.getLineAndCharacterOfPosition(item.getStart(tree)).line+1;
    console.log(JSON.stringify({name,consumer:relative(process.cwd(),file),line,provider:relative(process.cwd(),target)}));
   }
  }
 }
}
console.log(JSON.stringify({sources:sources.length,checked,parsed:documents.size}));
