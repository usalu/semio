import {copyFile,mkdir,open,readdir,readFile,rename,rm,stat} from "node:fs/promises";
import {dirname,join} from "node:path";
import {blobPathV1,copyVerifiedV1,ensureStoreDirectoryV1,largeBlobBytesV1,listOriginsV1,publishFlatHeadV1,readFlatHeadsV1,readHeadV1,requireOriginIdV1,storePathsV1,streamMembersV1,touchBlobV1,type FleetHeadV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
import {hashFileV1} from "../g23/🟦️.ts";
import {readRetirementV1} from "../g25/🟦️.ts";
import {aheadOf,gone,messageOf,pool,requireReplicaShapeV1,segmentName,storeReachableV1,throttled,token,type ReplicaSinkV1} from "../g16/🟦️.ts";

/** 🚚️ What one relay round copied. */
export type RelayResultV1=Readonly<{origins:number;blobs:number;segments:number;bytes:number}>;

/** 🛰️ The inputs of the relay loop: the own store, the read-only peer stores by group id and the poll interval. */
export type RelayOptionsV1=Readonly<{ownStore:string;peers:Readonly<Record<string,string>>;pollMilliseconds?:number;concurrency?:number}>;

const homes=new Map<string,string>(),verifiedBlobs=new Set<string>(),segmentPattern=/^[0-9]{12}\.jsonl$/u,hexPattern=/^[0-9a-f]{64}$/u,relayConcurrency=8,auditMilliseconds=10_000;

async function homeOf(store:string,origin:string):Promise<string|undefined>{
 const key=`${store}\0${origin}`,known=homes.get(key);
 if(known!==undefined)return known;
 try{
  const value=JSON.parse(await readFile(join(storePathsV1(store).origins,origin,"home.json"),"utf8")) as unknown;
  requireReplicaShapeV1("Home",value,"Closed replica home required");
  if(homes.size>=4096)homes.clear();
  homes.set(key,(value as {group:string}).group);
  return (value as {group:string}).group;
 }catch{return undefined;}
}

/** 🏠️ Lists the origins of a store whose recorded home group is the given group: the origins a relay may pull from that store. */
export async function homedOriginsV1(store:string,group:string):Promise<readonly string[]>{
 const homed:string[]=[];
 for(const origin of await listOriginsV1(store))if(await homeOf(store,origin)===group)homed.push(origin);
 return homed;
}

async function copyRange(source:string,from:number,to:number):Promise<Buffer>{
 const handle=await open(source,"r");
 try{
  const length=Math.max(0,to-from),data=Buffer.alloc(length);
  let done=0;
  while(done<length){const {bytesRead}=await handle.read(data,done,length-done,from+done);if(bytesRead===0)break;done+=bytesRead;}
  return data.subarray(0,done);
 }finally{await handle.close();}
}

async function replaceText(store:string,tmp:string,target:string,text:string):Promise<void>{
 await ensureStoreDirectoryV1(store,tmp);await ensureStoreDirectoryV1(store,dirname(target));
 const temporary=join(tmp,`relay-${token()}`);
 try{
  const handle=await open(temporary,"w");
  try{await handle.writeFile(text);await handle.sync();}finally{await handle.close();}
  await rename(temporary,target);
 }catch(error){await rm(temporary,{force:true});throw error;}
}

const auxiliaryChecked=new Map<string,number>(),auxiliaryMilliseconds=30_000,relayAudited=new Map<string,number>();
const snapshotNamePattern=/^[0-9]{13}-[0-9]{6}-[a-z0-9][a-z0-9-]{0,39}\.json$/u;

async function relayBlob(ownStore:string,peerStore:string,sha256:string,origin:string,sink:ReplicaSinkV1,signal?:AbortSignal):Promise<boolean>{
 const destination=blobPathV1(ownStore,sha256),own=storePathsV1(ownStore);
 if(await stat(destination).then(()=>true,()=>false)){
  if(verifiedBlobs.has(destination)||(await hashFileV1(destination).catch(()=>undefined))?.sha256===sha256){if(verifiedBlobs.size>=100_000)verifiedBlobs.clear();verifiedBlobs.add(destination);if(await touchBlobV1(destination))return false;}
  sink({version:1,event:"blob-missing",origin,reason:`blob-corrupt:${sha256}`});
 }
 const temporary=join(own.tmp,`relay-${token()}`);
 try{
  await ensureStoreDirectoryV1(ownStore,own.tmp);await ensureStoreDirectoryV1(ownStore,dirname(destination));
  const emit=throttled((done,total)=>sink({version:1,event:"progress",stage:"relay-blob",origin,reason:sha256,done,total}));
  if(await copyVerifiedV1(blobPathV1(peerStore,sha256),temporary,sha256,{signal,sync:true,clone:true,progress:(done,total)=>{if(total>=largeBlobBytesV1)emit(done,total);}})==="corrupt")throw Error(`Relay blob differs from its hash: ${sha256}`);
  await rename(temporary,destination);
  return true;
 }catch(error){
  await rm(temporary,{force:true});
  if(!gone(error)||!await storeReachableV1(peerStore)||!await storeReachableV1(ownStore))throw error;
  sink({version:1,event:"blob-missing",origin,reason:sha256});
  return false;
 }
}

async function relaySnapshot(ownStore:string,peerStore:string,origin:string,signal:AbortSignal|undefined,sink:ReplicaSinkV1):Promise<number>{
 const source=join(storePathsV1(peerStore).snapshots,origin),own=storePathsV1(ownStore);
 const newest=(await readdir(source).catch(()=>[] as string[])).filter(name=>snapshotNamePattern.test(name)).sort().slice(-1)[0];
 if(newest===undefined)return 0;
 const target=join(own.snapshots,origin,newest);
 if(await stat(target).then(()=>true,()=>false))return 0;
 const file=join(source,newest),found=new Set<string>();
 try{
  await streamMembersV1(file,new Set(["manifest"]),(outer,_inner,text)=>{
   if(outer!=="manifest")return;
   const entry=JSON.parse(text) as {operation?:string;sha256?:unknown};
   if(entry.operation==="put"&&typeof entry.sha256==="string"&&hexPattern.test(entry.sha256))found.add(entry.sha256);
  });
 }catch{return 0;}
 const shas=[...found];
 let copied=0;
 await pool(shas,8,async sha256=>{if(await relayBlob(ownStore,peerStore,sha256,origin,sink,signal))copied++;},signal);
 await ensureStoreDirectoryV1(ownStore,own.tmp);await ensureStoreDirectoryV1(ownStore,dirname(target));
 const temporary=join(own.tmp,`relay-${token()}`);
 try{
  await copyFile(file,temporary);
  const handle=await open(temporary,"r+");
  try{await handle.sync();}finally{await handle.close();}
  await rename(temporary,target);
 }catch(error){await rm(temporary,{force:true});throw error;}
 return copied;
}

async function relayOriginFile(ownStore:string,peerStore:string,origin:string,name:string):Promise<void>{
 const own=storePathsV1(ownStore),peer=storePathsV1(peerStore),text=await readFile(join(peer.origins,origin,name),"utf8").catch(()=>undefined);
 if(text!==undefined&&text!==await readFile(join(own.origins,origin,name),"utf8").catch(()=>undefined))await replaceText(ownStore,own.tmp,join(own.origins,origin,name),text);
}

async function relayAttestation(ownStore:string,peerStore:string,origin:string):Promise<void>{
 await relayOriginFile(ownStore,peerStore,origin,"wants.json");
 await relayOriginFile(ownStore,peerStore,origin,"view.txt");
 await relayOriginFile(ownStore,peerStore,origin,"attest.json");
}

async function relayRetirement(ownStore:string,peerStore:string,origin:string):Promise<void>{
 const peer=await readRetirementV1(peerStore,origin);
 if(peer===undefined)return;
 const own=await readRetirementV1(ownStore,origin);
 if(own===undefined||peer.hlc>own.hlc)await replaceText(ownStore,storePathsV1(ownStore).tmp,join(storePathsV1(ownStore).origins,origin,"retired.json"),JSON.stringify(peer));
}

/** 🔀️ One relay round from a read-only peer store into the own store, for the origins homed at that peer: missing blobs first (verified by hash), then only the missing bytes of the segments (appended, earlier bytes are never rewritten; a blob that cannot be read because a store vanished aborts the round instead of letting the events overtake their blobs), then `head.json` through tmp + rename; `attest.json` of every origin is copied as a whole file on every round, also when the origin has no head yet; `retired.json` of every origin of the peer store, homed there or not, is copied when its `hlc` is newer than the own record (so a retirement and its undo both spread); repeating it copies nothing. The own store root is created only when `create` is true (a fresh store); the relay loop sets it false once the store has been seen. */
export async function relayOnceV1(ownStore:string,peerStore:string,originsHomedAtPeer:readonly string[],signal?:AbortSignal,sink:ReplicaSinkV1=()=>{},create:boolean=true,concurrency:number=relayConcurrency):Promise<RelayResultV1>{
 const own=storePathsV1(ownStore),peer=storePathsV1(peerStore);
 if(create)await mkdir(own.root,{recursive:true});
 let copiedOrigins=0,blobs=0,segments=0,bytes=0;
 const noFlat=():ReadonlyMap<string,FleetHeadV1>=>new Map<string,FleetHeadV1>(),peerFlat=await readFlatHeadsV1(peerStore).catch(noFlat),ownFlat=await readFlatHeadsV1(ownStore).catch(noFlat),pair=`${ownStore}\0${peerStore}`,now=Date.now(),audit=now-(relayAudited.get(pair)??0)>=auditMilliseconds;
 if(audit){if(relayAudited.size>=64)relayAudited.clear();relayAudited.set(pair,now);}
 await pool(originsHomedAtPeer,concurrency,async origin=>{
  signal?.throwIfAborted();
  requireOriginIdV1(origin);
  await relayAttestation(ownStore,peerStore,origin);
  const hint=peerFlat.get(origin),polled=audit||hint===undefined?await readHeadV1(peerStore,origin):undefined,head=polled!==undefined&&hint!==undefined&&aheadOf(hint,polled)?hint:polled??hint;
  if(head===undefined)return;
  const have=await readHeadV1(ownStore,origin),auxiliary=`${ownStore}\0${peerStore}\0${origin}`;
  if(have!==undefined&&(ownFlat.get(origin)===undefined||aheadOf(have,ownFlat.get(origin)!)))await publishFlatHeadV1(ownStore,origin,have).catch(()=>{});
  if(have!==undefined&&have.segment===head.segment&&have.bytes===head.bytes&&Date.now()-(auxiliaryChecked.get(auxiliary)??0)<auxiliaryMilliseconds)return;
  if(auxiliaryChecked.size>=4096)auxiliaryChecked.clear();
  auxiliaryChecked.set(auxiliary,Date.now());
  const ownHome=join(own.origins,origin,"home.json"),home=await readFile(join(peer.origins,origin,"home.json"),"utf8").catch(()=>undefined);
  if(home!==undefined&&home!==await readFile(ownHome,"utf8").catch(()=>undefined))await replaceText(ownStore,own.tmp,ownHome,home);
  blobs+=await relaySnapshot(ownStore,peerStore,origin,signal,sink);
  if(have!==undefined&&have.segment===head.segment&&have.bytes===head.bytes)return;
  const sourceDirectory=join(peer.origins,origin,"segments"),targetDirectory=join(own.origins,origin,"segments");
  const numbers=(await readdir(sourceDirectory)).filter(name=>segmentPattern.test(name)).map(name=>Number(name.slice(0,12))).filter(number=>number<=head.segment&&number>=(have?.segment??0)).sort((left,right)=>left-right);
  let moved=0;
  for(const number of numbers){
   const source=join(sourceDirectory,segmentName(number)),target=join(targetDirectory,segmentName(number)),limit=number===head.segment?head.bytes:(await stat(source)).size,offset=(await stat(target).catch(()=>undefined))?.size??0;
   if(offset>=limit)continue;
   const delta=await copyRange(source,offset,limit),shas=new Set<string>();
   for(const line of delta.toString("utf8").split("\n")){
    if(line==="")continue;
    try{const event=JSON.parse(line) as {operation?:string;sha256?:string};if(event.operation==="put"&&typeof event.sha256==="string"&&hexPattern.test(event.sha256))shas.add(event.sha256);}catch{}
   }
   await pool([...shas],concurrency,async sha256=>{if(await relayBlob(ownStore,peerStore,sha256,origin,sink,signal))blobs++;},signal);
   await ensureStoreDirectoryV1(ownStore,targetDirectory);
   const handle=await open(target,"a");
   try{await handle.write(delta);await handle.sync();}finally{await handle.close();}
   segments++;bytes+=delta.length;moved+=delta.length;
  }
  await replaceText(ownStore,own.tmp,join(own.origins,origin,"head.json"),JSON.stringify(head));
  await publishFlatHeadV1(ownStore,origin,head).catch(()=>{});
  copiedOrigins++;
  sink({version:1,event:"relayed",origin,bytes:moved});
 },signal);
 await pool(await listOriginsV1(peerStore),concurrency,async origin=>{signal?.throwIfAborted();await relayRetirement(ownStore,peerStore,origin);},signal);
 return {origins:copiedOrigins,blobs,segments,bytes};
}

/** 🛰️ The relay loop of a group server: for every peer store it lists the origins homed there and relays them into the own store every poll interval; an unreachable peer is reported once per outage and retried. Once the own store has been seen, a vanished own store (unmounted share) pauses the relay instead of being recreated as a local directory. */
export async function relayV1(options:RelayOptionsV1,signal:AbortSignal,sink:ReplicaSinkV1=()=>{}):Promise<void>{
 const down=new Set<string>(),interval=options.pollMilliseconds??1000;
 let ownSeen=await storeReachableV1(options.ownStore),ownDown=false;
 sink({version:1,event:"started",stage:"relay",count:Object.keys(options.peers).length});
 while(!signal.aborted){
  if(ownSeen&&!await storeReachableV1(options.ownStore)){
   if(!ownDown){ownDown=true;sink({version:1,event:"store-unreachable",path:options.ownStore});}
  }else{
   if(ownDown){ownDown=false;sink({version:1,event:"store-reachable",path:options.ownStore});}
  await Promise.all(Object.entries(options.peers).map(async ([group,store])=>{
   if(signal.aborted)return;
   try{
    if(!await storeReachableV1(store)){
     if(!down.has(group)){down.add(group);sink({version:1,event:"store-unreachable",groupId:group,path:store});}
     return;
    }
    if(down.delete(group))sink({version:1,event:"store-reachable",groupId:group});
    await relayOnceV1(options.ownStore,store,await homedOriginsV1(store,group),signal,sink,!ownSeen,options.concurrency);
   }catch(error){
    if(signal.aborted)return;
    if(!await storeReachableV1(store)){if(!down.has(group)){down.add(group);sink({version:1,event:"store-unreachable",groupId:group,path:store});}}
    else if(!ownSeen||await storeReachableV1(options.ownStore))sink({version:1,event:"error",groupId:group,message:messageOf(error)});
   }
  }));
  ownSeen=ownSeen||await storeReachableV1(options.ownStore);
  }
  await new Promise<void>(done=>{
   const finish=()=>{clearTimeout(timer);signal.removeEventListener("abort",finish);done();};
   const timer=setTimeout(finish,interval);signal.addEventListener("abort",finish,{once:true});
  });
 }
 sink({version:1,event:"stopped",stage:"relay"});
}
