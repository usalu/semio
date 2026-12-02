import{createHash}from"node:crypto";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{canonicalJsonV1,compareCodePointsV1 as cp}from"../🧮️fact-codec/🟨️.mjs";
import{readsDigestV1,recordKeysV1}from"../🧩️environment-components/🟨️.mjs";

/** 📼️ The declared limits of owner records; the schema file is the single source. */
export const OWNER_RECORD_POLICY_V1=Object.freeze(structuredClone(schema.definitions.Policy.const));
/** 🗣️ The bilingual texts of owner publication; the schema file declares the table. */
export const OWNER_RECORD_MESSAGES_V1=Object.freeze(structuredClone(schema.definitions.Messages.const));
const P=OWNER_RECORD_POLICY_V1,HEX=/^[0-9a-f]{64}$/u,FILE=new RegExp(`^(\\d{${P.seqDigits}})-([0-9a-f]{${P.idDigits}})\\.json$`,"u"),FIELDS=["version","kind","name","id","inference","inputs","fragment","implementation","keys","stamps","readsDigest","seq","at","by"],fail=message=>Error(message);
const sha=text=>createHash("sha256").update(text).digest("hex"),digestOf=value=>sha(canonicalJsonV1(value)),newest=(a,b)=>b.seq-a.seq||cp(b.id,a.id);
const stampsOf=(keys,index)=>(keys.length===1&&keys[0]==="*"?[index.tableDigest]:keys.map(key=>index.digest(key))).map(digest=>sha(digest).slice(0,P.stampDigits));

/** 💬️ Renders one message in the language the caller resolved; no language is assumed. */
export function renderOwnerRecordMessageV1(key,fields,language){
 const template=OWNER_RECORD_MESSAGES_V1[language]?.[key];
 if(template===undefined)throw fail("Known message and language required: "+key+" "+language);
 return template.replace(/\{(\w+)\}/gu,(_,name)=>String(fields[name]));
}

/** 🧾️ Makes the record of one owner: the components its edges read under `index` (keys, their stamps, their digest) and the implementation that derived them. */
export function makeOwnerRecordV1({row,reads,inference,inputs=null,fragment,implementation,seq,at,by},index){
 const keys=recordKeysV1(row,reads,index),readsDigest=readsDigestV1(keys,index);
 return Object.freeze({version:1,kind:"edges",name:row.name,id:digestOf([row.name,inference,inputs,implementation,readsDigest]),inference,inputs,fragment,implementation,keys,stamps:stampsOf(keys,index),readsDigest,seq,at,by});
}

/** 🔀️ The record that names `fragment` instead (and as its inference result when the record named the same document twice) with the counter `seq`: how a record moves between machines whose copies of one fragment document carry different names because the root of the checkout is inside its bytes. Everything the record says about validity stays, the id is made again. */
export function retargetOwnerRecordV1(record,{fragment,seq=record.seq}){
 const inference=record.inference===record.fragment?fragment:record.inference;
 return Object.freeze({...record,inference,fragment,seq,id:digestOf([record.name,inference,record.inputs,record.implementation,record.readsDigest])});
}

/** 🔍️ Admits one stored record: closed, bounded, keys strictly ascending, the id the digest of its content. */
export function readOwnerRecordV1(bytes){
 if(bytes.length>P.maximumRecordBytes)throw fail("Record within its byte limit required");
 const value=JSON.parse(Buffer.from(bytes).toString("utf8"));
 if(value===null||typeof value!=="object"||Array.isArray(value)||Object.keys(value).sort().join()!==[...FIELDS].sort().join())throw fail("Closed owner record required");
 const{version,kind,name,id,inference,inputs,fragment,implementation,keys,stamps,readsDigest,seq,at,by}=value,text=item=>typeof item==="string"&&item.length>0,count=item=>Number.isSafeInteger(item)&&item>=0;
 if(version!==1||kind!=="edges"||!text(name)||!text(fragment)||!text(by)||by.length>200||!count(seq)||!count(at))throw fail("Owner record fields required");
 for(const digest of[id,inference,implementation,readsDigest])if(typeof digest!=="string"||!HEX.test(digest))throw fail("Hex digests required in an owner record");
 if(inputs!==null&&(typeof inputs!=="string"||!HEX.test(inputs)))throw fail("Hex digest or null as the facts of an owner record required");
 if(!Array.isArray(keys)||keys.length<1||keys.length>P.maximumKeys||!keys.every(text)||keys.some((key,at)=>at>0&&cp(keys[at-1],key)>=0))throw fail("Sorted unique component keys required");
 if(!Array.isArray(stamps)||stamps.length!==keys.length||!stamps.every(stamp=>typeof stamp==="string"&&stamp.length===P.stampDigits&&/^[0-9a-f]+$/u.test(stamp)))throw fail("One stamp per component key required");
 if(digestOf([name,inference,inputs,implementation,readsDigest])!==id)throw fail("Record id must be the digest of its content");
 return Object.freeze(value);
}

