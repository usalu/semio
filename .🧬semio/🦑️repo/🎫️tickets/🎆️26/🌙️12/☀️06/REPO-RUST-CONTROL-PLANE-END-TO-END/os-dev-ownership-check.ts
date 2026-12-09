import { readFileSync, existsSync } from "node:fs";
import { resolve } from "node:path";
import ts from "typescript";
const repo="/Users/ueli/Documents/semio";
const fx=JSON.parse(readFileSync(process.argv[2],"utf8"));
for(const o of fx.owners){const p=resolve(repo,o.path); if(!existsSync(p))continue;
 const src=ts.createSourceFile(p,readFileSync(p,"utf8"),ts.ScriptTarget.Latest,true); const ex=new Set<string>();
 for(const s of src.statements){ if(ts.isExportDeclaration(s)&&s.exportClause&&ts.isNamedExports(s.exportClause))for(const e of s.exportClause.elements)ex.add(e.name.text);
  if(!(ts.canHaveModifiers(s)&&ts.getModifiers(s)?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)))continue;
  if((ts.isFunctionDeclaration(s)||ts.isClassDeclaration(s)||ts.isInterfaceDeclaration(s)||ts.isTypeAliasDeclaration(s)||ts.isEnumDeclaration(s))&&s.name)ex.add(s.name.text);
  if(ts.isVariableStatement(s))for(const d of s.declarationList.declarations)if(ts.isIdentifier(d.name))ex.add(d.name.text);}
 const miss=o.exports.filter((n:string)=>!ex.has(n)); if(miss.length)console.log("EXPORT-MISSING",o.id,miss, "has:",[...ex].join(","));}
for(const c of fx.consumers){const p=resolve(repo,c.path); if(!existsSync(p)){console.log("CONSUMER-FILE-MISSING",c.id);continue}
 const s=readFileSync(p,"utf8"); for(const t of c.requiredTokens)if(!s.includes(t))console.log("CONSUMER-REQ-MISSING",c.id,t); for(const t of c.forbiddenTokens)if(s.includes(t))console.log("CONSUMER-FORBID-PRESENT",c.id,t);
 if(c.minimumOccurrences){const t=c.requiredTokens.at(-1);console.log("occ",c.id,s.split(t).length-1,">=",c.minimumOccurrences)}}
const proj=new Map<string,string[]>();
for(const pi of fx.projectInputs){const p=resolve(repo,pi.project); const d=JSON.parse(readFileSync(p,"utf8")).namedInputs?.default??[]; const strs=d.filter((x:any)=>typeof x==="string");
 for(const i of pi.inputs)if(!strs.includes(i))console.log("INPUT-MISSING",pi.project.split("/").slice(-6,-1).join("/"),i);
 const extra=strs.filter((x:string)=>!pi.inputs.includes(x)); console.log("INPUT-EXTRA-ON-DISK",pi.project.split("/").slice(-6,-1).join("/"),extra);}
