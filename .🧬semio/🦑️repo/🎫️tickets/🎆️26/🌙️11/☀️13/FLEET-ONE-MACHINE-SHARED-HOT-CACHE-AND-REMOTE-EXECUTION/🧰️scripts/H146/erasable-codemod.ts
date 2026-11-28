/** 🧬️ H146: re-derives the erasable-syntax rewrite (constructor parameter properties to explicit fields, enums to const objects with a type) from the CURRENT live tree, so the train can re-run it at landing time instead of landing a stale copy.
 * Fail-closed scope: the root argument is explicit and must be an existing directory inside the checkout holding at least one tracked TypeScript file; an empty or unknown root refuses and writes nothing.
 * usage: bun erasable-codemod.ts <checkout-root> <scope-directory-relative-to-root> <stage-output-dir> [--dry-run]
 * The output is `<stage-output-dir>/tree/<path>` plus `stage.json` (bases = sha256 of the live file read), ready for `repo land check`. Files the codemod cannot rewrite safely are listed as issues and left out. Hand-made edits of the changeset (law test, generator template, kernelGeometry namespace) are not produced here. */
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,statSync,writeFileSync} from "node:fs";
import {dirname,join,resolve,sep} from "node:path";
import {spawnSync} from "node:child_process";
import ts from "typescript";
import {rewriteEnums,rewriteParameterProperties} from "./erasable-fix.ts";
const [rootArgument,scope,output,...flags]=process.argv.slice(2),dry=flags.includes("--dry-run");
if(!rootArgument||!scope||!output){console.error("usage: erasable-codemod.ts <checkout-root> <scope-directory> <stage-output-dir> [--dry-run]");process.exit(2);}
const root=resolve(rootArgument),base=resolve(root,scope);
if(!existsSync(join(root,"MODULE.bazel"))||!statSync(root).isDirectory()){console.error("refused: root is no checkout: "+root);process.exit(2);}
if(!(base===root||base.startsWith(root+sep))||!existsSync(base)||!statSync(base).isDirectory()){console.error("refused: scope is no directory inside the root: "+base);process.exit(2);}
const relativeScope=base===root?".":base.slice(root.length+1);
const listed=spawnSync("git",["ls-files","-z","--",...["*.ts","*.mts","*.tsx"].map(glob=>relativeScope==="."?glob:relativeScope+"/"+glob)],{cwd:root,encoding:"utf8",maxBuffer:1<<30}).stdout.split("\0").filter(path=>path&&!path.startsWith(".\u{1F9EC}")&&!path.endsWith(".d.ts"));
if(listed.length===0){console.error("refused: no tracked TypeScript file below "+base);process.exit(2);}
const bases:Record<string,string>={},issues:string[]=[];let changed=0;
for(const rel of listed){
 let text:string;try{text=readFileSync(join(root,rel),"utf8");}catch{continue;}
 if(!/\bconstructor\s*\(|\benum\s/u.test(text))continue;
 const first=rewriteParameterProperties(rel,text),second=rewriteEnums(rel,first.out);
 issues.push(...first.issues,...second.issues);
 if(second.out===text)continue;
 const parsed=ts.createSourceFile(rel,second.out,ts.ScriptTarget.Latest,true,rel.endsWith("x")?ts.ScriptKind.TSX:ts.ScriptKind.TS);
 if(((parsed as any).parseDiagnostics?.length??0)>0){issues.push(rel+" syntax error after rewrite, left out");continue;}
 changed++;bases[rel]=createHash("sha256").update(readFileSync(join(root,rel))).digest("hex");
 if(!dry){const to=join(output,"tree",rel);mkdirSync(dirname(to),{recursive:true});writeFileSync(to,second.out);}
}
if(!dry)writeFileSync(join(output,"stage.json"),JSON.stringify({version:1,id:"stage-erasable",lane:"H146",title:"Erasable syntax rewrite",bases,deletes:[]},null,1));
console.log(JSON.stringify({root,scope:relativeScope,scanned:listed.length,changed,issues},null,1));
