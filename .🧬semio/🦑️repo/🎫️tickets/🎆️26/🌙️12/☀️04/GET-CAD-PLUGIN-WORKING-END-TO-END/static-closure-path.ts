import {readFileSync} from "node:fs";
const entry=process.argv[2]!,target=process.argv[3]!;
const tr=new Bun.Transpiler({loader:"ts"});
const seen=new Map<string,string|null>();
const queue=[entry];seen.set(entry,null);
while(queue.length){
 const file=queue.shift()!;
 let imports;try{imports=tr.scanImports(readFileSync(file,"utf8"));}catch{continue;}
 for(const row of imports){
  if(row.kind!=="import-statement"&&row.kind!=="require-call")continue;
  if(!row.path.startsWith("."))continue;
  let resolved;try{resolved=Bun.resolveSync(row.path,file.slice(0,file.lastIndexOf("/")));}catch{continue;}
  if(seen.has(resolved)||resolved.endsWith(".json"))continue;
  seen.set(resolved,file);queue.push(resolved);
 }
}
console.log("files",seen.size);
const hit=[...seen.keys()].find(path=>path.includes(target));
if(hit){const chain=[];for(let at:string|null=hit;at;at=seen.get(at)??null)chain.push(at.replace(process.cwd(),""));console.log(chain.reverse().join("\n -> "));}else console.log("not reached");
