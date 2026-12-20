import {dirname,join,sep} from "node:path";
import ts from "typescript";

const assetFolders=new Set(["🧬️schema","📖️texts"]);

/** 🔒️ One access into an imported JSON file that runs while the module loads: the reader, the JSON file and the text of the access. */
export type EagerReadV1=Readonly<{reader:string;json:string;access:string}>;

const posix=(path:string):string=>path.split(sep).join("/");
const ownerOf=(json:string):string=>{const folder=dirname(json);return assetFolders.has(folder.split("/").pop()!)?dirname(folder):folder;};
const kindOf=(path:string):ts.ScriptKind=>path.endsWith(".ts")?ts.ScriptKind.TS:ts.ScriptKind.JS;

/** 🔒️ Every access `binding.…` into an imported JSON file that is evaluated at import time in `text` (`path` relative to `root`): function and method bodies, parameter defaults, instance members and type positions run later or never, so they are skipped; a reader inside the folder that owns the JSON file is not a cross-module read. */
export function eagerCrossModuleReadsV1(path:string,text:string):EagerReadV1[]{
 const source=ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true,kindOf(path)),bindings=new Map<string,string>(),found:EagerReadV1[]=[];
 for(const statement of source.statements){
  if(!ts.isImportDeclaration(statement)||!ts.isStringLiteral(statement.moduleSpecifier)||!statement.moduleSpecifier.text.endsWith(".json")||!statement.moduleSpecifier.text.startsWith("."))continue;
  const clause=statement.importClause,json=posix(join(dirname(path),statement.moduleSpecifier.text));
  if(clause?.name!==undefined)bindings.set(clause.name.text,json);
  const named=clause?.namedBindings;
  if(named!==undefined&&ts.isNamespaceImport(named))bindings.set(named.name.text,json);
 }
 if(bindings.size===0)return found;
 const visit=(node:ts.Node):void=>{
  if(ts.isTypeNode(node)||ts.isImportDeclaration(node)||ts.isFunctionLike(node)&&!ts.isClassStaticBlockDeclaration(node))return;
  if(ts.isClassLike(node)){for(const member of node.members)if(ts.isClassStaticBlockDeclaration(member)||ts.isPropertyDeclaration(member)&&member.modifiers?.some(modifier=>modifier.kind===ts.SyntaxKind.StaticKeyword)===true)ts.forEachChild(member,visit);return;}
  if((ts.isPropertyAccessExpression(node)||ts.isElementAccessExpression(node))&&!ts.isPropertyAccessExpression(node.parent)&&!ts.isElementAccessExpression(node.parent)||ts.isPropertyAccessExpression(node)&&!(ts.isPropertyAccessExpression(node.parent)&&node.parent.expression===node)&&!(ts.isElementAccessExpression(node.parent)&&node.parent.expression===node)){
   let root:ts.Expression=node;while(ts.isPropertyAccessExpression(root)||ts.isElementAccessExpression(root))root=root.expression;
   if(ts.isIdentifier(root)&&bindings.has(root.text)){const json=bindings.get(root.text)!;if(!posix(path).startsWith(`${ownerOf(json)}/`)&&!json.startsWith(`${dirname(posix(path))}/`))found.push({reader:posix(path),json,access:node.getText(source)});return;}
  }
  ts.forEachChild(node,visit);
 };
 ts.forEachChild(source,visit);
 return found;
}
