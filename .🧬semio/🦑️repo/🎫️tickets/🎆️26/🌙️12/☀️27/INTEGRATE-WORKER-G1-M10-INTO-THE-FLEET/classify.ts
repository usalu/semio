/** 🔭️ Read-only: writes one row per shared path whose local bytes, applied register row and newest journal head do not all agree (`class`, `base`, `local`, `head`, `origin`, `hlc`, `known`). Run in the checkout root: bun classify.ts <out.jsonl>. */
import {createHash} from "node:crypto";
import {readFileSync,readdirSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const root=process.cwd(),module=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"),origins="/Volumes/semio-store/v1/origins";
const {loadLocal,tablesV1}=await import(join(module,"🔁️replica/🟦️.ts")),{localPathsV1}=await import(join(module,"🔁️replica/📇️book/🟦️.ts")),{scanSharedV1,compileIgnoreV1,sharedV1}=await import(join(module,"🚧️boundary/🟦️.ts"));
const tables=tablesV1();await loadLocal(localPathsV1(root),tables,"read");
const register=new Map<string,any>([...tables.files.entries()]),heads=new Map<string,{hlc:string;origin:string;sha:string|null;base:string|null}>(),seen=new Map<string,Set<string>>();
for(const origin of readdirSync(origins)){
 let names:string[]=[];try{names=readdirSync(join(origins,origin,"segments"));}catch{continue;}
 for(const name of names)for(const line of readFileSync(join(origins,origin,"segments",name),"utf8").split("\n")){
  if(line==="")continue;let e:any;try{e=JSON.parse(line);}catch{continue;}
  if(typeof e.path!=="string")continue;
  const sha=e.operation==="put"?e.sha256:null,head=heads.get(e.path);
  if(sha!==null){let set=seen.get(e.path);if(set===undefined)seen.set(e.path,set=new Set());set.add(sha);}
  if(head===undefined||e.hlc>head.hlc)heads.set(e.path,{hlc:e.hlc,origin,sha,base:e.base??null});
 }
}
const ignore=compileIgnoreV1(readFileSync(join(root,".gitignore"),"utf8"),{caseInsensitive:true});
const listed:string[]=(await scanSharedV1(root,ignore)).entries.filter((entry:any)=>entry.kind!=="link").map((entry:any)=>entry.path);
const rows:string[]=[],count:Record<string,number>={};
for(const path of new Set([...listed,...register.keys(),...heads.keys()])){
 if(path.startsWith(".git/")||path.startsWith(".cache/")||!sharedV1(path,false,ignore))continue;
 const row=register.get(path),head=heads.get(path),base:string|null=row?.operation==="put"?row.sha256:null;
 let info:any;try{info=statSync(join(root,path));if(!info.isFile())continue;}catch{info=undefined;}
 const local:string|null=info===undefined?null:base!==null&&row.mtimeMs===info.mtimeMs?base:createHash("sha256").update(readFileSync(join(root,path))).digest("hex");
 const target=head===undefined?base:head.sha;
 if(local===target)continue;
 const known=local!==null&&(seen.get(path)?.has(local)??false);
 const kind=local===base?(target===null?"incoming-delete":base===null?"incoming-new":"incoming"):target===base?(local===null?"local-delete":base===null?"local-new":"local-edit"):local===null?"clash-delete":target===null?"clash-remote-delete":known?"clash-known-old":base===null?"clash-new":"clash";
 count[kind]=(count[kind]??0)+1;
 rows.push(JSON.stringify({class:kind,path,base,local,head:target,origin:head?.origin??null,hlc:head?.hlc??null,known,size:info?.size??0,mtimeMs:info?.mtimeMs??null}));
}
writeFileSync(process.argv[2]!,rows.join("\n")+"\n");console.log(JSON.stringify(count),"register",register.size,"heads",heads.size,"listed",listed.length);
