import{createHash}from"node:crypto";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{canonicalJsonV1,compareCodePointsV1 as cp}from"../../🧮️fact-codec/🟨️.mjs";
import{readOwnerRecordV1,retargetOwnerRecordV1}from"../🟨️.mjs";
import{makePartRecordV1,readPartRecordV1}from"../🌐️part-records/🟨️.mjs";

/** 📼️ The declared limits of the fleet exchange of owner records; the schema file is the single source. */
export const FLEET_POLICY_V1=Object.freeze(structuredClone(schema.definitions.Policy.const));
/** 🗣️ The bilingual texts of the fleet exchange; the schema file declares the table. */
export const FLEET_MESSAGES_V1=Object.freeze(structuredClone(schema.definitions.Messages.const));
const P=FLEET_POLICY_V1,HEX=/^[0-9a-f]{64}$/u,fail=message=>Error(message),sha=bytes=>createHash("sha256").update(bytes).digest("hex");
const blobOf=bytes=>({hash:sha(bytes),size:bytes.length}),encode=value=>Buffer.from(canonicalJsonV1(value)),newest=(a,b)=>b.at-a.at||cp(b.id,a.id),digestsOf=entries=>entries.flatMap(entry=>[entry.record,entry.fragment]);
const isBlob=(value,limit)=>value!==null&&typeof value==="object"&&Object.keys(value).sort().join()==="hash,size"&&HEX.test(value.hash)&&Number.isSafeInteger(value.size)&&value.size>0&&value.size<=limit;
const closed=(value,fields)=>value!==null&&typeof value==="object"&&!Array.isArray(value)&&Object.keys(value).sort().join()===[...fields].sort().join();
const authentic=(bytes,blob)=>bytes!==undefined&&bytes.length===blob.size&&sha(bytes)===blob.hash;

/** 💬️ Renders one message in the language the caller resolved; no language is assumed. */
export function renderFleetMessageV1(key,fields,language){
 const template=FLEET_MESSAGES_V1[language]?.[key];
 if(template===undefined)throw fail("Known message and language required: "+key+" "+language);
 return template.replace(/\{(\w+)\}/gu,(_,name)=>String(fields[name]));
}

/** 🔑️ The key of one head in the fleet store: the SHA-256 of the canonical JSON of the domain, the kind and the fields, so every machine that asks the same question asks the same key. */
export const fleetKeyV1=(kind,fields)=>sha(canonicalJsonV1([P.domain,kind,...fields]));

/** 🌳️ The fingerprint of an observed tree: identity of the registry, platform, implementation (`code`), the digest of the environment table and the digest of the observation rows of every owner of the table (`facts`, none for a pin of a sealed manifest). Machines whose fingerprints are equal derived the same records, so one of them plans the tree and the others fetch. */
export function treeFingerprintV1({identity,platform,code,index,facts}){
 const names=[...index.rows.keys()].sort(cp);
 return sha(canonicalJsonV1([P.domain,"tree",identity,platform,code,index.tableDigest,names.map(name=>[name,facts?.(name)??null])]));
}

/** 🔍️ Admits the head note of one owner: closed, bounded, one to `headRecords` entries (id, time, the blobs of record and fragment). */
export function readOwnerNoteV1(bytes,name){
 if(bytes.length>P.maximumNoteBytes)throw fail("Head note within its byte limit required");
 const note=JSON.parse(Buffer.from(bytes).toString("utf8"));
 if(!closed(note,["version","kind","name","entries"])||note.version!==1||note.kind!=="owner"||note.name!==name||!Array.isArray(note.entries)||note.entries.length<1||note.entries.length>P.headRecords)throw fail("Closed owner head note required");
 for(const entry of note.entries)if(!closed(entry,["id","at","record","fragment"])||!HEX.test(entry.id)||!Number.isSafeInteger(entry.at)||entry.at<0||!isBlob(entry.record,P.maximumRecordBytes)||!isBlob(entry.fragment,P.maximumDocumentBytes))throw fail("Closed head entry required");
 return Object.freeze(note);
}

/** 🔎️ Admits the head note of one part of a tree. */
export function readPartNoteV1(bytes,{part,env,tree}){
 if(bytes.length>P.maximumNoteBytes)throw fail("Head note within its byte limit required");
 const note=JSON.parse(Buffer.from(bytes).toString("utf8"));
 if(!closed(note,["version","kind","part","env","tree","record","document"])||note.version!==1||note.kind!=="part"||note.part!==part||note.env!==env||note.tree!==tree||!isBlob(note.record,P.maximumPartRecordBytes)||!isBlob(note.document,P.maximumDocumentBytes))throw fail("Closed part head note required");
 return Object.freeze(note);
}

