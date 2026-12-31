import{createHash,randomUUID}from"node:crypto";
import{link,mkdir,open,rename,rm,type FileHandle}from"node:fs/promises";
import{dirname}from"node:path";
import{setImmediate}from"node:timers/promises";
import{readBuildOwnerAdmissionV1,type BuildOwnerAdmissionV1}from"../../🚪️admission/🟦️.ts";
import{createPackedRowListBuilderV1,createPackedRowStoreV1,sharedPackedRowStoreV1,type PackedRowListV1,type PackedRowStoreV1}from"../../../🧠️memory/🗜️packed-rows/🟨️.mjs";
import{streamJsonObjectV1}from"./🌊️json-stream/🟦️.ts";
import{decodeSharedListsV1}from"../🫙️shared-lists/🟦️.ts";
import{createPathRowDecoderV1,createPathTableBuilderV1}from"../📍️path-table/🟦️.ts";

/** 🧠️ What a selected read remembers on the machine: the closed owner admission of one scope, every observation it was derived from and the admission facts of each owner with the rows (indexes into `observations`) that owner was observed through, under the admission format that derived them. @see ../🟦️.ts */
export type AdmissionMemoV1={version:2;format:string;scope:string;partial?:true;admission:BuildOwnerAdmissionV1;observations:readonly unknown[];owners:readonly {suffix:string;facts:unknown;rows:readonly number[];factsText?():string|undefined}[]};

/** 📦️ The admission facts of one owner as the process remembers them. */
export type OwnerFactsEntryV1={suffix:string;facts:unknown;rows:readonly unknown[]};

/** 📖️ A stored memo as a read leaves it: the header is held and the observations are packed rows (four bytes per row over the row store, a row object only while someone reads it), the owners are an async stream still reading the file, so the facts of hundreds of owners never exist at once; `close` ends the stream and releases the file (it must be called, and ending the owners stream closes it too). */
export type StoredAdmissionMemoV1=Omit<AdmissionMemoV1,"owners"|"observations">&{observations:PackedRowListV1;owners:AsyncIterable<unknown>;observedDigest:string;storedAt:number;close():Promise<void>};

/** 🔖️ Names the exact JSON representation of an admission without retaining its object graph. */
export function admissionIdentityV1(admission:BuildOwnerAdmissionV1):string{return createHash("sha256").update(JSON.stringify(admission)).digest("hex");}

const observationDigest=({version,format,scope,admission}:Pick<AdmissionMemoV1,"version"|"format"|"scope"|"admission">)=>createHash("sha256").update(JSON.stringify([version,format,scope,admission]));
const addObservation=(digest:ReturnType<typeof observationDigest>,row:unknown)=>digest.update("\n").update(JSON.stringify(row));

/** 🔏️ Binds a journal cursor to exactly the closed admission and verified observation rows. */
export function admissionMemoObservationDigestV1(memo:AdmissionMemoV1):string{
 const digest=observationDigest(memo);
 for(const row of memo.observations)addObservation(digest,row);
 return digest.digest("hex");
}

/** 📖️ The remembered admission of a scope, or nothing: a missing, corrupt, foreign (scope, shape) or foreign-order memo, or one of another admission format (`accept`), is a miss, never an error (a memo of another format is refused before its observations are read). The file is read as a stream; whether its observations still hold is asked by the caller, and a memo that does not hold still lends the facts of its owners (`ownersOfAdmissionMemoV1`), each of which revalidates its own rows. */
export async function readAdmissionMemoV1(path:string,scope:string,accept:(value:AdmissionMemoV1)=>boolean,store:PackedRowStoreV1=sharedPackedRowStoreV1()):Promise<StoredAdmissionMemoV1|undefined>{
 let file:FileHandle;
 try{file=await open(path,"r");}catch{return undefined;}
 const events=streamJsonObjectV1(file,new Set(["observations","owners"])),header:Record<string,unknown>={},observations=createPackedRowListBuilderV1(store);
 let decoder:ReturnType<typeof createPathRowDecoderV1>;
 let closed=false;
 const close=async()=>{if(closed)return;closed=true;try{await events.return(undefined);}catch{}await file.close().catch(()=>undefined);};
 try{
  const {mtimeMs:storedAt}=await file.stat();
  let digest:ReturnType<typeof observationDigest>|undefined;
  for(;;){
   const next=await events.next();
   if(next.done)break;
   const event=next.value;
   if(event.key==="owners")break;
   if(event.key==="observations"){
    if(digest===undefined){
     if(header.version!==2||header.scope!==scope)break;
     readBuildOwnerAdmissionV1(header.admission as BuildOwnerAdmissionV1);
     if(!accept({...header,observations:[],owners:[]} as unknown as AdmissionMemoV1))break;
     digest=observationDigest(header as unknown as AdmissionMemoV1);
    }
    if("element" in event){decoder??=createPathRowDecoderV1(header.inventory);if(decoder===undefined)break;const row=decoder(event.element) as {kind?:unknown;path?:unknown;fact?:unknown}|undefined;if(typeof row?.kind!=="string"||typeof row.path!=="string")break;addObservation(digest,row);observations.push(row.kind,row.path,row.fact);}
    else if("end" in event){
     const owners=(async function*(){try{for(;;){const more=await events.next();if(more.done)return;const row=more.value;if(row.key!=="owners")continue;if("element" in row)yield row.element;else if("end" in row)return;}}finally{await close();}})();
     return{version:2,format:header.format as string,scope,...header.partial===true?{partial:true as const}:{},admission:header.admission as BuildOwnerAdmissionV1,observations:observations.finish(),owners,observedDigest:digest.digest("hex"),storedAt,close};
    }else break;
   }else if("value" in event)header[event.key]=event.value;
  }
 }catch{}
 await close();return undefined;
}

