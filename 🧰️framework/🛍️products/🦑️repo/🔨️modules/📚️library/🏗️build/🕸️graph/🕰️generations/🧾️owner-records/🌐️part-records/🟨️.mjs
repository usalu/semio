import{createHash}from"node:crypto";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{canonicalJsonV1,compareCodePointsV1 as cp}from"../../🧮️fact-codec/🟨️.mjs";

/** 📼️ The declared limits of part records; the schema file is the single source. */
export const PART_RECORD_POLICY_V1=Object.freeze(structuredClone(schema.definitions.Policy.const));
/** 🗣️ The bilingual texts of part publication; the schema file declares the table. */
export const PART_RECORD_MESSAGES_V1=Object.freeze(structuredClone(schema.definitions.Messages.const));
const P=PART_RECORD_POLICY_V1,HEX=/^[0-9a-f]{64}$/u,FILE=new RegExp(`^(\\d{${P.seqDigits}})-([0-9a-f]{${P.idDigits}})\\.json$`,"u"),FIELDS=["version","kind","part","env","inputs","value","membership","id","seq","at","by"],fail=message=>Error(message);
const sha=text=>createHash("sha256").update(text).digest("hex"),digestOf=value=>sha(canonicalJsonV1(value)),newest=(a,b)=>b.seq-a.seq||cp(b.id,a.id),text=value=>canonicalJsonV1(value)??"null";
const unique=(items,key)=>[...new Map(items.map(item=>[key(item),item])).values()].sort((a,b)=>cp(key(a),key(b)));

/** 💬️ Renders one message in the language the caller resolved; no language is assumed. */
export function renderPartRecordMessageV1(key,fields,language){
 const template=PART_RECORD_MESSAGES_V1[language]?.[key];
 if(template===undefined)throw fail("Known message and language required: "+key+" "+language);
 return template.replace(/\{(\w+)\}/gu,(_,name)=>String(fields[name]));
}

/** 🪪️ The digest of one slice a contributor made: the SHA-256 of its canonical JSON. */
export const sliceDigestV1=slice=>digestOf(slice);

const mergers={
 global(slices){
  const externalNodes={},edges=[],unavailable=[];
  for(const[,slice]of slices){Object.assign(externalNodes,slice.externalNodes??{});edges.push(...slice.edges??[]);unavailable.push(...slice.unavailable??[]);}
  return{version:1,externalNodes:Object.fromEntries(Object.entries(externalNodes).sort(([a],[b])=>cp(a,b))),edges:unique(edges,text),unavailable:unique(unavailable,row=>(row.root??"")+"\0"+text(row))};
 },
 facts(slices){
  const owners=slices.map(([name])=>name),places=new Map(),rows=new Map();
  for(const[at,[,list]]of slices.entries())for(const row of list){const key=text([row.kind,row.path,row.fact??null]),entry=rows.get(key)??{row:{kind:row.kind,path:row.path,fact:row.fact??null},owners:new Set()};entry.owners.add(at);rows.set(key,entry);}
  const sorted=[...rows.entries()].sort(([a],[b])=>cp(a,b)),classes=new Map();
  sorted.forEach(([key,entry],at)=>{places.set(key,at);const own=[...entry.owners].sort((a,b)=>a-b),id=own.join(","),found=classes.get(id)??{o:own,r:[]};found.r.push(at);classes.set(id,found);});
  return{owners,rows:sorted.map(([,entry])=>entry.row),classes:[...classes.values()].sort((a,b)=>a.o.length-b.o.length||a.o.reduce((d,x,i)=>d||x-b.o[i],0))};
 },
 frontier(slices){
  const directories=[],members=[];let capturedAt=0;
  for(const[,slice]of slices){directories.push(...slice.directories??[]);members.push(...slice.members??[]);capturedAt=Math.max(capturedAt,slice.capturedAt??0);}
  return{version:1,directories:unique(directories,text),members:unique(members,text),capturedAt};
 },
};

/** 🧮️ The plain merge of the slices of one part (`slices`: contributor to slice): the value a whole build makes, deterministic and independent of the order the slices were made in. `global` merges external nodes by key, unique edges and parse failures; `facts` the observation rows of the owners into the decoded fact index (owners in code point order, rows unique in code point order of `[kind, path, fact]`, one class per owner set); `frontier` the unique directories and members and the latest capture. */
export function mergePartV1(part,slices){
 const merge=mergers[part];
 if(!merge)throw fail("Known part required: "+part);
 return merge([...(slices instanceof Map?slices:new Map(Object.entries(slices))).entries()].sort(([a],[b])=>cp(a,b)));
}

/** 🗺️ What a part needs against the part record before it: contributors to derive (new, or whose slice digest moved), contributors dropped (gone), and those kept (same digest, the slice is read from the slice store). */
export function planPartV1({previous,contributions}){
 const before=previous?.inputs??{},now=contributions instanceof Map?contributions:new Map(Object.entries(contributions)),derive=[],keep=[];
 for(const[name,digest]of[...now].sort(([a],[b])=>cp(a,b)))(before[name]===digest?keep:derive).push(name);
 return{derive,keep,drop:Object.keys(before).filter(name=>!now.has(name)).sort(cp)};
}

