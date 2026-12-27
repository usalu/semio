import {createHash,randomBytes} from "node:crypto";
import {constants,type BigIntStats,type Dirent} from "node:fs";
import {chmod,lstat,mkdir,open,readdir,realpath,rename,rm,unlink,writeFile} from "node:fs/promises";
import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import tiersSchema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🎣 The path book a `DirectoryTableV1` shares with its replica: paths in, small integer ids out. */
export type PathBookV1=Readonly<{intern(path:string):number;find(path:string):number|undefined;name(id:number):string}>;

/** 📈 The passive latency of one replica over its newest samples: the 50th and 95th percentile (nearest rank, whole milliseconds, `null` without samples) of the time from an edit to its published event and of the time from a remote event to its application, with the sample counts. */
export type LatencyReportV1=Readonly<{publishMs:Readonly<{p50:number|null;p95:number|null}>;applyMs:Readonly<{p50:number|null;p95:number|null}>;samples:Readonly<{publish:number;apply:number}>;tiers:Readonly<Record<TierNameV1,TierReportV1>>}>;

/** ⏱️ The background tiers that are timed: `hot` pass, directory `sweep`, known-path `file` sweep, full tree `walk` and the `view` (`git status`). */
export type TierNameV1="hot"|"sweep"|"file"|"walk"|"view";

/** 🪫 What the last pass of one tier cost: how many passes ran, the cost of the last one in milliseconds (CPU time of the pass, wall time for the view) and the duty cycle it was scheduled for, in percent of one core. */
export type TierReportV1=Readonly<{passes:number;lastMs:number|null;dutyPercent:number|null}>;

/** 🔋 The wait before a tier starts again: the larger of its `floorMs` and the time that keeps its duty cycle at `dutyPercent` of one core after a pass that cost `costMs`. */
export function nextDelayV1(floorMs:number,costMs:number,dutyPercent:number):number{return Math.max(floorMs,Math.ceil(costMs*(100/dutyPercent-1)));}

/** 🕰️ The timings of the tiers: `record` notes the cost of a pass and the wait that was chosen after it, `report` states passes, last cost and the resulting duty cycle. */
export class TierClocksV1{
 private readonly clocks=new Map<TierNameV1,{passes:number;cost:number;delay:number}>();
 record(name:TierNameV1,costMs:number,delayMs:number):void{
  const known=this.clocks.get(name);
  this.clocks.set(name,{passes:(known?.passes??0)+1,cost:costMs,delay:delayMs});
 }
 report():Readonly<Record<TierNameV1,TierReportV1>>{
  const row=(name:TierNameV1):TierReportV1=>{const known=this.clocks.get(name);return known===undefined?{passes:0,lastMs:null,dutyPercent:null}:{passes:known.passes,lastMs:Math.round(known.cost),dutyPercent:Math.round(known.cost/Math.max(1,known.cost+known.delay)*1000)/10};};
  return {hot:row("hot"),sweep:row("sweep"),file:row("file"),walk:row("walk"),view:row("view")};
 }
}

/** 🤫 The latency report of a replica that has measured nothing yet. */
export function silentLatencyV1():LatencyReportV1{return new LatencyV1().report();}

/** 🔢 The usual path budget for one hint read, with the first receipt always kept whole. */
export const hintPathLimitV1=5000;

/** 📏 The largest hint file that is read; larger ones are deleted unread. */
export const hintBytesLimitV1=1<<20;

/** 🪝 The largest hook payload file (`*.hook`, a whole `PostToolUse` payload that a shell wrote unparsed) that is read: a `Write` carries the file content. */
export const hookBytesLimitV1=32<<20;

/** 🛟 The age after which an unfinished hint file (name starting with a dot) is removed. */
export const hintStaleMillisecondsV1=60_000;

const shallowDepthV1=3,staleTemporaryMilliseconds=hintStaleMillisecondsV1,sealedPrefix=".cache/f";
const token=():string=>randomBytes(6).toString("hex");
const sealedPath=(path:string):boolean=>path===sealedPrefix||path.startsWith(`${sealedPrefix}/`);

/** 🐚 The command of the Claude Code `PostToolUse` hook for POSIX shells (and Git Bash on Windows): no launcher, no JSON parser, four tiny processes. It copies the hook payload into the drop directory under a dot name and renames it to `*.hook`, which the daemon parses; without a drop directory it does nothing, and it always exits 0. */
export const hookCommandV1='d="$CLAUDE_PROJECT_DIR/.cache/f/hints";[ -d "$d" ]&&cat >"$d/.h$$"&&mv "$d/.h$$" "$d/h$$-$(date +%s).hook";exit 0';

/** 🪟 The same hook for PowerShell on Windows without Git Bash (a per-machine `shell: powershell` setting). */
export const hookPowerShellCommandV1='$d=Join-Path $env:CLAUDE_PROJECT_DIR ".cache/f/hints";if(Test-Path $d){$t=Join-Path $d ".h$PID";[Console]::In.ReadToEnd()|Set-Content -NoNewline -Encoding utf8 $t;Move-Item $t (Join-Path $d "h$PID-$([DateTimeOffset]::UtcNow.ToUnixTimeSeconds()).hook")};exit 0';

/** 📮 The drop directory of a worktree: any process may create a file there (temp name starting with a dot, then rename inside the directory) and the daemon consumes it. */
export function hintsPathV1(worktree:string):string{return join(worktree,".cache","f","hints");}

/** 📭 Creates the drop directory open for every local account (mode 1777: anybody creates, only the owner of the directory or of the file removes). */
export async function ensureHintsV1(worktree:string):Promise<string>{
 const directory=hintsPathV1(worktree);
 await mkdir(directory,{recursive:true});
 await chmod(directory,0o1777).catch(()=>{});
 return directory;
}

/** ✂️ Splits hint text at NUL and newline into raw paths; a trailing carriage return is dropped, empty items vanish, nothing else is trimmed. */
export function parseHintTextV1(text:string):readonly string[]{
 return text.split(/[\0\n]/u).map(item=>item.endsWith("\r")?item.slice(0,-1):item).filter(item=>item!=="");
}

function insideV1(root:string,target:string):string|undefined{
 const rel=relative(root,target);
 if(rel===""||rel===".."||rel.startsWith(`..${sep}`)||isAbsolute(rel))return undefined;
 const path=rel.split(sep).join("/").normalize("NFC");
 return path.split("/").some(part=>part===""||part==="."||part==="..")||sealedPath(path)?undefined:path;
}

/** 🧶 Turns one raw hint path (absolute, or relative to the worktree) into a worktree-relative POSIX NFC path; `undefined` for the worktree itself, anything outside it, a path below the sealed `.cache/f` and an empty or NUL-carrying text. An absolute path outside the lexical root is retried through the real paths of the worktree and of the parent directory of the target (symbolic links, case on macOS). */
export async function normaliseHintPathV1(worktree:string,raw:string):Promise<string|undefined>{
 if(raw===""||raw.includes("\0"))return undefined;
 const root=resolve(worktree),target=isAbsolute(raw)?resolve(raw):resolve(root,raw),lexical=insideV1(root,target);
 if(lexical!==undefined||!isAbsolute(raw))return lexical;
 try{return insideV1(await realpath(root),join(await realpath(dirname(target)),basename(target)));}catch{return undefined;}
}

/** 🧾 A finished hint and its distinct normalised paths. Acknowledge after processing. Returns true when the observed file was removed or superseded, and false on an I/O failure. */
export type HintReceiptV1=Readonly<{name:string;paths:readonly string[];acknowledge():Promise<boolean>}>;

/** 🧭 Caller-owned position for successive bounded reads. Each pass resumes after the last inspected file and wraps at the end. */
export type HintReadCursorV1={after?:string};

const hintStampV1=(info:BigIntStats):string=>[info.dev,info.ino,info.mode,info.nlink,info.size,info.mtimeNs,info.ctimeNs].join(":");

async function readHintTextV1(path:string,bytes:number,stamp:string):Promise<string|undefined>{
 const file=await open(path,constants.O_RDONLY|constants.O_NOFOLLOW|constants.O_NONBLOCK);
 try{
  if(hintStampV1(await file.stat({bigint:true}))!==stamp)return undefined;
  const data=Buffer.alloc(bytes);
  for(let offset=0;offset<bytes;){
   const {bytesRead}=await file.read(data,offset,bytes-offset,offset);
   if(bytesRead===0)return undefined;
   offset+=bytesRead;
  }
  if(hintStampV1(await file.stat({bigint:true}))!==stamp||hintStampV1(await lstat(path,{bigint:true}))!==stamp)return undefined;
  return data.toString("utf8");
 }finally{await file.close();}
}

/** 🪣 Reads finished hints in name order under per-file, aggregate-byte and file-count bounds. Returns complete receipts and leaves their files on disk until acknowledgement. Removes obsolete temporary files and stable files with no usable paths. */
export async function readHintsV1(worktree:string,limit:number=hintPathLimitV1,now:number=Date.now(),deferred?:Pick<ReadonlySet<string>,"has">,cursor?:HintReadCursorV1):Promise<readonly HintReceiptV1[]>{
 const directory=hintsPathV1(worktree),receipts:HintReceiptV1[]=[];
 let files=0,paths=0,bytes=0;
 const fileLimit=Math.min(64,limit);
 let entries:Dirent[];
 try{entries=await readdir(directory,{withFileTypes:true});}catch{return [];}
 entries.sort((a,b)=>a.name<b.name?-1:a.name>b.name?1:0);
 const after=cursor?.after,start=after===undefined?0:Math.max(0,entries.findIndex(entry=>entry.name>after));
 for(let offset=0;offset<entries.length;offset++){
  if(paths>=limit||files>=fileLimit)break;
  const entry=entries[(start+offset)%entries.length]!,name=entry.name;
  if(!entry.isFile()||deferred?.has(name))continue;
  files++;
  const file=join(directory,name);
  let advance=true;
  try{
   const info=await lstat(file,{bigint:true}),stamp=hintStampV1(info);
   if(!info.isFile())continue;
   const acknowledge=async():Promise<boolean>=>{
    try{if(hintStampV1(await lstat(file,{bigint:true}))===stamp)await unlink(file);return true;}
    catch(error){const code=(error as NodeJS.ErrnoException).code;return code==="ENOENT"||code==="ENOTDIR";}
   };
   if(name.startsWith(".")){if(now-Number(info.mtimeMs)>staleTemporaryMilliseconds)await acknowledge();continue;}
   const hook=name.endsWith(".hook"),size=Number(info.size);
   if(size>(hook?hookBytesLimitV1:hintBytesLimitV1)){await acknowledge();continue;}
   if(bytes+size>hookBytesLimitV1){advance=false;break;}
   bytes+=size;
   const text=await readHintTextV1(file,size,stamp);
   if(text===undefined)continue;
   const found=new Set<string>();
   for(const raw of new Set(hook?parseHookInputV1(text):parseHintTextV1(text))){const path=await normaliseHintPathV1(worktree,raw);if(path!==undefined)found.add(path);}
   if(found.size===0){await acknowledge();continue;}
   if(paths>0&&paths+found.size>limit){advance=false;break;}
   paths+=found.size;
   receipts.push({name,paths:[...found],acknowledge});
  }catch{}finally{if(advance&&cursor!==undefined)cursor.after=name;}
 }
 return receipts;
}