/** 🪪️ The digest of what a plan graph was asked for (arguments, tool and graph policy of the request): requests that differ in anything else (priority, grant, owner) get the same graph. */
export const sliceRequestDigestV1=request=>sha(canonicalJsonV1([P.domain,"request",request.arguments??[],request.tool??null,request.graphPolicy??null]));

/** 🔬️ Admits the head note of one plan graph of a tree. */
export function readSliceNoteV1(bytes,{tree,request}){
 if(bytes.length>P.maximumNoteBytes)throw fail("Head note within its byte limit required");
 const note=JSON.parse(Buffer.from(bytes).toString("utf8"));
 if(!closed(note,["version","kind","tree","request","document"])||note.version!==1||note.kind!=="slice"||note.tree!==tree||note.request!==request||!isBlob(note.document,P.maximumSliceBytes))throw fail("Closed slice head note required");
 return Object.freeze(note);
}

/** 🧮️ The head after a producer added its entries: every entry once by id (the producer's own wins), the newest `limit` by (time, id). */
export function mergeHeadV1(existing,fresh,limit=P.headRecords){
 return[...new Map([...existing,...fresh].map(entry=>[entry.id,entry])).values()].sort(newest).slice(0,limit);
}

async function each(items,visit,signal){
 let next=0;
 await Promise.all(Array.from({length:Math.min(P.concurrency,items.length)},async()=>{while(next<items.length){signal?.throwIfAborted();await visit(items[next++]);}}));
}

