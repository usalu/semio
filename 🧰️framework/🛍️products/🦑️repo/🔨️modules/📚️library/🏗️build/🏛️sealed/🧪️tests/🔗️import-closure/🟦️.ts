/** 🔗️ Contract: every named import of every module of the sealed tree (code and tests) resolves to an export of its target, transitively through `export *` and `export {x} from`. A stale overwrite (an older copy of a file winning last-writer-wins) or a half-landed refactor removes exports without touching their importers; the first command that loads the importer then dies at link time with `Export named X not found`, and the sealed tree is how every `repo` command and every worker stage starts. This test fails fast with the missing `importer -> export (target)` pairs. It is an independent walk of the live tree with the TypeScript compiler, next to the snapshot proof of the promotion.
 * @see ../🔭️named-exports/🟦️.ts the same proof on a snapshot, ../../📤️promotion/🟦️.ts `missingExportRowsOfSnapshotV1` */
import{expect,test}from"bun:test";
import ts from"typescript";
import{existsSync,readFileSync,readdirSync,statSync}from"node:fs";
import{dirname,join,resolve}from"node:path";

const root=resolve(import.meta.dir,"../.."),fixtures=join(import.meta.dir,"🧫️fixtures","📁️some"),extensions=new Set([".ts",".mts",".mjs",".js"]);

function sourcesOf(directory:string,skip=true):string[]{
 const found:string[]=[];
 for(const name of readdirSync(directory)){
  const path=join(directory,name),status=statSync(path);
  if(status.isDirectory()){if(name!=="node_modules"&&name!==".cache"&&!(skip&&path===fixtures))found.push(...sourcesOf(path,skip));}
  else if(extensions.has(name.slice(name.lastIndexOf("."))))found.push(path);
 }
 return found;
}

const parsed=new Map<string,ts.SourceFile|undefined>(),exported=new Map<string,Set<string>|"open">();
const parse=(path:string)=>{
 if(!parsed.has(path))parsed.set(path,existsSync(path)?ts.createSourceFile(path,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true):undefined);
 return parsed.get(path);
};
const hasModifier=(statement:ts.Statement,kind:ts.SyntaxKind)=>ts.canHaveModifiers(statement)&&(ts.getModifiers(statement)??[]).some(modifier=>modifier.kind===kind);

function exportsOf(path:string,seen=new Set<string>()):Set<string>|"open"{
  const known=exported.get(path);if(known)return known;
  if(seen.has(path))return new Set();
  seen.add(path);
  const source=parse(path);if(!source)return new Set();
  const names=new Set<string>();let open=false;
  for(const statement of source.statements){
   if(hasModifier(statement,ts.SyntaxKind.ExportKeyword)){
    if(hasModifier(statement,ts.SyntaxKind.DefaultKeyword))names.add("default");
    else if(ts.isVariableStatement(statement)){for(const declaration of statement.declarationList.declarations)collect(declaration.name,names);}
    else if((ts.isFunctionDeclaration(statement)||ts.isClassDeclaration(statement)||ts.isEnumDeclaration(statement)||ts.isInterfaceDeclaration(statement)||ts.isTypeAliasDeclaration(statement)||ts.isModuleDeclaration(statement))&&statement.name&&ts.isIdentifier(statement.name))names.add(statement.name.text);
   }
   if(ts.isExportAssignment(statement))names.add("default");
   if(ts.isExportDeclaration(statement)){
    const target=statement.moduleSpecifier&&ts.isStringLiteral(statement.moduleSpecifier)?targetOf(path,statement.moduleSpecifier.text):undefined;
    if(statement.exportClause&&ts.isNamedExports(statement.exportClause)){for(const element of statement.exportClause.elements)names.add(element.name.text);}
    else if(statement.exportClause&&ts.isNamespaceExport(statement.exportClause))names.add(statement.exportClause.name.text);
    else if(target===undefined)open=true;
    else{const inner=exportsOf(target,seen);if(inner==="open")open=true;else for(const name of inner)if(name!=="default")names.add(name);}
   }
  }
  const result=open?"open":names;
  if(seen.size===1||result==="open")exported.set(path,result);
  return result;
}
function collect(name:ts.BindingName,into:Set<string>){
 if(ts.isIdentifier(name))into.add(name.text);
 else for(const element of name.elements)if(ts.isBindingElement(element))collect(element.name,into);
}
function targetOf(from:string,specifier:string):string|undefined{
 if(!specifier.startsWith("."))return undefined;
 const path=resolve(dirname(from),specifier);
 return existsSync(path)&&statSync(path).isFile()?path:undefined;
}