/** 🖋️ Drops one hint file into the drop directory: NUL-separated paths written to a temporary name and renamed inside the directory, so the daemon never reads half a file; returns the final file name. Nothing is normalised here. */
export async function writeHintV1(worktree:string,paths:readonly string[]):Promise<string>{
 const directory=await ensureHintsV1(worktree),name=`${Date.now()}-${token()}`,temporary=join(directory,`.${name}`),final=`${name}.hint`;
 try{await writeFile(temporary,paths.join("\0"));await rename(temporary,join(directory,final));}
 catch(error){await rm(temporary,{force:true});throw error;}
 return final;
}

/** 🧷 Reads the paths a Claude Code `PostToolUse` hook payload names: `tool_input.file_path` and `tool_input.notebook_path`, when they are non-empty strings; everything else in the payload is ignored, and text that is not a JSON object yields nothing. Never throws. */
export function parseHookInputV1(text:string):readonly string[]{
 try{
  const value=JSON.parse(text) as unknown;
  if(typeof value!=="object"||value===null)return [];
  const input=(value as {tool_input?:unknown}).tool_input;
  if(typeof input!=="object"||input===null)return [];
  const found:string[]=[];
  for(const key of ["file_path","notebook_path"] as const){const item=(input as Record<string,unknown>)[key];if(typeof item==="string"&&item!==""&&!found.includes(item))found.push(item);}
  return found;
 }catch{return [];}
}

/** 🔥 The hot set: the paths that were published, applied, hinted or seen by the watcher recently, newest last. A path is kept until `ttlMilliseconds` after its latest note, the oldest are dropped beyond `limit`. */
export class HotSetV1{
 private readonly stamps=new Map<string,number>();
 readonly limit:number; readonly ttlMilliseconds:number; constructor(limit:number=20_000,ttlMilliseconds:number=600_000){this.limit=limit;this.ttlMilliseconds=ttlMilliseconds;}
 get size():number{return this.stamps.size;}
 note(path:string,now:number):void{
  this.stamps.delete(path);this.stamps.set(path,now);
  if(this.stamps.size>this.limit){const oldest=this.stamps.keys().next().value;if(oldest!==undefined)this.stamps.delete(oldest);}
 }
 noteMany(paths:Iterable<string>,count:number,now:number,bulk:number=500):void{if(count<=bulk)for(const path of paths)this.note(path,now);}
 has(path:string):boolean{return this.stamps.has(path);}
 expire(now:number):void{
  for(const [path,stamp] of this.stamps){if(now-stamp<=this.ttlMilliseconds)break;this.stamps.delete(path);}
 }
 snapshot(now:number):string[]{this.expire(now);return [...this.stamps.keys()];}
}

/** 🌳 The known directories of the shared tree with the modification time they had when they were last listed, stored by path id; a pass of `begin` and `next` visits every present directory once, in the order they were learnt. */
export class DirectoryTableV1{
 private mtime:Float64Array=new Float64Array(1024);
 private present:Uint8Array=new Uint8Array(1024);
 private listed:Uint8Array=new Uint8Array(1024);
 private members:Int32Array=new Int32Array(1024);
 private length=0;
 private cursor=0;
 private stale=0;
 private readonly near=new Set<number>();
 size=0;
 readonly book:PathBookV1; constructor(book:PathBookV1){this.book=book;}
 private widen(id:number):void{
  if(id<this.mtime.length)return;
  const size=Math.max(id+1,this.mtime.length*2),mtime=new Float64Array(size),present=new Uint8Array(size),listed=new Uint8Array(size);
  mtime.set(this.mtime);present.set(this.present);listed.set(this.listed);
  this.mtime=mtime;this.present=present;this.listed=listed;
 }
 set(path:string,mtimeMs:number):void{
  let id:number;
  try{id=this.book.intern(path);}catch{return;}
  this.widen(id);
  let depth=path===""?0:1;
  for(let index=0;index<path.length&&depth<=shallowDepthV1;index++)if(path.charCodeAt(index)===47)depth++;
  if(depth<=shallowDepthV1)this.near.add(id);
  if(this.present[id]!==1){
   this.present[id]=1;this.size++;
   if(this.listed[id]===1)this.stale--;
   else{
    if(this.length>=this.members.length){const next=new Int32Array(this.members.length*2);next.set(this.members);this.members=next;}
    this.members[this.length++]=id;this.listed[id]=1;
   }
  }
  this.mtime[id]=mtimeMs;
 }
 get(path:string):number|undefined{
  const id=this.book.find(path);
  return id===undefined||id>=this.present.length||this.present[id]!==1?undefined:this.mtime[id];
 }
 has(path:string):boolean{return this.get(path)!==undefined;}
 delete(path:string):void{
  const id=this.book.find(path);
  if(id===undefined||id>=this.present.length||this.present[id]!==1)return;
  this.present[id]=0;this.size--;this.stale++;
 }
 columns():Readonly<{mtime:Float64Array;present:Uint8Array;members:Int32Array}>{
  let rows=0;
  for(let index=0;index<this.length;index++)rows=Math.max(rows,this.members[index]!+1);
  return {mtime:this.mtime.subarray(0,rows),present:this.present.subarray(0,rows),members:this.members.subarray(0,this.length)};
 }
 adopt(mtime:Float64Array,present:Uint8Array,members:Int32Array,length:number):void{
  this.mtime=mtime;this.present=present;this.members=members;this.listed=new Uint8Array(mtime.length);this.length=length;this.cursor=0;this.size=0;this.stale=0;
  for(let index=0;index<length;index++){const id=members[index]!;this.listed[id]=1;if(present[id]===1)this.size++;else this.stale++;}
 }
 /** 🪦️ Marks every present directory in `keep`; a directory listed but no longer present is dropped by `remap`, as `begin` would drop it. */
 markLive(keep:Uint8Array):void{for(let index=0;index<this.length;index++){const id=this.members[index]!;if(this.present[id]===1)keep[id]=1;}}
 /** 🗜️ Moves every present directory to the id `map` gives it after the book dropped the paths no table holds, in the order they were learnt. */
 remap(map:Int32Array,rows:number):void{
  const mtime=new Float64Array(Math.max(rows,1)),present=new Uint8Array(mtime.length),listed=new Uint8Array(mtime.length),members=new Int32Array(Math.max(1024,this.size)),near=[...this.near];
  let length=0;
  for(let index=0;index<this.length;index++){
   const id=this.members[index]!,next=map[id]!;
   if(this.present[id]!==1||next<0||listed[next]===1)continue;
   mtime[next]=this.mtime[id]!;present[next]=1;listed[next]=1;members[length++]=next;
  }
  this.near.clear();
  for(const id of near){const next=map[id]??-1;if(next>=0&&present[next]===1)this.near.add(next);}
  this.mtime=mtime;this.present=present;this.listed=listed;this.members=members;this.length=length;this.size=length;this.cursor=0;this.stale=0;
 }
 mtimeAt(id:number):number{return this.mtime[id]!;}
 /** 🌿 The present directories at most three levels below the worktree (the root included): few enough to be checked with every hot pass. */
 shallow():string[]{const found:string[]=[];for(const id of this.near)if(this.present[id]===1)found.push(this.book.name(id));return found;}
 nameAt(id:number):string{return this.book.name(id);}
 begin():void{
  if(this.stale*2>this.length){
   let kept=0;
   for(let index=0;index<this.length;index++){const id=this.members[index]!;if(this.present[id]===1)this.members[kept++]=id;else this.listed[id]=0;}
   this.length=kept;this.stale=0;
  }
  this.cursor=0;
 }
 next():number{
  while(this.cursor<this.length){const id=this.members[this.cursor++]!;if(this.present[id]===1)return id;}
  return -1;
 }
 get remaining():number{return this.length-this.cursor;}
 /** 📍️ How far the pass of `begin` and `next` has come: the number of members passed and the id of the last one, the generation stamp that `resume` checks. */
 position():Readonly<{position:number;lastId:number}>{return {position:this.cursor,lastId:this.cursor===0?-1:this.members[this.cursor-1]!};}
 /** ⏩️ Continues a pass at `position` after `begin`, only when the member before it is still `lastId` (the same learnt order); otherwise the pass stays at its start. */
 resume(position:number,lastId:number):boolean{
  if(!Number.isInteger(position)||position<=0||position>this.length||this.members[position-1]!==lastId)return false;
  this.cursor=position;return true;
 }
}

/** 📐 The nearest-rank percentile of a list: the value at rank `ceil(percent / 100 * n)` of the sorted list; `null` for an empty list. */
export function percentileV1(values:readonly number[],percent:number):number|null{
 if(values.length===0)return null;
 const sorted=[...values].sort((left,right)=>left-right);
 return sorted[Math.min(sorted.length,Math.max(1,Math.ceil(percent/100*sorted.length)))-1]!;
}

/** ⏲️ The newest samples of publish and apply latency (100 each, edits and events older than ten minutes are not samples, a clock skew of up to ten minutes is read as zero). A sample stays in the report for one hour (`retainMilliseconds`) after it was taken: a slow outlier of a blocked period must not describe a machine that has been quiet or fast since. */
export class LatencyV1{
 private readonly publishes:{at:number;ms:number}[]=[];
 private readonly applies:{at:number;ms:number}[]=[];
 readonly tiers=new TierClocksV1();
 readonly capacity:number; readonly windowMilliseconds:number; readonly retainMilliseconds:number; readonly now:()=>number; constructor(capacity:number=100,windowMilliseconds:number=600_000,retainMilliseconds:number=3_600_000,now:()=>number=Date.now){this.capacity=capacity;this.windowMilliseconds=windowMilliseconds;this.retainMilliseconds=retainMilliseconds;this.now=now;}
 private record(list:{at:number;ms:number}[],milliseconds:number):void{
  if(!Number.isFinite(milliseconds)||milliseconds>this.windowMilliseconds||milliseconds<-this.windowMilliseconds)return;
  list.push({at:this.now(),ms:Math.max(0,Math.round(milliseconds))});
  if(list.length>this.capacity)list.shift();
 }
 private current(list:{at:number;ms:number}[]):number[]{
  const oldest=this.now()-this.retainMilliseconds;
  while(list.length>0&&list[0]!.at<oldest)list.shift();
  return list.map(sample=>sample.ms);
 }
 publish(milliseconds:number):void{this.record(this.publishes,milliseconds);}
 apply(milliseconds:number):void{this.record(this.applies,milliseconds);}
 report():LatencyReportV1{
  const publishes=this.current(this.publishes),applies=this.current(this.applies);
  return {publishMs:{p50:percentileV1(publishes,50),p95:percentileV1(publishes,95)},applyMs:{p50:percentileV1(applies,50),p95:percentileV1(applies,95)},samples:{publish:publishes.length,apply:applies.length},tiers:this.tiers.report()};
 }
}

/** 🧭️ The scan order of the known files: the newest recorded modification time first, equal times by id. A file edited lately is the likeliest one to be edited again, so an interrupted pass has covered the files that matter. */
export function recencyOrderV1(ids:ArrayLike<number>,mtimeOf:(id:number)=>number):Int32Array{
 const order=Int32Array.from(ids);
 order.sort((left,right)=>mtimeOf(right)-mtimeOf(left)||left-right);
 return order;
}

