import {createHash} from "node:crypto";
import {readFileSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {basename,dirname,join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {provenUnchangedV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🪪️vouch/🟦️.ts";
import {linkIndexV1,type JournalCursorV1,type JournalFeedV1,type JournalRefusedV1,type JournalRowV1,type LinkStateV1} from "../🗞️journal-clean/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const limits=schema.$defs.Limits.const,PATH_KINDS:ReadonlySet<string>=new Set(["file","exists","stat","lstat","fileExists","directoryExists","readdir","readdirNames"]);
type LedgerV1=Readonly<{version:2;key:string;epoch:string;seq:number;owners:readonly string[];links?:LinkStateV1}>;
export type OwnerVouchPortsV1=Readonly<{feed:JournalFeedV1;root:string;file:string;key:string;insensitive?:boolean;timeoutMilliseconds?:number;signal?:AbortSignal;now?:()=>number}>;
export type OwnerVouchV1=Readonly<{
 cleanFor:(owner:string,rows:readonly JournalRowV1[])=>Promise<((row:JournalRowV1)=>boolean)|undefined>;
 record:(owner:string)=>void;
 prove:(rows:readonly JournalRowV1[])=>void;
 flush:()=>void;
 clear:()=>void;
 counts:()=>Readonly<{vouched:number;recorded:number;skipped:number;changed:number|undefined;reason?:"no-journal"|"no-ledger"|"journal-gap"}>;
}>;

const NONE:OwnerVouchV1=Object.freeze({cleanFor:async()=>undefined,record:()=>undefined,prove:()=>undefined,flush:()=>undefined,clear:()=>undefined,counts:()=>({vouched:0,recorded:0,skipped:0,changed:undefined,reason:"no-journal" as const})});
const within=<T>(work:Promise<T>,milliseconds:number):Promise<T|undefined>=>new Promise(resolve=>{const timer=setTimeout(()=>resolve(undefined),milliseconds);work.then(value=>{clearTimeout(timer);resolve(value);},()=>{clearTimeout(timer);resolve(undefined);});});
const readLedger=(file:string,key:string):LedgerV1|undefined=>{try{const value=JSON.parse(readFileSync(file,"utf8"));return validateJsonSchemaSubset(schema.$defs.Ledger,value,schema).length===0&&value.key===key?value:undefined;}catch{return undefined;}};

/** 📄️ The ledger file of one journal epoch beside `file`: a ledger of another epoch is never read, so each epoch keeps its own name.
 * @see ./🧪️tests/🟦️.ts */
export const ownerVouchFileV1=(file:string,epoch:string):string=>file.replace(/\.vouched\.json$/u,"."+epoch+".vouched.json");

/** 🧊️ The change feed of a source that cannot change (the bound snapshot lane of a frozen read): its cursor is the digest of the source identity and nothing ever changed since it, so a restarted worker of the same read keeps every owner it verified vouched, and a ledger of any other source is refused.
 * @see ./🧪️tests/🧊️immutable/🟦️.ts */
export function immutableJournalFeedV1(identity:string):JournalFeedV1&Readonly<{frozen:true}>{
 const epoch=createHash("sha256").update(identity).digest("hex"),cursor={epoch,seq:0};
 return {frozen:true,excluder:()=>()=>false,cursor:async()=>cursor,since:async from=>from.epoch===epoch&&from.seq===0?{exact:true as const,cursor,rows:[]}:{exact:false as const}};
}

/** 🧊️ The path rows one read over a frozen source has proven, shared by all its owners: the owners of a large closure carry mostly the same listings and probes, so a row with the same kind, path and fact is proven once per read instead of once per owner. A row with another fact is not known. */
function provenRowsV1(){
 const known=new Map<string,Map<string,string>>(),spelled=(fact:unknown):string=>typeof fact==="string"?"s"+fact:JSON.stringify(fact??null);
 return Object.freeze({
  add(row:JournalRowV1):void{let paths=known.get(row.kind);if(paths===undefined)known.set(row.kind,paths=new Map());paths.set(row.path,spelled(row.fact));},
  has:(row:JournalRowV1):boolean=>{const fact=known.get(row.kind)?.get(row.path);return fact!==undefined&&fact===spelled(row.fact);},
 });
}
/** 📦️ Directories below a frozen source that are filled from mutable stores, so their rows are never shared. */
const MUTABLE_BELOW_SOURCE_V1=/(?:^|\/)(?:node_modules|\.cache)(?:\/|$)/u;

/** 🪪️ Opens the vouch ledger of one selected read: the owners an earlier worker of the same read verified stay vouched while the journal reports no change at, above or below a path row of theirs since the cursor of the ledger, so a restarted worker skips those probes and repeats no completed owner check. Without an exact journal, a ledger of another key or epoch, a gap or a refusal nothing is vouched and every row is probed as before; the cursor is taken before the first probe, so a change during a probe is reported by the next question.
 * @see ./🧪️tests/🟦️.ts
 * @see ../🗞️journal-clean/🟦️.ts the same trust model for the rows of an admission memo */
export async function openOwnerVouchV1(ports:OwnerVouchPortsV1):Promise<OwnerVouchV1>{
 const {feed,root,key,timeoutMilliseconds=limits.timeoutMilliseconds,signal,now=Date.now}=ports,legacy=/\.vouched\.json$/u,insensitive=ports.insensitive??(process.platform==="darwin"||process.platform==="win32");
 const fold=(path:string)=>insensitive?path.toLowerCase():path,prefix=fold(root.replaceAll("\\","/").replace(/\/+$/,""))+"/";
 const at=await within(feed.cursor(signal),timeoutMilliseconds);
 if(at===undefined||(at as JournalRefusedV1).exact===false)return NONE;
 const file=ownerVouchFileV1(ports.file,(at as JournalCursorV1).epoch);
 try{for(const name of readdirSync(dirname(file)))if(legacy.test(name)&&name!==basename(file))rmSync(join(dirname(file),name),{force:true});}catch{}
 const stored=readLedger(file,key);
 let answer=stored===undefined?undefined:await within(feed.since({epoch:stored.epoch,seq:stored.seq},[""],signal),timeoutMilliseconds);
 if(answer!==undefined&&answer.exact!==true)answer=undefined;
 const lineage:JournalCursorV1=stored!==undefined&&answer!==undefined?{epoch:stored.epoch,seq:stored.seq}:at as JournalCursorV1,usable=stored!==undefined&&answer!==undefined;
 const vouched=new Set<string>(usable?stored!.owners:[]),recorded=new Set<string>(vouched),excluded=feed.excluder(),links=linkIndexV1(root,usable?stored!.links:undefined,usable?{rows:answer!.rows,excluded,insensitive}:undefined);
  const proven=(feed as {frozen?:boolean}).frozen===true?provenRowsV1():undefined;
 const relativeOf=(row:JournalRowV1):string|undefined=>{
  if(!PATH_KINDS.has(row.kind))return undefined;
  const original=row.path.replaceAll("\\","/");
  return fold(original).startsWith(prefix)&&original.length>prefix.length?original.slice(prefix.length):undefined;
 };
 const sharedOf=async(rows:readonly JournalRowV1[]):Promise<ReadonlySet<JournalRowV1>>=>{
  const found:{row:JournalRowV1;relative:string}[]=[];
  if(proven!==undefined)for(const row of rows){const relative=proven.has(row)?relativeOf(row):undefined;if(relative!==undefined&&!MUTABLE_BELOW_SOURCE_V1.test(relative))found.push({row,relative});}
  if(found.length===0)return new Set();
  const relatives=found.map(item=>item.relative),kept=provenUnchangedV1(relatives,[],excluded,insensitive,await links.among(relatives));
  return new Set(found.filter(item=>kept.has(item.relative)).map(item=>item.row));
 };
 const state={skipped:0};let lastFlush=now(),written=recorded.size;
 const flush=()=>{try{const temporary=file+"."+process.pid+".tmp";writeFileSync(temporary,JSON.stringify({version:2,key,epoch:lineage.epoch,seq:lineage.seq,owners:[...recorded],links:links.state()}));renameSync(temporary,file);lastFlush=now();written=recorded.size;}catch{}};
 signal?.addEventListener("abort",flush,{once:true});
 return Object.freeze({
  async cleanFor(owner,rows){
   const shared=await sharedOf(rows),reused=(row:JournalRowV1):boolean=>{if(!shared.has(row))return false;state.skipped++;return true;};
   if(!usable||!vouched.has(owner))return shared.size===0?undefined:reused;
   const found:{row:JournalRowV1;relative:string;folded:string}[]=[];
   for(const row of rows){
    if(!PATH_KINDS.has(row.kind))continue;
    const original=row.path.replaceAll("\\","/"),folded=fold(original);
    if(folded.startsWith(prefix)&&original.length>prefix.length)found.push({row,relative:original.slice(prefix.length),folded});
   }
   const linked=await links.among(found.map(item=>item.relative)),kept=provenUnchangedV1(found.map(item=>item.relative),answer!.rows as never,excluded,insensitive,linked),eligible=new Map<string,JournalRowV1>();
   for(const item of found)if(kept.has(item.relative))eligible.set(item.row.kind+"\0"+item.folded,item.row);
   return row=>{
    const known=eligible.get(row.kind+"\0"+fold(row.path.replaceAll("\\","/")));
    if(known===undefined||known!==row&&JSON.stringify(known.fact)!==JSON.stringify(row.fact))return reused(row);
    state.skipped++;return true;
   };
  },
  prove(rows){if(proven!==undefined)for(const row of rows)if(PATH_KINDS.has(row.kind))proven.add(row);},
  record(owner){
   if(recorded.size>=limits.maximumOwners&&!recorded.has(owner))return;
   recorded.add(owner);
   if(recorded.size-written>=limits.flushOwners||now()-lastFlush>=limits.flushMilliseconds)flush();
  },
  flush,
  clear(){try{rmSync(file,{force:true});}catch{}},
  counts:()=>({vouched:vouched.size,recorded:recorded.size,skipped:state.skipped,changed:usable?answer!.rows.length:undefined,...usable?{}:{reason:stored===undefined?"no-ledger" as const:"journal-gap" as const}}),
 });
}

/** 🧾️ The id under which a ledger vouches for one owner: the owner id and a digest of the path rows (kind, path and fact) it was verified with. The same owner carries different rows in different selected reads, so an id with another row digest is not vouched, and an edit to one owner's rows changes its id alone.
 * @see ./🧪️tests/🟦️.ts */
export function ownerRowsDigestV1(owner:string,rows:readonly JournalRowV1[]):string{
  const lines:string[]=[];
  for(const row of rows)if(PATH_KINDS.has(row.kind))lines.push(row.kind+"\0"+row.path+"\0"+JSON.stringify(row.fact??null));
  lines.sort();
  return createHash("sha256").update(owner+"\0"+lines.join("\n")).digest("hex");
}

/** 🪪️ The two hooks that tie one owner of a read to the shared ledger, shared by the live read and its tests: `hold` probes the rows (`probe` receives the vouch predicate, `undefined` when this owner with these rows is not vouched) and records the owner with those rows once they hold, `outcome(rows)` records it when its answer was served or discovered, because an owner that was discovered fresh was observed after the cursor of the ledger and is vouched like one that was verified.
 * @see ../../🧪️tests/🕸️graph/🩹️repair-rounds */
export function vouchedOwnerV1(vouch:OwnerVouchV1|undefined,owner:string,probe:(rows:readonly JournalRowV1[],clean:((row:JournalRowV1)=>boolean)|undefined)=>Promise<boolean>){
 return Object.freeze({
  async hold(rows:readonly JournalRowV1[]):Promise<boolean>{
   if(vouch===undefined)return probe(rows,undefined);
   const id=ownerRowsDigestV1(owner,rows),held=await probe(rows,await vouch.cleanFor(id,rows));
   if(held){vouch.record(id);vouch.prove(rows);}
   return held;
  },
  outcome(rows?:readonly JournalRowV1[]):void{
   if(vouch===undefined||rows===undefined)return;
   vouch.record(ownerRowsDigestV1(owner,rows));vouch.prove(rows);
  },
 });
}
