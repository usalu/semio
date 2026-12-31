import{createHash}from"node:crypto";
import{lstat,mkdir,open,readFile,readdir,readlink,rename,writeFile}from"node:fs/promises";
import{dirname,isAbsolute,join,relative,resolve,sep}from"node:path";
import{promisify}from"node:util";
import{zstdCompress}from"node:zlib";
import type{RemoteExecutionContentV1}from"../../../../🗄️content/🟦️.ts";
import{CARRIED_SOURCE_POLICY_V1 as policy,carriedEachV1,carriedManifestTextV1,carriedPacksV1,carriedPathIsV1,carriedRowsTextV1,CarriedSourceErrorV1,readCarriedSentV1,sortCarriedRowsV1,type CarriedPackV1,type CarriedRowV1,type CarriedSourceRequestV1}from"../🟦️.ts";

/** 📊️ How far sending is: the scan is complete, so many packs are in the store, or the source is sent under its manifest digest. */
export type CarriedSendProgressV1=Readonly<{phase:"scan";files:number;content:number;packs:number}>|Readonly<{phase:"upload";done:number;total:number;bytes:number}>|Readonly<{phase:"sent";manifest:string}>;

type FilesV1=Readonly<Record<string,readonly[string,string]>>;
type PacksV1=Readonly<Record<string,readonly[string,number]>>;
const compress=promisify(zstdCompress)as unknown as(data:Uint8Array,options:object)=>Promise<Uint8Array>;
const sha=(data:Uint8Array|string):string=>createHash("sha256").update(data).digest("hex");
const LEVEL={params:{100:policy.pack.level}};

const heldOf=async<T extends object>(path:string,name:string):Promise<T>=>readFile(path,"utf8").then(text=>{const held=JSON.parse(text);return(held.version===1&&typeof held[name]==="object"&&held[name]!==null?held[name]:{})as T;}).catch(()=>({})as T);

async function replace(path:string,text:string):Promise<void>{
 await mkdir(dirname(path),{recursive:true});
 const temporary=`${path}.${process.pid}.tmp`;
 await writeFile(temporary,text);
 await rename(temporary,path);
}

async function hashOf(path:string):Promise<string>{
 const hash=createHash("sha256"),file=await open(path);
 try{for await(const chunk of file.createReadStream({autoClose:false}))hash.update(chunk as Uint8Array);}finally{await file.close();}
 return hash.digest("hex");
}

/** 🔗️ Omits declared advisory aliases and links into excluded source paths without following them. */
export function carriedExcludedLinkV1(source:string,path:string,target:string):boolean{
 const root=resolve(source),at=relative(root,resolve(dirname(join(root,path)),target));
 if(at===""||at===".."||at.startsWith(".."+sep)||isAbsolute(at))return false;
 const normalized=at.split(sep).join("/");
 return policy.exclude.advisoryAliases.some(alias=>alias.path===path&&alias.target===normalized)
  ||normalized.split("/").some(name=>policy.exclude.names.includes(name))||policy.exclude.paths.some(path=>normalized===path||normalized.startsWith(path+"/"));
}