/** 📍️ Where a pass over a `recencyOrderV1` stopped: the pass start and the last file it covered (its recorded time and id). */
export type ScanCursorV1=Readonly<{version:1;startedMs:number;mtimeMs:number;id:number}>;

/** ⏩️ The first position of `order` behind the cursor; 0 without a cursor or when the pass began more than `maxAgeMs` before `now` (a new pass starts then). The order is monotone, so the position is found by bisection. */
export function scanResumeV1(order:ArrayLike<number>,mtimeOf:(id:number)=>number,cursor:ScanCursorV1|undefined,now:number,maxAgeMs:number):number{
 if(cursor===undefined||now-cursor.startedMs>maxAgeMs||now<cursor.startedMs)return 0;
 let low=0,high=order.length;
 while(low<high){
  const middle=(low+high)>>>1,id=order[middle]!,time=mtimeOf(id);
  if(time>cursor.mtimeMs||(time===cursor.mtimeMs&&id<=cursor.id))low=middle+1;else high=middle;
 }
 return low;
}

/** 📌️ The cursor of a pass that has covered the first `done` entries of `order`; `undefined` before the first. */
export function scanCursorAtV1(order:ArrayLike<number>,mtimeOf:(id:number)=>number,done:number,startedMs:number):ScanCursorV1|undefined{
 if(done<=0||done>order.length)return undefined;
 const id=order[done-1]!;
 return {version:1,startedMs,mtimeMs:mtimeOf(id),id};
}

/** 🧾️ The text a cursor is kept as (one JSON object). */
export const encodeScanCursorV1=(cursor:ScanCursorV1):string=>JSON.stringify(cursor);

/** 🧾️ Reads a kept cursor; `undefined` for anything that is not exactly one.  */
export function decodeScanCursorV1(text:string):ScanCursorV1|undefined{
 try{
  const value=JSON.parse(text) as Record<string,unknown>;
  const keys=Object.keys(value).sort().join();
  if(keys!=="id,mtimeMs,startedMs,version"||value.version!==1)return undefined;
  const {startedMs,mtimeMs,id}=value as Record<string,number>;
  return [startedMs,mtimeMs,id].every(item=>typeof item==="number"&&Number.isFinite(item))&&Number.isInteger(id)&&id>=0?{version:1,startedMs:startedMs!,mtimeMs:mtimeMs!,id}:undefined;
 }catch{return undefined;}
}

/** 🌿️ The directories to list first: the parents of the newest of `rows` (files recently written), newest first, each once, at most `dirLimit`. `rows` older than `sinceMs` do not count and only the newest `fileLimit` are looked at. */
export function recentDirectoriesV1(rows:readonly Readonly<{path:string;mtimeMs:number}>[],sinceMs:number,fileLimit:number,dirLimit:number):string[]{
 const fresh=rows.filter(row=>row.mtimeMs>=sinceMs).sort((left,right)=>right.mtimeMs-left.mtimeMs||(left.path<right.path?-1:left.path>right.path?1:0)).slice(0,fileLimit),found=new Set<string>();
 for(const row of fresh){
  const cut=row.path.lastIndexOf("/");
  found.add(cut<0?"":row.path.slice(0,cut));
  if(found.size>=dirLimit)break;
 }
 return [...found];
}

/** 🐤️ The declared bounds of the canary probe of the event source: how long a probe may take, how often one is sent (in a live source, and in a source not yet proven), and how many probes in a row must stay unanswered before the source counts as dead. */
export type EventSourcePolicyV1=Readonly<{graceMs:number;liveEveryMs:number;provingEveryMs:number;deadMisses:number}>;
export const EVENT_SOURCE_POLICY_V1:EventSourcePolicyV1=Object.freeze({graceMs:10_000,liveEveryMs:60_000,provingEveryMs:15_000,deadMisses:2});

/** 🐤️ What the canary probe knows: `unknown` before the first answer, `live` when an event came after a probe, `dead` after `deadMisses` unanswered probes in a row. `sentMs` is the open probe (`null` when none), `nextMs` the time of the next one. */
export type EventSourceV1=Readonly<{state:"unknown"|"live"|"dead";sinceMs:number;misses:number;sentMs:number|null;nextMs:number}>;

/** 🐤️ The state before the first probe; the first probe is due at once. */
export const eventSourceStartV1=(now:number):EventSourceV1=>({state:"unknown",sinceMs:now,misses:0,sentMs:null,nextMs:now});

/** 🐤️ One step of the probe at `now`; `seenMs` is the time of the newest event of the source (`null` when none yet). An open probe is answered by any event at or after its send time, and missed once `graceMs` passed without one. When no probe is open and one is due, `probe` is true and the caller touches the canary file (the step has recorded the send). Pure: the same inputs give the same step in every language. */
export function eventSourceStepV1(previous:EventSourceV1,now:number,seenMs:number|null,policy:EventSourcePolicyV1=EVENT_SOURCE_POLICY_V1):Readonly<{next:EventSourceV1;probe:boolean}>{
 let {state,sinceMs,misses,sentMs,nextMs}=previous;
 if(sentMs!==null){
  if(seenMs!==null&&seenMs>=sentMs){if(state!=="live")sinceMs=now;state="live";misses=0;sentMs=null;}
  else if(now-sentMs>=policy.graceMs){misses++;sentMs=null;if(misses>=policy.deadMisses&&state!=="dead"){state="dead";sinceMs=now;}}
 }
 let probe=false;
 if(sentMs===null&&now>=nextMs){probe=true;sentMs=now;nextMs=now+(state==="live"?policy.liveEveryMs:policy.provingEveryMs);}
 return {next:{state,sinceMs,misses,sentMs,nextMs},probe};
}

/** 🛰️ The declared event daemon of the machine: which platforms have one, its program name, the process listing that names its generation, how often it is read and how long a read may take.
 * @see ./🧬️schema/🔣️.json */
export const EVENT_DAEMON_POLICY_V1=tiersSchema.definitions.EventDaemonPolicy.const;

/** 🛰️ One generation of the event daemon: its process id and its start time (whitespace collapsed), so a process id the system reuses is still a new generation. */
export type EventDaemonGenerationV1=Readonly<{pid:number;start:string}>;

/** 🛰️ The generation of `program` in a `ps -axo pid=,lstart=,comm=` listing: the line whose command has exactly that base name (the lowest process id when several do), `null` when none does. Lines that are no process row are skipped. */
export function eventDaemonGenerationV1(listing:string,program:string=EVENT_DAEMON_POLICY_V1.program):EventDaemonGenerationV1|null{
 let found:EventDaemonGenerationV1|null=null;
 for(const line of listing.split("\n")){
  const row=/^\s*(\d+)\s+(\S+\s+\S+\s+\d{1,2}\s+\d{1,2}:\d{2}:\d{2}\s+\d{4})\s+(.+?)\s*$/u.exec(line);
  if(row===null||row[3]!.split("/").at(-1)!==program)continue;
  const pid=Number(row[1]);
  if(found===null||pid<found.pid)found={pid,start:row[2]!.split(/\s+/u).join(" ")};
 }
 return found;
}

/** 🛰️ One read of the event daemon: an unreadable read or a listing without the daemon (`observed` null) keeps what is known; the first generation seen is the baseline; any later generation that differs in process id or start time is a restart, after which every open stream of the old one is silent. Pure, a twin of `event_daemon_step`. */
export function eventDaemonStepV1(known:EventDaemonGenerationV1|null,observed:EventDaemonGenerationV1|null):Readonly<{next:EventDaemonGenerationV1|null;restarted:boolean}>{
 if(observed===null)return {next:known,restarted:false};
 return {next:observed,restarted:known!==null&&(known.pid!==observed.pid||known.start!==observed.start)};
}

/** 🥇️ Splits the paths of one publish round into what it takes and what waits: every hot path (everything outside `.git/objects/`) in order, then at most `cap` bulk paths; the rest of the bulk paths waits for the next round, so one edit is never behind more than one bounded round of the object store. */
export function publishSplitV1(paths:readonly string[],cap:number):Readonly<{take:string[];rest:string[]}>{
 const hot:string[]=[],bulk:string[]=[];
 for(const path of paths)(path.startsWith(".git/objects/")?bulk:hot).push(path);
 return {take:[...hot,...bulk.slice(0,cap)],rest:bulk.slice(cap)};
}

/** 🪞️ The echo-revert hold of the machine: the window in seconds during which a local write of the content an apply just replaced is kept back.
 * @see ./🧬️schema/🔣️.json */
export const ECHO_REVERT_POLICY_V1=tiersSchema.definitions.EchoRevertPolicy.const;

/** 🪞️ What the last apply of a path replaced and applied, and when. */
export type EchoRecordV1=Readonly<{replacedSha256:string;appliedSha256:string;atMs:number;stampMs:number}>;

/** 🪞️ The verdict on one local write of `sha256`: a write of the content this replica replaced by an apply less than `windowSeconds` ago is held (publish nothing, keep the applied content); once the window expired with that content still on disk it is restored (the applied content is written back); every other write, a newer edit included and any write whose file stamp is newer than the stamp the apply left (a fresh local edit), is published.
 * @see ./🧬️schema/🔣️.json */
export function echoRevertVerdictV1(record:EchoRecordV1|null,sha256:string,writeMs:number,nowMs:number,windowSeconds:number,held:boolean):"publish"|"hold"|"restore"{
 if(record===null||sha256!==record.replacedSha256||sha256===record.appliedSha256||writeMs>record.stampMs)return "publish";
 if(nowMs-record.atMs<windowSeconds*1000)return "hold";
 return held?"restore":"publish";
}

/** 🧓 The stale-base guard of the machine: how long before the event of its base a file may have been written last.
 * @see ./🧬️schema/🔣️.json */
export const STALE_BASE_POLICY_V1=tiersSchema.definitions.StaleBasePolicy.const;

/** 🧓 The verdict on one local write on top of a base: `stale` when the file was last written more than `slackSeconds` before the event that created the base content (no edit on that base can predate it: a stale copy written back by a snapshot jump or an old checkout, however long ago it was written) and not before `floorMilliseconds` (an older stamp is a synthetic time, no evidence), `publish` otherwise. Pure; the Rust twin and the Python oracle read the same vectors.
 * @see ./🧬️schema/🔣️.json */
export function staleBaseVerdictV1(baseHlcMs:number|null,mtimeMs:number,slackSeconds:number,floorMilliseconds:number):"publish"|"stale"{
 return baseHlcMs!==null&&mtimeMs+slackSeconds*1000<baseHlcMs&&mtimeMs>=floorMilliseconds?"stale":"publish";
}

/** 🧱️ The one row that decides a clash of a kept local edit that is older than the head.
 * @see ./🧬️schema/🔣️.json `KeptClashPolicy` */
export const KEPT_CLASH_POLICY_V1=tiersSchema.definitions.KeptClashPolicy.const as Readonly<{olderLocalEdit:"on-top"|"head-stays";burstFiles:number;burstWindowSeconds:number;reapplyMode:"own-only"|"own-or-previous"}>;

