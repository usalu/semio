/** 🔎️ Names that the given sources (the `files` of a tsconfig) import from a relative module, statically or by `await import()`, and that the module does not export. Parses only, so it needs no type check slot. Usage: bun <this file> <tsconfig.json> */
import {existsSync,readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import ts from "typescript";
const files:string[]=JSON.parse(readFileSync(process.argv[2]!,"utf8")).files,parsed=new Map<string,ts.SourceFile>();
const parse=(path:string)=>parsed.get(path)??parsed.set(path,ts.createSourceFile(path,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true)).get(path)!;
const exports=new Map<string,Set<string>|null>();
const exported=(path:string):Set<string>|null=>{
 if(exports.has(path))return exports.get(path)!;
 const names=new Set<string>();exports.set(path,names);
 const bind=(name:ts.BindingName):void=>{if(ts.isIdentifier(name))names.add(name.text);else for(const one of name.elements)if(!ts.isOmittedExpression(one))bind(one.name);};
 for(const node of parse(path).statements){
  if(ts.isExportDeclaration(node)){
   if(node.exportClause&&ts.isNamedExports(node.exportClause))for(const one of node.exportClause.elements)names.add(one.name.text);
   else if(node.exportClause)names.add(node.exportClause.name.text);
   else{const target=join(dirname(path),(node.moduleSpecifier as ts.StringLiteral).text),inner=existsSync(target)?exported(target):null;if(inner)for(const one of inner)names.add(one);else{exports.set(path,null);return null;}}
  }else if(ts.canHaveModifiers(node)&&ts.getModifiers(node)?.some(one=>one.kind===ts.SyntaxKind.ExportKeyword)){
   if(ts.isVariableStatement(node))for(const one of node.declarationList.declarations)bind(one.name);
   else{const name=(node as ts.DeclarationStatement).name;if(name)names.add((name as ts.Identifier).text);if(ts.getModifiers(node)?.some(one=>one.kind===ts.SyntaxKind.DefaultKeyword))names.add("default");}
  }else if(ts.isExportAssignment(node))names.add("default");
 }
 return names;
};
const missing:string[]=[];let checked=0;
for(const file of files){
 const need=(specifier:string,name:string)=>{
  if(!specifier.startsWith(".")||!/\.(ts|tsx)$/u.test(specifier))return;
  const target=join(dirname(file),specifier);
  if(!existsSync(target)){missing.push(`${file}: module ${specifier} does not exist`);return;}
  const names=exported(target);checked++;if(names&&!names.has(name))missing.push(`${file}: ${name} is not exported by ${specifier}`);
 };
 const visit=(node:ts.Node):void=>{
  if(ts.isImportDeclaration(node)&&node.importClause?.namedBindings&&ts.isNamedImports(node.importClause.namedBindings))for(const one of node.importClause.namedBindings.elements)need((node.moduleSpecifier as ts.StringLiteral).text,(one.propertyName??one.name).text);
  if(ts.isCallExpression(node)&&node.expression.kind===ts.SyntaxKind.ImportKeyword&&node.arguments[0]&&ts.isStringLiteral(node.arguments[0])){
   let at:ts.Node=node.parent;while(ts.isAwaitExpression(at)||ts.isParenthesizedExpression(at))at=at.parent;
   const specifier=node.arguments[0].text;
   if(ts.isPropertyAccessExpression(at))need(specifier,at.name.text);
   else if(ts.isVariableDeclaration(at)&&ts.isObjectBindingPattern(at.name))for(const one of at.name.elements)need(specifier,(one.propertyName??one.name).getText());
  }
  ts.forEachChild(node,visit);
 };
 visit(parse(file));
}
console.log(JSON.stringify({files:files.length,checked,missing:missing.map(row=>row.replace(process.cwd()+"/",""))},null,1));
