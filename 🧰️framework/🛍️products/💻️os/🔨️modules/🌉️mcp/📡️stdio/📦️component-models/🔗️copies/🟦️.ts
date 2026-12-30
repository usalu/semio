import {createHash} from "node:crypto";
import {createReadStream,createWriteStream,statfsSync} from "node:fs";
import {lstat,mkdir,readdir,rename,rm,stat} from "node:fs/promises";
import {homedir} from "node:os";
import {basename,dirname,join,posix,sep,win32} from "node:path";
import {pipeline} from "node:stream/promises";
import {acquireResourceLease,type ResourceLease,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import host from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🧬️schema/🔣️.json" with {type:"json"};
import modelSchema from "../../../../🔌️plugin/📦️model/🧬️schema/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Protocol.const,layout=modelSchema.definitions.Layout.const;
const reserve=host.definitions.Protocol.const,generationPattern=new RegExp(`^[a-f0-9]{${layout.generationLength}}$`,"u");

/** 🧾️ One verified model inside a retained artifact task: its root, its complete roster and the proof that it is still unchanged. */
export type McpModelCopySourceV1=Readonly<{pluginId:string;root:string;files:readonly string[];recheck:()=>Promise<void>}>;
/** 🔗️ Private roots in the order of the sources, owned until `release`. */
export type McpModelCopiesV1=Readonly<{roots:readonly string[];release:()=>Promise<void>}>;
export type McpModelCopyPortsV1=Readonly<{lease:typeof acquireResourceLease;space:(path:string)=>Readonly<{free:number;capacity:number}>;report:(line:string)=>void}>;

const systemPorts:McpModelCopyPortsV1={
 lease:acquireResourceLease,
 space:path=>{const row=statfsSync(path);return{free:row.bavail*row.bsize,capacity:row.blocks*row.bsize};},
 report:line=>{process.stderr.write(`[semio-os-mcp] ${line}\n`);},
};

const absent=(error:unknown):boolean=>(error as NodeJS.ErrnoException).code==="ENOENT";
const names=async(path:string):Promise<string[]>=>{try{return await readdir(path);}catch(error){if(absent(error))return[];throw error;}};
const present=async(path:string):Promise<boolean>=>{try{await lstat(path);return true;}catch(error){if(absent(error))return false;throw error;}};

/** 🏠️ The one folder per user and machine that every session shares, below the user cache of the operating system, which the repository collectors count but never clear.
 * @see https://specifications.freedesktop.org/basedir-spec/latest/ */
export function mcpModelCopiesRootV1(home:string=homedir(),platform:string=process.platform,environment:Readonly<Record<string,string|undefined>>=process.env):string{
 const rule:Readonly<{folder:readonly string[];environment?:string}>=policy.cacheHome[platform==="darwin"||platform==="win32"?platform:"linux"],path=platform==="win32"?win32:posix,stated=rule.environment===undefined?undefined:environment[rule.environment];
 return path.join(stated!==undefined&&path.isAbsolute(stated)?stated:path.join(home,...rule.folder),...policy.name);
}

/** 🗃️ Owns shared verified model copies below `root`. An owner holds a shared lease per copy, which the kernel drops with its process; taking and removing are serialised by one writer lease per plugin directory, and only the exclusive owner lease allows a removal. A process keeps the claims of its latest ended holding while another one lives, because the native child of the superseded admission may still read them. */
export function createMcpModelCopyStoreV1(root:string,ports:McpModelCopyPortsV1=systemPorts){
 let live=0,lingering:ResourceLease[]=[];
 const key=(directory:string):string=>createHash("sha256").update(directory.slice(root.length).replaceAll("\\","/")).digest("hex").slice(0,layout.generationLength);
 const leases=join(root,policy.leases),ownerOf=(directory:string,generation:string):string=>`${policy.ownerResource}${key(directory)}.${generation}`;
 const writing=async<T>(directory:string,signal:AbortSignal,control:ResourceLeaseControl|undefined,timeoutMs:number|undefined,body:()=>Promise<T>):Promise<T>=>{
  const lease=await ports.lease({directory:leases,resource:policy.writerResource+key(directory),mode:"exclusive",signal,...(control?{control}:{}),...(timeoutMs===undefined?{}:{timeoutMs})});
  try{return await body();}finally{lease.release();}
 };
 const unowned=async(directory:string,generation:string,signal:AbortSignal):Promise<ResourceLease|undefined>=>{
  try{return await ports.lease({directory:leases,resource:ownerOf(directory,generation),mode:"exclusive",signal,timeoutMs:0});}
  catch{signal.throwIfAborted();return undefined;}
 };
 const retire=async(directory:string,generation:string):Promise<void>=>{
  const retired=join(directory,policy.retiredPrefix+generation);
  await rm(retired,{recursive:true,force:true});
  await rename(join(directory,generation),retired);
  await rm(retired,{recursive:true,force:true});
 };
 const sweepDirectory=async(directory:string,signal:AbortSignal):Promise<void>=>{
  for(const name of await names(directory)){
   if(name.startsWith(policy.partialPrefix)||name.startsWith(policy.retiredPrefix))await rm(join(directory,name),{recursive:true,force:true});
   if(!generationPattern.test(name))continue;
   const alone=await unowned(directory,name,signal);
   if(alone)try{await retire(directory,name);}finally{alone.release();}
  }
 };
 const sweep=async():Promise<void>=>{
  for(const mode of await names(join(root,"browser")))for(const plugin of await names(join(root,"browser",mode,layout.directory))){
   const directory=join(root,"browser",mode,layout.directory,plugin),signal=AbortSignal.timeout(policy.releaseTimeoutMilliseconds);
   try{await writing(directory,signal,undefined,0,()=>sweepDirectory(directory,signal));}catch{}
  }
 };
 const stepped=(source:McpModelCopySourceV1,control:ResourceLeaseControl)=>{
  const started=Date.now();let unreported=0;
  return async(bytes:number):Promise<void>=>{
   unreported+=bytes;
   if(bytes&&unreported<policy.progressBytes)return;
   unreported=0;await control.publish({resource:policy.writerResource+source.pluginId,mode:"exclusive",elapsedMs:Date.now()-started});
  };
 };
 const digest=async(path:string,signal:AbortSignal,step:(bytes:number)=>Promise<void>):Promise<string>=>{
  const hash=createHash("sha256");await step(0);
  for await(const chunk of createReadStream(path,{signal})){hash.update(chunk);await step((chunk as Buffer).length);}
  return hash.digest("hex");
 };
 const identical=async(source:McpModelCopySourceV1,target:string,control:ResourceLeaseControl):Promise<boolean>=>{
  const step=stepped(source,control);
  if(JSON.stringify((await names(target)).sort())!==JSON.stringify([...source.files].sort()))return false;
  for(const file of source.files){
   const facts=await lstat(join(target,file));
   if(!facts.isFile()||await digest(join(target,file),control.signal,step)!==await digest(join(source.root,file),control.signal,step))return false;
  }
  return true;
 };
 const write=async(source:McpModelCopySourceV1,partial:string,control:ResourceLeaseControl):Promise<void>=>{
  const step=stepped(source,control);
  await mkdir(partial,{recursive:true,mode:0o700});
  for(const file of source.files){
   if(file!==basename(file))throw Error("Flat model roster required");
   await step(0);
   const hash=createHash("sha256");
   await pipeline(createReadStream(join(source.root,file)),async function*(chunks:AsyncIterable<Buffer>){
    for await(const chunk of chunks){hash.update(chunk);await step(chunk.length);yield chunk;}
   },createWriteStream(join(partial,file),{flags:"wx",mode:0o600}),{signal:control.signal});
   if(await digest(join(partial,file),control.signal,step)!==hash.digest("hex"))throw Error(`Model copy of ${file} differs from its source`);
  }
  await source.recheck();
 };
 const take=(source:McpModelCopySourceV1,directory:string,claims:ResourceLease[],control:ResourceLeaseControl):Promise<void>=>{
  const generation=basename(source.root),target=join(directory,generation),partial=join(directory,policy.partialPrefix+generation);
  return writing(directory,control.signal,control,undefined,async()=>{
   await rm(partial,{recursive:true,force:true});
   if(await present(target)&&!await identical(source,target,control)){
    const alone=await unowned(directory,generation,control.signal);
    if(!alone)throw Error(`Model copy ${generation} differs from its source while it is held`);
    try{await retire(directory,generation);}finally{alone.release();}
   }
   claims.push(await ports.lease({directory:leases,resource:ownerOf(directory,generation),mode:"shared",signal:control.signal,control}));
   if(await present(target))return;
   try{await write(source,partial,control);await rename(partial,target);}
   catch(error){await rm(partial,{recursive:true,force:true});throw error;}
  });
 };
 const room=async(sources:readonly McpModelCopySourceV1[],targets:readonly string[]):Promise<void>=>{
  let needed=0;
  for(const[index,source]of sources.entries())if(!await present(targets[index]!))for(const file of source.files)needed+=(await stat(join(source.root,file))).size;
  if(!needed)return;
  const{free,capacity}=ports.space(root),floor=Math.max(reserve.reserveFloorBytes,Math.min(reserve.reserveCeilingBytes,Math.floor(capacity*reserve.reservePercent/100)));
  if(free<floor+needed)throw Error((["en","de"] as const).map(language=>schema.definitions.NoRoom.const[language].replace("{needed}",String(needed)).replace("{free}",String(free)).replace("{floor}",String(floor))).join(" / "));
 };
 const drop=async(claims:readonly ResourceLease[]):Promise<void>=>{
  try{for(const claim of claims)claim.release();await sweep();}catch(error){ports.report(String(error));}
 };
 const settle=(claims:ResourceLease[],served:boolean):Promise<void>=>{
  const others=--live>0;
  const retired=others?served?lingering:claims:[...lingering,...claims];
  lingering=others?served?claims:lingering:[];
  return drop(retired);
 };
 return Object.freeze({
  /** 🤝️ Claims one verified copy per source, or reports once why the image has to stay open and answers `undefined`. */
  async take(sources:readonly McpModelCopySourceV1[],control:ResourceLeaseControl):Promise<McpModelCopiesV1|undefined>{
   const claims:ResourceLease[]=[];live++;
   try{
    await mkdir(root,{recursive:true,mode:0o700});
    const directories=sources.map(source=>join(root,...dirname(source.root).split(sep).slice(-4))),targets=sources.map((source,index)=>join(directories[index]!,basename(source.root)));
    if(targets.some(target=>target.length>layout.maximumPathUnits))throw Error("Model copy path exceeds the native bound");
    await room(sources,targets);
    for(const[index,source]of sources.entries())await take(source,directories[index]!,claims,control);
    await sweep();
    let released:Promise<void>|undefined;
    return Object.freeze({roots:Object.freeze(targets),release:()=>released??=settle(claims,true)});
   }catch(error){
    await settle(claims,false);
    control.signal.throwIfAborted();
    ports.report((["en","de"] as const).map(language=>schema.definitions.Refused.const[language].replace("{reason}",error instanceof Error?error.message:String(error))).join(" / "));
    return undefined;
   }
  },
  sweep,
 });
}

const stores=new Map<string,ReturnType<typeof createMcpModelCopyStoreV1>>();
/** 🔁️ The one store of this process for a root, so that successive admissions count as holdings of one owner. */
export function mcpModelCopyStoreV1(root:string=mcpModelCopiesRootV1()):ReturnType<typeof createMcpModelCopyStoreV1>{
 let store=stores.get(root);
 if(!store)stores.set(root,store=createMcpModelCopyStoreV1(root));
 return store;
}
