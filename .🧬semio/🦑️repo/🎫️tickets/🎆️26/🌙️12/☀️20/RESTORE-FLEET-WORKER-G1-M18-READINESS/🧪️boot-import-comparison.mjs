import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import {pathToFileURL} from "node:url";
import {homedir} from "node:os";
import {join,resolve} from "node:path";
const root=process.cwd(),require=createRequire(join(root,"package.json")),parser=require("@babel/parser");
const ticket=join(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS");
const path=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs");
const old=join(homedir(),"Library/Application Support/semio/fleet/entry/boot.mjs");
const current=await import(pathToFileURL(path).href),installed=await import(pathToFileURL(old).href);
const cases=JSON.parse(readFileSync(join(ticket,"🧪️boot-import-cases.json"),"utf8"));
const normalize=rows=>JSON.stringify([...rows].sort((a,b)=>a.path.localeCompare(b.path)||Number(a.static)-Number(b.static)));
let oldFailures=0;
for(const row of cases){
 const ast=parser.parse(row.source,{sourceType:"module",plugins:["typescript"],createImportExpressions:true}),independent=[];
 const walk=node=>{
  if(!node||typeof node!=="object")return;
  if((node.type==="ImportDeclaration"&&node.importKind!=="type"||["ExportNamedDeclaration","ExportAllDeclaration"].includes(node.type)&&node.exportKind!=="type")&&node.source?.value?.startsWith("."))independent.push({path:node.source.value,static:true});
  if(node.type==="ImportExpression"&&node.source?.value?.startsWith("."))independent.push({path:node.source.value,static:false});
  for(const value of Object.values(node))if(Array.isArray(value))value.forEach(walk);else if(value&&typeof value==="object")walk(value);
 };
 walk(ast.program);
 const expected=normalize(row.expected),third=normalize(independent),now=normalize(current.relativeImportsV1(row.source)),before=normalize(installed.relativeImportsV1(row.source));
 if(third!==expected||now!==expected)throw Error("Import comparison failed: "+row.source+" expected="+expected+" parser="+third+" current="+now);
 if(before!==expected)oldFailures++;
}
if(oldFailures===0)throw Error("Installed program did not reproduce the missing-import difference");
console.log(JSON.stringify({cases:cases.length,currentMatches:cases.length,installedFailures:oldFailures}));
