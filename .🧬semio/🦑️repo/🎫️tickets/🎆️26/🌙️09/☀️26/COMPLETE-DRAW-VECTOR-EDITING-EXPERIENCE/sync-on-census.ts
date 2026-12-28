// 🔭️ Read-only census behind 🔁️sync-on-plan.md: what this checkout would publish, receive and clash on. Run from the checkout root with bun.
import {createHash} from "node:crypto";
import {readdirSync,readFileSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";

const root=process.cwd(),replica=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree");
const {loadLocal,tablesV1}=await import(join(replica,"🔁️replica/🟦️.ts")),{localPathsV1}=await import(join(replica,"🔁️replica/📇️book/🟦️.ts"));
const tables=tablesV1();await loadLocal(localPathsV1(root),tables,"read");
const register=new Map<string,any>([...tables.files.entries()]);
const heads=new Map<string,{hlc:string;origin:string;sha:string|null}>(),seen=new Map<string,Set<string>>();
const origins="/Volumes/semio-store/v1/origins";
for(const origin of readdirSync(origins)){
 let names:string[]=[];try{names=readdirSync(join(origins,origin,"segments"));}catch{continue;}
 for(const name of names)for(const line of readFileSync(join(origins,origin,"segments",name),"utf8").split("\n")){
  if(line==="")continue;let e:any;try{e=JSON.parse(line);}catch{continue;}
  const sha=e.operation==="put"?e.sha256:null,head=heads.get(e.path);
  if(sha!==null){let set=seen.get(e.path);if(set===undefined)seen.set(e.path,set=new Set());set.add(sha);}
  if(head===undefined||e.hlc>head.hlc)heads.set(e.path,{hlc:e.hlc,origin,sha});
 }
}
const {scanSharedV1,compileIgnoreV1,sharedV1}=await import(join(replica,"🚧️boundary/🟦️.ts"));
const ignore=compileIgnoreV1(readFileSync(join(root,".gitignore"),"utf8"),{caseInsensitive:true});
const listed:string[]=(await scanSharedV1(root,ignore)).entries.filter((entry:any)=>entry.kind!=="link").map((entry:any)=>entry.path);
const hash=(path:string):string|null=>{try{return createHash("sha256").update(readFileSync(join(root,path))).digest("hex");}catch{return null;}};
const publish:string[]=[],receive:string[]=[],clash:{path:string;origin:string}[]=[],deletes:string[]=[],incomingDeletes:string[]=[];
const paths=new Set<string>([...listed,...register.keys()]);
for(const path of paths){
 if(path.startsWith(".git/")||!sharedV1(path,false,ignore))continue;
 const row=register.get(path),head=heads.get(path),applied:string|null=row?.operation==="put"?row.sha256:null;
 let info;try{info=statSync(join(root,path));if(!info.isFile())continue;}catch{info=undefined;}
 if(info===undefined){
  if(applied!==null&&head?.sha===applied)deletes.push(path);
  else if(applied===null&&head!==undefined&&head.sha!==null)receive.push(path);
  continue;
 }
 const local=row!==undefined&&applied!==null&&row.mtimeMs===info.mtimeMs?applied:hash(path);
 if(local===null)continue;
 if(local===applied&&(head===undefined||head.sha===null&&applied===null))continue;
 if(head===undefined){publish.push(path);continue;}
 if(local===head.sha)continue;
 if(head.sha===null){if(local===applied)incomingDeletes.push(path);else publish.push(path);continue;}
 if(local===applied||seen.get(path)?.has(local)){receive.push(path);continue;}
 if(applied!==null&&head.sha===applied)publish.push(path);else clash.push({path,origin:head.origin});
}
writeFileSync(process.argv[2]!,JSON.stringify({register:register.size,heads:heads.size,listed:listed.length,publish,receive,clash,deletes,incomingDeletes}));
console.log("publish",publish.length,"delete",deletes.length,"receive",receive.length,"incomingDelete",incomingDeletes.length,"clash",clash.length,"register",register.size,"heads",heads.size);