/** 🧱️ The verdict on a kept local edit whose applied base is older than the head of another origin (schema `KeptClashCase`). Evidence is content: `applied` is `none` without an applied digest (the stamp decides: an older edit leaves the head under the policy `head-stays`), `same` when the file equals the applied digest (`unchanged`, no edit) and `differs` when it was written after the apply whatever its stamp says; `known` says where known content stands against the applied digest (`unknown`, `behind`: a person's undo or revert wins and goes `on-top`, `ahead`: a version never applied here, a `replay` that loses); other new content merges when the line merge is clean, else goes `on-top` of the head. An unavailable base blob is a clash. Pure; the Rust twin, the Python oracle and a SQLite oracle play the same vectors.
 * @see ./🧬️schema/🔣️.json `KeptClashCase` */
export function keptClashVerdictV1(merge:"clean"|"conflict"|"unavailable",applied:"none"|"same"|"differs",known:"unknown"|"behind"|"ahead",burst:boolean,older:boolean,olderPolicy:"on-top"|"head-stays"):"burst"|"head-stays"|"merge"|"on-top"|"replay"|"unchanged"{
 if(applied==="same")return "unchanged";
 if(applied==="differs"&&known==="ahead")return "replay";
 if(applied==="differs"&&known==="behind")return burst?"burst":"on-top";
 if(merge==="clean")return "merge";
 return applied==="none"&&older&&olderPolicy==="head-stays"?"head-stays":"on-top";
}

/** 🛡️ The invariant of every publish path (schema `PutBaseCase`): no put over a path that already has a fleet head is published without that head as its base. `keep` when nothing is to add, `head` when the base is the head (a kept row or an own head: this replica applied or published that head), `deleted` when the base is the content the delete removed (this replica saw the delete), `hold` when the put goes over a head this replica never saw: the head stays and the bytes are kept and recorded. Pure; the Rust twin, the Python oracle and a SQLite oracle play the same vectors.
 * @see ./🧬️schema/🔣️.json `PutBaseCase` */
export function putBaseVerdictV1(head:"none"|"put"|"delete",baseGiven:boolean,sameContent:boolean,headOwn:boolean,keptRow:boolean,sawDelete:boolean):"keep"|"head"|"deleted"|"hold"{
 if(head==="none"||baseGiven||sameContent)return "keep";
 if(head==="put")return keptRow||headOwn?"head":"hold";
 return sawDelete?"deleted":"hold";
}

/** 🏃️ Whether the replica has run continuously since the apply of a file (schema `RunContinuityCase`): the register row was last seen during this run and after the last snapshot jump. Only then does a file that differs from the applied digest win by its content whatever its stamp says.
 * @see ./🧬️schema/🔣️.json `RunContinuityCase` */
export function appliedRunContinuousV1(seenMs:number|null,watchingSinceMs:number,jumpMs:number|null):boolean{
 return seenMs!==null&&seenMs>=watchingSinceMs&&(jumpMs===null||seenMs>=jumpMs);
}

/** 🔁️ Whether a file put back to known older content is a re-apply (schema `KeptReapplyCase`): `journal` are the rows of its path, oldest first; the content is `origin`'s own last published content or the content the current head replaced (the newest content that differs from the head's). Pure; the Rust twin, the Python oracle and a SQLite oracle play the same vectors.
 * @see ./🧬️schema/🔣️.json `KeptReapplyCase` */
export function keptReapplyV1(journal:readonly Readonly<{hlc:string;sha256:string|null}>[],origin:string,sha256:string,mode:"own-only"|"own-or-previous"=KEPT_CLASH_POLICY_V1.reapplyMode):boolean{
 const puts=[...journal].filter(row=>row.sha256!==null).sort((one,two)=>one.hlc<two.hlc?-1:one.hlc>two.hlc?1:0);
 if(puts.length===0)return false;
 const own=puts.filter(row=>row.hlc.split("-").slice(2).join("-")===origin);
 if(own.length>0&&own[own.length-1]!.sha256===sha256)return true;
 if(mode==="own-only")return false;
 const head=puts[puts.length-1]!.sha256;
 for(let at=puts.length-1;at>=0;at--)if(puts[at]!.sha256!==head)return puts[at]!.sha256===sha256;
 return false;
}

/** 🧱️ Which stamps of one publish pass are held as part of a burst (schema `KeptBurstCase`): a stamp is eligible when some window of `windowSeconds` seconds holds at least `files` stamps and contains it; a burst is a chain of eligible stamps whose neighbours are at most the window apart; it is held unless every file in it is a `reapplied` file. A file whose head this writer authored itself (`own`) counts for the burst but is never held: the rule protects the work of other origins, an own head that is replaced is recorded in the ledger anyway, and a foreign edit on top makes the head foreign again. The stamps are the modification times of the files that were put back to known older content after the apply; their order does not matter.
 * @see ./🧬️schema/🔣️.json `KeptBurstCase` */
export function keptBurstV1(stampsMs:readonly number[],reapplied:readonly boolean[],files:number=KEPT_CLASH_POLICY_V1.burstFiles,windowSeconds:number=KEPT_CLASH_POLICY_V1.burstWindowSeconds,own:readonly boolean[]=[]):boolean[]{
 const order=stampsMs.map((stamp,index)=>({stamp,index})).sort((one,two)=>one.stamp-two.stamp),eligible=new Array<boolean>(stampsMs.length).fill(false),held=new Array<boolean>(stampsMs.length).fill(false);
 for(let start=0;start<order.length;start++){
  let end=start;
  while(end+1<order.length&&order[end+1]!.stamp-order[start]!.stamp<=windowSeconds*1000)end++;
  if(end-start+1>=files)for(let at=start;at<=end;at++)eligible[order[at]!.index]=true;
 }
 let chain:number[]=[];
 const close=():void=>{if(chain.length>0&&!chain.every(index=>reapplied[index]===true))for(const index of chain)held[index]=true;chain=[];};
 for(const {stamp,index} of order){
  if(!eligible[index]){close();continue;}
  if(chain.length>0&&stamp-stampsMs[chain[chain.length-1]!]!>windowSeconds*1000)close();
  chain.push(index);
 }
 close();
 return held.map((flag,index)=>flag&&own[index]!==true);
}

/** 🧱️ The verdict on a put without a base against the committed history of its path (schema `ReplayCase`): `replay` when there is no base, a different head of another origin exists and committed history holds exactly the bytes; `retry` when git failed or ran out of time or the journal that names the head cannot be read (nothing is published, the check is repeated visibly); `publish` otherwise, also without a `.git` folder where the check cannot decide. Only the commits of the checked-out line count. Pure; the Rust twin and the Python oracle play the same vectors.
 * @see ./🧬️schema/🔣️.json `ReplayCase` */
export function replayVerdictV1(base:string|null,head:"foreign"|"other"|"unreadable",git:"known"|"unknown"|"error"|"unchecked"|"no-git"):"publish"|"replay"|"retry"{
 if(base!==null)return "publish";
 if(git==="unchecked")return "retry";
 if(head==="other")return "publish";
 if(head==="unreadable")return git==="unknown"||git==="no-git"?"publish":"retry";
 return git==="known"?"replay":git==="error"?"retry":"publish";
}

/** 🧱️ The verdict on an untracked or kept local file of a path whose head this machine has not applied (schema `KeptEditCase`): `adopt` when the file is the head, `publish` when the head is the own one or the file was written at or after the moment the head's content began, `hold` otherwise (a foreign head and an older file, whatever its age and also a synthetic stamp: nothing is published, the bytes stay on disk and under `lost/`, a conflict is reported). Pure; the Rust twin and the Python oracle play the same vectors.
 * @see ./🧬️schema/🔣️.json `KeptEditCase` */
export function keptEditVerdictV1(headOrigin:string,origin:string,headMs:number,firstSeenMs:number|null,mtimeMs:number,sameContent:boolean,slackSeconds:number,floorMilliseconds:number):"adopt"|"hold"|"publish"{
 if(sameContent)return "adopt";
 if(headOrigin===origin)return "publish";
 return mtimeMs>=floorMilliseconds&&mtimeMs+slackSeconds*1000<Math.min(headMs,firstSeenMs??Infinity)?"hold":"publish";
}

/** 🧱️ Whether a local file was last written before the head of its path was applied here (schema `FileBeforeApplyCase`): its stamp is below the stamp the register row recorded for the head, or the head came from another origin and the file is older than that head. The hlc of an own head proves nothing (the file was written before the publish that minted it), so a restore written right after an own publish, in the racy window of a coarse clock too, is no old file. Pure; the Rust twin and the Python oracle play the same vectors.
 * @see ./🧬️schema/🔣️.json `FileBeforeApplyCase` */
export function fileBeforeApplyV1(headOrigin:string,origin:string,headMs:number,rowMtimeMs:number|null,mtimeMs:number):boolean{
 return rowMtimeMs!==null&&rowMtimeMs>0&&mtimeMs<rowMtimeMs||headOrigin!==origin&&mtimeMs<headMs;
}

/** 🧓 The hlc of the first put of exactly `sha256` in the journal of a path, ever (`null` when it never carried it): the moment the content first appeared in the fleet for this path. Later republishes of the same content, also after other content or a delete in between (X, Y, X again), do not move it, so the stale-base rule and the clash verdict judge a local edit by when its content began, not by the stamp of its newest put. Pure; the Rust twin and the Python oracle play the same vectors.
 * @see ./🧬️schema/🔣️.json `ContentFirstSeenCase` */
export function contentFirstSeenV1(journal:readonly Readonly<{hlc:string;sha256:string|null}>[],sha256:string):string|null{
 let first:string|null=null;
 for(const event of journal)if(event.sha256===sha256&&(first===null||event.hlc<first))first=event.hlc;
 return first;
}

/** 🧳️ The change set policy.
 * @see ./🧬️schema/🔣️.json `SetPolicy` */
export const SET_POLICY_V1=Object.freeze(tiersSchema.definitions.SetPolicy.const);

export type BaseGuardVerdictV1="same"|"apply"|"set-back"|"diverged"|"stale-base"|"local-deleted";

/** 🧭️ What an inbound put does to the local file at its path (schema `IncomingFateCase`): `apply` when the file matches the known state, already holds the incoming bytes or holds the base of the put; `lost-apply` when it holds an older published version; otherwise `merge-or-hold`.
 * @see ./🧬️schema/🔣️.json `IncomingFateCase` */
export function incomingFateV1(differs:boolean,same:boolean,base:boolean,older:boolean):"apply"|"lost-apply"|"merge-or-hold"{
 if(!differs||same||base)return "apply";
 return older?"lost-apply":"merge-or-hold";
}

/** 🕰️ Twin of `content_order`: `newer` when the latest put of the content comes after the folded head, `earlier` when up to the head, `unknown` when no event put it. */
export function contentOrderV1(puts:readonly (readonly [string,string|null])[],headHlc:string,sha256:string):"newer"|"earlier"|"unknown"{
 const latest=puts.filter(([,held])=>held===sha256).map(([hlc])=>hlc).sort().at(-1);
 return latest===undefined?"unknown":latest>headHlc?"newer":"earlier";
}

/** ♻️ Whether a local write of known earlier content is stale (schema `UnprovenRevertCase`): the head differs, the history holds the content, and either the replica has just resumed (a restore or copy written while it was down looks like an edit by any file stamp, so none proves it) or the file is not newer than the register row proves.
 * @see ./🧬️schema/🔣️.json `UnprovenRevertCase` */