/** 🗜️ A memo of the observations and of the owners, the rows of each owner stored once as indexes into the observations (an owner row that the capture did not retain is appended). A row is known by its number in `store` (one number per equal row, so an equal row of another instance is the same row): an owner that names its rows by number (`ids`, of the same store) is indexed without making any row object, an owner that holds row objects is numbered by `put`, and no text of a row is ever built, so packing costs a few typed words per row reference, not an object and a text per reference.
 * @see ../📚️owner-facts-pages/🟦️.ts */
export function packAdmissionMemoV1(input:{format:string;scope:string;admission:BuildOwnerAdmissionV1;observations:Iterable<unknown>;owners:readonly (OwnerFactsEntryV1&{ids?:Uint32Array|undefined;factsText?():string|undefined})[];store?:PackedRowStoreV1}):AdmissionMemoV1{
 const store=input.store??createPackedRowStoreV1(),observations=[...input.observations];let index=new Int32Array(Math.max(1024,store.size())).fill(-1);
 const number=(id:number)=>{if(id>=index.length){const grown=new Int32Array(Math.max(id+1,index.length*2)).fill(-1);grown.set(index);index=grown;}return id;};
 const place=(id:number,row:()=>unknown)=>{const at=number(id);let found=index[at]!;if(found<0){found=observations.push(row())-1;index[at]=found;}return found;};
 for(let at=0;at<observations.length;at++){const row=observations[at] as {kind:string;path:string;fact:unknown},id=number(store.put(row.kind,row.path,row.fact));if(index[id]!<0)index[id]=at;}
 const owners=input.owners.map(owner=>{
  const rows=owner.ids!==undefined?Array.from(owner.ids,id=>place(id,()=>store.unpack(id))):owner.rows.map(row=>{const {kind,path,fact}=row as {kind:string;path:string;fact:unknown};return place(store.put(kind,path,fact),()=>row);});
  return {suffix:owner.suffix,get facts(){return owner.facts;},rows,factsText:owner.factsText};
 });
 return {version:2,format:input.format,scope:input.scope,admission:input.admission,observations,owners};
}

/** 🧩️ The memo of a read that did not finish: the closed admission is empty and `partial` says so, so the scope itself never answers from it, but every owner whose facts the read did observe stays on the machine and seeds the next read of this or of any other scope of the same format (each seeded entry revalidates its own rows). Observations are facts about files, whatever the outcome of the target that asked.
 * @see ../🌱️sibling-seed/🟦️.ts */
export function packPartialAdmissionMemoV1(input:{format:string;scope:string;owners:readonly (OwnerFactsEntryV1&{ids?:Uint32Array|undefined;factsText?():string|undefined})[];store?:PackedRowStoreV1}):AdmissionMemoV1{
 const memo=packAdmissionMemoV1({...input,admission:readBuildOwnerAdmissionV1({owners:[],files:[],targets:{},catalogProviders:[],inputs:{}}),observations:[]});
 return {version:memo.version,format:memo.format,scope:memo.scope,partial:true,admission:memo.admission,observations:memo.observations,owners:memo.owners};
}

/** 💬️ The typed English and German reason a partial memo was published. */
export const partialAdmissionMemoTextV1=(owners:number):{en:string;de:string}=>({en:`The read did not finish; the facts of ${owners} projects stay on this machine and seed the next read.`,de:`Das Lesen wurde nicht abgeschlossen; die Fakten von ${owners} Projekten bleiben auf diesem Rechner und starten das nächste Lesen.`});