/** 🧾️ Makes the record of one part under one environment. */
export function makePartRecordV1({part,env,inputs,value,membership=null,seq,at,by}){
 const sorted=Object.fromEntries(Object.entries(inputs).sort(([a],[b])=>cp(a,b)));
 return Object.freeze({version:1,kind:"part",part,env,inputs:sorted,value,membership,id:digestOf([part,env,sorted,value,membership]),seq,at,by});
}

/** 🔍️ Admits one stored record: closed, bounded, hex digests, the id the digest of its content. */
export function readPartRecordV1(bytes){
 if(bytes.length>P.maximumRecordBytes)throw fail("Part record within its byte limit required");
 const value=JSON.parse(Buffer.from(bytes).toString("utf8"));
 if(value===null||typeof value!=="object"||Array.isArray(value)||Object.keys(value).sort().join()!==[...FIELDS].sort().join())throw fail("Closed part record required");
 const count=item=>Number.isSafeInteger(item)&&item>=0;
 if(value.version!==1||value.kind!=="part"||!P.parts.includes(value.part)||!HEX.test(value.env)||!HEX.test(value.id)||typeof value.value!=="string"||!value.value||!count(value.seq)||!count(value.at)||typeof value.by!=="string"||!value.by||value.by.length>200||(value.membership!==null&&typeof value.membership!=="string"))throw fail("Part record fields required");
 if(value.inputs===null||typeof value.inputs!=="object"||Array.isArray(value.inputs)||!Object.values(value.inputs).every(digest=>typeof digest==="string"&&HEX.test(digest)))throw fail("Hex slice digest per contributor required");
 if(digestOf([value.part,value.env,value.inputs,value.value,value.membership])!==value.id)throw fail("Record id must be the digest of its content");
 return Object.freeze(value);
}

/** 🗄️ The immutable store of part records and slices on a file port. `put` writes a record once (false when it exists); `newest(part,env)` answers the newest readable record of a part under an environment, `latest(part)` the newest one of any environment (the base of the next incremental assembly); damaged files are skipped. Slices are content addressed: `putSlice` answers the digest, `slice(digest)` the slice or undefined when it is missing or does not hash to its name. */
export function createPartRecordStoreV1({fs,root,now=Date.now}){
 const dir=part=>`${root}/${part}`,slicePath=digest=>`${root}/slices/${digest.slice(0,2)}/${digest}.json`;
 const files=async part=>(await fs.names(dir(part))).filter(file=>FILE.test(file)).sort((a,b)=>cp(b,a));
 async function scan(part,accept,signal){
  const found=[];
  for(const file of(await files(part)).slice(0,P.candidates*8)){
   signal?.throwIfAborted();
   const bytes=await fs.read(`${dir(part)}/${file}`);
   if(!bytes)continue;
   try{const record=readPartRecordV1(bytes);if(record.part===part&&FILE.exec(file)[2]===record.id.slice(0,P.idDigits)&&accept(record))found.push(record);}catch{}
  }
  return found.sort(newest);
 }
 return Object.freeze({
  async put(record){const bytes=Buffer.from(canonicalJsonV1(record));readPartRecordV1(bytes);return fs.write(`${dir(record.part)}/${String(record.seq).padStart(P.seqDigits,"0")}-${record.id.slice(0,P.idDigits)}.json`,bytes,{ifAbsent:true});},
  async newest(part,env,{signal}={}){return(await scan(part,record=>record.env===env,signal))[0];},
  async latest(part,{signal}={}){return(await scan(part,()=>true,signal))[0];},
  async nextSeq(part){const[head]=await files(part);return head?Number(FILE.exec(head)[1])+1:0;},
  async putSlice(slice){const bytes=Buffer.from(canonicalJsonV1(slice));if(bytes.length>P.maximumSliceBytes)throw fail("Slice within its byte limit required");const digest=sha(bytes);await fs.write(slicePath(digest),bytes,{ifAbsent:true});return digest;},
  async slice(digest){const bytes=await fs.read(slicePath(digest));if(!bytes||sha(bytes)!==digest)return undefined;try{return JSON.parse(Buffer.from(bytes).toString("utf8"));}catch{return undefined;}},
  async sweepSlices({keep,signal}){let removed=0;for(const prefix of await fs.names(`${root}/slices`)){for(const file of await fs.names(`${root}/slices/${prefix}`)){signal?.throwIfAborted();if(!keep.has(file.replace(/\.json$/u,""))){await fs.remove(`${root}/slices/${prefix}/${file}`);removed++;}}}return{removed};},
 });
}