export function unprovenRevertIsStaleV1(head:string|null,sha256:string,known:boolean,row:Readonly<{mtimeMs:number;seenMs:number|null}>|null,fileMtimeMs:number,resumed:boolean):boolean{
 if(head===null||head===sha256||!known)return false;
 if(resumed)return true;
 return row===null||row.seenMs===null||fileMtimeMs<=row.seenMs;
}

/** ⏳️ The policy of the self-check of the publish path: the bound a local edit may wait unpublished, the repeat interval of its report and the log the reporter reads.
 * @see ./🧬️schema/🔣️.json `UnpublishedEditPolicy` */
export const UNPUBLISHED_EDIT_POLICY_V1=(tiersSchema as unknown as {definitions:{UnpublishedEditPolicy:{const:{version:1;boundMilliseconds:number;repeatMilliseconds:number;maximumWatched:number;maximumLogBytes:number;logPath:string}}}}).definitions.UnpublishedEditPolicy.const;

/** ⏳️ The verdict on one local file that was not published (schema `UnpublishedEditCase`): `none` when it holds the winner of the manifest or is not newer than it, `watch` while it waited less than `boundMs`, `report` from then on.
 * @see ./🧬️schema/🔣️.json `UnpublishedEditCase` */
export function unpublishedEditVerdictV1(local:string,winner:string|null,winnerMs:number|null,localMtimeMs:number,firstSeenMs:number|null,nowMs:number,boundMs:number):"none"|"watch"|"report"{
 if(local===winner||(winnerMs!==null&&localMtimeMs<=winnerMs))return "none";
 return firstSeenMs!==null&&nowMs-firstSeenMs>=boundMs?"report":"watch";
}

/** 🚦️ The verdict of an external gate on one change set from the text of its record (`null` when there is none; schema `SetGateRecord`, vectors `SetGateCase`): a veto, an unreadable record or one of another shape holds the set, a pass releases it, no record holds it only when `required`.
 * @see ./🧬️schema/🔣️.json `SetGateRecord` */
export function setGateVerdictV1(text:string|null,required:boolean):"pass"|"veto"|"none"{
 if(text===null)return required?"veto":"none";
 try{
  const row=JSON.parse(text) as Record<string,unknown>;
  if(row===null||typeof row!=="object"||row.version!==1||typeof row.id!=="string"||typeof row.reason!=="string"||!Number.isInteger(row.atMs)||Object.keys(row).length!==5)return "veto";
  return row.verdict==="pass"?"pass":"veto";
 }catch{return "veto";}
}

/** 🛡️ The verdict on one inbound put, link or delete against the content on this machine (content ids: sha-256 of the bytes, `null` absent). `relation` is the lineage order of the applied version to the base of the entry. */
export function baseGuardVerdictV1(local:string|null,applied:string|null,base:string|null,incoming:string|null,relation:"same"|"behind"|"ahead",published:boolean,staleTree:boolean):BaseGuardVerdictV1{
 if(local===incoming)return "same";
 if(local===null&&applied===null)return "apply";
 if(local===null)return staleTree?"set-back":"local-deleted";
 if(local===applied)return relation==="ahead"?"stale-base":"apply";
 if(local===base||published)return "apply";
 return staleTree?"set-back":"diverged";
}

export type LineageRelationV1="same"|"behind"|"ahead";

/** 🔗️ The order of the applied version against the base of an inbound entry in the chain of recorded versions of the path, oldest first (schema `LineageRelationCase`). */
export function lineageRelationV1(chain:readonly string[],applied:string|null,base:string|null):LineageRelationV1{
 if(applied===base)return "same";
 if(applied===null||base===null)return "behind";
 const one=chain.indexOf(applied),two=chain.indexOf(base);
 if(one<0)return "behind";
 return two>=0&&one>two?"ahead":"behind";
}

export type SetVerdictV1="release"|"conflict"|"wait"|"escalate"|"abandon"|"veto"|"apply";

/** 🧳️ What a receiver does with the members of one change set (`missing + ready + conflicts + superseded + foreign = size`). */
export function setVerdictV1(row:Readonly<{size:number;missing:number;conflicts:number;superseded:number;foreign:number;ageSeconds:number;hlcAgeSeconds:number;vetoed:boolean}>,policy=SET_POLICY_V1):SetVerdictV1{
 if(row.size-row.superseded-row.foreign<=0||row.hlcAgeSeconds>policy.horizonSeconds)return "release";
 if(row.conflicts>0)return "conflict";
 if(row.missing>0)return row.ageSeconds>=policy.abandonSeconds?"abandon":row.ageSeconds>=policy.waitSeconds?"escalate":"wait";
 return row.vetoed?"veto":"apply";
}

/** 📦️ The publisher's grouping of one quiet window into change sets: members in path order, split at `maxBytes`, a window above `maxMembers` members (a bulk import) unmarked as a whole; `.git/` and `.cache/` paths, files above `maxBytes` and chunks below `minMembers` stay unmarked. */
export function setPlanV1(files:readonly Readonly<{path:string;bytes:number}>[],policy=SET_POLICY_V1):Readonly<{sets:string[][];unmarked:string[]}>{
 const odd:string[]=[],members=files.filter(file=>file.path.startsWith(".git/")||file.path.startsWith(".cache/")||file.bytes>policy.maxBytes?(odd.push(file.path),false):true).sort((left,right)=>left.path<right.path?-1:1);
 if(members.length>policy.maxMembers)return {sets:[],unmarked:files.map(file=>file.path).sort()};
 const chunks:Array<Array<{path:string;bytes:number}>>=[[]];let used=0;
 for(const file of members){
  const last=chunks[chunks.length-1]!;
  if(last.length>0&&(last.length===policy.maxMembers||used+file.bytes>policy.maxBytes)){chunks.push([]);used=0;}
  chunks[chunks.length-1]!.push(file);used+=file.bytes;
 }
 const sets=chunks.filter(chunk=>chunk.length>=policy.minMembers).map(chunk=>chunk.map(file=>file.path));
 return {sets,unmarked:[...odd,...chunks.filter(chunk=>chunk.length<policy.minMembers).flat().map(file=>file.path)].sort()};
}

/** 🗃️ The recent-hash ring of a replica: depth per path, paths in memory, paths persisted and the persist interval.
 * @see ./🧬️schema/🔣️.json */
export const RECENT_HASH_RING_POLICY_V1=tiersSchema.definitions.RecentHashRingPolicy.const;

/** 🗃️ The memo key of the ring in the replica state and the memo key of the snapshot jump time.
 * @see ./🧬️schema/🔣️.json */
export const JUMP_POLICY_V1=tiersSchema.definitions.JumpPolicy.const;

/** 🗃️ Pushes the content a head replaced into the ring of its path: newest last, an immediate repeat is ignored, the oldest entries beyond `depth` are dropped. Pure; the Rust twin reads the same policy. */
export function ringPushV1(ring:readonly string[],replaced:string,depth:number):string[]{
 const next=ring.at(-1)===replaced?[...ring]:[...ring,replaced];
 return next.length>depth?next.slice(next.length-depth):next;
}

/** 🗃️ The verdict on one incoming put against the ring of its path: `hold` when its content is an older content of the path (in the ring), it is not on the head, and its base is absent or an older content too; `apply` otherwise. A base that IS the head is causal proof that the writer had applied the head, so such a put is an edit of its own and never held, whatever its content: the stale tree that adopted a head hash without the content is stopped by its publisher, which writes no base for a register row it never verified. Pure; the Rust twin and the Python oracle play the same vectors.
 * @see ./🧬️schema/🔣️.json */
export function ringVerdictV1(ring:readonly string[],head:string,sha256:string,base:string|null):"apply"|"hold"{
 const older=olderThanHeadV1(ring,head);
 return sha256!==head&&older(sha256)&&(base===null||(base!==head&&older(base)))?"hold":"apply";
}

/** 🧓 The stale-writer guard of the machine: how much older than a put its head must be before a write on a superseded base is no concurrent edit.
 * @see ./🧬️schema/🔣️.json `StaleWriterPolicy` */
export const STALE_WRITER_POLICY_V1=tiersSchema.definitions.StaleWriterPolicy.const;

/** 🧓 The verdict on one put by the base of its writer (schema `StaleWriterCase`): `hold` when the base is an older content of the ring but not the head (the writer never applied the head), the content is not the head and the head is at least `graceSeconds` older than the put (`headAgeSeconds`, hlc against hlc: no concurrent edit); `apply` otherwise. Pure; the Rust twin and the Python oracle play the same vectors.
 * @see ./🧬️schema/🔣️.json `StaleWriterCase` */
export function staleWriterVerdictV1(ring:readonly string[],head:string,sha256:string,base:string|null,headAgeSeconds:number,graceSeconds:number):"apply"|"hold"{
 return sha256!==head&&base!==null&&base!==head&&olderThanHeadV1(ring,head)(base)&&headAgeSeconds>=graceSeconds?"hold":"apply";
}

/** 🕳️ When a publish round asks the journal about the puts it writes without a register row.
 * @see ./🧬️schema/🔣️.json `BlindPutPolicy` */
export const BLIND_PUT_POLICY_V1=tiersSchema.definitions.BlindPutPolicy.const;

/** 🧱️ The verdict on one put by the base it is written on, against the head of its path at publish time (schema `PublishBaseCase`): `old-file` when the bytes are an earlier version of the path and the head is not applied yet, the base is not the head or the file predates the head (the old file, not an edit); `publish` for a path without a live head, the content of the head, and an edit or a deliberate revert on the applied head; otherwise the base is unknown or older than the head: `merge` when the line merge is clean, else `hold` (a recorded conflict, the head stays). Pure; the Rust twin, the Python oracle and a SQLite oracle play the same vectors.
 * @see ./🧬️schema/🔣️.json `PublishBaseCase` */
export function publishBaseVerdictV1(head:string|null,base:string|null,sha256:string,earlier:readonly string[],headApplied:boolean,fileBeforeHead:boolean,merge:"clean"|"conflict"|"unavailable"):"hold"|"merge"|"old-file"|"publish"{
 if(head===null||sha256===head)return "publish";
 if(earlier.includes(sha256)&&(base!==head||!headApplied||fileBeforeHead))return "old-file";
 if(base===head&&headApplied)return "publish";
 return base!==null&&merge==="clean"?"merge":"hold";
}

/** 🕳️ One event of the journal of a path as the blind-put verdict reads it: its hlc, the content of a put (`null` for a delete) and the mode of a put when known. */
export type BlindJournalEventV1=Readonly<{hlc:string;sha256:string|null;executable?:boolean}>;

/** 🕳️ The verdict on one put against the journal of its path, whatever the register and manifest of the machine hold (schema `BlindPutCase`): `adopt` when the newest event of the path is a put of exactly this content and mode (the fleet head already is this: nothing is published and the replica takes the head as its register row), `stale` when it has no base, the newest event is a put of other content and an older event carried exactly these bytes (leftovers of a replica without register republished over newer work: nothing is published, the head stays), else `publish`. Pure; the Rust twin and the Python oracle play the same vectors.
 * @see ./🧬️schema/🔣️.json `BlindPutCase` */
