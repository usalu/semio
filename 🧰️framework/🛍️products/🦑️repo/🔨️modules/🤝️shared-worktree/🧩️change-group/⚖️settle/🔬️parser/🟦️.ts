/** 🔬️ The definitions of a text: TypeScript and JavaScript by the TypeScript parser, Rust by its braces and keywords, JSON by its keys, TOML by its parser.
 * @see ../🟦️.ts `SettleDefinitionsV1` */
import * as ts from "typescript";
import type {SettleDefinitionsV1} from "../🟦️.ts";

function scriptV1(path:string,text:string):string[]|undefined{
 const source=ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true,path.endsWith("x")?ts.ScriptKind.TSX:ts.ScriptKind.TS);
 if((source as unknown as {parseDiagnostics:readonly unknown[]}).parseDiagnostics.length>0)return undefined;
 const found:string[]=[];
 const visit=(node:ts.Node,scope:string):void=>{
  const declares=ts.isFunctionDeclaration(node)||ts.isMethodDeclaration(node)?node.body!==undefined:ts.isClassDeclaration(node)||ts.isInterfaceDeclaration(node)||ts.isTypeAliasDeclaration(node)||ts.isEnumDeclaration(node)||ts.isVariableDeclaration(node)||ts.isPropertyDeclaration(node)||ts.isPropertyAssignment(node)||ts.isImportSpecifier(node);
  const name=(node as ts.NamedDeclaration).name,own=declares&&name!==undefined&&(ts.isIdentifier(name)||ts.isStringLiteral(name))?`${scope}/${name.text}`:undefined;
  if(own!==undefined)found.push(own);
  ts.forEachChild(node,child=>visit(child,own??(ts.isBlock(node)||ts.isObjectLiteralExpression(node)?`${scope}/${node.pos}`:scope)));
 };
 visit(source,"");
 return found.map(name=>name.replace(/\/\d+(?=\/)/gu,"/{}"));
}

function rustV1(text:string):string[]|undefined{
 const code=text.replace(/\/\/[^\n]*|\/\*[\s\S]*?\*\/|r(#*)"[\s\S]*?"\1|b?"(?:[^"\\]|\\[\s\S])*"|'(?:[^'\\\n]|\\[^\n]+?)'/gu,'""'),found:string[]=[],scopes:string[]=[],open:string[]=[];
 let header="";
 for(const token of code.match(/[{}()[\]]|;|[^{}()[\];]+/gu)??[]){
  if(token==="{"||token==="("||token==="["){open.push(token);if(token==="{"){scopes.push(header.trim().replace(/\s+/gu," "));header="";}else header+=token;}
  else if(token==="}"||token===")"||token==="]"){if(open.pop()!==({"}":"{",")":"(","]":"["} as const)[token])return undefined;if(token==="}"){scopes.pop();header="";}else header+=token;}
  else if(token===";")header="";
  else{for(const match of token.matchAll(/\b(?:fn|struct|enum|trait|type|const|static|mod|union|macro_rules!)\s+(\w+)/gu))found.push(`${scopes.join("/")}/${match[1]}`);header+=token;}
 }
 return open.length===0?found:undefined;
}

function jsonV1(text:string):string[]|undefined{
 try{JSON.parse(text);}catch{return undefined;}
 const found:string[]=[],stack:string[]=[];
 let key="";
 for(const match of text.matchAll(/("(?:[^"\\]|\\.)*")(\s*:)?|[{}[\]]/gu)){
  if(match[1]!==undefined){if(match[2]!==undefined){key=JSON.parse(match[1]) as string;found.push(`${stack.join("/")}/${key}`);}}
  else if(match[0]==="{"||match[0]==="["){stack.push(`${key}${match.index}`);key="";}
  else stack.pop();
 }
 return found;
}

export const settleDefinitionsV1:SettleDefinitionsV1=(path,text)=>{
 if(/\.(?:ts|tsx|mts|cts|js|mjs|jsx)$/u.test(path))return scriptV1(path,text);
 if(path.endsWith(".rs"))return rustV1(text);
 if(path.endsWith(".json"))return jsonV1(text);
 if(path.endsWith(".toml")){try{Bun.TOML.parse(text);return [];}catch{return undefined;}}
 return path.endsWith(".md")?[]:null;
};