/** 📤️ Resolves the rows of owners missing from the current admission cache, one at a time as the memo yields them. Malformed owner entries are skipped. */
export async function* ownersOfAdmissionMemoV1(memo:{observations:readonly unknown[]|PackedRowListV1;owners:AsyncIterable<unknown>|Iterable<unknown>},known?:ReadonlySet<string>):AsyncGenerator<OwnerFactsEntryV1>{
 const observations=memo.observations,rowAt=Array.isArray(observations)?(index:number)=>observations[index]:(index:number)=>(observations as PackedRowListV1).freshAt(index);
 for await(const entry of memo.owners){
  const owner=entry as {suffix?:unknown;facts?:unknown;rows?:unknown};
  if(typeof owner?.suffix!=="string"||known?.has(owner.suffix)||!Object.hasOwn(owner,"facts")||!Array.isArray(owner.rows))continue;
  if(!owner.rows.every(at=>Number.isSafeInteger(at)&&at>=0&&at<observations.length))continue;
  const rows=owner.rows.map(index=>rowAt(index as number));
  if(rows.every(row=>row!==undefined))yield{suffix:owner.suffix,facts:decodeSharedListsV1(owner.facts),rows};
 }
}

/** 📏️ The size of one write of a memo: the text of the rows is cut into chunks of about this many characters, so writing a memo of hundreds of megabytes never holds the text of the whole memo. */
const MEMO_CHUNK_CHARACTERS_V1=1<<20;

/** 💾️ Writes a bounded admission memo in exclusive staging and publishes it after all bytes are written. A cancelled write preserves the previous memo. */
export async function writeAdmissionMemoV1(path:string,value:AdmissionMemoV1,maximumBytes:number,signal?:AbortSignal):Promise<boolean>{
 const temporary=path+"."+randomUUID(),tooLarge=Symbol("memo too large");let file:FileHandle|undefined,owned=false;
 try{
  signal?.throwIfAborted();
  await mkdir(dirname(path),{recursive:true});
  signal?.throwIfAborted();
  file=await open(temporary,"wx");owned=true;
  let bytes=0,chunk:string[]=[],length=0;
  const flush=async()=>{
   signal?.throwIfAborted();
   if(length===0)return;
   const buffer=Buffer.from(chunk.join(""));chunk=[];length=0;
   if(bytes+buffer.length>maximumBytes)throw tooLarge;
   for(let written=0;written<buffer.length;){
    const {bytesWritten}=await file!.write(buffer,written,buffer.length-written,bytes+written);
    signal?.throwIfAborted();
    if(bytesWritten===0)throw Error("Admission memo short write");
    written+=bytesWritten;
   }
   bytes+=buffer.length;
  };
  const put=(text:string)=>{chunk.push(text);length+=text.length;};
  put("{");
  let first=true;
  for(const [key,field] of Object.entries(value)){
   signal?.throwIfAborted();
   if(field===undefined)continue;
   let stored:readonly unknown[]=field as readonly unknown[];
   if(key==="observations"&&Array.isArray(field)){
    const builder=createPathTableBuilderV1(),encoded:unknown[]=[];
    for(let at=0;at<field.length;at++){
     if(signal&&at>0&&at%16384===0){await setImmediate();signal.throwIfAborted();}
     encoded.push(builder.encode(field[at]));
    }
    stored=encoded;put((first?"":",")+'"inventory":'+JSON.stringify(builder.table()));first=false;
    if(length>=MEMO_CHUNK_CHARACTERS_V1)await flush();
   }
   put((first?"":",")+JSON.stringify(key)+":");first=false;
   if(Array.isArray(field)&&(key==="observations"||key==="owners")){
    put("[");
    for(let at=0;at<field.length;at++){
     signal?.throwIfAborted();
     const owner=field[at] as {suffix?:string;rows?:unknown;factsText?:()=>string|undefined},text=key==="owners"?owner?.factsText?.():undefined;
     put((at?",":"")+(text===undefined?JSON.stringify(key==="observations"?stored[at]:field[at])??"null":'{"suffix":'+JSON.stringify(owner.suffix)+',"facts":'+text+',"rows":'+JSON.stringify(owner.rows)+"}"));
     if(length>=MEMO_CHUNK_CHARACTERS_V1)await flush();
    }
    put("]");
   }else put(JSON.stringify(field));
   if(length>=MEMO_CHUNK_CHARACTERS_V1)await flush();
  }
  put("}");await flush();await file.close();file=undefined;
  signal?.throwIfAborted();
  if(value.partial)await link(temporary,path);
  else{await rename(temporary,path);owned=false;}
  return true;
 }catch(error){if(error===tooLarge)return false;throw error;}
 finally{await file?.close().catch(()=>undefined);if(owned)await rm(temporary,{force:true});}
}
