import{readFileSync,readdirSync,writeFileSync}from"node:fs";
import{join}from"node:path";
const G="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph";
const {KIND_RULES_V1,verifyObservedV1}=await import(G+"/🧮️derived-nodes/🧩️kinds/🟨️.mjs") as any;
const {createDerivedGraphV1}=await import(G+"/🧮️derived-nodes/🟨️.mjs") as any;
const {ROSTER_RULES_V1}=await import(G+"/🧭️roster/🟨️.mjs") as any;
const root=process.argv[2]!,out=process.argv[3]!;
const files:string[]=[],pending=[""];
while(pending.length){const directory=pending.pop()!;for(const entry of readdirSync(join(root,directory),{withFileTypes:true})){if(entry.isSymbolicLink())continue;const path=directory===""?entry.name:directory+"/"+entry.name;if(entry.isDirectory()){if(ROSTER_RULES_V1.descends(entry.name,path,directory))pending.push(path);}else if(entry.isFile())files.push(path);}}
files.sort();
const started=Date.now();
const world={read:async(path:string)=>{try{return readFileSync(join(root,path));}catch{return undefined;}},files:async()=>files};
const environment={listProjectFiles:async()=>files,readdir:async()=>[]};
const graph=createDerivedGraphV1({rules:KIND_RULES_V1,world,environment,verifyObserved:verifyObservedV1});
const set=JSON.parse(JSON.stringify((await graph.get(graph.key("project-set","workspace",{}))).value));
writeFileSync(out,JSON.stringify(set,null,1));
console.log("typescript project-set:",set.projects.length,"projects in",Date.now()-started,"ms");
