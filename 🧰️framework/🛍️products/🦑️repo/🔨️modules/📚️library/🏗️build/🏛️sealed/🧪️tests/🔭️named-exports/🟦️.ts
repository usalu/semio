/** 🔭️ Contract: a snapshot whose relative named import names an export the target of the snapshot does not have is refused before it is promoted. A file that was cut short (an editor's truncation, a half-written save) still parses and its import paths still resolve, so the syntax and path proofs pass and the boot check, which loads only the modules the entry evaluates, may never meet it; the first command that does fails at link time with `Export named X not found`. The check is compared with the TypeScript compiler (an independent parser of the same files).
 * @see ../../📤️promotion/🟦️.ts `missingExportRowsOfSnapshotV1` */
import{expect,test}from"bun:test";
import ts from"typescript";
import{affectedFilesOfSnapshotV1,missingExportRowsOfSnapshotV1,schemaRowsOfSnapshotV1}from"../../📤️promotion/🟦️.ts";
import onDemand from "./on-demand.json" with {type:"json"};
import policy from"../../🔣️.json"with{type:"json"};

const encode=(path:string,text:string)=>({path,base64:Buffer.from(text).toString("base64")});
const files=(rows:Record<string,string>)=>Object.entries(rows).map(([path,text])=>encode(path,text));

