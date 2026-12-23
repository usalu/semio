import{createHash}from"node:crypto";
import{constants}from"node:fs";
import{chmod,copyFile,lstat,mkdir,readFile,readdir,rename,rm,rmdir,statfs,writeFile}from"node:fs/promises";
import{dirname,join,resolve}from"node:path";
import{promisify}from"node:util";
import{zstdDecompress}from"node:zlib";
import type{RemoteExecutionContentV1}from"../../../../🗄️content/🟦️.ts";
import{snapshotLeaseTakeV1}from"../../../../../📸️snapshot/🔒️lease/🟦️.ts";
import{CARRIED_SOURCE_POLICY_V1 as policy,carriedEachV1,CarriedSourceErrorV1,readCarriedManifestV1,type CarriedRowV1,type CarriedSourceRequestV1}from"../🟦️.ts";

/** 🛤️ A lane that holds exactly the carried source until it is released. */
export type CarriedLaneV1=Readonly<{directory:string;log:string;release:()=>void}>;

const expand=promisify(zstdDecompress)as unknown as(data:Uint8Array,options:object)=>Promise<Uint8Array>;
const sha=(data:Uint8Array):string=>createHash("sha256").update(data).digest("hex");

async function blobOf(input:Readonly<{content:RemoteExecutionContentV1;instance:string;signal:AbortSignal}>,sha256:string,bytes:number,maximum:number):Promise<Uint8Array>{
 const blob=await input.content.read(input.instance,{hash:sha256,size:bytes},input.signal);
 if(blob===undefined||blob.length!==bytes||sha(blob)!==sha256)throw new CarriedSourceErrorV1("blob",{sha256});
 return expand(blob,{maxOutputLength:Math.max(1,maximum)}).catch(()=>{throw new CarriedSourceErrorV1("blob",{sha256});});
}

/** 📥️ Brings the lane of this machine to the state of a manifest and holds it: a file whose recorded identity still fits stays, everything the manifest does not name is removed, an equal file of the checkout is cloned, the rest comes from the packs. Every written file is hashed in the lane before it counts. One request holds the lane at a time. */
export async function receiveCarriedSourceV1(input:Readonly<{request:CarriedSourceRequestV1;checkout:string;lane:string;content:RemoteExecutionContentV1;instance:string;signal:AbortSignal;onProgress?:(done:number,total:number)=>void}>):Promise<CarriedLaneV1>{
 const{signal}=input,lane=resolve(input.lane),directory=join(lane,policy.lane.tree),statePath=join(lane,policy.lane.state);
 signal.throwIfAborted();
 const release=await snapshotLeaseTakeV1(lane,"",policy.lane.lock,process.pid,false);
 if(release===undefined)throw new CarriedSourceErrorV1("busy");
 try{
  const manifest=readCarriedManifestV1(Buffer.from(await blobOf(input,input.request.manifest,input.request.bytes,policy.limits.manifest*4)).toString("utf8")),{rows,packs}=manifest;
  if(rows.length!==input.request.files)throw new CarriedSourceErrorV1("manifest",{detail:"files"});
  await mkdir(directory,{recursive:true});
  const files=new Set(rows.map(row=>row.path)),folders=new Set<string>();
  for(const{path}of rows)for(let at=path.lastIndexOf("/");at>0;at=path.lastIndexOf("/",at-1)){const folder=path.slice(0,at);if(folders.has(folder))break;folders.add(folder);}
  const clear=async(at:string):Promise<void>=>{
   signal.throwIfAborted();
   for(const entry of await readdir(join(directory,at),{withFileTypes:true})){
    const path=at===""?entry.name:`${at}/${entry.name}`;
    if(entry.isDirectory()){await clear(path);if(!folders.has(path))await rmdir(join(directory,path));}
    else if(!entry.isFile()||!files.has(path))await rm(join(directory,path),{force:true});
   }
  };
  await clear("");
  await carriedEachV1([...folders],policy.concurrency.files,signal,async path=>{await mkdir(join(directory,path),{recursive:true});});
  const identityOf=async(path:string):Promise<string|undefined>=>{const facts=await lstat(path,{bigint:true}).catch(()=>undefined);return facts?.isFile()?`${facts.ino}.${facts.size}.${facts.mtimeNs}.${facts.ctimeNs}.${facts.mode&0o777n}`:undefined;};
  let held:Record<string,readonly[string,string]>={};
  try{held=JSON.parse(await readFile(statePath,"utf8"));}catch{}
  const state:Record<string,readonly[string,string]>={},markOf=(row:CarriedRowV1):string=>`${row.sha256}${row.executable?"x":"-"}`,open=new Set<number>();
  let done=0;
  const settle=async(row:CarriedRowV1):Promise<void>=>{
   const path=join(directory,row.path);
   if(process.platform!=="win32")await chmod(path,row.executable?0o755:0o644);
   state[row.path]=[(await identityOf(path))!,markOf(row)];
  };
  const tick=():void=>{if(++done%4096===0||done===rows.length)input.onProgress?.(done,rows.length);};
  await carriedEachV1(rows,policy.concurrency.files,signal,async(row,index)=>{
   const path=join(directory,row.path),mark=held[row.path],now=mark?.[1]===markOf(row)?await identityOf(path):undefined;
   if(now!==undefined&&now===mark![0]){state[row.path]=mark!;tick();return;}
   await rm(path,{force:true});
   const donor=join(input.checkout,row.path),facts=await lstat(donor).catch(()=>undefined);
   if(facts?.isFile()&&facts.size===row.bytes){
    const copied=await copyFile(donor,path,constants.COPYFILE_FICLONE).then(()=>readFile(path)).catch(()=>undefined);
    if(copied!==undefined&&sha(copied)===row.sha256){await settle(row);tick();return;}
    await rm(path,{force:true});
   }
   open.add(index);
  });
  let first=0;
  const needed=packs.flatMap(pack=>{const start=first;first+=pack.files;for(let index=start;index<first;index++)if(open.has(index))return[{pack,start}];return[];}),need=needed.reduce((sum,{pack})=>sum+pack.content,0);
  if(need>0){const volume=await statfs(lane),free=volume.bavail*volume.bsize;if(free<need*2)throw new CarriedSourceErrorV1("space",{need:Math.ceil(need*2/1048576),free:Math.floor(free/1048576)});}
  await carriedEachV1(needed,policy.concurrency.packs,signal,async({pack,start})=>{
   const bytes=await blobOf(input,pack.sha256,pack.bytes,pack.content);
   if(bytes.length!==pack.content)throw new CarriedSourceErrorV1("blob",{sha256:pack.sha256});
   let at=0;
   for(let index=start;index<start+pack.files;index++){
    const row=rows[index]!,part=bytes.subarray(at,at+=row.bytes);
    if(!open.has(index))continue;
    if(sha(part)!==row.sha256)throw new CarriedSourceErrorV1("content",{path:row.path});
    await writeFile(join(directory,row.path),part,{flag:"wx"});
    await settle(row);tick();
   }
  });
  const temporary=`${statePath}.tmp`;
  await mkdir(dirname(statePath),{recursive:true});
  await writeFile(temporary,JSON.stringify(state));
  await rename(temporary,statePath);
  signal.throwIfAborted();
  return{directory,log:join(lane,policy.lane.log),release};
 }catch(error){release();throw error;}
}