export function blindPutVerdictV1(journal:readonly BlindJournalEventV1[],sha256:string,base:string|null,executable:boolean|null):"adopt"|"publish"|"stale"{
 let newest:BlindJournalEventV1|undefined;
 for(const event of journal)if(newest===undefined||event.hlc>newest.hlc)newest=event;
 if(newest===undefined||newest.sha256===null)return "publish";
 if(newest.sha256===sha256)return executable===null||newest.executable===undefined||newest.executable===executable?"adopt":"publish";
 return base===null&&journal.some(event=>event.hlc<newest.hlc&&event.sha256===sha256)?"stale":"publish";
}

/** 🧬️ The committed-ancestry guard of a replica: whether it is `enabled`, how many commits of a path it scans (`maxCommits`), how many paths it caches (`paths`) and the refs naming the archivist line, the first that resolves wins (`refs`).
 * @see ./🧬️schema/🔣️.json `AncestryPolicy` */
export const ANCESTRY_POLICY_V1=tiersSchema.definitions.AncestryPolicy.const;

/** 🧬️ The shape of `ANCESTRY_POLICY_V1`. */
export type AncestryPolicyV1=Readonly<{enabled:boolean;maxCommits:number;paths:number;refs:readonly string[]}>;

/** 🧬️ The committed history of the paths of a worktree, behind any version control: `blobsOf` maps every git blob id the path held in the scanned commits of the archivist line to the newest commit that held it (empty without history). It is asked lazily and answers from a cache until the line moves.
 * @see ../🌿️git/🟦️.ts `gitPathAncestryV1` */
export type PathAncestryV1=Readonly<{blobsOf(path:string,signal?:AbortSignal):Promise<ReadonlyMap<string,string>>}>;

/** 🧬️ The git blob id of `bytes`: SHA-1 over `blob <byte length>`, a NUL byte and the bytes, as `git hash-object` names it.
 * @see ./🧬️schema/🔣️.json `GitBlobCase` */
export function gitBlobIdV1(bytes:Uint8Array):string{return createHash("sha1").update(`blob ${bytes.byteLength}\0`).update(bytes).digest("hex");}

/** 🧬️ The git blob id of the file at `file`, read once in chunks (`gitBlobIdV1`), or `null` when the file is gone.
 * @see ./🧬️schema/🔣️.json `GitBlobCase` */
export async function gitBlobIdOfFileV1(file:string,signal?:AbortSignal):Promise<string|null>{
 let handle;
 try{handle=await open(file,"r");}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}
 try{
  const size=(await handle.stat()).size,hash=createHash("sha1").update(`blob ${size}\0`),chunk=Buffer.allocUnsafe(1<<20);
  for(let at=0;at<size;){
   signal?.throwIfAborted();
   const {bytesRead}=await handle.read(chunk,0,Math.min(chunk.length,size-at),at);
   if(bytesRead===0)return null;
   hash.update(chunk.subarray(0,bytesRead));at+=bytesRead;
  }
  return hash.digest("hex");
 }finally{await handle.close();}
}

/** 🧬️ The verdict on one incoming put against the committed history of its path: `hold` when its content is not the `head` the replica holds, its `base` (as far as the replica traces it) is not the head either, its git `blob` is one the path held in a commit of the archivist line (`ancestors`) and no explicit user restore (`reassert`) vouches for it: a peer whose tree is weeks behind republishing committed work it never saw. `apply` otherwise. Pure; the Rust twin and the Python oracle read the same vectors.
 * @see ./🧬️schema/🔣️.json `AncestryCase` */
export function ancestorPutVerdictV1(head:string,sha256:string,base:string|null,blob:string,ancestors:Pick<ReadonlySet<string>,"has">,reassert:boolean):"apply"|"hold"{
 return sha256!==head&&base!==head&&!reassert&&ancestors.has(blob)?"hold":"apply";
}

/** 🪦️ The verdict on one incoming put against a head that is a delete: `hold` when its content is one the path held before (`past`), it names no base (a blind put of a tree that never saw the delete) and neither the author of the delete nor an explicit `reassert` marker vouches for it. A put of new content, or one derived from a base, applies on top of the delete as before; the content of a held put stays in the store.
 * @see ../🔁️replica/🧪️tests/🪦️deleted-put.ts */
export function deletedPutVerdictV1(past:boolean,blind:boolean,authoredDelete:boolean,reassert:boolean):"apply"|"hold"{
 return past&&blind&&!authoredDelete&&!reassert?"hold":"apply";
}

const olderThanHeadV1=(ring:readonly string[],head:string):((content:string)=>boolean)=>{
 const known=ring.indexOf(head),limit=known>=0?known:ring.length;
 return content=>{const at=ring.indexOf(content);return at>=0&&at<limit;};
};

/** 🕳️ What to do with a manifest path that is absent locally and was never in the local state: `ignore` (its head is a delete or a link: never auto-published, never guessed), `held` (the head comes from an origin the publish gate holds: neutral for trust and already counted in the publish-held finding), `materialise` (an applicable put whose blob is present: queue it through the normal apply path) or `finding` (an applicable put whose blob is missing: a named finding). Deletes of unknown state are never published.
 * @see ./🧬️schema/🔣️.json `AbsentHeadCase` */
export function absentHeadVerdictV1(operation:"put"|"delete"|"link",admitted:boolean,blobPresent:boolean):"ignore"|"held"|"materialise"|"finding"{
 if(operation!=="put")return "ignore";
 if(!admitted)return "held";
 return blobPresent?"materialise":"finding";
}

/** 🩹️ The bounds of the re-judge of a stranded path (`RejudgePolicy`).
 * @see ./🧬️schema/🔣️.json */
export const REJUDGE_POLICY_V1=tiersSchema.definitions.RejudgePolicy.const;

/** 🩹️ What the re-judge of a stranded path decides: keep the head, wait for the want, adopt the entry of the hlc, or give the path up as lost. */
export type RejudgedV1=Readonly<{verdict:"keep"|"wait"|"lost"}|{verdict:"adopt";hlc:string}>;

/** 🩹️ The verdict on a path whose head blob may be unobtainable (schema `RejudgeCase`): the head is kept while its blob is in the store, awaited while its want is younger than `REJUDGE_POLICY_V1.waitMilliseconds`, and then replaced by the newest candidate that is later than the head and has its blob; no such candidate leaves the path lost.
 * @see ./🧬️schema/🔣️.json */
export function rejudgeVerdictV1(headHlc:string,headPresent:boolean,waitedMs:number,candidates:readonly Readonly<{hlc:string;present:boolean}>[]):RejudgedV1{
 if(headPresent)return {verdict:"keep"};
 if(waitedMs<REJUDGE_POLICY_V1.waitMilliseconds)return {verdict:"wait"};
 let best:string|undefined;
 for(const candidate of candidates)if(candidate.present&&candidate.hlc>headHlc&&(best===undefined||candidate.hlc>best))best=candidate.hlc;
 return best===undefined?{verdict:"lost"}:{verdict:"adopt",hlc:best};
}

/** 🔓️ The verdict on one put of an origin held by the publish gate (the origin attests a level below the floor): `release` only when the path is new to the replica or the put was written on the head itself (`base` equals the head) or continues an own line that contains the head (`chain`: the head and `base` are both contents the same origin put on the path before, so a held put never blocks all later edits of the same file and nothing of another writer is overwritten) with content that is neither the head nor an older version; everything else stays held (an old build rewriting a whole file on an unknown, absent or older base clobbered newer content and unpublished local edits, on 12/11 at 03:45 and 04:32) and applied as a normal conflict-aware put; the deletes of such an origin are never asked (they stay held). Pure; the Rust twin and the Python oracle read the same vectors.
 * @see ./🧬️schema/🔣️.json */
export function heldReleaseVerdictV1(ring:readonly string[],head:string|null,sha256:string,base:string|null,chain:boolean=false):"release"|"hold"{
 if(head===null)return "release";
 return (base===head||chain&&base!==null)&&sha256!==head&&!olderThanHeadV1(ring,head)(sha256)?"release":"hold";
}

/** 🔓️ One event of a batch the publish gate holds, as the fold of a whole store judges it (schema `HeldBatchCase`). */
export type HeldBatchEventV1=Readonly<{path:string;operation:"put"|"delete"|"link";sha256?:string|null;base?:string|null}>;

/** 🔓️ The verdict on one batch of events of a held origin when no replica judges it (the compaction snapshot): per event `true` when it is released, each put judged by `heldReleaseVerdictV1` (no ring, no chain) against the head of its path as the batch left it, the put it released last on that path, else `headOf` before the batch; a delete, a link, a Git object, a path below the shared cache and a put that stays held never move the head. Judging every put against the head before the batch held the second of two consecutive edits of a file and left the snapshot on the older bytes. Pure; the Rust twin and the Python oracle read the same vectors.
 * @see ./🧬️schema/🔣️.json `HeldBatchCase` */
export function heldBatchReleasedV1(headOf:(path:string)=>string|null,events:readonly HeldBatchEventV1[]):boolean[]{
 const running=new Map<string,string>();
 return events.map(event=>{
  if(event.operation!=="put"||event.sha256===undefined||event.sha256===null||event.path.startsWith(".git/")||event.path===".cache/f"||event.path.startsWith(".cache/f/"))return false;
  const head=running.get(event.path)??headOf(event.path);
  if(heldReleaseVerdictV1([],head,event.sha256,event.base??null)!=="release")return false;
  running.set(event.path,event.sha256);
  return true;
 });
}

/** 🧳️ The sender rule after a snapshot jump: a file written before the jump (`mtimeMs` < `jumpMs`) is a leftover of the old tree and never published; `publish` for any later write or without a jump. Pure; the Rust twin and the Python oracle read the same vectors.
 * @see ./🧬️schema/🔣️.json */
export function jumpPublishVerdictV1(jumpMs:number|null,mtimeMs:number):"publish"|"leftover"{
 return jumpMs!==null&&mtimeMs<jumpMs?"leftover":"publish";
}

/** 🧓 The verdict of the quarantine on one live put: `stale` only when all of these hold: it leaves content that differs from its predecessor, that content is an older version of the path (an event in `earlier`, oldest first, or the Git HEAD `headSha256`, which counts as the oldest) that appeared before the first appearance of the predecessor (the journal order, also when the predecessor is the Git HEAD itself: committed work is the newest, not the oldest; a put of content never seen, or of content that appeared after the predecessor, is new or newer work and never stale), and the put was written on top of the predecessor or of another older version of the path (`base` equals the predecessor or is itself an older known version: a writer that republished a stale tree) or on no base at all (a blind put: a writer without a register row cannot know what it replaces, and a deliberate revert always names the head as its base); a put on an unknown base is an edit of its own; `keep` otherwise. Pure; the Rust twin and the Python oracle read the same vectors.
 * @see ./🧬️schema/🔣️.json */
export function staleContentVerdictV1(earlier:readonly string[],predecessor:string,sha256:string,headSha256:string|null,base:string|null):"keep"|"stale"{
 const rank=(content:string):number|null=>headSha256===content?-1:earlier.indexOf(content)>=0?earlier.indexOf(content):null,put=rank(sha256),live=earlier.indexOf(predecessor)>=0?earlier.indexOf(predecessor):earlier.length,written=base===null?null:rank(base);
 return sha256!==predecessor&&put!==null&&put<live&&(base===null||base===predecessor||written!==null&&written<live)?"stale":"keep";
}