/** 🧷️ Whether the facts of an owner (the digest of its observation rows) are those the record was derived from: always true for a reader without facts (a pin of a sealed manifest), otherwise the pin must have observed the owner and seen the same digest, so a record without facts (`inputs` null) or of an owner the pin did not observe never holds under a pin that carries facts. */
export const ownerFactsHoldV1=(record,facts)=>{if(facts===undefined)return true;const seen=facts(record.name);return seen!==undefined&&seen===record.inputs;};

/** ✅️ A record holds for a reader iff the implementation is the reader's, the components it read still have the digest it saw and its facts hold under the reader's pin. */
export const ownerRecordHoldsV1=(record,index,implementation,facts)=>record.implementation===implementation&&readsDigestV1(record.keys,index)===record.readsDigest&&ownerFactsHoldV1(record,facts);

/** 🔬️ The first component that moved since a record was made (`implementation` when the code moved, `facts` when only the facts of the owner moved), or undefined while it holds. */
export function movedComponentV1(record,index,implementation,facts){
 if(record.implementation!==implementation)return"implementation";
 if(readsDigestV1(record.keys,index)===record.readsDigest)return ownerFactsHoldV1(record,facts)?undefined:"facts";
 const now=stampsOf(record.keys,index),at=now.findIndex((stamp,place)=>stamp!==record.stamps[place]);
 return record.keys[Math.max(at,0)];
}

/** 🌳️ The consistent view of one pinned environment: per owner the newest record that holds (`heads`: name to records), owners with records that no longer hold are `stale` with the component that moved, owners without any record are `missing`. The generation id is a digest of environment, implementation and chosen record ids, so readers with the same pin and records agree without a coordinator. */
export function assembleOwnerViewV1({heads,index,implementation,names,facts}){
 const sorted=[...new Set(names)].sort(cp),chosen=[],stale=[],missing=[];
 for(const name of sorted){
  const list=[...heads.get(name)??[]].sort(newest);
  if(!list.length){missing.push(name);continue;}
  const held=list.find(record=>ownerRecordHoldsV1(record,index,implementation,facts));
  if(held)chosen.push(held);else stale.push({name,component:movedComponentV1(list[0],index,implementation,facts)});
 }
 return Object.freeze({environment:index.tableDigest,implementation,chosen,stale,missing,generation:digestOf([index.tableDigest,implementation,chosen.map(record=>[record.name,record.id])]),usable:chosen.length,total:sorted.length});
}

/** 🚦️ The order a verifier works in: owners the live commands want first (in the order asked), then the other stale owners, then the missing ones; owners that hold are never queued. */
export function verifierQueueV1(view,wanted=[]){
 const need=new Set([...view.stale.map(row=>row.name),...view.missing]),first=[];
 for(const name of wanted)if(need.delete(name))first.push(name);
 return[...first,...view.stale.map(row=>row.name).filter(name=>need.has(name)),...view.missing.filter(name=>need.has(name))];
}

/** 🎲️ The owners an audit re-derives to catch a recorder that under-reports: the `count` held records verified longest ago (ties by name), deterministic. */
export const auditSampleV1=(view,count)=>[...view.chosen].sort((a,b)=>a.at-b.at||cp(a.name,b.name)).slice(0,count).map(record=>record.name);

/** 🎯️ Whether a command whose closure is `names` can be answered: every owner of the closure holds; otherwise the blockers in code point order. */
export function closureReadyV1(view,names){
 const held=new Set(view.chosen.map(record=>record.name)),blockers=[...new Set(names)].filter(name=>!held.has(name)).sort(cp);
 return Object.freeze({ready:blockers.length===0,blockers});
}

