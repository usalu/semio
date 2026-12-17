import {constants, closeSync, existsSync, fstatSync, lstatSync, openSync, readFileSync, readdirSync, renameSync, writeFileSync, mkdirSync, fsyncSync} from "node:fs";
import {createHash} from "node:crypto";
import {dirname, join, relative, resolve, sep} from "node:path";
import {pathToFileURL} from "node:url";

const workspace=process.cwd(), expectedWorkspace="/Users/ueli/Documents/semio", id="b37fc07ad2465de824c206bd4e56a2021fa893154af1d8fd4f5328b9f844d6a4";
const graph=join(workspace,".cache/b/g/m"), catalog=join(graph,"retired"), data=join(catalog,id+".d"), intentPath=join(catalog,id+".json"), original=join(graph,"inference/np");
const generated=join(workspace,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER","🗑️generated"), saved=join(generated,id+".json"), backup=join(generated,id+".backup.json");
const fail=(message:string):never=>{throw Error(message);};
const stamp=(x:ReturnType<typeof lstatSync>)=>[x.dev,x.ino,x.mode,x.nlink,x.size,x.mtimeNs,x.ctimeNs].join(":");
const identity=(x:ReturnType<typeof lstatSync>)=>[x.dev,x.ino,x.mode].join(":");
const digest=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex");
const info=(p:string)=>lstatSync(p,{bigint:true});
function absent(p:string){try{info(p);fail("Expected absent: "+p)}catch(e){if((e as NodeJS.ErrnoException).code!=="ENOENT")throw e;}}
function inspect(){
 if(resolve(workspace)!==expectedWorkspace)fail("Exact workspace required");
 const raw=readFileSync(intentPath), value=JSON.parse(raw.toString("utf8"));
 if(value.version!==1||value.committed!==false||value.plan.source!=="inference/np"||digest(JSON.stringify(value.plan))!==id)fail("Exact uncommitted retirement intent required");
 absent(original);
 const root=info(graph), directory=info(data), intentStat=info(intentPath);
 if(!root.isDirectory()||!directory.isDirectory()||!intentStat.isFile()||intentStat.nlink!==1n||directory.dev!==root.dev||intentStat.dev!==root.dev||identity(directory)!==value.plan.identity)fail("Original graph ownership required");
 const members=new Map<string,any>(value.plan.members.map((x:any)=>[x.path,x])), directories=new Map<string,string>(value.plan.directories.map((x:any)=>[x.path,x.identity]));
 if(members.size!==2996||directories.size!==626||directories.get("")!==value.plan.identity)fail("Exact planned inventory required");
 const seen=new Set<string>(), seenDirs=new Set<string>(), extras:string[]=[], records:{path:string;stamp:string;hash:string}[]=[];
 function walk(dir:string){
  const rel=relative(data,dir).split(sep).join("/"), before=info(dir);if(!before.isDirectory()||before.isSymbolicLink()||before.dev!==root.dev||directories.get(rel)!==identity(before))fail("Directory identity mismatch: "+rel);seenDirs.add(rel);
  const names=readdirSync(dir).sort();for(const name of names){const file=join(dir,name), local=relative(data,file).split(sep).join("/"), stat=info(file);if(stat.isSymbolicLink()||stat.dev!==root.dev)fail("Foreign graph leaf: "+local);if(stat.isDirectory()){walk(file);continue;}if(!stat.isFile()||stat.nlink!==1n)fail("Non-owned graph leaf: "+local);
   const member=members.get(local);if(!member){if(!/^[a-f0-9]{24}-[a-f0-9]{12}\.selection\.json$/u.test(local)||!members.has(local.replace(/\.selection\.json$/u,".json")))fail("Unknown unplanned leaf: "+local);extras.push(local);}
   const fd=openSync(file,constants.O_RDONLY|(constants.O_NOFOLLOW??0));let bytes:Buffer;try{const opened=fstatSync(fd,{bigint:true});if(stamp(opened)!==stamp(stat))fail("Changed before read: "+local);bytes=readFileSync(fd);if(stamp(fstatSync(fd,{bigint:true}))!==stamp(stat))fail("Changed during read: "+local);}finally{closeSync(fd);}
   const hash=digest(bytes);if(member){const prior=String(member.stamp).split(":"), now=stamp(stat).split(":");if(prior.length!==7||prior.some((x:string,i:number)=>i!==6&&x!==now[i])||Number(stat.size)!==member.bytes||hash!==member.hash)fail("Planned member mismatch: "+local);seen.add(local);}records.push({path:local,stamp:stamp(stat),hash});
  }
  if(stamp(info(dir))!==stamp(before)||JSON.stringify(readdirSync(dir).sort())!==JSON.stringify(names))fail("Directory changed: "+rel);
 }
 walk(data);if(seen.size!==members.size||seenDirs.size!==directories.size||extras.length!==31)fail("Incomplete exact inventory");if(stamp(info(intentPath))!==stamp(intentStat)||!readFileSync(intentPath).equals(raw))fail("Intent changed");absent(original);
 return {raw,records,extras,rootDevice:root.dev.toString(),identity:identity(directory)};
}
async function main(){
 const args=process.argv.slice(2),apply=args.includes("--apply"),quarantine=args.includes("--quarantine-sidecars");if(args.some(x=>x!=="--apply"&&x!=="--quarantine-sidecars"))fail("Unknown option");if(!apply){const result=inspect();console.log(JSON.stringify({mode:"read-only",members:result.records.length,extras:result.extras.length,identity:result.identity}));return;}
 const imp=async(p:string)=>import(pathToFileURL(join(workspace,p)).href);
 const routing=await imp("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const opening=await imp("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts");
 const partition=await imp("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts");
 const custody=await imp("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🔧️custody/🟨️.mjs");
 await routing.receiveOrOpenScriptProcessInvocationV1(process.env,"graph-retirement-rollback",async(invocation:any)=>routing.withIssuedResourceControlV1(invocation,"graph-retirement-rollback",600000,async(control:any)=>{
  const owner=await partition.openRepositoryCachePartitionV1(workspace,"graph",control,"existing");try{
   const held=await owner.withExclusiveMaintenance({version:1,wait:false},async(_port:any,actual:any)=>{
    const image=opening.repositoryCachePartitionNativeImageV1(owner);custody.requireRepositoryBuildGraphMaintenanceImageV1(image,actual);
    const result=await custody.withRepositoryBuildGraphMaintenanceWriterV1(image,actual,{kind:"canonical"},async()=>{
     await image.recheck();const check=inspect();mkdirSync(generated,{recursive:true});if(info(generated).dev.toString()!==check.rootDevice)fail("Quarantine must share graph device");absent(saved);absent(backup);
     const sidecars=join(generated,id+".sidecars");if(quarantine)absent(sidecars);
     const fd=openSync(backup,"wx",0o600);try{writeFileSync(fd,check.raw);fsyncSync(fd);}finally{closeSync(fd);}await image.recheck();const final=inspect();if(JSON.stringify(check.records)!==JSON.stringify(final.records)||!check.raw.equals(final.raw))fail("Inventory changed before rollback");
     if(quarantine)mkdirSync(sidecars,{mode:0o700});let restored=false,intentMoved=false;const moved:string[]=[];
     try{
      renameSync(data,original);restored=true;renameSync(intentPath,saved);intentMoved=true;
      if(quarantine)for(const name of final.extras){const source=join(original,name),destination=join(sidecars,name),record=final.records.find((row:any)=>row.path===name);absent(destination);if(!record||stamp(info(source))!==record.stamp||digest(readFileSync(source))!==record.hash)fail("Sidecar changed: "+name);renameSync(source,destination);moved.push(name);}
      if(identity(info(original))!==final.identity||!readFileSync(saved).equals(final.raw))fail("Rollback verification failed");absent(data);absent(intentPath);
      if(quarantine)for(const name of moved){const record=final.records.find((row:any)=>row.path===name);if(!record||digest(readFileSync(join(sidecars,name)))!==record.hash)fail("Quarantined sidecar changed: "+name);}
     }catch(error){try{for(const name of moved.reverse())renameSync(join(sidecars,name),join(original,name));if(intentMoved)renameSync(saved,intentPath);if(restored)renameSync(original,data);}catch(rollback){throw new AggregateError([error,rollback],"Rollback failed; preserve quarantine and inspect under custody");}throw error;}
     console.log(JSON.stringify({mode:"applied",members:final.records.length,extras:final.extras.length,intent:saved,backup,sidecars:quarantine?sidecars:null}));
    });if(!result.acquired)fail("Canonical graph writer is busy");
   });if(!held.acquired)fail("Graph maintenance custody is busy");
  }finally{await owner.close();}
 }));
}
await main();
