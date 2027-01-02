import {readFileSync,existsSync} from "node:fs";
import {join,dirname,relative,resolve} from "node:path";
import {cargoLockManifestsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts";
const [rootArg,reviewArg,...rest]=process.argv.slice(2);
if(!rootArg||!reviewArg||rest.length)throw Error("Provide exact source root and review");
const root=resolve(rootArg),review=JSON.parse(readFileSync(reviewArg,"utf8"));
const bridge=join(root,"✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏭️bridge/📦️packages/🦀️rust/Cargo.toml");
const documents=new Map<string,any>(),read=(p:string)=>{if(!documents.has(p)){try{documents.set(p,Bun.TOML.parse(readFileSync(p,"utf8")))}catch{documents.set(p,null)}}return documents.get(p)};
const owner=(manifest:string)=>{const doc=read(manifest);if(doc?.workspace!==undefined)return manifest;if(typeof doc?.package?.workspace==="string"){const declared=resolve(dirname(manifest),doc.package.workspace,"Cargo.toml");if(!read(declared)?.workspace)throw Error("Invalid declared workspace "+declared);return declared;}for(let dir=dirname(dirname(manifest));;dir=dirname(dir)){const p=join(dir,"Cargo.toml");if(existsSync(p)&&read(p)?.workspace!==undefined)return p;if(dirname(dir)===dir)return null}};
const entries=(table:any)=>Object.entries(table??{}) as Array<[string,any]>;
const direct=(v:any,base:string)=>v&&typeof v==="object"&&typeof v.path==="string"?join(base,v.path,"Cargo.toml"):undefined;
const seen=new Set<string>(),queue=[bridge],edges:Array<{from:string;to:string;kind:string}>=[];
const push=(from:string,to:string|undefined,kind:string)=>{if(to){edges.push({from,to,kind});queue.push(to)}};
while(queue.length){
 const manifest=queue.pop()!;if(seen.has(manifest))continue;seen.add(manifest);if(!existsSync(manifest))continue;
 const doc=read(manifest);if(!doc)throw Error("Unreadable manifest "+manifest);
 const own=owner(manifest);if(own&&own!==manifest)push(manifest,own,"owner");
 const ws=own?read(own)?.workspace?.dependencies:undefined;
 for(const group of [doc,...Object.values(doc.target??{})] as any[])for(const kind of ["dependencies","dev-dependencies","build-dependencies"])for(const [alias,v] of entries(group?.[kind])){
  push(manifest,direct(v,dirname(manifest)),kind);
  if(v&&typeof v==="object"&&v.workspace===true){
   if(!own||!ws?.[alias])throw Error("Missing inherited dependency "+alias+" in "+manifest);
   push(manifest,direct(ws[alias],dirname(own)),"inherited:"+kind+":"+alias);
  }
 }
 for(const [,table] of entries(doc.patch))for(const [,v] of entries(table))push(manifest,direct(v,dirname(manifest)),"patch");
}
const precise=[...seen].filter(existsSync).sort(),old=cargoLockManifestsV1(dirname(bridge),[bridge]);
const lock=Bun.TOML.parse(readFileSync(join(dirname(bridge),"Cargo.lock"),"utf8")) as any;
const locked=new Set<string>((lock.package??[]).filter((row:any)=>!row.source).map((row:any)=>row.name));
const names=(files:string[])=>new Set(files.map(p=>read(p)?.package?.name).filter((x:any)=>typeof x==="string"));
const oldNames=names(old),preciseNames=names(precise),missing=(set:Set<string>)=>[...locked].filter(n=>!set.has(n)).sort();
const changed=review.changes.filter((row:any)=>row.path.endsWith("Cargo.toml")).map((row:any)=>{
 const p=join(root,row.path),name=read(p)?.package?.name;
 return {path:row.path,name,old:old.includes(p),precise:precise.includes(p),locked:locked.has(name),incoming:edges.filter(e=>e.to===p).map(e=>({from:relative(root,e.from),kind:e.kind}))};
});
console.log(JSON.stringify({bridge:relative(root,bridge),oldCount:old.length,preciseCount:precise.length,oldLocalNames:oldNames.size,preciseLocalNames:preciseNames.size,lockedLocalNames:locked.size,lockedMissingOld:missing(oldNames),lockedMissingPrecise:missing(preciseNames),changed},null,2));