/** 🧭️ The receive-only restart of a worker whose tree is stale by days: the marker file the boot stage writes (`mode` `rebaseline` of a directed restart).
 * @see ./🧬️schema/🔣️.json `RebaselinePolicy` */
export const REBASELINE_POLICY_V1=tiersSchema.definitions.RebaselinePolicy.const;

/** 🧭️ The verdict on one local file (or a local delete) while the rebaseline marker exists: `publish` without the marker and for a file equal to its head; `hold` (publish nothing, retry) until the replica caught up with every origin; `restore` for a file that differs from a put or delete head (keep it under `lost/`, apply the head) for a delete of a path whose head is a put and for a file of a path the mesh never saw (kept under `lost/`, removed). Pure; the Rust twin and the Python oracle read the same vectors.
 * @see ./🧬️schema/🔣️.json `RebaselineCase` */
export function rebaselineVerdictV1(active:boolean,caughtUp:boolean,head:"none"|"put"|"delete",same:boolean):"publish"|"hold"|"restore"{
 if(!active)return "publish";
 if(!caughtUp)return "hold";
 return same?"publish":"restore";
}

/** ✏️ The verdict on one local file of a receive-only restart: `kept` for content never published that is newer than the fleet head or has none, and for an edit made on top of what was applied (written at or after the marker `markerAtMs`, or more than a millisecond after the applied row was stamped while that row is still the fleet head `headHlc`: a fast-forward), else `set-back` (its bytes go under `lost/`, the head is applied).
 * @see ./🧬️schema/🔣️.json `RebaselineEditCase` */
export function rebaselineEditVerdictV1(markerAtMs:number|null,mtimeMs:number,applied:Readonly<{hlc:string;mtimeMs:number}>|null,headHlc:string|null,published:boolean):"kept"|"set-back"{
 if(!published&&(headHlc===null||Math.floor(mtimeMs)>Number(headHlc.split("-")[0])))return "kept";
 const ahead=applied!==null&&applied.mtimeMs>0&&applied.hlc===headHlc&&mtimeMs>applied.mtimeMs+1;
 return ahead||markerAtMs!==null&&mtimeMs>=markerAtMs?"kept":"set-back";
}

/** 🔁️ Whether a replica resyncs receive-only before its first publish after its own retirement was lifted: the own record exists, is lifted (with or without probation) and is later than the record the replica last resynced for (`done`), so the resync runs once per lift. An empty inbound queue never proves that the tree equals the mesh. Pure; the Rust twin and the Python oracle read the same vectors.
 * @see ./🧬️schema/🔣️.json `LiftResyncCase` */
export function liftResyncVerdictV1(record:Readonly<{hlc:string;retired:boolean}>|null,done:string|null):"none"|"resync"{
 return record!==null&&!record.retired&&(done===null||record.hlc>done)?"resync":"none";
}

/** 🔭️ The declared bounds of the rolling drift audit of an idle replica: rows, bytes and milliseconds per turn, the cadence of a full cycle and the quiet time of a file before its difference counts as drift.
 * @see ./🧬️schema/🔣️.json `DriftAuditPolicy` */
export const DRIFT_AUDIT_POLICY_V1=tiersSchema.definitions.DriftAuditPolicy.const;

/** 🔭️ The verdict on one register row the drift audit looked at: `match` for bytes equal to the head, `pending` for a local edit on its way, `held` for a replica that cannot publish, `recent` for a file written less than `quietSeconds` ago, else `drift` (the head is applied, the local bytes are kept under `lost/`). Pure; the Rust twin and the Python oracle read the same vectors.
 * @see ./🧬️schema/🔣️.json `DriftAuditCase` */
export function driftAuditVerdictV1(same:boolean,pending:boolean,held:boolean,ageSeconds:number,quietSeconds:number):"match"|"pending"|"held"|"recent"|"drift"{
 if(same)return "match";
 if(pending)return "pending";
 if(held)return "held";
 return ageSeconds<quietSeconds?"recent":"drift";
}

/** 🔭️ Whether the drift audit looks at a slice now: while a cycle runs, when none was started, or once `cycleSeconds` passed since the last start. Pure; the Rust twin and the Python oracle read the same vectors.
 * @see ./🧬️schema/🔣️.json `DriftAuditDueCase` */
export function driftAuditDueV1(startedMs:number|null,running:boolean,nowMs:number,cycleSeconds:number):"run"|"wait"{
 return running||startedMs===null||nowMs>=startedMs+cycleSeconds*1000?"run":"wait";
}

/** 🔭️ Whether a busy turn of the daemon still looks at a drift audit slice (schema `DriftAuditStarveCase`): `run` when none ran yet in this process or `starveSeconds` passed since the last, else `wait`. Pure; the Rust twin and the Python oracle read the same vectors.
 * @see ./🧬️schema/🔣️.json `DriftAuditStarveCase` */
export function driftAuditStarvedV1(lastMs:number|null,nowMs:number,starveSeconds:number):"run"|"wait"{
 return lastMs===null||nowMs>=lastMs+starveSeconds*1000?"run":"wait";
}

/** 🪝️ Whether a replica adopts a put its stale-writer guard holds as the head of its path: `release` while it runs receive-only to take the fleet head or once the put is `releaseSeconds` old, else `keep`. Pure; the Rust twin and the Python oracle read the same vectors.
 * @see ./🧬️schema/🔣️.json `StaleHoldReleaseCase` */
export function staleHoldReleaseVerdictV1(ageSeconds:number,rebaselining:boolean,releaseSeconds:number):"release"|"keep"{
 return rebaselining||ageSeconds>=releaseSeconds?"release":"keep";
}

/** 🧮️ The register-lag guard of a replica (`RegisterLagPolicy`).
 * @see ./🧬️schema/🔣️.json `RegisterLagPolicy` */
export const REGISTER_LAG_POLICY_V1=tiersSchema.definitions.RegisterLagPolicy.const;

/** 🧮️ Whether the applied register lags behind the fleet head it folded: from `minimumTracked` live head entries on, a register below `survivorBasisPoints` of them while the apply queue holds at most `queueBasisPoints` of them. Neither the attested `files` of another worker nor the disk is asked, so it holds for every worker whatever its role. Pure; the Rust twin and the Python oracle read the same vectors.
 * @see ./🧬️schema/🔣️.json `RegisterLagCase` */
export function registerLagVerdictV1(manifestLive:number,files:number,queue:number):"ok"|"lagging"{
 const policy=REGISTER_LAG_POLICY_V1;
 if(manifestLive<policy.minimumTracked||queue*10000>manifestLive*policy.queueBasisPoints)return "ok";
 return files*10000<manifestLive*policy.survivorBasisPoints?"lagging":"ok";
}

/** 🚪️ The ground a replica needs to publish anything (`PublishGroundPolicy`).
 * @see ./🧬️schema/🔣️.json `PublishGroundPolicy` */
export const PUBLISH_GROUND_POLICY_V1=tiersSchema.definitions.PublishGroundPolicy.const;

export type PublishGroundReasonV1="ok"|"unsealed"|"basis"|"register";

/** 🚪️ The reason a replica publishes or does not: `unsealed` when the running native binary is no sealed one of the store, `basis` when the manifest is not proven by the journals, `register` when the live register holds less than `survivorBasisPoints` of the rows the manifest expects (`manifestRows + missing - extra`, the manifest corrected by `manifestJudged`), else `ok`; only `ok` publishes. Pure; the Rust twin and the Python oracle read the same vectors.
 * @see ./🧬️schema/🔣️.json `PublishGroundCase` */
export function publishGroundVerdictV1(sealed:boolean,basis:"none"|"save"|"journal",manifestRows:number,missing:number,extra:number,files:number):PublishGroundReasonV1{
 const policy=PUBLISH_GROUND_POLICY_V1,expected=Math.max(0,manifestRows+missing-extra);
 if(!sealed)return "unsealed";
 if(basis!=="journal")return "basis";
 if(expected<policy.minimumTracked)return "ok";
 return files*10000<expected*policy.survivorBasisPoints?"register":"ok";
}

/** 🚪️ The minimum-publisher-code gate of the fleet: the floor of the publish level an origin must attest for its events to be applied, the level this code attests and how often an attestation is read.
 * @see ./🧬️schema/🔣️.json */
export const PUBLISH_FLOOR_POLICY_V1=tiersSchema.definitions.PublishFloorPolicy.const;

/** 🚪️ What the store says of the publish level of one origin: its attestation cannot be read, does not exist, or carries `publishCode` (null when the field is absent: an old build). */
export type PublishObservationV1=Readonly<{state:"unreadable"}|{state:"missing"}|{state:"attested";level?:number|null}>;
export type PublishGateVerdictV1=Readonly<{admit:boolean;reason:"ok"|"unreadable"|"below"|"missing"}>;

/** 🚷️ What the store says of the retirement of one origin: the hlc of its record and whether the record is in force. */
export type RetirementObservationV1=Readonly<{hlc:string;retired:boolean}>;
export type RetiredPutVerdictV1=Readonly<{admit:boolean;reason:"ok"|"retired"|"new-path"}>;

/** 🚷️ The verdict on one put of an origin against its retirement record: refused (reason `retired`) when the record is in force and the hlc of the put is later than the hlc of the record (a retired origin publishes nothing, so such a put is the stale tree of an old build), admitted otherwise. A put on a path that had no head and no tombstone at its hlc (`pathHadHead` false) is a first put and admitted (reason `new-path`). A refused put never enters the fold, so it can neither become the head nor wedge the path: the head stays what it was.
 * @see ./🧬️schema/🔣️.json */
export function retiredPutVerdictV1(retirement:RetirementObservationV1|null|undefined,hlc:string,pathHadHead:boolean):RetiredPutVerdictV1{
 if(retirement==null||!retirement.retired||hlc<=retirement.hlc)return {admit:true,reason:"ok"};
 return pathHadHead?{admit:false,reason:"retired"}:{admit:true,reason:"new-path"};
}

/** ♻️ When the fleet lifts a retirement by itself and how long a lifted origin is on probation (`RetirementPolicy`).
 * @see ./🧬️schema/🔣️.json */
export const RETIREMENT_POLICY_V1=tiersSchema.definitions.RetirementPolicy.const;

/** 🛂️ What the store says of a retirement record that matters to a put: its hlc, whether it is in force and, for a lifted one, until when the origin is on probation (`probationUntilMs`, absent for none). */
export type ProbationObservationV1=Readonly<{hlc:string;retired:boolean;probationUntilMs?:number|null}>;
export type ProbationPutVerdictV1=Readonly<{admit:boolean;reason:"ok"|"probation"}>;

/** 🛂️ The verdict on one put or delete of an origin against a lifted retirement with a probation: refused (reason `probation`) while the probation lasts when the event is later than the record, the path has a head put (`head`, the sha256 of its content, null for none or a delete) and the event is neither identical to it (`sha256`, null for a delete) nor its fast-forward (`base` is the head: an ordinary edit of an origin that is in step; or `baseHeld`: the base is the content of a held proven fast-forward put, `heldFastForwardV1`); a stale base, a blind overwrite and a regressive put are refused, every other event is admitted. The receiver that refuses one re-retires the origin (the guard that lifting a retirement is safe).
 * @see ./🧬️schema/🔣️.json */