function oracle(rows:Record<string,string>):string[]{
 const found:string[]=[],exported=(text:string)=>{
  const source=ts.createSourceFile("x.ts",text,ts.ScriptTarget.Latest,true),names=new Set<string>();let star=false;
  for(const statement of source.statements){
   const modifiers=ts.canHaveModifiers(statement)?ts.getModifiers(statement)??[]:[],isExport=modifiers.some(modifier=>modifier.kind===ts.SyntaxKind.ExportKeyword),isDefault=modifiers.some(modifier=>modifier.kind===ts.SyntaxKind.DefaultKeyword);
   if(isExport&&!isDefault){if(ts.isVariableStatement(statement))for(const declaration of statement.declarationList.declarations){if(ts.isIdentifier(declaration.name))names.add(declaration.name.text);}else if((ts.isFunctionDeclaration(statement)||ts.isClassDeclaration(statement)||ts.isEnumDeclaration(statement))&&statement.name)names.add(statement.name.text);else if(ts.isInterfaceDeclaration(statement)||ts.isTypeAliasDeclaration(statement))names.add(statement.name.text);}
   if(ts.isExportDeclaration(statement)){if(statement.exportClause&&ts.isNamedExports(statement.exportClause))for(const element of statement.exportClause.elements)names.add(element.name.text);else if(!statement.exportClause||ts.isNamespaceExport(statement.exportClause)){if(!statement.exportClause)star=true;else names.add(statement.exportClause.name.text);}}
  }
  return{names,star};
 };
 for(const[path,text]of Object.entries(rows)){
  const source=ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true);
  for(const statement of source.statements){
   if(!ts.isImportDeclaration(statement)||!ts.isStringLiteral(statement.moduleSpecifier)||!statement.moduleSpecifier.text.startsWith("."))continue;
   const clause=statement.importClause;if(!clause||clause.isTypeOnly||!clause.namedBindings||!ts.isNamedImports(clause.namedBindings))continue;
   const target=path.split("/").slice(0,-1).concat(statement.moduleSpecifier.text.split("/")).reduce<string[]>((parts,part)=>{if(part==="."||part==="")return parts;if(part==="..")parts.pop();else parts.push(part);return parts;},[]).join("/");
   if(rows[target]===undefined)continue;
   const table=exported(rows[target]!);if(table.star)continue;
   for(const element of clause.namedBindings.elements){if(element.isTypeOnly)continue;const name=(element.propertyName??element.name).text;if(!table.names.has(name))found.push(path+" "+name);}
  }
 }
 return found.sort();
}
const ours=(rows:Record<string,string>)=>missingExportRowsOfSnapshotV1(files(rows),policy as never).map(row=>row.path+" "+/\{name\}|`([^`]+)`/u.exec(row.message)?.[1]).sort();

const corpus:Record<string,Record<string,string>>={
 "everything exists":{"a/main.ts":'import{one,two as deux}from"./lib.ts";import three from"./lib.ts";export const x=one+deux;',"a/lib.ts":"export const one=1;export function two(){return 2;}export default 3;"},
 "a cut-short target":{"a/main.ts":'import{one,two}from"./lib.ts";export const x=one+two;',"a/lib.ts":"export const one=1;"},
 "an empty target":{"a/main.ts":'import{one}from"./lib.ts";',"a/lib.ts":""},
 "a multi-line import with a missing name":{"a/main.ts":'import{\n one,\n gone,\n}from"./lib.ts";',"a/lib.ts":"export const one=1;"},
 "type only imports are erased":{"a/main.ts":'import type{Gone}from"./lib.ts";import{type Gone2,one}from"./lib.ts";',"a/lib.ts":"export const one=1;"},
 "an export list and a renamed export":{"a/main.ts":'import{renamed,plain}from"./lib.ts";',"a/lib.ts":"const inner=1;const plain=2;export{inner as renamed,plain};"},
 "a star re-export makes the table unknown":{"a/main.ts":'import{anything}from"./lib.ts";',"a/lib.ts":'export*from"./other.ts";',"a/other.ts":"export const anything=1;"},
 "a named re-export":{"a/main.ts":'import{viaList}from"./lib.ts";',"a/lib.ts":'export{viaList}from"./other.ts";',"a/other.ts":"export const viaList=1;"},
 "classes enums and nested directories":{"a/b/main.ts":'import{Klass,Mode,Missing}from"../lib.ts";',"a/lib.ts":"export class Klass{};export enum Mode{A}"},
 "a package import and a target outside the snapshot are not checked":{"a/main.ts":'import{x}from"pkg";import{y}from"./outside.ts";'},
 "a comment and a string are no import":{"a/main.ts":'// import{gone}from"./lib.ts";\nconst text=`\nimport{gone}from"./lib.ts"`;export{text};',"a/lib.ts":"export const one=1;"},
};

test("the named-export proof finds exactly what the TypeScript compiler finds, and names the file and the export",()=>{
 for(const[name,rows]of Object.entries(corpus))expect(ours(rows),name).toEqual(oracle(rows));
 expect(oracle(corpus["a cut-short target"]!)).toEqual(["a/main.ts two"]);
 expect(oracle(corpus["a multi-line import with a missing name"]!)).toEqual(["a/main.ts gone"]);
});

test("the refusal prints both languages with the export and the module, and is bounded by the policy",()=>{
 const rows=missingExportRowsOfSnapshotV1(files(corpus["a cut-short target"]!),policy as never);
 expect(rows).toHaveLength(1);expect(rows[0]!.path).toBe("a/main.ts");expect(rows[0]!.line).toBe(1);
 expect(policy.texts.exportMissing.en).toContain("{name}");expect(policy.texts.exportMissing.de).toContain("{name}");expect(policy.texts.exportMissing.de).toContain("{module}");
 const many:Record<string,string>={"m/lib.ts":""};for(let index=0;index<policy.maximumBlockedRows+20;index++)many["m/f"+index+".ts"]='import{gone}from"./lib.ts";';
 expect(missingExportRowsOfSnapshotV1(files(many),policy as never).length).toBe(policy.maximumBlockedRows);
});

test("checking only the files that changed and their importers finds exactly the rows a full check finds",()=>{
 const base={"a/x.ts":'export const one=1;export function two(){return 2;}',"a/y.ts":'import{one,two}from"./x.ts";export const y=one+two();',"a/z.ts":'import{y}from"./y.ts";import s from"./s.json";export const z=y+s.definitions.Name.const;',"b/w.ts":'export const w=1;',"a/s.json":'{"definitions":{"Name":{"const":1}}}'};
 const cut=(rows:Record<string,string>,paths:string[])=>files(Object.fromEntries(Object.entries(rows).filter(([path])=>paths.includes(path))));
 const imports:Record<string,Record<string,string>>={"a/y.ts":{"./x.ts":"a/x.ts"},"a/z.ts":{"./y.ts":"a/y.ts","./s.json":"a/s.json"}};
 const rows=(texts:Record<string,string>)=>Object.entries(texts).map(([path,text])=>({...encode(path,text),imports:imports[path]??{}}));
 const text=(rows:readonly{path:string;message:string}[])=>rows.map(row=>row.path+" "+row.message).sort();
 for(const[name,edited,changed]of[["an export is cut",{...base,"a/x.ts":'export const one=1;'},["a/x.ts"]],["a schema definition is cut",{...base,"a/s.json":'{"definitions":{}}'},["a/s.json"]],["nothing changed",base,[]],["an unrelated file changed",{...base,"b/w.ts":'export const w=2;'},["b/w.ts"]]] as const){
  const snapshot=rows(edited),affected=affectedFilesOfSnapshotV1(snapshot,new Set(changed));
  expect(text([...missingExportRowsOfSnapshotV1(snapshot,policy as never,affected),...schemaRowsOfSnapshotV1(snapshot,policy as never,affected)]),name).toEqual(text([...missingExportRowsOfSnapshotV1(snapshot,policy as never),...schemaRowsOfSnapshotV1(snapshot,policy as never)]));
 }
 expect(affectedFilesOfSnapshotV1(rows(base),new Set(["a/x.ts"])).map(file=>file.path).sort()).toEqual(["a/x.ts","a/y.ts"]);
 expect(cut(base,["a/x.ts"]).length).toBe(1);
});

test("only checked importers and referenced export tables are decoded",()=>{
 for(const row of onDemand){const present=Object.fromEntries(Object.entries(row.files).filter((entry):entry is [string,string]=>entry[1]!==undefined));const reads:Record<string,number>=Object.fromEntries(Object.keys(present).map(path=>[path,0]));const input=Object.entries(present).map(([path,text])=>({path,get base64(){reads[path]++;return Buffer.from(text).toString("base64");}}));const got=missingExportRowsOfSnapshotV1(input,policy as never,row.checked.map(path=>({path}))).map(value=>value.path+" "+/\{name\}|`([^`]+)`/u.exec(value.message)?.[1]).sort();expect(got,row.name).toEqual(oracle(present));expect<unknown>(reads,row.name).toEqual(row.reads);}
});
