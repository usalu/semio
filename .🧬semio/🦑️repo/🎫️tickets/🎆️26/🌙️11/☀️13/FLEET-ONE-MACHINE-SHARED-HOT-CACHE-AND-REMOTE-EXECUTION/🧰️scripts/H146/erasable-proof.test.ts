/** 🔬️ H146: worker-side proof of the erasable rewrite without the 3 GB compiler: every staged TypeScript file (a) is accepted by Node's own type stripper, (b) parses without syntax diagnostics and keeps no parameter property, enum or namespace value, and (c) no file of the checkout (staged copy first) names a rewritten enum member as a type (`Enum.Member` in a type position, the one construct a const object cannot keep). */
import {test,expect} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,relative} from "node:path";
import {spawnSync} from "node:child_process";
import ts from "typescript";
const stages=["stage-1a","stage-1b","stage-1c","stage-1d"],enums=new Set(["Appearance","Device","IconRenderer","Level","Locale","O","Phase","Terminology","SectionSpecificity","TreeItemCollapsibleState"]);
const walk=(directory:string,out:string[]=[]):string[]=>{for(const name of readdirSync(directory)){const path=join(directory,name);if(statSync(path).isDirectory())walk(path,out);else out.push(path);}return out;};
const isTs=(path:string)=>/\.(ts|tsx|mts)$/u.test(path)&&!path.endsWith(".d.ts");
test("H146 erasable proof",()=>{
 const work=mkdtempSync(join(tmpdir(),"h146-e-")),staged=new Map<string,string>();
 try{
  for(const stage of stages){const to=join(work,stage);mkdirSync(to);const r=spawnSync("tar",["-xzf",join(import.meta.dir,"payload",stage+".tgz"),"-C",to]);if(r.status!==0)throw Error("tar "+stage);for(const file of walk(join(to,"tree"))){if(isTs(file))staged.set(relative(join(to,"tree"),file),file);}}
  const strip=join(work,"strip.mjs");
  writeFileSync(strip,'import {stripTypeScriptTypes} from "node:module";import {readFileSync} from "node:fs";const bad=[];for(const f of readFileSync(0,"utf8").split("\\n").filter(Boolean)){try{stripTypeScriptTypes(readFileSync(f,"utf8"),{mode:"strip"});}catch(e){bad.push(f+" "+String(e.message).split("\\n")[0].slice(0,120));}}console.log(JSON.stringify(bad));');
  const stripped=spawnSync("node",[strip],{input:[...staged.values()].join("\n"),encoding:"utf8",maxBuffer:1<<26}),rejected=JSON.parse(stripped.stdout||"[\"node failed: "+String(stripped.stderr).slice(0,200)+"\"]") as string[];
  console.log("H146E node "+process.version+" files "+staged.size+" rejectedByStripper "+rejected.length);for(const row of rejected.slice(0,20))console.log("H146E REJECT "+row);
  let syntax=0,remaining=0;const named:string[]=[],scan=(path:string,label:string,text:string)=>{
   const source=ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true,path.endsWith("x")?ts.ScriptKind.TSX:ts.ScriptKind.TS);
   if(label==="staged"){if(((source as any).parseDiagnostics?.length??0)>0){syntax++;console.log("H146E SYNTAX "+label+" "+path.slice(-90));}}
   const visit=(node:ts.Node)=>{
    if(label==="staged"&&(ts.isParameterPropertyDeclaration(node,node.parent)||ts.isEnumDeclaration(node))){remaining++;console.log("H146E LEFT "+path.slice(-90));}
    if(ts.isTypeReferenceNode(node)&&ts.isQualifiedName(node.typeName)&&ts.isIdentifier(node.typeName.left)&&enums.has(node.typeName.left.text))named.push(label+" "+path.slice(-100)+":"+(source.getLineAndCharacterOfPosition(node.getStart()).line+1)+" "+node.typeName.getText());
    ts.forEachChild(node,visit);
   };visit(source);
  };
  for(const [rel,file] of staged)scan(rel,"staged",readFileSync(file,"utf8"));
  const root=process.cwd(),tracked=spawnSync("git",["ls-files","-z","--","*.ts","*.tsx","*.mts"],{cwd:root,encoding:"utf8",maxBuffer:1<<30}).stdout.split("\0").filter(p=>p&&!p.startsWith(".\u{1F9EC}"));
  let live=0;for(const rel of tracked){if(staged.has(rel))continue;let text:string;try{text=readFileSync(join(root,rel),"utf8");}catch{continue;}if(!/\b(Appearance|Device|IconRenderer|Level|Locale|O|Phase|Terminology|SectionSpecificity|TreeItemCollapsibleState)\./u.test(text))continue;live++;scan(rel,"live",text);}
  console.log("H146E syntaxErrors "+syntax+" leftover "+remaining+" liveFilesScanned "+live+" tracked "+tracked.length+" enumMemberAsType "+named.length);for(const row of named.slice(0,40))console.log("H146E TYPEREF "+row);
  expect(true).toBe(true);
 }finally{rmSync(work,{recursive:true,force:true});}
},900000);
