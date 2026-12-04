import {existsSync,readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {parsePatch,applyPatch} from "diff";
import ts from "typescript";

const ticket=import.meta.dir,files=new Map<string,string>(),failures:string[]=[];
for(const name of ["sourcing-cut-authority.draft.patch","prepared-sourcing-boot.patch","sourcing-prepared-serve.patch","sourcing-prepared-browser-completion.patch","sourcing-prepared-reference.patch","sourcing-prepared-completion-activation.patch"]){
 let accepted=0;
 for(const part of parsePatch(readFileSync(resolve(ticket,name),"utf8"))){
  const raw=part.newFileName?.replace(/^b\//u,"");if(!raw){failures.push(`${name}: missing target`);continue;}const path=resolve(raw);
  const original=files.get(path)??(existsSync(path)?readFileSync(path,"utf8"):"");
  if(part.oldFileName==="/dev/null"&&original){failures.push(`${name}: existing new file ${path}`);continue;}
  let exact=true;for(const hunk of part.hunks){const before=hunk.lines.filter(line=>line.startsWith(" ")||line.startsWith("-")).map(line=>line.slice(1)).join("\n");if(before&&(!original.includes(before)||original.indexOf(before)!==original.lastIndexOf(before))){exact=false;break;}}
  const result=exact?applyPatch(original,part,{fuzzFactor:0}):false;
  if(result===false){failures.push(`${name}: incompatible ${path}`);continue;}
  files.set(path,result);accepted++;
 }
 console.log(`${name}: ${accepted} file sections applied`);
}
let syntax=0,imports=0;
for(const [path,source] of files){
 if(!/\.[cm]?tsx?$/u.test(path))continue;
 const parsed=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true),errors=parsed.parseDiagnostics;
 for(const error of errors)failures.push(`${path}: ${ts.flattenDiagnosticMessageText(error.messageText," ")}`);
 syntax++;
 for(const statement of parsed.statements){if(!ts.isImportDeclaration(statement)&&!ts.isExportDeclaration(statement))continue;const specifier=statement.moduleSpecifier;if(!specifier||!ts.isStringLiteral(specifier)||!specifier.text.startsWith("."))continue;const target=resolve(dirname(path),specifier.text),candidates=[target,target.replace(/\.js$/u,".ts"),resolve(target,"index.ts")];if(!candidates.some(candidate=>existsSync(candidate)||files.has(candidate)))failures.push(`${path}: unresolved ${specifier.text}`);imports++;}
}
console.log(`Checked ${syntax} TypeScript files and ${imports} relative imports`);
for(const failure of failures)console.log(failure);
if(failures.length)process.exitCode=1;
