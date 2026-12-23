/** 🔒️ Stages a group of stale workspace locks, generated at the moment it can land: resolved offline from the filled store and verified with `--locked`; a new registry entry must come from crates.io with a checksum and is pinned to a version the old, root or `✏️s` lock already uses where the dependents allow it; no existing entry is upgraded. `✏️s` comes first, then quiet locks (oldest write), bridges before the rest. Usage, from the repository root: bun <this file> <new stage directory> <new scratch directory> [size=8] [stale list of fleet-native-lock-stale.ts, which skips the slow listing]. */
import {mkdirSync,readFileSync,statSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const [stage,scratch,sizeText="8",list]=process.argv.slice(2) as string[],root=process.cwd(),size=Number(sizeText),began=Date.now();
const load=(path:string)=>import(pathToFileURL(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build",path)).href);
const {lockCheckV1}=await load("🚧️limits/🔒️lock/🟦️.ts"),{stageLockWorkspacesV1}=await load("🚉️land/🎭️stage-run/🔒️lock/🫧️owners/🟦️.ts");
const run=(command:string[])=>Bun.spawnSync(command,{cwd:root,stdout:"pipe",stderr:"pipe"});
const manifests=run(["find",".","-name","node_modules","-prune","-o","-name","target","-prune","-o","-name",".cache","-prune","-o","-name",".🧬semio","-prune","-o","-name","Cargo.toml","-print"]).stdout.toString().trim().split("\n").map(path=>path.slice(2));
async function listing(){
const parsed=new Map<string,unknown>(),toml=(source:string)=>parsed.get(source)??parsed.set(source,Bun.TOML.parse(source)).get(source);
return [...stageLockWorkspacesV1(root,manifests)].filter(([directory,{members}]:any)=>directory!=="."&&lockCheckV1(root,members,{toml}).some((one:any)=>one.detail.lock===directory+"/Cargo.lock")).map(([directory]:any)=>directory as string);
}
const stale:string[]=list?JSON.parse(readFileSync(list,"utf8")).stale.filter((directory:string)=>!directory.includes("🤖️generated")):await listing();
if(!stale.includes("✏️s"))stale.push("✏️s");
const rank=(directory:string)=>directory==="✏️s"?0:directory.includes("/🏭️bridge/")?1:2;
const written=(directory:string)=>statSync(join(root,directory,"Cargo.lock")).mtimeMs;
stale.sort((a,b)=>rank(a)-rank(b)||written(a)-written(b));
type Entry={name:string;version:string;source?:string;checksum?:string};
const registry=(text:string)=>((Bun.TOML.parse(text) as any).package??[]).filter((one:Entry)=>one.source) as Entry[];
const id=(one:Entry)=>`${one.name} ${one.version}`;
const compatible=(version:string)=>{const[major,minor,patch]=version.split(/[.+-]/u);return major!=="0"?major!:minor!=="0"?`0.${minor}`:`0.0.${patch}`;};
const shared=["Cargo.lock","✏️s/Cargo.lock"].map(path=>registry(readFileSync(join(root,path),"utf8")));
const newer=(a:string,b:string)=>Bun.semver.order(a,b)>0;
const staged:{path:string;text:string}[]=[],skipped:string[]=[],fresh=new Set<string>();
for(const directory of stale){
 if(staged.length>=size)break;
 const path=directory+"/Cargo.lock",live=readFileSync(join(root,path),"utf8"),out=join(scratch!,createHash("sha256").update(directory).digest("hex").slice(0,16),"Cargo.lock");
 mkdirSync(join(out,".."),{recursive:true});writeFileSync(out,live);
 const update=run(["repo","cargo","--store=shared","--configuration=prototype","--","update","--workspace","--offline","--manifest-path",directory+"/Cargo.toml","--config",`resolver.lockfile-path=${JSON.stringify(out)}`]);
 const cargo=(...more:string[])=>run(["repo","cargo","--store=shared","--configuration=prototype","--","update",...more,"--offline","--manifest-path",directory+"/Cargo.toml","--config",`resolver.lockfile-path=${JSON.stringify(out)}`]);
 const old=registry(live),kept=new Set(old.map(id)),tried=new Set<string>();
 for(let more=update.exitCode===0;more;){
  more=false;
  for(const one of registry(readFileSync(out,"utf8"))){
   if(kept.has(id(one))||tried.has(id(one)))continue;
   tried.add(id(one));
   const want=[old,...shared].map(lock=>lock.filter(other=>other.name===one.name&&compatible(other.version)===compatible(one.version)).map(other=>other.version)).find(list=>list.length>0)?.sort(Bun.semver.order).at(-1);
   if(want&&want!==one.version&&cargo("-p",`${one.name}@${one.version}`,"--precise",want).exitCode===0){more=true;break;}
  }
 }
 const verified=update.exitCode===0&&cargo("--workspace","--locked").exitCode===0;
 const next=readFileSync(out,"utf8"),entries=registry(next),added=entries.filter(one=>!kept.has(id(one)));
 const foreign=added.filter(one=>one.source!=="registry+https://github.com/rust-lang/crates.io-index"||!one.checksum);
 const upgraded=added.filter(one=>old.some(other=>other.name===one.name&&compatible(other.version)===compatible(one.version)&&newer(one.version,other.version)&&!entries.some(still=>id(still)===id(other))));
 if(!verified||foreign.length||upgraded.length||next===live||readFileSync(join(root,path),"utf8")!==live){skipped.push(`${directory}: ${!verified?"offline resolution failed":foreign.length?"entry not from crates.io with checksum":upgraded.length?"upgrades "+upgraded.map(id).slice(0,3).join(", "):next===live?"already current":"live moved"}`);continue;}
 for(const one of added)fresh.add(id(one));
 staged.push({path,text:next});
}
if(staged.length){
 const checkout=run(["repo","land","checkout",stage!,...staged.map(one=>one.path)]);
 if(checkout.exitCode!==0){console.log(checkout.stdout.toString(),checkout.stderr.toString());process.exit(1);}
 for(const one of staged)writeFileSync(join(stage!,"tree",one.path),one.text);
}
console.log(JSON.stringify({stale:stale.length,staged:staged.length,seconds:Math.round((Date.now()-began)/1000),skipped:skipped.length,reasons:skipped.slice(0,6),newEntries:[...fresh].sort()},null,1));