/** 🧱️ Assembles one part under one environment from its contributors without deriving what did not move. `contributions` maps every contributor of the environment to the digest of its slice (what its inputs say now); `derive(names, signal)` answers the slices of exactly the contributors that moved (a Map); the slices of the others are read from the slice store through the part record before (`previous`, the newest of any environment). A kept slice that the store lost is derived too. The merged value goes to `persist(value, slices)`, which stores it where the generation keeps it and answers its digest; the record is published once and answers `{record, derived, kept, dropped, total}`. The result equals `mergePartV1` of all slices of a plain build, whatever the previous record was. */
export async function assemblePartV1({part,env,store,contributions,derive,persist,membership=null,by,now=Date.now,signal,say}){
 const previous=await store.latest(part,{signal}),now_=contributions instanceof Map?contributions:new Map(Object.entries(contributions)),plan=planPartV1({previous,contributions:now_}),slices=new Map(),derived=new Set(plan.derive);
 for(const name of plan.keep){signal?.throwIfAborted();const slice=await store.slice(previous.inputs[name]);if(slice===undefined)derived.add(name);else slices.set(name,slice);}
 const fresh=derived.size?await derive([...derived].sort(cp),signal):new Map(),inputs={};
 for(const name of derived){
  const slice=fresh.get(name);
  if(slice===undefined)throw fail("Slice of contributor "+name+" required");
  const digest=await store.putSlice(slice);
  if(digest!==now_.get(name))throw fail("Slice of contributor "+name+" must have the digest it was derived for");
  slices.set(name,slice);
 }
 for(const[name]of now_)inputs[name]=now_.get(name);
 const value=await persist(mergePartV1(part,slices),slices),existing=await store.newest(part,env,{signal}),record=makePartRecordV1({part,env,inputs,value,membership,seq:await store.nextSeq(part),at:now(),by}),same=existing&&existing.id===record.id;
 if(!same)await store.put(record);
 say?.("assembled",{part,environment:env.slice(0,8),derived:derived.size,total:now_.size,kept:now_.size-derived.size});
 return Object.freeze({record:same?existing:record,derived:[...derived].sort(cp),kept:now_.size-derived.size,dropped:plan.drop,total:now_.size});
}

/** 📦️ The digests of the three global parts a sealed manifest carries (`global`, `facts` = the fact index, `frontier`) and its membership digest: the cache of the newest complete set. */
export const partsOfManifestV1=manifest=>Object.freeze({global:manifest.global,facts:manifest.factIndex,frontier:manifest.frontier??null,membership:manifest.membership??null});

/** 🎯️ The parts an answer under environment `env` stands on: the sealed manifest's own when it was built under `env`, else the newest records of that environment, complete only when `global` and `facts` are published and `frontier` too (or the sealed manifest holds none). Missing parts are listed so the caller can say which one blocks. */
export async function partsOfEnvironmentV1({store,env,manifest,signal}){
 if(manifest?.env===env)return Object.freeze({complete:true,sealed:true,missing:[],...partsOfManifestV1(manifest)});
 const found={},missing=[];
 for(const part of P.parts){const record=await store.newest(part,env,{signal});if(record)found[part]=record;else missing.push(part);}
 if(missing.includes("frontier")&&manifest&&manifest.frontier===null)missing.splice(missing.indexOf("frontier"),1);
 return Object.freeze({complete:missing.length===0,sealed:false,missing,global:found.global?.value,facts:found.facts?.value,frontier:found.frontier?.value??null,membership:found.frontier?.membership??manifest?.membership??null});
}

/** 📤️ Publishes the three global parts of a manifest the engine assembled (an overlay read: its global fragment, its fact index patched with the rows of the owners it derived, its frontier and membership) as part records of the environment the manifest was built under, with the contributors the engine knows: the whole global payload, the whole frontier and the observation digest of each owner (`facts`). A part whose newest record under that environment already is this record writes nothing. Answers the parts it wrote. */
export async function publishPartsOfManifestV1({store,manifest,facts={},by,now=Date.now,signal}){
 const wanted={global:{inputs:{"@global":manifest.global},value:manifest.global,membership:null},facts:{inputs:facts,value:manifest.factIndex,membership:null},...manifest.frontier?{frontier:{inputs:{"@frontier":manifest.frontier},value:manifest.frontier,membership:manifest.membership??null}}:{}},written=[];
 for(const[part,body]of Object.entries(wanted)){
  signal?.throwIfAborted();
  const existing=await store.newest(part,manifest.env,{signal}),record=makePartRecordV1({part,env:manifest.env,...body,seq:await store.nextSeq(part),at:now(),by});
  if(existing?.id!==record.id){await store.put(record);written.push(part);}
 }
 return written;
}

/** 🛡️ The stored documents the newest part records name, per directory of the generation store (`fragments`, `indexes`, `frontiers`), so the retirement of old generations keeps them. */
export async function retainedPartsV1(store){
 const out={fragments:[],indexes:[],frontiers:[]};
 for(const[part,key]of[["global","fragments"],["facts","indexes"],["frontier","frontiers"]]){const record=await store.latest(part);if(record)out[key].push(record.value);}
 return out;
}