/** 🗄️ The immutable record store on a file port: one file per record, never overwritten; the head of an owner is its newest file. `put` writes once (false when the record exists), `nextSeq` is the next counter of an owner, `heads` answers the newest `headRecords` readable records per owner newest first plus the count of damaged or foreign files, `fragments` answers the fragment documents the retained records of every owner name (what the retirement of old generations must keep, whoever derived or fetched them), `sweep` removes records beyond the newest `retain` except pinned ones and those younger than the minimum age (older ones stay for the rollback of an edit). Concurrent writers of one owner leave both files and every reader picks the same newest by (seq, id). */
export function createOwnerRecordStoreV1({fs,root,now=Date.now}){
 const place=name=>{const h=sha(name);return`${root}/${h.slice(0,2)}/${h.slice(2,34)}`;};
 const files=async name=>(await fs.names(place(name))).filter(file=>FILE.test(file)).sort((a,b)=>cp(b,a));
 const read=async(name,file)=>{
  const bytes=await fs.read(`${place(name)}/${file}`);
  if(!bytes)return undefined;
  try{const record=readOwnerRecordV1(bytes);return record.name===name&&FILE.exec(file)[2]===record.id.slice(0,P.idDigits)?record:undefined;}catch{return undefined;}
 };
 return Object.freeze({
  async put(record){
   const bytes=Buffer.from(canonicalJsonV1(record));readOwnerRecordV1(bytes);
   return fs.write(`${place(record.name)}/${String(record.seq).padStart(P.seqDigits,"0")}-${record.id.slice(0,P.idDigits)}.json`,bytes,{ifAbsent:true});
  },
  async nextSeq(name){const[head]=await files(name);return head?Number(FILE.exec(head)[1])+1:0;},
  async heads(names,{signal}={}){
   const heads=new Map();let corrupt=0;const queue=[...new Set(names)];
   const work=async()=>{for(let name=queue.pop();name!==undefined;name=queue.pop()){
    signal?.throwIfAborted();
    const list=[];for(const file of(await files(name)).slice(0,P.headRecords)){const record=await read(name,file);if(record)list.push(record);else corrupt++;}
    if(list.length)heads.set(name,list);
   }};
   await Promise.all(Array.from({length:Math.min(P.readParallel,queue.length)},work));
   return{heads,corrupt};
  },
  async fragments({signal}={}){
   const out=new Set();
   for(const prefix of await fs.names(root))for(const hash of await fs.names(`${root}/${prefix}`)){
    signal?.throwIfAborted();
    for(const file of(await fs.names(`${root}/${prefix}/${hash}`)).filter(file=>FILE.test(file)).sort((a,b)=>cp(b,a)).slice(0,P.retain)){const bytes=await fs.read(`${root}/${prefix}/${hash}/${file}`);if(bytes)try{out.add(readOwnerRecordV1(bytes).fragment);}catch{}}
   }
   return out;
  },
  async sweep({names,pinned=new Set(),signal}){
   const prefixes=new Set([...pinned].map(id=>id.slice(0,P.idDigits)));let removed=0,kept=0;
   for(const name of new Set(names)){
    signal?.throwIfAborted();
    const aged=new Map((await fs.list(place(name))).map(row=>[row.name,row.modifiedMs]));
    for(const file of(await files(name)).slice(P.retain)){
     if(prefixes.has(FILE.exec(file)[2])||now()-(aged.get(file)??now())<P.minimumAgeMilliseconds){kept++;continue;}
     await fs.remove(`${place(name)}/${file}`);removed++;
    }
   }
   return{removed,kept};
  },
 });
}

/** ✔️ The verifier: derives the queued owners one by one and publishes each record at once, so a cancelled or killed run loses nothing it finished. `derive(name,signal)` answers `{row,reads,inference,fragment}` or nothing. Stops between owners on `signal`. */
export async function verifyOwnersV1({queue,derive,store,index,implementation,by,now=Date.now,signal,progress,say}){
 const total=queue.length,failed=[];let done=0,published=0;
 const result=cancelled=>({published,failed,cancelled,done,total});
 const finish=async(name,reason)=>{if(reason!==undefined){failed.push({name,reason});say?.("failed",{name,reason});}done++;await progress?.({phase:"owners",done,total});};
 for(const name of queue){
  if(signal?.aborted){say?.("cancelled",{done,total});return result(true);}
  let out;
  try{out=await derive(name,signal);}catch(error){
   if(signal?.aborted){say?.("cancelled",{done,total});return result(true);}
   await finish(name,String(error?.message??error));continue;
  }
  if(!out){await finish(name,"absent");continue;}
  const record=makeOwnerRecordV1({...out,implementation,seq:await store.nextSeq(name),at:now(),by},index);
  await store.put(record);published++;say?.("verified",{name,id:record.id.slice(0,8)});await finish(name);
 }
 return result(false);
}

/** 📤️ Publishes the records of manifest or journal owner rows without touching how they were derived: every untagged project row that recorded its edge reads gets the record its reads and fragment describe, unless its head already is that record (publishing twice writes nothing). Rows without recorded reads are left out: they read everything and stay stale as before. Stops between owners on `signal`. */
export async function publishOwnerRowsV1({owners,index,implementation,store,facts,at,by,signal,progress}){
 const names=Object.keys(owners).filter(name=>{const row=owners[name];return row.kind==="project"&&!row.tag&&row.reads&&row.fragment;}).sort(cp),{heads}=await store.heads(names,{signal});
 let published=0,done=0;
 for(const name of names){
  signal?.throwIfAborted();
  const row=owners[name],head=heads.get(name)?.[0],record=makeOwnerRecordV1({row:{name,root:row.root,nativeRoot:row.nativeRoot},reads:row.reads,inference:row.fragment,inputs:facts?.(name)??null,fragment:row.fragment,implementation,seq:(head?.seq??-1)+1,at,by},index);
  if(head?.id!==record.id){await store.put(record);published++;}
  await progress?.({phase:"owners",done:++done,total:names.length});
 }
 return{published,skipped:names.length-published,total:names.length};
}
