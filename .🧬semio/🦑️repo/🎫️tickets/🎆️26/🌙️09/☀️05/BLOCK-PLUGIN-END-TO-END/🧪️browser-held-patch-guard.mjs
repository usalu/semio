import {readFile} from "node:fs/promises";
import {resolve,dirname} from "node:path";
import assert from "node:assert/strict";
import ts from "typescript";
const patch=await readFile(new URL("🗑️generated/🧩️browser-held-package-identity.patch",import.meta.url),"utf8");
const lines=patch.match(/.*(?:\n|$)/g).filter(Boolean);let i=0;
while(i<lines.length){assert(lines[i].startsWith("--- a/"));const path=lines[i].slice(6).trimEnd();i+=2;const source=(await readFile(path,"utf8")).match(/.*(?:\n|$)/g).filter(Boolean);let at=0,result="";
 while(i<lines.length&&lines[i].startsWith("@@")){const m=/^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@/.exec(lines[i++]);assert(m);const start=Number(m[1])-1;result+=source.slice(at,start).join("");at=start;
  while(i<lines.length&&!lines[i].startsWith("@@")&&!lines[i].startsWith("--- a/")){const line=lines[i++],tag=line[0],body=line.slice(1);assert(" +-".includes(tag));if(tag===" "||tag==="-")assert.equal(source[at++],body,`${path}:${at}`);if(tag===" "||tag==="+")result+=body;}
 } result+=source.slice(at).join("");const tree=ts.createSourceFile(path,result,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);assert.equal(tree.parseDiagnostics.length,0,path);
 for(const row of ts.preProcessFile(result,true,true).importedFiles.filter(x=>x.fileName.startsWith("."))){const file=resolve(dirname(path),row.fileName);try{await readFile(file)}catch{if(row.fileName.includes("activation-registry"))throw Error(`missing ${file}`)}}
 console.log("guard and TS syntax pass:",path);
}