export function probationPutVerdictV1(retirement:ProbationObservationV1|null|undefined,nowMs:number,hlc:string,head:string|null,sha256:string|null,base:string|null,baseHeld:boolean,guarded=false):ProbationPutVerdictV1{
 const until=retirement?.probationUntilMs??null;
 if(retirement==null||retirement.retired||until===null||nowMs>=until||hlc<=retirement.hlc||head===null||head===sha256||head===base||baseHeld||guarded&&base!==null)return {admit:true,reason:"ok"};
 return {admit:false,reason:"probation"};
}

export type HeldPutVerdictV1="settled"|"reassert";

/** 🧾️ The reassert limit per publish turn (`HeldPutPolicy`).
 * @see ./🧬️schema/🔣️.json */
export const HELD_REASSERT_PER_TURN_V1=256;

/** 🧾️ What a replica does with one held put or delete (`heldSha256` null) of the ledger: `settled` when the path has no head, the head is not older than the put or the head content is the held content; else `reassert`: the holder publishes its head again over the held put, so no machine and no journal reads a held put as the head. Twin of `held_put_verdict`.
 * @see ./🧬️schema/🔣️.json `HeldPutPolicy` `HeldPutCase` */
export function heldPutVerdictV1(heldHlc:string,heldSha256:string|null,head:Readonly<{hlc:string;sha256:string}>|null):HeldPutVerdictV1{
 return head!==null&&head.hlc<heldHlc&&head.sha256!==heldSha256?"reassert":"settled";
}

/** 🧾️ Whether a held put was a proven fast-forward of the head when the receiver held it: its `base` equals the head at that time. Twin of `held_fast_forward`.
 * @see ./🧬️schema/🔣️.json `HeldPutPolicy` */
export function heldFastForwardV1(base:string|null,headAtHold:string|null):boolean{return base!==null&&base===headAtHold;}

export type RetirementWatchReasonV1="ok"|"not-retired"|"no-auto-lift"|"cooldown"|"no-attestation"|"attest-age"|"publish-code"|"incoming"|"sync"|"files-off-head"|"daemon"|"catching-up";
export type RetirementWatchVerdictV1=Readonly<{expect:"lift"|"keep";reason:RetirementWatchReasonV1}>;
/** 🔎️ What an origin attests for its lift: when, its inbound queue, publish level, register, file count, daemon digest and activity stage. */
export type LiftEvidenceV1=Readonly<{wallMs:number;incoming:number|null;publishCode:number|null;sync:boolean|null;expected:number|null;daemonDigest:string|null;stage:string|null}>;
/** 🎯️ The head an attestation is held against: its file count and the digest of the daemon it runs. */
export type LiftHeadV1=Readonly<{expected:number|null;daemonDigest:string|null}>;
/** 🗣️ The text of every reason of the lift verdict in both languages. @see ./🧬️schema/🔣️.json `LiftReasonTexts` */
export const LIFT_REASON_TEXTS_V1=tiersSchema.definitions.LiftReasonTexts.const as Readonly<Record<RetirementWatchReasonV1,Readonly<{en:string;de:string}>>>;

/** ♻️ The verdict on the attestation of one origin, the same for the watch and for a lift by hand: lift when the origin attests (not older than `attestationFreshBeats` beats) the publish level of the floor or more, at most `incomingAtMost` inbound paths, a complete register, a file count within `filesOffHeadPercent` percent of the head, the daemon digest of the head and no catch-up stage (`catchUpStages`); else keep, with the first reason that holds. A count, digest or stage that is not attested never lifts.
 * @see ./🧬️schema/🔣️.json `RetirementWatchCase` */
export function liftVerdictV1(attestation:LiftEvidenceV1|null,head:LiftHeadV1,nowMs:number):RetirementWatchVerdictV1{
 const policy=RETIREMENT_POLICY_V1,keep=(reason:RetirementWatchReasonV1):RetirementWatchVerdictV1=>({expect:"keep",reason});
 if(attestation===null)return keep("no-attestation");
 if(nowMs-attestation.wallMs>policy.attestationBeatMilliseconds*policy.attestationFreshBeats)return keep("attest-age");
 if(attestation.publishCode===null||attestation.publishCode<PUBLISH_FLOOR_POLICY_V1.minimumPublishCode)return keep("publish-code");
 if(attestation.incoming===null||attestation.incoming>policy.incomingAtMost)return keep("incoming");
 if(attestation.sync!==true)return keep("sync");
 if(attestation.expected===null||head.expected===null||Math.abs(attestation.expected-head.expected)*100>head.expected*policy.filesOffHeadPercent)return keep("files-off-head");
 if(attestation.daemonDigest===null||attestation.daemonDigest!==head.daemonDigest)return keep("daemon");
 if(attestation.stage===null||policy.catchUpStages.includes(attestation.stage))return keep("catching-up");
 return {expect:"lift",reason:"ok"};
}

/** ♻️ The verdict of the retirement watch on one record: keep unless the record is in force with `autoLift` (or, as a strike of a probation breach, with `breach`) and has been in force for `minimumRetiredMilliseconds` (`struckMinimumRetiredMilliseconds` for a strike), then the verdict on the attestation (`liftVerdictV1`). A daemon that drained its queue lifts the records that ask for it.
 * @see ./🧬️schema/🔣️.json */
export function retirementWatchVerdictV1(record:Readonly<{retired:boolean;autoLift:boolean;wallMs:number;breach?:boolean}>,attestation:LiftEvidenceV1|null,head:LiftHeadV1,nowMs:number):RetirementWatchVerdictV1{
 if(!record.retired)return {expect:"keep",reason:"not-retired"};
 if(!record.autoLift&&record.breach!==true)return {expect:"keep",reason:"no-auto-lift"};
 if(nowMs-record.wallMs<(record.autoLift?RETIREMENT_POLICY_V1.minimumRetiredMilliseconds:RETIREMENT_POLICY_V1.struckMinimumRetiredMilliseconds))return {expect:"keep",reason:"cooldown"};
 return liftVerdictV1(attestation,head,nowMs);
}

export type BreachAuthorityVerdictV1=Readonly<{authority:boolean;reason:"ok"|"retired"|"unsynced"}>;

/** 🚨️ Whether a receiver may retire an origin again for a put on probation: not while it is retired itself and not while its own register is incomplete (it then judges against a head it does not have yet); it still refuses the put locally. Twin of `breach_authority_verdict`.
 * @see ./🧬️schema/🔣️.json `BreachAuthorityCase` */
export function breachAuthorityVerdictV1(retired:boolean,syncComplete:boolean):BreachAuthorityVerdictV1{
 return retired?{authority:false,reason:"retired"}:!syncComplete?{authority:false,reason:"unsynced"}:{authority:true,reason:"ok"};
}

export type NewPathPutVerdictV1=Readonly<{publish:boolean;reason:"ok"|"new-path"|"held"}>;

/** 🌱️ Whether a sender that is held back (retired, or lagging behind the store) publishes one put: only when the path has no head and no tombstone it knows of, because the first put of a path cannot overwrite anything and so cannot be stale; every other put of a held sender is a modification and stays held. A sender that is not held publishes as always. The receivers admit the same puts of a retired origin (`retiredPutVerdictV1`, reason `new-path`).
 * @see ./🧬️schema/🔣️.json */
export function newPathPutVerdictV1(held:boolean,head:boolean,tombstone:boolean):NewPathPutVerdictV1{
 if(!held)return {publish:true,reason:"ok"};
 return head||tombstone?{publish:false,reason:"held"}:{publish:true,reason:"new-path"};
}

/** 🧯️ Whether this daemon runs code the boot stage chose because the worktree code did not start (`last-good`, `snapshot` or `store`). */
export const fallbackCodeV1=(environment:Readonly<Record<string,string|undefined>>=process.env):boolean=>["last-good","snapshot","store"].includes(environment.SEMIO_FLEET_BOOT_SOURCE??"");

/** 🚪️ The verdict on the events of one origin: a missing attestation holds nothing, an unreadable one keeps the verdict it had (`wasHeld`: an origin held a moment ago stays held while its attestation cannot be read, a hiccup never lets a flood of old-build events through), an attestation without `publishCode` is level 0, and a level below the floor is held; while the daemon runs fallback code (`fallback`: the boot stage did not start the worktree code) a missing attestation is held as well, so a code without the guards never applies a batch of an origin that attests nothing. Pure; the Rust twin and the Python oracle read the same vectors.
 * @see ./🧬️schema/🔣️.json */
export function publishGateVerdictV1(observation:PublishObservationV1,floor:number,wasHeld:boolean=false,fallback:boolean=false):PublishGateVerdictV1{
 if(observation.state==="unreadable")return {admit:!wasHeld,reason:"unreadable"};
 if(observation.state==="missing")return {admit:!fallback,reason:"missing"};
 if((observation.level??0)>=floor)return {admit:true,reason:"ok"};
 return {admit:false,reason:"below"};
}

/** 🧳️ The record of a set one publisher appends in more than one batch (schema `OpenSetRecord`). */
export type OpenSetV1=Readonly<{version:1;id:string;complete:boolean;count:number;members:readonly string[];planned:readonly string[]}>;

/** 🧳️ Twin of `open_set_record`: the record after `events` `[hlc, path]` are added, `undefined` while nothing has to stay open. */
export function openSetRecordV1(open:OpenSetV1|undefined,events:readonly (readonly [string,string])[],waiting:readonly string[],held:readonly string[],differs:(path:string)=>boolean):OpenSetV1|undefined{
 const kept=open?.complete===false?open:undefined;
 if(kept===undefined&&(waiting.length===0||events.length===0))return undefined;
 const id=kept?.id??events[0]?.[0];
 if(id===undefined)return undefined;
 const members=[...(kept?.members??[]),...events.map(event=>event[0])],published=new Set(events.map(event=>event[1])),refused=new Set(held);
 const planned=new Set([...(kept?.planned??[]).filter(path=>!refused.has(path)&&!published.has(path)&&differs(path)),...waiting]);
 return {version:1,id,complete:false,count:members.length,members,planned:[...planned].sort()};
}

/** 🧳️ Twin of `open_set_held`: the queued `[path, hlc]` rows a peer holds back for one record. */
export function openSetHeldV1(record:OpenSetV1,released:number,queued:readonly (readonly [string,string])[]):string[]{
 if(record.complete!==false)return [];
 const members=new Set(record.members.slice(released));
 return queued.filter(row=>members.has(row[1])).map(row=>row[0]);
}

/** 🪦️ Twin of `deleted_path_put_verdict`: what a put without a base does over a path another origin deleted, from what the history of the path says about its bytes. */
export function deletedPathPutVerdictV1(git:"known"|"unknown"|"error"|"no-git"):"stale"|"hold"|"publish"{return git==="known"?"stale":git==="error"?"hold":"publish";}

/** ✂️ How many distinct lines the head gained over its base that an incoming content no longer has; lines are compared trimmed, shorter than four characters do not count.
 * @see ./🧪️tests/🧫️fixtures/✂️dropped-lines.json */
export function droppedLinesV1(base:string,head:string,incoming:string):number{
 const lines=(text:string)=>new Set(text.split("\n").map(line=>line.trim()).filter(line=>line.length>3)),before=lines(base),after=lines(incoming);
 return [...lines(head)].filter(line=>!before.has(line)&&!after.has(line)).length;
}
