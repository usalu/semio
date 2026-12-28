/** 🔎️ Why test files count as unlisted: per file of the drift-hits result the sources of its closure that cannot be listed, by the shape that causes it. Usage: bun unlisted-reasons.ts <drift-hits.json> <out.json> */
import {readFileSync,writeFileSync} from "node:fs";
const root=process.cwd(),B=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const {landClosureV1}=await import(B+"🚉️land/🔁️recheck/🟦️.ts"),{landScriptReadsV1}=await import(B+"🚉️land/🧾️unlisted/🟦️.ts");
const rows=JSON.parse(readFileSync(process.argv[2]!,"utf8")).rows,why=new Map<string,string[]>(),out:any[]=[];
const shapes:[string,RegExp][]=[["spawn",/\bBun\s*\.\s*(?:spawn|\$)|["'](?:node:)?child_process["']/u],["cwd",/process\s*\.\s*cwd\b|SEMIO_WORKSPACE_ROOT|rev-parse/u],["dynamic-import",/\bimport\s*\(\s*(?![\s"'])/u],["here",/import\.meta\.(?:dir|dirname|url|path|filename)\b|\b__(?:dirname|filename)\b/u]];
for(const row of rows){
 const un:string[]=[];
 for(const file of landClosureV1(root,[row.file])){
  if(!/\.(?:ts|tsx|mts|cts|mjs|cjs|js)$/u.test(file)||file.endsWith(".d.ts"))continue;
  if(!why.has(file)){let text="";try{text=readFileSync(file,"utf8");}catch{}why.set(file,landScriptReadsV1(root,file,text).listed?[]:[...shapes.filter(([,p])=>p.test(text)).map(([n])=>n),"unlisted"]);}
  if(why.get(file)!.length)un.push(file);
 }
 const count:Record<string,number>={};for(const file of un)count[why.get(file)!.join("+")]=(count[why.get(file)!.join("+")]??0)+1;
 out.push({file:row.file,closure:row.closure,unlisted:un.length,count,files:un.slice(0,60)});
 console.log(row.closure,un.length,JSON.stringify(count),row.file.split("/").slice(-4).join("/"));
}
writeFileSync(process.argv[3]!,JSON.stringify(out,null,1));
