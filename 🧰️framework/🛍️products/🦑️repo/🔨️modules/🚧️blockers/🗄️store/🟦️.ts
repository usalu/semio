import {createHash} from "node:crypto";
import {closeSync,fsyncSync,mkdirSync,openSync,readdirSync,readFileSync,renameSync,rmSync,statSync,truncateSync,writeFileSync,writeSync} from "node:fs";
import {join,resolve} from "node:path";
import {BLOCKER_CONFIRM,BLOCKER_REPORT,BLOCKER_RESOLVE,BLOCKER_TRIAGE,BlockerError,vocabulary,type Blocker,type ConfirmPayload,type ConfirmRequest,type ListQuery,type ReportOutcome,type ReportPayload,type ReportRequest,type ResolvePayload,type ResolveRequest,type Stamp,type TriagePayload,type TriageRequest} from "../📐️model/🟦️.ts";
import {byBytes,fingerprint} from "../🔑️fingerprint/🟦️.ts";
import {validOrigin} from "../🏷️origin/🟦️.ts";
import {wellFormedJson} from "../✂️text/🟦️.ts";
import type {Warning} from "../🛡️replay/🟦️.ts";
import {canonical,closesCycle,fold,rank,similar,type Folded,type LogRecord} from "../📈️projection/🟦️.ts";
import {acquire,checkInterrupt,StoreError,type Interrupt} from "./🔒️ownership/🟦️.ts";

export {StoreError,type Interrupt};
export const SCHEMA="semio.event/1",STAGE_SCHEMA="semio.event.stage/1",MAX_EVENT_SIZE=1<<20;
const ATTEMPTS=5,SIMILAR_LIMIT=5;
export type StoreEvent={schema:string;sequence:number;id:string;kind:string;data:string;checksum:string};
export type StoreInput={id:string;kind:string;data:string};
type Stage={schema:string;priorExists:boolean;priorSize:number;priorChecksum:string;batchSize:number;batchChecksum:string};

