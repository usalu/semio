/** 🧹️ Clears unit entries of one unit cache that nothing has looked up or published since a given moment, in two steps with a way back in between.
 * `list` (default) prints the numbers and ten samples; `move` puts the selected entry files into a dated folder beside the cache root (reversible with `back <folder>`); `reclaim <folder>` hands the digests of the moved entries to the store's own `reclaimCasObjectsV1`, which skips whatever an entry that stayed, a pin or a lease still holds.
 * Options: `--root=<unit cache root>` (cleared), `--also=<root>` (repeatable: only consulted), `--cas=<store root>`, `--since=<ISO time>`, `--keys=<file>` (one unit key per line: selects instead the entry files of exactly these keys written between `--since` and `--until=<ISO time>`). `move` and `reclaim` refuse while a compiler or a Cargo command runs. */
import {existsSync,mkdirSync,readdirSync,readFileSync,renameSync,statSync,writeFileSync} from "node:fs";
import {basename,dirname,join,relative} from "node:path";
import {spawnSync} from "node:child_process";

const ticket=import.meta.dir,library=join(ticket.slice(0,ticket.indexOf("/.🧬semio/")),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas");
const {reclaimCasObjectsV1}=await import(join(library,"🪦️reclaim/🟦️.ts")),{casObjectPathV1}=await import(join(library,"🗃️store/🟦️.ts")),{CAS_POLICY_V1}=await import(join(library,"🧬️schema/🟦️.ts"));
const argv=process.argv.slice(2),option=(name:string)=>argv.filter(word=>word.startsWith(`--${name}=`)).map(word=>word.slice(name.length+3)),words=argv.filter(word=>!word.startsWith("--"));
const verb=words[0]??"list",root=option("root")[0]!,others=option("also"),cas=option("cas")[0]!,since=Date.parse(option("since")[0]??"");
if(!root||!cas||!Number.isFinite(since))throw Error("--root=, --cas= and --since= are required");

type Entry={file:string;key:string;mtimeMs:number;crate:string;digests:string[]};
const names=(path:string):string[]=>{try{return readdirSync(path);}catch{return[];}};
const entries=(at:string):Entry[]=>["e","r"].flatMap(kind=>names(join(at,kind)).flatMap(shard=>names(join(at,kind,shard)).flatMap(key=>names(join(at,kind,shard,key)).filter(name=>name.endsWith(".json")).flatMap(name=>{
 const file=join(at,kind,shard,key,name);
 try{const row=JSON.parse(readFileSync(file,"utf8"));return[{file,key,mtimeMs:statSync(file).mtimeMs,crate:String(row.crate??row.package??"?"),digests:[...(row.outputs??[]).map((output:{sha256?:string})=>output.sha256),row.stdout,row.stderr].filter((digest:unknown):digest is string=>typeof digest==="string")}];}catch{return[];}
}))));
const lines=(path:string):string[]=>{try{return readFileSync(path,"utf8").split("\n");}catch{return[];}};
function touched():Set<string>{
 const keys=new Set<string>();
 for(const at of[root,...others]){
  for(const name of names(join(at,"x")))for(const line of lines(join(at,"x",name)))if(line.includes('"hit"')||line.includes('"publish"'))try{const event=JSON.parse(line);if(event.atMs>=since&&event.key)keys.add(event.key);}catch{}
  for(const name of names(join(at,"i")))if(statSync(join(at,"i",name)).mtimeMs>=since)for(const line of lines(join(at,"i",name)))if(line)keys.add(line);
 }
 return keys;
}
const named=option("keys")[0],until=Date.parse(option("until")[0]??"");
if(named&&!Number.isFinite(until))throw Error("--keys= needs --until=");
const select=()=>{if(named){const keys=new Set(lines(named).filter(Boolean));return entries(root).filter(entry=>keys.has(entry.key)&&entry.mtimeMs>=since&&entry.mtimeMs<=until);}const used=touched();return entries(root).filter(entry=>entry.mtimeMs<since&&!used.has(entry.key));};
const stayingDigests=()=>new Map([root,...others].flatMap(entries).flatMap(entry=>entry.digests).map(digest=>[digest,"unit-entry"] as const));
const size=(digests:Iterable<string>)=>{let bytes=0;for(const digest of digests)for(const suffix of["",".z"])try{bytes+=statSync(casObjectPathV1(cas,digest)+suffix).blocks*512;}catch{}return bytes;};
const quiet=()=>{const running=spawnSync("ps",["-axo","comm="],{encoding:"utf8"}).stdout.split("\n").filter(command=>["rustc","cargo"].includes(basename(command.trim())));if(running.length&&!process.env.CLEAR_UNITS_TEST)throw Error(`${running.length} compiler or Cargo process(es) run; nothing was changed`);};
const gib=(bytes:number)=>(bytes/1024**3).toFixed(2)+" GiB";

if(verb==="list"){
 const chosen=select(),files=new Set(chosen.map(entry=>entry.file)),staying=new Set([root,...others].flatMap(entries).filter(entry=>!files.has(entry.file)).flatMap(entry=>entry.digests)),only=new Set(chosen.flatMap(entry=>entry.digests).filter(digest=>!staying.has(digest)));
 console.log(`entry files ${chosen.length}, unit keys ${new Set(chosen.map(entry=>entry.key)).size}, objects named by nothing else ${only.size}, ${gib(size(only))} on disk`);
 for(let index=0;index<Math.min(10,chosen.length);index++){const entry=chosen[Math.floor(index*chosen.length/Math.min(10,chosen.length))]!;console.log(`  ${new Date(entry.mtimeMs).toISOString().slice(0,16)}  ${entry.key.slice(0,12)}  ${entry.crate}`);}
}else if(verb==="move"){
 quiet();
 const chosen=select(),folder=join(dirname(root),`cleared-units-${new Date().toISOString().replace(/[-:]/g,"").slice(0,15)}`);mkdirSync(folder,{recursive:true});
 writeFileSync(join(folder,"moved.json"),JSON.stringify({root,entries:chosen.map(entry=>({path:relative(root,entry.file),digests:entry.digests}))}));
 for(const entry of chosen){const target=join(folder,relative(root,entry.file));mkdirSync(dirname(target),{recursive:true});renameSync(entry.file,target);}
 console.log(`moved ${chosen.length} entry files to ${folder}`);
}else if(verb==="back"||verb==="reclaim"){
 const folder=words[1]!,moved=JSON.parse(readFileSync(join(folder,"moved.json"),"utf8")) as {root:string;entries:{path:string;digests:string[]}[]};
 if(moved.root!==root)throw Error("the folder was moved out of another cache root");
 if(verb==="back"){
  let restored=0;
  for(const row of moved.entries){const from=join(folder,row.path),to=join(root,row.path);if(existsSync(from)){mkdirSync(dirname(to),{recursive:true});renameSync(from,to);restored++;}}
  console.log(`restored ${restored} entry files`);
 }else{
  quiet();
  const report=await reclaimCasObjectsV1({root:cas,policy:CAS_POLICY_V1,objectPath:(hash:string)=>casObjectPathV1(cas,hash)},moved.entries.flatMap(row=>row.digests),{held:stayingDigests()});
  console.log(JSON.stringify(report));
 }
}else throw Error("verbs: list, move, back <folder>, reclaim <folder>");
