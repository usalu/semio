/** 🔌️ The TypeScript parser behind `SourceFactsV1`.
 * @see ../🟦️.ts */
import * as ts from "typescript";
import type{SourceExportsV1,SourceFactsV1,SourceImportV1}from"../🟦️.ts";

const parse=(path:string,text:string)=>ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true,path.endsWith("x")?ts.ScriptKind.TSX:ts.ScriptKind.TS);
const exported=(node:ts.Node)=>ts.canHaveModifiers(node)&&(ts.getModifiers(node)??[]).some(modifier=>modifier.kind===ts.SyntaxKind.ExportKeyword);
const defaulted=(node:ts.Node)=>ts.canHaveModifiers(node)&&(ts.getModifiers(node)??[]).some(modifier=>modifier.kind===ts.SyntaxKind.DefaultKeyword);
const specifierOf=(node:ts.Expression|undefined)=>node!==undefined&&ts.isStringLiteralLike(node)?node.text:undefined;
/** 🎭️ Whether a loader turns the module into something else (a query such as `?raw`, or an import type other than JSON), so that the names taken from it are not its exports. */
const transformed=(specifier:string,attributes:ts.ImportAttributes|undefined)=>specifier.includes("?")||(attributes?.elements.some(attribute=>attribute.name.text==="type"&&specifierOf(attribute.value)!=="json")??false);

function imports(path:string,text:string):SourceImportV1[]{
 const rows:SourceImportV1[]=[];
 const visit=(node:ts.Node)=>{
  if(ts.isImportDeclaration(node)){
   const specifier=specifierOf(node.moduleSpecifier),clause=node.importClause,names:string[]=[];
   if(clause?.name)names.push("default");
   if(clause?.namedBindings&&ts.isNamedImports(clause.namedBindings))for(const element of clause.namedBindings.elements)names.push((element.propertyName??element.name).text);
   if(specifier!==undefined)rows.push({specifier,names:transformed(specifier,node.attributes)?[]:names});
  }else if(ts.isExportDeclaration(node)&&node.moduleSpecifier){
   const specifier=specifierOf(node.moduleSpecifier),names=node.exportClause&&ts.isNamedExports(node.exportClause)?node.exportClause.elements.map(element=>(element.propertyName??element.name).text):[];
   if(specifier!==undefined)rows.push({specifier,names:transformed(specifier,node.attributes)?[]:names});
  }else if(ts.isCallExpression(node)&&node.expression.kind===ts.SyntaxKind.ImportKeyword){
   const specifier=specifierOf(node.arguments[0]),awaited=node.parent,bound=ts.isAwaitExpression(awaited)?awaited.parent:undefined;
   const names=bound&&ts.isVariableDeclaration(bound)&&ts.isObjectBindingPattern(bound.name)?bound.name.elements.flatMap(element=>{const name=element.propertyName??element.name;return!element.dotDotDotToken&&ts.isIdentifier(name)?[name.text]:[];}):[];
   if(specifier!==undefined)rows.push({specifier,names:specifier.includes("?")?[]:names});
  }
  ts.forEachChild(node,visit);
 };
 visit(parse(path,text));
 return rows;
}

function exports_(path:string,text:string):SourceExportsV1{
 const names:string[]=[],stars:string[]=[];
 let open=!/\.tsx?$|\.mts$/u.test(path);
 const bound=(name:ts.BindingName)=>{if(ts.isIdentifier(name))names.push(name.text);else for(const element of name.elements)if(ts.isBindingElement(element))bound(element.name);};
 for(const node of parse(path,text).statements){
  if(ts.isExportDeclaration(node)){
   if(node.exportClause===undefined)stars.push(specifierOf(node.moduleSpecifier)??"");
   else if(ts.isNamedExports(node.exportClause))names.push(...node.exportClause.elements.map(element=>element.name.text));
   else names.push(node.exportClause.name.text);
  }else if(ts.isExportAssignment(node)){if(node.isExportEquals)open=true;else names.push("default");}
  else if(exported(node)){
   if(defaulted(node))names.push("default");
   else if(ts.isVariableStatement(node))for(const declaration of node.declarationList.declarations)bound(declaration.name);
   else if("name"in node&&node.name&&ts.isIdentifier(node.name as ts.Node))names.push((node.name as ts.Identifier).text);
   else open=true;
  }else if(ts.isModuleDeclaration(node))open=true;
 }
 return{names,stars,open};
}

/** 🏷️ The local names that the import declarations of a source bind. */
export function importedBindingsV1(path:string,text:string):string[]{
 const names:string[]=[];
 for(const node of ts.createSourceFile(path,text,ts.ScriptTarget.Latest,false).statements){
  if(!ts.isImportDeclaration(node)||!node.importClause)continue;
  const{name,namedBindings}=node.importClause;
  if(name)names.push(name.text);
  if(namedBindings)names.push(...(ts.isNamedImports(namedBindings)?namedBindings.elements.map(element=>element.name.text):[namedBindings.name.text]));
 }
 return names;
}

export const typescriptFactsV1:SourceFactsV1={imports,exports:exports_};