const sha256=(bytes:string|Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");
const missing=(error:unknown):boolean=>(error as NodeJS.ErrnoException).code==="ENOENT";
const readOrUndefined=(path:string):Buffer|undefined=>{try{return readFileSync(path);}catch(error){if(missing(error))return undefined;throw error;}};
const removeQuietly=(path:string):void=>{rmSync(path,{force:true});};

/** 🕰️ The current UTC time in milliseconds. */
export const nowMs=():number=>Date.now();

/** 🔏️ The SHA-256 identity of a record over schema, sequence, id, kind and the exact data text. @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/📡️events/🗄️store/🦀️.rs */
export const checksum=(event:Omit<StoreEvent,"checksum">):string=>sha256(`${event.schema}\0${event.sequence}\0${event.id}\0${event.kind}\0${event.data}`);

/** 🧩️ The raw text of every member of a JSON object line, so a record's `data` keeps the exact bytes its writer checksummed. */
function members(line:string,strict=false):Map<string,string>{
 const found=new Map<string,string>();let at=line.indexOf("{")+1;
 const skip=():void=>{while(/\s/u.test(line[at]??""))at++;};
 const value=():string=>{
  skip();const start=at;let depth=0,quoted=false;
  for(;at<line.length;at++){
   const character=line[at]!;
   if(quoted){if(character==="\\")at++;else if(character==="\"")quoted=false;if(!quoted&&depth===0){at++;break;}continue;}
   if(character==="\""){quoted=true;continue;}
   if(character==="{"||character==="[")depth++;
   else if(character==="}"||character==="]"){if(depth===0)break;depth--;if(depth===0){at++;break;}}
   else if(character===","&&depth===0)break;
  }
  return line.slice(start,at).trim();
 };
 for(;;){
  skip();if(line[at]==="}"||at>=line.length)return found;
  const key=JSON.parse(value()) as string;skip();at++;if(strict&&found.has(key))throw new Error("duplicate event member");found.set(key,value());skip();if(line[at]===",")at++;
 }
}

function decodeLine(line:string,expected:number,strict=false):StoreEvent{
 let parsed:Record<string,unknown>,raw:Map<string,string>;
 try{parsed=JSON.parse(line);raw=members(line,strict);}catch(error){throw new StoreError("corrupt",`at sequence ${expected}: ${(error as Error).message}`);}
 const {schema,sequence,id,kind}=parsed,data=raw.get("data"),sum=parsed.checksum;
 if(typeof schema!=="string"||typeof sequence!=="number"||typeof id!=="string"||typeof kind!=="string"||data===undefined||typeof sum!=="string")throw new StoreError("corrupt",`at sequence ${expected}`);
 const event={schema,sequence,id,kind,data,checksum:sum};
 if(schema!==SCHEMA||sequence!==expected||id===""||kind===""||sum!==checksum(event))throw new StoreError("corrupt",`at sequence ${expected}`);
 return event;
}

/** 🗄️ A recoverable append-only JSONL log with deterministic replay, byte compatible with the Rust store (`semio.event/1`, the `.stage` and `.stage.next` files, the `.lock` sidecar). */
export class Store{
 readonly path:string;
 constructor(path:string){this.path=path;}
 private get stagePath():string{return `${this.path}.stage`;}
 private get nextPath():string{return `${this.stagePath}.next`;}

 /** ➕️ Stages, writes and syncs a batch, leaving the prior log untouched on any failure. */
 append(inputs:readonly StoreInput[],interrupt?:Interrupt):StoreEvent[]{
  if(this.path==="")throw new StoreError("invalid","event log path is required");
  checkInterrupt(interrupt);
  const store=new Store(resolve(this.path)),ownership=acquire(store.path,inputs.length>0,interrupt);
  if(ownership===undefined)return [];
  try{return store.appendOwned(inputs,interrupt);}finally{ownership.release();}
 }

 /** ⏪️ Recovers any interrupted append, then reads and validates the whole log; a log that does not exist reads as `undefined`. */
 replay(interrupt?:Interrupt):StoreEvent[]|undefined{
  if(this.path==="")throw new StoreError("invalid","event log path is required");
  checkInterrupt(interrupt);
  const store=new Store(resolve(this.path)),ownership=acquire(store.path,false,interrupt);
  if(ownership===undefined)return undefined;
  try{store.recover(interrupt);return readOrUndefined(store.path)===undefined?undefined:store.replayLocked(interrupt);}finally{ownership.release();}
 }

 private replayLocked(interrupt?:Interrupt,strict=false):StoreEvent[]{
  const content=readOrUndefined(this.path);
  if(content===undefined)throw new StoreError("io",`ENOENT: ${this.path}`);
  const text=content.toString("utf8"),events:StoreEvent[]=[],seen=new Set<string>();
  let start=0;
  while(start<text.length){
   checkInterrupt(interrupt);
   const end=text.indexOf("\n",start);
   if(end<0)throw new StoreError("corrupt",`incomplete event at sequence ${events.length+1}`);
   const line=text.slice(start,end);
   if(Buffer.byteLength(line)>MAX_EVENT_SIZE*2)throw new StoreError("corrupt","encoded event too large");
   const event=decodeLine(line,events.length+1,strict);
   if(seen.has(event.id))throw new StoreError("duplicate",event.id);
   seen.add(event.id);events.push(event);start=end+1;
  }
  return events;
 }

 private appendOwned(inputs:readonly StoreInput[],interrupt?:Interrupt):StoreEvent[]{
  this.recover(interrupt);
  const existing=readOrUndefined(this.path)===undefined?[]:this.replayLocked(interrupt),seen=new Set(existing.map(event=>event.id)),created:StoreEvent[]=[];
  let batch="";
  inputs.forEach((input,index)=>{
   checkInterrupt(interrupt);
   if(input.id===""||input.kind==="")throw new StoreError("invalid","event id and kind are required");
   if(seen.has(input.id))throw new StoreError("duplicate",input.id);
   seen.add(input.id);
   if(!input.id.isWellFormed()||!input.kind.isWellFormed()||!wellFormedJson(input.data))throw new StoreError("invalid",`event ${input.id} holds a lone surrogate, which is not valid UTF-8 text`);
   if(Buffer.byteLength(input.data)>MAX_EVENT_SIZE)throw new StoreError("too-large",`${Buffer.byteLength(input.data)} > ${MAX_EVENT_SIZE}`);
   const body={schema:SCHEMA,sequence:existing.length+index+1,id:input.id,kind:input.kind,data:input.data},event={...body,checksum:checksum(body)};
   batch+=`{"schema":${JSON.stringify(event.schema)},"sequence":${event.sequence},"id":${JSON.stringify(event.id)},"kind":${JSON.stringify(event.kind)},"data":${event.data},"checksum":"${event.checksum}"}\n`;
   created.push(event);
  });
  if(created.length===0)return created;
  checkInterrupt(interrupt);
  const prior=readOrUndefined(this.path),bytes=Buffer.from(batch);
  const staged:Stage={schema:STAGE_SCHEMA,priorExists:prior!==undefined,priorSize:prior?.length??0,priorChecksum:sha256(prior??new Uint8Array()),batchSize:bytes.length,batchChecksum:sha256(bytes)};
  this.writeStage(staged);
  try{
   checkInterrupt(interrupt);
   const file=openSync(this.path,"a");
   try{writeSync(file,bytes);fsyncSync(file);}finally{closeSync(file);}
   checkInterrupt(interrupt);
  }catch(error){this.rollback(staged);throw error;}
  removeQuietly(this.stagePath);
  return created;
 }

 private writeStage(staged:Stage):void{
  removeQuietly(this.nextPath);
  const file=openSync(this.nextPath,"w");
  try{writeSync(file,`${JSON.stringify(staged)}\n`);fsyncSync(file);}finally{closeSync(file);}
  renameSync(this.nextPath,this.stagePath);
 }

 private recover(interrupt?:Interrupt):void{
  const data=readOrUndefined(this.stagePath);
  if(data===undefined){removeQuietly(this.nextPath);return;}
  let staged:Stage;
  try{staged=JSON.parse(data.toString("utf8"));}catch{throw new StoreError("corrupt","invalid append stage");}
  if(staged===null||typeof staged!=="object"||staged.schema!==STAGE_SCHEMA||typeof staged.priorExists!=="boolean"||typeof staged.priorChecksum!=="string"||typeof staged.batchChecksum!=="string"||!(staged.batchSize>0))throw new StoreError("corrupt","invalid append stage");
  const content=readOrUndefined(this.path);
  if(content===undefined){
   if(!staged.priorExists){removeQuietly(this.stagePath);return;}
   throw new StoreError("corrupt","staged log missing");
  }
  const size=content.length;
  if(!Number.isSafeInteger(staged.priorSize)||staged.priorSize<0||!Number.isSafeInteger(staged.batchSize)||staged.batchSize<=0||!Number.isSafeInteger(staged.priorSize+staged.batchSize))throw new StoreError("corrupt","invalid append stage");
  const end=staged.priorSize+staged.batchSize;
  if(size<staged.priorSize)throw new StoreError("corrupt","staged append size");
  if(sha256(content.subarray(0,staged.priorSize))!==staged.priorChecksum)throw new StoreError("corrupt","staged append prefix");
  if(size>end){
   if((!staged.priorExists&&staged.priorSize!==0)||(staged.priorSize>0&&content[staged.priorSize-1]!==10)||content[end-1]!==10||sha256(content.subarray(staged.priorSize,end))!==staged.batchChecksum)throw new StoreError("corrupt","staged append successor");
   try{new TextDecoder("utf-8",{fatal:true}).decode(content);}catch{throw new StoreError("corrupt","staged append successor");}
   try{this.replayLocked(interrupt,true);}catch(error){if(error instanceof StoreError&&error.code==="duplicate")throw new StoreError("corrupt","staged append successor");throw error;}
   checkInterrupt(interrupt);removeQuietly(this.stagePath);return;
  }
  removeQuietly(this.nextPath);
  const committed=size===staged.priorSize+staged.batchSize&&sha256(content.subarray(staged.priorSize))===staged.batchChecksum;
  checkInterrupt(interrupt);
  if(!committed&&size!==staged.priorSize){truncateSync(this.path,staged.priorSize);const file=openSync(this.path,"r+");try{fsyncSync(file);}finally{closeSync(file);}}
  if(!staged.priorExists&&staged.priorSize===0&&!committed)removeQuietly(this.path);
  removeQuietly(this.stagePath);
 }

 private rollback(staged:Stage):void{
  try{truncateSync(this.path,staged.priorSize);}catch(error){
   if(!missing(error))throw error;
   if(!staged.priorExists){removeQuietly(this.stagePath);return;}
   throw error;
  }
  if(!staged.priorExists)removeQuietly(this.path);
  removeQuietly(this.stagePath);
 }
}

const wrap=(error:unknown):BlockerError=>error instanceof BlockerError?error:error instanceof StoreError&&error.code==="cancelled"?BlockerError.cancelled():BlockerError.store(error);
const clean=(value:string|undefined):string|undefined=>{const text=value?.toWellFormed().trim();return text===undefined||text===""?undefined:text;};
const required=(value:string,field:string):string=>{const text=value.toWellFormed().trim();if(text==="")throw BlockerError.required(field);return text;};
const find=(rows:readonly Blocker[],id:string):Blocker=>rows.find(row=>row.id===id)??((()=>{throw BlockerError.notFound(id);})());
const sorted=(value:unknown):string=>JSON.stringify(value,(_,item)=>item!==null&&typeof item==="object"&&!Array.isArray(item)?Object.fromEntries(Object.entries(item).sort(([left],[right])=>byBytes(left,right))):item);

/** 🚧️ The blocker log of one machine inside one checkout: commands append to the stream of its origin, queries fold every origin stream. */
export class Blockers{
 readonly root:string;readonly origin:string;
 /** 🆕️ Opens the blockers of `root` for appending to the stream of `origin`; the origin must match `^[a-z][a-z0-9-]{0,63}$`. */
 constructor(root:string,origin:string){
  if(!validOrigin(origin))throw BlockerError.origin(origin);
  this.root=root;this.origin=origin;
 }
 /** 📁️ The folder holding one `<origin>.jsonl` per machine. */
 get directory():string{return join(this.root,".🧬semio","🦑️repo","🚧️blockers");}
 private store(origin:string):Store{return new Store(join(this.directory,`${origin}.jsonl`));}
 private replay(origin:string,interrupt?:Interrupt):StoreEvent[]{
  try{return this.store(origin).replay(interrupt)??[];}catch(error){throw wrap(error instanceof StoreError&&error.code==="corrupt"?new StoreError("corrupt",`corrupt event log: ${origin} ${error.message}`):error);}
 }
 private origins():string[]{
  try{return readdirSync(this.directory).filter(name=>name.endsWith(".jsonl")&&validOrigin(name.slice(0,-6))).map(name=>name.slice(0,-6)).sort(byBytes);}catch(error){if(missing(error))return [];throw BlockerError.store(error);}
 }

 /** 🧾️ Every committed event of every origin stream, origin by origin in sequence order. */
 events(interrupt?:Interrupt):LogRecord[]{
  const records:LogRecord[]=[];
  for(const origin of this.origins()){
   checkBlocker(interrupt);
   for(const event of this.replay(origin,interrupt)){
    try{records.push({origin,sequence:event.sequence,kind:event.kind,data:JSON.parse(event.data)});}catch(error){throw BlockerError.store(new StoreError("corrupt",`${origin} at sequence ${event.sequence}: ${(error as Error).message}`));}
   }
  }
  return records;
 }
 private folded(now:number,interrupt?:Interrupt):Folded{const {rows,warnings}=fold(this.events(interrupt),now);return {rows:rank(rows),warnings};}
 private rows(now:number,interrupt?:Interrupt):Blocker[]{return this.folded(now,interrupt).rows;}

 private append(kind:string,interrupt:Interrupt|undefined,build:(sequence:number)=>unknown):StoreEvent{
  mkdirSync(this.directory,{recursive:true});
  const store=this.store(this.origin);let last:unknown;
  for(let attempt=0;attempt<ATTEMPTS;attempt++){
   checkBlocker(interrupt);
   const sequence=(this.replay(this.origin,interrupt).at(-1)?.sequence??0)+1;
   try{return store.append([{id:`${kind}:${this.origin}-${sequence}`,kind,data:JSON.stringify(build(sequence))}],interrupt)[0]!;}
   catch(error){if(error instanceof StoreError&&error.code==="duplicate"){last=error;continue;}throw wrap(error);}
  }
  throw wrap(last);
 }
 private stamp(at:number,agent:string,client?:string,llm?:string):Stamp{
  const client_=clean(client),llm_=clean(llm);
  return {at,origin:this.origin,agent:agent.trim(),...client_===undefined?{}:{client:client_},...llm_===undefined?{}:{llm:llm_}};
 }
 private appendedConfirm(target:string,request:ConfirmRequest,at:number,interrupt?:Interrupt):void{
  const stamp=this.stamp(at,request.agent,request.client,request.llm),note=clean(request.note),ticket=clean(request.ticket);
  this.append(BLOCKER_CONFIRM,interrupt,()=>({...stamp,blocker:target,...note===undefined?{}:{note},...ticket===undefined?{}:{ticket}}) satisfies ConfirmPayload);
 }

 /** 📣️ Reports a blocker; when an unresolved blocker has the same fingerprint, or a duplicate of one has, it appends a confirmation to the canonical blocker instead. */
 report(request:ReportRequest,interrupt?:Interrupt):ReportOutcome{
  const summary=required(request.summary,"summary"),agent=required(request.agent,"agent");
  vocabulary("category",request.category);vocabulary("severity",request.severity);vocabulary("suggestion.kind",request.suggestion.kind);vocabulary("suggestion.scope",request.suggestion.scope);
  const suggestion={summary:required(request.suggestion.summary,"suggestion.summary"),kind:request.suggestion.kind,scope:request.suggestion.scope};
  const at=request.at??nowMs(),area=clean(request.area),print=fingerprint(request.category,area??"",summary),before=this.rows(at,interrupt),lookup=(id:string)=>before.find(row=>row.id===id);
  const existing=before.filter(row=>row.fingerprint===print&&row.status!=="resolved").map(row=>canonical(lookup,row)).find(row=>row.status!=="resolved");
  if(existing!==undefined){
   this.appendedConfirm(existing.id,{agent,...request.client===undefined?{}:{client:request.client},...request.llm===undefined?{}:{llm:request.llm},at,blocker:existing.id,...request.detail===undefined?{}:{note:request.detail},...request.ticket===undefined?{}:{ticket:request.ticket}},at,interrupt);
   return {similar:similar(before,summary,existing.id,SIMILAR_LIMIT),blocker:find(this.rows(at,interrupt),existing.id),confirmedExisting:true};
  }
  const stamp=this.stamp(at,agent,request.client,request.llm),detail=clean(request.detail),ticket=clean(request.ticket),goal=clean(request.goal);
  const created=this.append(BLOCKER_REPORT,interrupt,sequence=>({...stamp,blocker:`${this.origin}-${sequence}`,summary,...detail===undefined?{}:{detail},category:request.category,severity:request.severity,...area===undefined?{}:{area},suggestion,evidence:(request.evidence??[]).map(item=>item.toWellFormed().trim()).filter(item=>item!==""),...ticket===undefined?{}:{ticket},...goal===undefined?{}:{goal},fingerprint:print}) satisfies ReportPayload);
  return {similar:similar(before,summary,undefined,SIMILAR_LIMIT),blocker:find(this.rows(at,interrupt),`${this.origin}-${created.sequence}`),confirmedExisting:false};
 }

 /** 🔁️ Records another occurrence of an unresolved blocker; confirming a duplicate confirms the canonical blocker it ends in, and returns that one. */
 confirm(request:ConfirmRequest,interrupt?:Interrupt):Blocker{
  required(request.agent,"agent");
  const at=request.at??nowMs(),rows=this.rows(at,interrupt),target=canonical(id=>rows.find(row=>row.id===id),find(rows,request.blocker));
  if(target.status==="resolved")throw BlockerError.alreadyResolved(target.id);
  this.appendedConfirm(target.id,request,at,interrupt);
  return find(this.rows(at,interrupt),target.id);
 }

 /** ⚖️ Decides about an unresolved blocker; `accepted` needs a priority and `duplicate` needs an existing other blocker. */
 triage(request:TriageRequest,interrupt?:Interrupt):Blocker{
  required(request.agent,"agent");vocabulary("decision",request.decision);
  if(request.priority!==undefined)vocabulary("priority",request.priority);
  const at=request.at??nowMs(),rows=this.rows(at,interrupt),current=find(rows,request.blocker);
  if(current.status==="resolved")throw BlockerError.alreadyResolved(current.id);
  const duplicateOf=clean(request.duplicateOf),lookup=(id:string)=>rows.find(row=>row.id===id);
  if(request.decision==="duplicate"){
   if(duplicateOf===undefined)throw BlockerError.required("duplicateOf");
   if(lookup(duplicateOf)===undefined||closesCycle(lookup,current.id,duplicateOf))throw BlockerError.invalidDuplicate(duplicateOf);
  }else if(duplicateOf!==undefined)throw BlockerError.invalidDuplicate(duplicateOf);
  if(request.decision==="accepted"&&request.priority===undefined)throw BlockerError.required("priority");
  const stamp=this.stamp(at,request.agent,request.client,request.llm),ticket=clean(request.ticket),note=clean(request.note);
  this.append(BLOCKER_TRIAGE,interrupt,()=>({...stamp,blocker:request.blocker,decision:request.decision,...request.priority===undefined?{}:{priority:request.priority},...duplicateOf===undefined?{}:{duplicateOf},...ticket===undefined?{}:{ticket},...note===undefined?{}:{note}}) satisfies TriagePayload);
  return find(this.rows(at,interrupt),request.blocker);
 }

 /** ✅️ Marks an unresolved blocker as fixed. */
 resolve(request:ResolveRequest,interrupt?:Interrupt):Blocker{
  required(request.agent,"agent");
  const resolution=required(request.resolution,"resolution"),at=request.at??nowMs(),current=find(this.rows(at,interrupt),request.blocker);
  if(current.status==="resolved")throw BlockerError.alreadyResolved(current.id);
  const stamp=this.stamp(at,request.agent,request.client,request.llm),ticket=clean(request.ticket);
  this.append(BLOCKER_RESOLVE,interrupt,()=>({...stamp,blocker:request.blocker,resolution,...ticket===undefined?{}:{ticket}}) satisfies ResolvePayload);
  return find(this.rows(at,interrupt),request.blocker);
 }

 /** 🪝️ Appends a raw event of any kind and payload to the stream of this origin without validating it, as a worker without the `repo` binary appends by hand; the replay judges it later. Returns its sequence. */
 appendRaw(kind:string,data:unknown,interrupt?:Interrupt):number{return this.append(kind,interrupt,()=>JSON.parse(sorted(data))).sequence;}

 /** 📚️ The ranked blockers of every origin at `now`, filtered by the query, with the warnings of every line the replay did not apply. */
 list(query:ListQuery,now:number,interrupt?:Interrupt):{blockers:Blocker[];warnings:Warning[]}{
  const {rows,warnings}=this.folded(now,interrupt);
  const kept=rows.filter(row=>(query.status===undefined||query.status.includes(row.status))&&(query.category===undefined||row.category===query.category)&&(query.origin===undefined||row.origins.includes(query.origin)));
  return {blockers:kept.slice(0,query.limit??undefined),warnings};
 }

 /** 🚨️ The warnings of every line of every origin stream that the replay did not apply. */
 warnings(interrupt?:Interrupt):Warning[]{return this.folded(nowMs(),interrupt).warnings;}

 /** 🔎️ One blocker by id at `now`. */
 show(id:string,now:number,interrupt?:Interrupt):Blocker{return find(this.rows(now,interrupt),id);}
}

function checkBlocker(interrupt?:Interrupt):void{if(interrupt?.cancelled?.()===true)throw BlockerError.cancelled();}