/** 📤️ Sends a folder to the content store by content: hashes its files (a file whose identity is unchanged since the last call keeps its hash), builds only the packs the store lacks and returns what a request carries. A file that changes while it is sent refuses the call. */
export async function sendCarriedSourceV1(input:Readonly<{source:string;ledger:string;content:RemoteExecutionContentV1;instance:string;signal:AbortSignal;onProgress?:(progress:CarriedSendProgressV1)=>void}>):Promise<CarriedSourceRequestV1>{
 const{content,instance,signal}=input,source=resolve(input.source),ledgerPath=join(input.ledger,`${sha(source).slice(0,16)}.json`),started=Date.now(),limits=policy.limits;
 signal.throwIfAborted();
 const packsPath=join(input.ledger,policy.sent.packs),knownFiles=await heldOf<FilesV1>(ledgerPath,"files"),knownPacks=await heldOf<PacksV1>(packsPath,"packs");
 const paths:string[]=[];
 const walk=async(at:string):Promise<void>=>{
  signal.throwIfAborted();
  const below:string[]=[];
  for(const entry of await readdir(join(source,at),{withFileTypes:true}).catch(error=>{throw new CarriedSourceErrorV1("unreadable",{detail:`${at||"."} ${error.code}`});})){
   const path=at===""?entry.name:`${at}/${entry.name}`;
   if(policy.exclude.names.includes(entry.name)||policy.exclude.paths.includes(path))continue;
   if(entry.isDirectory())below.push(path);
   else if(entry.isSymbolicLink()&&carriedExcludedLinkV1(source,path,await readlink(join(source,path))))continue;
   else if(!entry.isFile()||!carriedPathIsV1(path))throw new CarriedSourceErrorV1("unsupported",{path});
   else if(paths.push(path)>limits.files)throw new CarriedSourceErrorV1("limit",{name:"files",value:paths.length,maximum:limits.files});
  }
  for(const path of below)await walk(path);
 };
 await walk("");
 const rows:CarriedRowV1[]=new Array(paths.length),files:Record<string,readonly[string,string]>={};
 await carriedEachV1(paths,policy.concurrency.files,signal,async(path,index)=>{
  const facts=await lstat(join(source,path),{bigint:true}),identity=`${facts.ino}.${facts.size}.${facts.mtimeNs}.${facts.ctimeNs}`,held=knownFiles[path],bytes=Number(facts.size);
  if(bytes>limits.file)throw new CarriedSourceErrorV1("limit",{name:path,value:bytes,maximum:limits.file});
  const sha256=held?.[0]===identity?held[1]:await hashOf(join(source,path));
  if(Number(facts.ctimeMs)<started-policy.racyMilliseconds)files[path]=[identity,sha256];
  rows[index]={path,sha256,bytes,executable:process.platform!=="win32"&&(facts.mode&0o111n)!==0n};
 });
 const ordered=sortCarriedRowsV1(rows),total=ordered.reduce((sum,row)=>sum+row.bytes,0);
 if(total>limits.content)throw new CarriedSourceErrorV1("limit",{name:"content",value:total,maximum:limits.content});
 let at=0;
 const plan=carriedPacksV1(ordered).map(pack=>{const held=ordered.slice(at,at+=pack.files);return{...pack,rows:held,key:sha(carriedRowsTextV1(held))};});
 input.onProgress?.({phase:"scan",files:ordered.length,content:total,packs:plan.length});
 const named=plan.map(pack=>knownPacks[pack.key]),digests=named.flatMap(pack=>pack===undefined?[]:[{hash:pack[0],size:pack[1]}]);
 const absent=new Set((await content.missing(instance,digests,signal,"input")).map(digest=>digest.hash)),packs:CarriedPackV1[]=new Array(plan.length),building=plan.flatMap((pack,index)=>{
  const held=named[index];
  if(held===undefined||absent.has(held[0]))return[index];
  packs[index]={sha256:held[0],bytes:held[1],files:pack.files,content:pack.content};
  return[];
 });
 const save=async():Promise<void>=>{
  const built=Object.fromEntries(plan.flatMap((pack,index)=>packs[index]===undefined?[]:[[pack.key,[packs[index]!.sha256,packs[index]!.bytes]as const]])),others=Object.entries(await heldOf<PacksV1>(packsPath,"packs")).filter(([key])=>built[key]===undefined);
  await replace(ledgerPath,JSON.stringify({version:1,files}));
  await replace(packsPath,JSON.stringify({version:1,packs:{...Object.fromEntries(others.slice(-Math.max(0,policy.sent.maximumPacks-plan.length))),...built}}));
 };
 let done=0,sent=0;
 try{
  await carriedEachV1(building,policy.concurrency.packs,signal,async index=>{
   const pack=plan[index]!,parts:Uint8Array[]=[];
   for(const row of pack.rows){
    const bytes=await readFile(join(source,row.path));
    if(bytes.length!==row.bytes||sha(bytes)!==row.sha256)throw new CarriedSourceErrorV1("content",{path:row.path});
    parts.push(bytes);
   }
   const blob=await compress(Buffer.concat(parts),LEVEL),digest={hash:sha(blob),size:blob.length};
   await content.write(instance,digest,blob,signal,"input");
   packs[index]={sha256:digest.hash,bytes:digest.size,files:pack.files,content:pack.content};
   sent+=digest.size;
   input.onProgress?.({phase:"upload",done:++done,total:building.length,bytes:sent});
  });
 }finally{await save();}
 const manifest=await compress(Buffer.from(carriedManifestTextV1(ordered,packs)),LEVEL),digest={hash:sha(manifest),size:manifest.length};
 if(manifest.length>limits.manifest)throw new CarriedSourceErrorV1("limit",{name:"manifest",value:manifest.length,maximum:limits.manifest});
 if((await content.missing(instance,[digest],signal,"input")).length>0)await content.write(instance,digest,manifest,signal,"input");
 const request:CarriedSourceRequestV1={version:1,manifest:digest.hash,bytes:digest.size,files:ordered.length};
 await replace(join(input.ledger,`${digest.hash}.json`),JSON.stringify({version:1,source,request,packs:packs.map(pack=>({hash:pack.sha256,size:pack.bytes}))}));
 input.onProgress?.({phase:"sent",manifest:digest.hash});
 return request;
}

/** 🫀️ Renews the leases of a sent source until the returned function is called, so the store keeps it while a request waits for a worker. */
export function keepCarriedSourceV1(input:Readonly<{manifest:string;ledger:string;content:RemoteExecutionContentV1;instance:string;signal:AbortSignal;milliseconds?:number}>):()=>void{
 let busy=false;
 const timer=setInterval(()=>{if(busy||input.signal.aborted)return;busy=true;void renewCarriedSourceV1(input).catch(()=>undefined).finally(()=>{busy=false;});},input.milliseconds??policy.timeouts.leaseRefreshMilliseconds);
 timer.unref?.();
 return()=>clearInterval(timer);
}

/** 🔁️ Names a source this machine sent before, without reading its folder: the question whether the store holds its manifest and every pack renews their leases. When the store dropped one, the folder is sent once more (only what is missing) and must still be the named source. */
export async function renewCarriedSourceV1(input:Readonly<{manifest:string;ledger:string;content:RemoteExecutionContentV1;instance:string;signal:AbortSignal}>):Promise<CarriedSourceRequestV1>{
 const held=await readFile(join(input.ledger,`${input.manifest}.json`),"utf8").then(text=>readCarriedSentV1(JSON.parse(text))).catch(()=>undefined);
 if(held===undefined||held.request.manifest!==input.manifest)throw new CarriedSourceErrorV1("unknown",{manifest:input.manifest});
 const absent=(await input.content.missing(input.instance,[...held.packs,{hash:held.request.manifest,size:held.request.bytes}],input.signal,"input"))[0];
 if(absent===undefined)return held.request;
 const again=await sendCarriedSourceV1({source:held.source,ledger:input.ledger,content:input.content,instance:input.instance,signal:input.signal});
 if(again.manifest!==input.manifest)throw new CarriedSourceErrorV1("blob",{sha256:absent.hash});
 return again;
}
