/** 🕳️ Writes every Rust gap of the whole live tree beside itself: `rust-gaps-on-live.tsv` (kind, target, importer, line), `rust-gaps-open.txt` (the missing files) and `broken-folder-names.txt` (folders with lost characters, whose sources are not judged). Reads only otherwise. The mirror links into live, so it runs only through `rust-gaps-on-live.sh`, which forbids every write there and copies the lists back. */
import {execFileSync} from "node:child_process";
import {cpSync,existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,renameSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {join,resolve} from "node:path";

const out=process.env.RUST_GAPS_OUT;
if(!out)throw new Error("start it with rust-gaps-on-live.sh");
const root=resolve(import.meta.dir,"../".repeat(7)),limits="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits",own=`${limits}/🦀️new-rust-gaps`;
const stages=join(homedir(),".local/share/semio"),mirror=realpathSync(mkdtempSync(join(tmpdir(),"rust-gaps-on-live-")));
const DELETED_ON_PURPOSE="🗺️surface/🎨️paint/✍️gesture/🪢️compaction/🧪️tests/🦀️.rs";
/** 🪞️ Links the live checkout into the mirror, real only along the given paths, which take the files of a stage that has not landed. */
const overlay=(tree:string,paths:readonly string[]):void=>{
 const unlink=(path:string):void=>{
  const parts=path.split("/");
  for(let at=0;at<parts.length;at++){
   const folder=join(mirror,...parts.slice(0,at));
   if(at>0&&lstatSync(folder,{throwIfNoEntry:false})?.isSymbolicLink()){const real=realpathSync(folder);rmSync(folder);mkdirSync(folder);for(const name of readdirSync(real))symlinkSync(join(real,name),join(folder,name));}
   else if(!existsSync(folder))mkdirSync(folder,{recursive:true});
  }
 };
 for(const path of paths){unlink(path);rmSync(join(mirror,path),{force:true,recursive:true});cpSync(join(tree,path),join(mirror,path),{recursive:true});}
};
const staged=(stage:string):Readonly<{tree:string;paths:readonly string[]}>|undefined=>{
 const file=join(stages,stage,"stage.json");
 return existsSync(file)?{tree:join(stages,stage,"tree"),paths:Object.keys(JSON.parse(readFileSync(file,"utf8")).bases)}:undefined;
};
try{
 for(const name of readdirSync(root))symlinkSync(join(root,name),join(mirror,name));
 const cargo="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts",owner=staged("membership-two-owners-stage"),check=staged("rust-references-stage");
 if(owner&&!readFileSync(join(root,cargo),"utf8").includes("cargoWorkspaceForManifestReadingV1"))overlay(owner.tree,owner.paths);
 if(check)overlay(check.tree,check.paths);
 const {newRustGapsV1}=await import(join(mirror,own,"🟦️.ts"));
 const {diskTreeV1,searchNamingV1}=await import(join(mirror,own,"🔌️adapters/🟦️.ts"));
 const {gitIgnoredV1}=await import(join(mirror,limits,"🕳️missing-targets/🟦️.ts"));
 const disk=diskTreeV1(root),manifests=new Map<string,string|undefined>(),present=new Map<string,boolean>();
 const after={list:disk.list,has:(path:string)=>present.get(path)??(present.set(path,disk.has(path)),present.get(path)!),read:(path:string)=>{if(!path.endsWith("Cargo.toml"))return disk.read(path);if(!manifests.has(path))manifests.set(path,disk.read(path));return manifests.get(path);}};
 const changed=execFileSync("git",["-c","core.quotePath=false","ls-files","-z","--cached","--others","--exclude-standard","--","*.rs","*Cargo.toml"],{cwd:root,encoding:"utf8",maxBuffer:1<<28}).split("\0").filter(Boolean);
 let shown=Date.now();
 const {gaps}=await newRustGapsV1({before:{has:()=>false,read:()=>undefined,list:()=>[]},after,changed,naming:searchNamingV1(root),ignored:(paths:string[])=>gitIgnoredV1(root,paths),progress:(done:number,total:number)=>{if(Date.now()-shown>30_000){shown=Date.now();console.error(`${done}/${total}`);}}});
 const put=(name:string,text:string):void=>{const file=join(out,name),part=`${file}.${process.pid}.part`;writeFileSync(part,text);renameSync(part,file);};
 put("rust-gaps-on-live.tsv","kind\ttarget\timporter\tline\n"+gaps.map((gap:any)=>`${gap.kind}\t${gap.target}\t${gap.importer}\t${gap.line}\n`).join(""));
 const open=[...new Set<string>(gaps.filter((gap:any)=>!gap.kind.startsWith("membership")&&!gap.target.endsWith(DELETED_ON_PURPOSE)).map((gap:any)=>gap.target))].sort();
 put("rust-gaps-open.txt",open.map(path=>path+"\n").join(""));
 const broken=[...new Set(changed.flatMap(path=>{const parts=path.split("/").slice(0,-1),at=parts.findIndex(part=>part.includes("\uFFFD"));return at<0?[]:[parts.slice(0,at+1).join("/")];}))].sort();
 put("broken-folder-names.txt",broken.map(path=>path+"\n").join(""));
 const kinds:Record<string,number>={};
 for(const gap of gaps)kinds[gap.kind]=(kinds[gap.kind]??0)+1;
 console.log(`${new Date().toISOString()} gaps ${gaps.length} ${Object.entries(kinds).sort().map(([kind,count])=>`${kind}=${count}`).join(" ")} open-files ${open.length}`);
}finally{rmSync(mirror,{recursive:true,force:true});}