/** 🛰️ The exchange of owner records with the fleet store. `port` is the store (`missing(digests)`, `put(digest,bytes)`, `get(digest)`, `putHead(key,note,digests)`, `getHead(key)`: blobs by content, heads by key; every call takes the signal last), `documents` moves the documents the records name between this checkout and the neutral form (`neutral({directory,extension,name})` answers `{hash,bytes}` or nothing, `install({directory,extension,bytes})` answers the name of the installed document), `platform` is this machine's, `upload` whether it may write, `say(key,fields)` tells the user. A failing store never fails the caller: the exchange answers what it has and pauses for `retryMilliseconds`. */
export function createFleetExchangeV1({port,documents,platform,upload=true,now=Date.now,say}){
 let retryAt=-Infinity;
 const paused=()=>now()<retryAt;
 const guard=async(run,fallback,signal)=>{
  if(paused())return{...fallback,paused:true};
  try{return await run();}catch(error){
   if(signal?.aborted)throw error;
   retryAt=now()+P.retryMilliseconds;say?.("failed",{reason:String(error?.message??error).slice(0,200)});return{...fallback,paused:true};
  }
 };
 async function takeOwner({name,bytes,holds,records,signal}){
  let note;try{note=readOwnerNoteV1(bytes,name);}catch{return"invalid";}
  let verdict="absent";
  for(const entry of[...note.entries].sort(newest)){
   const recordBytes=await port.get(entry.record,signal);let neutral;
   try{if(!authentic(recordBytes,entry.record))throw fail("record");neutral=readOwnerRecordV1(recordBytes);if(neutral.name!==name||neutral.id!==entry.id||neutral.fragment!==entry.fragment.hash)throw fail("record");}catch{verdict="invalid";continue;}
   if(!holds(neutral)){if(verdict!=="invalid")verdict="stale";continue;}
   const fragment=await port.get(entry.fragment,signal);
   if(!authentic(fragment,entry.fragment)){verdict="invalid";continue;}
   const local=await documents.install({directory:P.ownerDirectory,extension:P.ownerExtension,bytes:fragment},signal);
   if(!local){verdict="invalid";continue;}
   await records.put(retargetOwnerRecordV1(neutral,{fragment:local,seq:await records.nextSeq(name)}));
   return"fetched";
  }
  return verdict;
 }
 /** 📥️ Takes the records of `names` the fleet published and that `holds` for this reader: per owner the newest head entry that holds is installed (fragment document under the name of its own bytes, then the record into `records`). Answers how many were fetched, not published (`absent`), made for another tree (`stale`) or unusable (`invalid`). */
 async function fetchOwners({identity,names,holds,records,signal,progress}){
  const wanted=[...new Set(names)].sort(cp),out={wanted:wanted.length,fetched:0,absent:0,stale:0,invalid:0};
  if(!wanted.length)return out;
  const result=await guard(async()=>{
   let done=0;
   await each(wanted,async name=>{
    const bytes=await port.getHead(fleetKeyV1("owner",[identity,platform,name]),signal);
    out[bytes?await takeOwner({name,bytes,holds,records,signal}):"absent"]++;
    await progress?.({phase:"fleet",done:++done,total:wanted.length});
   },signal);
   return out;
  },out,signal);
  if(result.fetched||result.stale)say?.("fetched",result);
  return result;
 }
 /** 📤️ Publishes the newest records of `names` from `records`: the neutral fragment and record blobs the store lacks, then the head of each owner merged with the head other machines wrote (entries whose blobs the store lost are dropped). Owners whose fragment document is not stored are skipped. Writes nothing without `upload`. */
 async function publishOwners({identity,names,records,signal,progress}){
  const wanted=[...new Set(names)].sort(cp),out={wanted:wanted.length,records:0,sent:0,skipped:0,unchanged:0};
  if(!upload||!wanted.length)return out;
  const result=await guard(async()=>{
   const{heads}=await records.heads(wanted,{signal});let done=0;
   await each(wanted,async name=>{
    const entries=[],blobs=new Map();
    for(const record of heads.get(name)??[]){
     const neutral=await documents.neutral({directory:P.ownerDirectory,extension:P.ownerExtension,name:record.fragment},signal);
     if(!neutral)continue;
     const moved=retargetOwnerRecordV1(record,{fragment:neutral.hash}),bytes=encode(moved),entry={id:moved.id,at:record.at,record:blobOf(bytes),fragment:{hash:neutral.hash,size:neutral.bytes.length}};
     if(bytes.length>P.maximumRecordBytes)continue;
     blobs.set(entry.record.hash,bytes);blobs.set(entry.fragment.hash,neutral.bytes);entries.push(entry);
    }
    if(!entries.length)out.skipped++;
    else{
     const key=fleetKeyV1("owner",[identity,platform,name]),before=await port.getHead(key,signal);let existing=[];
     try{existing=before?[...readOwnerNoteV1(before,name).entries].sort(newest):[];}catch{}
     const lost=new Set((await port.missing([...digestsOf(existing),...digestsOf(entries)],signal)).map(digest=>digest.hash)),kept=existing.filter(entry=>!lost.has(entry.record.hash)&&!lost.has(entry.fragment.hash)),merged=mergeHeadV1(kept,entries);
     for(const[hash,bytes]of blobs)if(lost.has(hash)){await port.put({hash,size:bytes.length},bytes,signal);out.sent++;}
     if(merged.length===existing.length&&merged.every((entry,at)=>entry.id===existing[at].id))out.unchanged++;
     else{await port.putHead(key,encode({version:1,kind:"owner",name,entries:merged}),digestsOf(merged),signal);out.records+=merged.filter(entry=>!kept.some(old=>old.id===entry.id)).length;}
    }
    await progress?.({phase:"fleet",done:++done,total:wanted.length});
   },signal);
   return out;
  },out,signal);
  if(result.records)say?.("published",result);
  return result;
 }
 /** 🛬️ Takes the part records of environment `env` that this machine lacks from the fleet under the fingerprint of its tree, installing each part document (global fragment, fact index, frontier) under the name of its own bytes. */
 async function fetchParts({identity,env,tree,parts,signal}){
  const out={parts:0,absent:0,invalid:0};
  const result=await guard(async()=>{
   for(const part of Object.keys(P.parts)){
    signal?.throwIfAborted();
    if(await parts.newest(part,env,{signal}))continue;
    const bytes=await port.getHead(fleetKeyV1("part",[identity,platform,part,tree]),signal);
    if(!bytes){out.absent++;continue;}
    try{
     const note=readPartNoteV1(bytes,{part,env,tree}),recordBytes=await port.get(note.record,signal);
     if(!authentic(recordBytes,note.record))throw fail("record");
     const neutral=readPartRecordV1(recordBytes);
     if(neutral.part!==part||neutral.env!==env||neutral.value!==note.document.hash)throw fail("record");
     const document=await port.get(note.document,signal);
     if(!authentic(document,note.document))throw fail("document");
     const local=await documents.install({...P.parts[part],bytes:document},signal);
     if(!local)throw fail("install");
     await parts.put(makePartRecordV1({part,env,inputs:neutral.inputs,value:local,membership:neutral.membership,seq:await parts.nextSeq(part),at:neutral.at,by:neutral.by}));
     out.parts++;
    }catch(error){if(signal?.aborted)throw error;out.invalid++;}
   }
   return out;
  },out,signal);
  if(result.parts)say?.("partsFetched",{parts:result.parts,tree:tree.slice(0,8)});
  return result;
 }
 /** 🛫️ Publishes the part records of `env` under the fingerprint `tree`: the neutral document of each part and its neutral record, and the head (nothing is written when the head already names the record). */
 async function publishParts({identity,env,tree,parts,signal}){
  const out={parts:0,sent:0};
  if(!upload)return out;
  const result=await guard(async()=>{
   for(const part of Object.keys(P.parts)){
    signal?.throwIfAborted();
    const record=await parts.newest(part,env,{signal});if(!record)continue;
    const neutral=await documents.neutral({...P.parts[part],name:record.value},signal);if(!neutral)continue;
    const bytes=encode(makePartRecordV1({part,env,inputs:record.inputs,value:neutral.hash,membership:record.membership,seq:record.seq,at:record.at,by:record.by}));
    if(bytes.length>P.maximumPartRecordBytes)continue;
    const note={version:1,kind:"part",part,env,tree,record:blobOf(bytes),document:{hash:neutral.hash,size:neutral.bytes.length}};
    const key=fleetKeyV1("part",[identity,platform,part,tree]),before=await port.getHead(key,signal);
    let same=false;try{same=before!==undefined&&readPartNoteV1(before,{part,env,tree}).record.hash===note.record.hash;}catch{}
    const lost=new Set((await port.missing([note.record,note.document],signal)).map(digest=>digest.hash));
    for(const[blob,body]of[[note.record,bytes],[note.document,neutral.bytes]])if(lost.has(blob.hash)){await port.put(blob,body,signal);out.sent++;}
    if(!same||lost.size){await port.putHead(key,encode(note),[note.record,note.document],signal);out.parts++;}
   }
   return out;
  },out,signal);
  if(result.parts)say?.("partsPublished",{parts:result.parts,tree:tree.slice(0,8)});
  return result;
 }
 /** 🗺️ Takes the plan graph (the slice a plan stands on, in the neutral form its producer made) of one request under the fingerprint of this machine's tree: undefined when nobody published it or the store does not answer. */
 async function fetchSlice({identity,tree,request,signal}){
  const out=await guard(async()=>{
   const digest=sliceRequestDigestV1(request),bytes=await port.getHead(fleetKeyV1("slice",[identity,platform,tree,digest]),signal);
   if(!bytes)return{};
   let note;try{note=readSliceNoteV1(bytes,{tree,request:digest});}catch{return{};}
   const document=await port.get(note.document,signal);
   return authentic(document,note.document)?{document}:{};
  },{},signal);
  if(out.document)say?.("sliceFetched",{tree:tree.slice(0,8),bytes:out.document.length});
  return out.document;
 }
 /** 🧭️ Publishes the plan graph of one request under the fingerprint of the tree it was planned from (`bytes`: the neutral encoding); writes nothing when the head already names these bytes. */
 async function publishSlice({identity,tree,request,bytes,signal}){
  if(!upload||bytes.length<1||bytes.length>P.maximumSliceBytes)return false;
  const out=await guard(async()=>{
   const digest=sliceRequestDigestV1(request),key=fleetKeyV1("slice",[identity,platform,tree,digest]),document=blobOf(bytes),before=await port.getHead(key,signal);
   let same=false;try{same=before!==undefined&&readSliceNoteV1(before,{tree,request:digest}).document.hash===document.hash;}catch{}
   const lost=(await port.missing([document],signal)).length>0;
   if(lost)await port.put(document,bytes,signal);
   if(!same||lost){await port.putHead(key,encode({version:1,kind:"slice",tree,request:digest,document}),[document],signal);return{wrote:true};}
   return{};
  },{},signal);
  if(out.wrote)say?.("slicePublished",{tree:tree.slice(0,8),bytes:bytes.length});
  return out.wrote===true;
 }
 return Object.freeze({fetchOwners,publishOwners,fetchParts,publishParts,fetchSlice,publishSlice,platform,upload,paused});
}

/** 🚰️ The background publisher of one machine: `schedule(names)` queues the owners a wave finished, one drain at a time publishes them in batches of `batch` through the exchange (a name queued twice is published once), `idle()` answers when the queue is empty. It never throws into the build and stops on `signal`. */
export function createFleetPublisherV1({exchange,records,identity,signal,batch=P.batch}){
 const pending=new Set();let running;
 async function drain(){
  while(pending.size&&!signal?.aborted){
   const names=[...pending].slice(0,batch);for(const name of names)pending.delete(name);
   try{await exchange.publishOwners({identity:await identity(),names,records,signal});}catch{}
  }
 }
 const start=()=>{running=drain().finally(()=>{running=undefined;if(pending.size&&!signal?.aborted)start();});};
 return Object.freeze({
  schedule(names){for(const name of names)pending.add(name);if(running===undefined&&pending.size)start();},
  async idle(){while(running!==undefined)await running;},
 });
}
