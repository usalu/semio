/** 🧹️ Removes from one idle compiler lane only the build outputs of one norm's own crates (`semio-s-artifact-norm-<norm>` and `-<norm>-*`): each crate folder of `<profile>/build` goes whole, so its fingerprints and outputs leave together, with its `<profile>/incremental` sessions. Without --go it only reports. Run from the repository root: `bun <ticket>/lane-drop-norm.ts <lane> <norm> [--go]`; `--root=<cache>/m/u` points at a made-up lane for the test and is refused below the compiler images `.cache/b`. @see ./tooling-slot-scripts/retire-idle-lane.ts */
import{lstatSync,readdirSync,realpathSync,rmSync}from"node:fs";
import{join,resolve,sep}from"node:path";

const[id,norm]=process.argv.slice(2).filter(argument=>!argument.startsWith("--")),go=process.argv.includes("--go"),fake=process.argv.find(argument=>argument.startsWith("--root="))?.slice(7);
if(!id||!norm||!/^[a-z]+[0-9][a-z0-9]*$/u.test(norm))throw Error("usage: lane-drop-norm.ts <lane> <norm> [--go]; a norm id is letters followed by digits, such as en1996");
const cache=resolve(process.cwd(),".cache"),root=fake===undefined?join(cache,"b","r","m","u"):realpathSync(fake);
if(fake!==undefined&&(root+sep).startsWith(join(cache,"b")+sep))throw Error("--root is for made-up lanes, never a compiler lane of the repository");
const base=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache";
const lane=await import(base+"/🧵️lane/🟦️.ts"),{tryClaimV1}=await import(base+"/🔒️lock/🟦️.ts");
const paths=lane.lanePathsV1(root,id);
const ports=fake===undefined?await(await import(base+"/🧵️lane/🏊️pool/🧩️image/🟦️.ts")).laneImagePortsV1(root):undefined;
if(fake===undefined&&ports?.holders===undefined)throw Error("lane image ports with a holder census required");

const folders=(directory:string):string[]=>{try{return readdirSync(directory,{withFileTypes:true}).filter(entry=>entry.isDirectory()).map(entry=>entry.name).sort();}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return[];throw error;}};
const ownerOf=(crate:string)=>/^semio-s-artifact-norm-([a-z0-9]+)(?:-[a-z0-9-]+)?$/u.exec(crate)?.[1];
function select(){
 const picked:{crate:string;path:string}[]=[],kept=new Set<string>();
 const profiles=folders(paths.base).flatMap(name=>[join(paths.base,name),...folders(join(paths.base,name)).filter(child=>child!=="build"&&child!=="incremental").map(child=>join(paths.base,name,child))]);
 for(const profile of profiles)for(const kind of["build","incremental"]as const)for(const name of folders(join(profile,kind))){
  const crate=kind==="build"?name:name.replace(/-[0-9a-z]+$/u,"").replaceAll("_","-"),owner=ownerOf(crate);
  if(owner===norm)picked.push({crate,path:join(profile,kind,name)});
  else if(/(^|-)norm(-|$)/u.test(crate)&&(crate.includes(norm)||owner===undefined||!/[0-9]/u.test(owner)))kept.add(crate);
 }
 return{picked,kept:[...kept].sort()};
}
function measure(directories:readonly string[]){
 const inodes=new Map<string,{seen:number;links:number;bytes:number}>();let entries=0;
 const walk=(path:string)=>{const facts=lstatSync(path);entries++;if(facts.isDirectory()){for(const name of readdirSync(path))walk(join(path,name));inodes.set(facts.dev+":"+facts.ino,{seen:1,links:1,bytes:facts.blocks*512});return;}const key=facts.dev+":"+facts.ino,row=inodes.get(key);if(row)row.seen++;else inodes.set(key,{seen:1,links:facts.nlink,bytes:facts.blocks*512});};
 directories.forEach(walk);
 return{entries,bytes:[...inodes.values()].reduce((sum,row)=>sum+(row.seen>=row.links?row.bytes:0),0)};
}
const busy=async()=>{
 if(lane.laneLiveV1(paths,Date.now(),undefined,false))return"a build is in the lane";
 if(ports!==undefined&&await ports.holders!({mountPoint:paths.base,directory:`${ports.directory}/s/${id}`,image:`${ports.directory}/s/${id}/fixed.dmg`}as never)>0)return"a process holds the lane";
 return undefined;
};
const report=(removed:boolean,refused:string|undefined,selection:ReturnType<typeof select>,size:ReturnType<typeof measure>)=>console.log(JSON.stringify({lane:id,norm,removed,...refused===undefined?{}:{refused},crates:new Set(selection.picked.map(row=>row.crate)).size,folders:selection.picked.length,entries:size.entries,mebibytes:Math.round(size.bytes/1048576),keptNormNames:selection.kept}));

if(!folders(join(root,"l")).includes(id))throw Error(`no lane ${id} below ${root}`);
const claim=go?tryClaimV1(join(root,"locks"),"lane-"+id):undefined;
try{
 const refused=go&&claim===undefined?"the lane claim is taken":await busy(),selection=select(),size=measure(selection.picked.map(row=>row.path));
 const removing=go&&refused===undefined;
 if(removing)for(const row of selection.picked)rmSync(row.path,{recursive:true,force:true});
 report(removing,refused,selection,size);
 process.exitCode=go&&refused!==undefined?3:0;
}finally{claim?.release();}
process.exit();