function declaredIn(path:string):Set<string>{
 const names=new Set<string>(),source=parse(path);
 for(const statement of source?.statements??[]){
  if(ts.isVariableStatement(statement)){for(const declaration of statement.declarationList.declarations)collect(declaration.name,names);}
  else if((ts.isFunctionDeclaration(statement)||ts.isClassDeclaration(statement)||ts.isEnumDeclaration(statement))&&statement.name)names.add(statement.name.text);
 }
 return names;
}
function extractedPairs(path:string,source:ts.SourceFile,directory:string):string[]{
 const missing:string[]=[],shown=path.slice(directory.length+1);
 const visit=(node:ts.Node):void=>{
  if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&/^loadProductFunctions(Sync)?V1$/u.test(node.expression.text)&&node.arguments.length>=2){
   const [url,names]=node.arguments,specifier=url&&ts.isNewExpression(url)&&url.arguments?.[0]&&ts.isStringLiteral(url.arguments[0])?url.arguments[0].text:undefined;
   const target=specifier===undefined?undefined:targetOf(path,specifier);
   if(specifier!==undefined&&names&&ts.isArrayLiteralExpression(names)){
    if(target===undefined)missing.push(shown+" -> "+specifier+" (module missing)");
    else{const declared=declaredIn(target);for(const name of names.elements)if(ts.isStringLiteral(name)&&!declared.has(name.text))missing.push(shown+" -> "+name.text+" ("+target.slice(directory.length+1)+")");}
   }
  }
  ts.forEachChild(node,visit);
 };
 visit(source);
 return missing;
}

export function missingImportPairsV1(directory:string,skip=true):string[]{
 const missing:string[]=[];
 for(const path of sourcesOf(directory,skip)){
  const source=parse(path)!;
  missing.push(...extractedPairs(path,source,directory));
  for(const statement of source.statements){
   if(!ts.isImportDeclaration(statement)||!ts.isStringLiteral(statement.moduleSpecifier))continue;
   const specifier=statement.moduleSpecifier.text;
   if(!specifier.startsWith("."))continue;
   const clause=statement.importClause;
   if(!clause||clause.isTypeOnly)continue;
   const target=targetOf(path,specifier),shown=path.slice(directory.length+1);
   if(!target){missing.push(shown+" -> "+specifier+" (module missing)");continue;}
   if(!extensions.has(target.slice(target.lastIndexOf("."))))continue;
   const table=exportsOf(target);if(table==="open")continue;
   const wanted=[...(clause.name?["default"]:[]),...(clause.namedBindings&&ts.isNamedImports(clause.namedBindings)?clause.namedBindings.elements.filter(element=>!element.isTypeOnly).map(element=>(element.propertyName??element.name).text):[])];
   for(const name of wanted)if(!table.has(name))missing.push(shown+" -> "+name+" ("+target.slice(directory.length+1)+")");
  }
 }
 return missing.sort();
}

test("every named import of the sealed tree resolves to an export of its target",()=>{
 expect(missingImportPairsV1(root)).toEqual([]);
});

test("the proof names importer, export and target for a cut-short module",()=>{
 expect(existsSync(fixtures)).toBe(true);
 expect(missingImportPairsV1(fixtures,false)).toEqual(["main.ts -> gone (lib.ts)"]);
});
