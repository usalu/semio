import {readdirSync,readFileSync,writeFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {parse} from "@babel/parser";
import {literalUrlReads} from "./url-token-candidate.ts";

const root=process.cwd(),entry=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules"),queue=[entry],started=Date.now(),findings:unknown[]=[],failures:{path:string;reason:string}[]=[];let files=0,parsed=0,failed=0,incomplete=false;
while(queue.length){
 if(files>=3000||Date.now()-started>25000){incomplete=true;break;}
 const directory=queue.shift()!;
 for(const item of readdirSync(directory,{withFileTypes:true})){
  if(["node_modules","🧪️tests",".cache"].includes(item.name))continue;
  const path=join(directory,item.name);
  if(item.isDirectory()){queue.push(path);continue;}
  if(!item.isFile()||!/\.(?:ts|mts|js|mjs)$/u.test(item.name))continue;
  files++;
  try{
   const source=readFileSync(path,"utf8"),tree=parse(source,{sourceType:"unambiguous",plugins:["typescript","jsx","decorators-legacy"]}),oracle=new Set<string>();
   const visit=(node:unknown):void=>{if(Array.isArray(node)){for(const value of node)visit(value);return;}if(node===null||typeof node!=="object")return;const value=node as Record<string,any>;if(value.type==="NewExpression"&&value.callee?.type==="Identifier"&&value.callee.name==="URL"&&value.arguments?.[0]?.type==="StringLiteral"&&value.arguments[0].value.startsWith("."))oracle.add(value.arguments[0].value);for(const child of Object.values(value))visit(child);};
   visit(tree.program);const actual=new Set(literalUrlReads(source).filter(value=>value.startsWith(".")));parsed++;
   const missing=[...oracle].filter(value=>!actual.has(value)),extra=[...actual].filter(value=>!oracle.has(value));
   if(missing.length||extra.length)findings.push({path:relative(root,path),missing,extra});
  }catch(error){failed++;failures.push({path:relative(root,path),reason:String((error as Error).message).slice(0,160)});}
  if(files>=3000||Date.now()-started>25000){incomplete=true;break;}
 }
}
const report={files,parsed,failed,incomplete,findings,failures};writeFileSync(join(import.meta.dir,"url-token-corpus-audit.md"),"# URL Token Corpus Audit\n\nBounded read-only comparison with Babel over source files. Parse and scanner failures are counted together; paths outside the visited subset are not covered. The scanner is ticket-only.\n\n"+JSON.stringify(report,null,2)+"\n");console.log(JSON.stringify({files,parsed,failed,incomplete,differences:findings.length}));
