import {test} from "bun:test";
import {execFileSync} from "node:child_process";
import {existsSync,readFileSync,readdirSync,lstatSync} from "node:fs";
import {userInfo} from "node:os";
import {join,resolve} from "node:path";

const root=resolve(import.meta.dir,...Array(7).fill(".."));
const sh=(command:string)=>{try{return execFileSync("/bin/sh",["-c",command],{encoding:"utf8",maxBuffer:32<<20,timeout:420_000});}catch(error){return String((error as{stdout?:string}).stdout??"");}};
const quote=(path:string)=>"'"+path.replace(/'/gu,"'\\''")+"'";
const list=(path:string)=>{try{return readdirSync(path);}catch{return [];}};
const sizes=(folder:string)=>Object.fromEntries(sh(`cd ${quote(folder)} 2>/dev/null && du -sk -- * 2>/dev/null`).trim().split("\n").filter(Boolean).map(line=>{const [kib,name]=line.split("\t");return [name!,+(Number(kib)/1048576).toFixed(2)];}));

/** 🔬️ Read-only: what the dependencies image of this machine holds (current against other package versions, dependency generations and their retirement plan) and which checkout owns each folder below `~/.l`. Prints one line `PROBE {json}`; changes nothing. */
test("probe the dependencies image and the short bases",async()=>{
 const store=join(root,".cache","b","d","m"),report:Record<string,unknown>={root};
 if(existsSync(store)){
  const collection=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection/🟦️.ts"));
  const pointers=collection.readDependencyPointersV1(store),bound=collection.readDependencyBindingFactsV1(store)?.bound??[];
  const locked=new Set<string>();
  for(const lock of sh(`find ${quote(root)} -name bun.lock -not -path '*/node_modules/*' -not -path '*/.*' 2>/dev/null`).trim().split("\n").filter(Boolean))for(const match of readFileSync(lock,"utf8").matchAll(/\["((?:@[^/"]+\/)?[^@"/]+)@([^"]+)"/gu))locked.add(match[1]+"@"+match[2]);
  const cache=join(store,"bun-cache"),packages:Record<string,number>={};
  for(const [name,gib] of Object.entries(sizes(cache)))if(name.startsWith("@"))for(const [inner,size] of Object.entries(sizes(join(cache,name))))packages[name+"/"+inner]=size;else packages[name]=gib;
  const versions=Object.entries(packages).filter(([name])=>/@[0-9]/u.test(name)).map(([name,gib])=>({id:name.split("@@")[0]!,gib})),held=versions.filter(row=>locked.has(row.id)),other=versions.filter(row=>!locked.has(row.id)),sum=(rows:readonly{gib:number}[])=>+rows.reduce((total,row)=>total+row.gib,0).toFixed(2);
  report.store=sizes(store);
  report.bunCache={lockedVersions:locked.size,inLock:{count:held.length,gib:sum(held)},notInLock:{count:other.length,gib:sum(other),largest:other.sort((a,b)=>b.gib-a.gib).slice(0,8)},manifests:sum(Object.entries(packages).filter(([name])=>!/@[0-9]/u.test(name)).map(([,gib])=>({gib})))};
  report.generations={sizes:sizes(join(store,"j")),current:pointers?.current,bound,retained:pointers?.retained.length,plan:collection.inspectDependencyGenerationCollectionV1(store)};
  report.blobs=sh(`cd ${quote(join(store,"remote-execution","blobs"))} 2>/dev/null && find . -type f -exec stat -f %m {} + | sort -n | sed -n '1p;$p'`).trim().split("\n");
 }
 const short=join(userInfo().homedir,".l"),mounts=sh("mount"),table=sh("ps -axo pid=,command="),open=sh("lsof -nP 2>/dev/null | grep -F /.l/ | awk '{print $1\" \"$2\" \"$NF}'");
 report.short=list(short).filter(name=>/^[0-9a-f]{4}$/u.test(name)).map(hash=>{
  const folder=join(short,hash),marker=(()=>{try{return JSON.parse(readFileSync(folder+".checkout","utf8")).root as string;}catch{return undefined;}})();
  const newest=sh(`find ${quote(folder)} -xdev -maxdepth 4 -exec stat -f %m {} + 2>/dev/null | sort -n | tail -1`).trim();
  return {hash,root:marker??null,rootExists:marker===undefined?null:existsSync(marker),lastWrite:newest?new Date(Number(newest)*1000).toISOString():null,entries:list(folder).slice(0,12),lanes:list(join(folder,"s")).filter(name=>name.endsWith(".lane.json")).map(name=>{try{return JSON.parse(readFileSync(join(folder,"s",name),"utf8")).root??name;}catch{return name;}}),mounted:mounts.split("\n").filter(line=>line.includes(`/.l/${hash}/`)).length,imageGiB:sh(`du -sk ${quote(folder)}/x/*/fixed.dmg ${quote(folder)}/x/*/*.sparseimage 2>/dev/null | awk '{s+=$1} END {printf "%.2f", s/1048576}'`),processes:table.split("\n").filter(line=>line.includes(`/.l/${hash}/`)||(marker!==undefined&&marker!==root&&line.includes(marker))).slice(0,4).map(line=>line.slice(0,160)),openFiles:open.split("\n").filter(line=>line.includes(`/.l/${hash}/`)).slice(0,4),deviceSame:(()=>{try{return lstatSync(folder).dev;}catch{return null;}})()};
 });
 console.log("PROBE "+JSON.stringify(report));
},900_000);
