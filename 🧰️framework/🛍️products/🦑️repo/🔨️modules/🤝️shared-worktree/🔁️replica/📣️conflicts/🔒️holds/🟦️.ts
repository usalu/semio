import {appendFileSync,existsSync,linkSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";

/** 🔒️ Why an inbound put was refused and the local file kept (schema `BaseGuardCase` verdicts, `set`: a member of a change set that was held, and `change-group`: the own file of an unfinished change group is not published yet; no conflict). */
export type ConflictReasonV1="diverged"|"stale-base"|"local-deleted"|"set"|"dropped-lines"|"change-group";

/** ⚖️ How a conflict is resolved: keep the local file (it publishes on top of the incoming head), take the incoming content (the local bytes go to `lost/`), or merge the two over the applied version. */
export type ConflictChoiceV1="keep-local"|"take-theirs"|"merge";

/** 🧾️ One event of the local conflict log `.cache/f/conflicts/events.jsonl`: `conflict-detected` (the incoming put `hlc`/`sha256` on `base` was not applied, the local file was left alone) or `conflict-resolved` (with the choice). The set of open conflicts is the fold of the log. */
export type ConflictEventV1=Readonly<{event:"conflict-detected"|"conflict-resolved";path:string;hlc:string;sha256:string;base:string|null;local:string|null;reason:ConflictReasonV1;held:boolean;lost?:string;choice?:ConflictChoiceV1;atMs:number}>;

const logOf=(worktree:string):string=>join(worktree,".cache","f","conflicts","events.jsonl");
const commandsOf=(worktree:string):string=>join(worktree,".cache","f","conflicts","resolve");
const cache=new Map<string,{mtimeMs:number;size:number;open:Map<string,ConflictEventV1>}>();

/** ➕️ Appends one event to the log. */
export function appendConflictEventV1(worktree:string,row:ConflictEventV1):void{
 const file=logOf(worktree);mkdirSync(dirname(file),{recursive:true});appendFileSync(file,`${JSON.stringify(row)}\n`);cache.delete(worktree);
}

/** ➕️ Appends several events in one write, so a reader sees all of them or none. The write starts on a line of its own, so it never merges with the piece of a row another writer is still writing. */
export function appendConflictEventsV1(worktree:string,rows:readonly ConflictEventV1[]):void{
 const file=logOf(worktree);mkdirSync(dirname(file),{recursive:true});
 appendFileSync(file,`\n${rows.map(row=>JSON.stringify(row)).join("\n")}\n`);cache.delete(worktree);
}

/** 🧾️ The row of one line, `undefined` for anything else: a piece of a torn row can be valid JSON on its own (a number, a quoted hash). */
function rowOfV1(line:string):ConflictEventV1|undefined{
 if(!line.startsWith("{"))return undefined;
 try{const row=JSON.parse(line) as ConflictEventV1;return typeof row.event==="string"&&typeof row.path==="string"&&typeof row.hlc==="string"?row:undefined;}catch{return undefined;}
}

/** 🧵️ Restores rows that another writer's append tore apart. The daemon writes one row in several calls, so a foreign append can land inside it; the pieces stay in the log as lines that do not parse.
 * A run of such lines that parses when joined is appended again as one row, unless the row is there already or a later row closed it. Returns how many were restored. */
export function repairTornRowsV1(worktree:string):number{
 const file=logOf(worktree);
 if(!existsSync(file))return 0;
 const lines=readFileSync(file,"utf8").split("\n"),whole:ConflictEventV1[]=[],pieces:string[]=[];
 for(const line of lines){if(line==="")continue;const row=rowOfV1(line);if(row===undefined)pieces.push(line);else whole.push(row);}
 const found:ConflictEventV1[]=[];
 for(let from=0;from<pieces.length;from++){
  if(!pieces[from]!.startsWith("{"))continue;
  let joined=pieces[from]!;
  for(let next=from+1;next<pieces.length&&!pieces[next]!.startsWith("{");next++){
   joined+=pieces[next]!;
   const row=rowOfV1(joined);
   if(row===undefined)continue;
   found.push(row);break;
  }
 }
 const lost=found.filter(row=>!whole.some(other=>other.path===row.path&&other.hlc===row.hlc&&(other.event==="conflict-resolved"||other.event===row.event&&other.atMs===row.atMs)));
 if(lost.length>0)appendConflictEventsV1(worktree,lost);
 return lost.length;
}

const RECENT_LINES=64;

/** 🧹️ Drops the rows of one reason whose path is no longer held by it, keeping every other line. The daemon appends without a lock and a rewrite would reorder the pieces of a row it is writing, so nothing is rewritten
 * until no other writer has added a row for `quietMilliseconds`; the old file stays linked until late rows have been carried over. */
export function compactConflictEventsV1(worktree:string,reason:ConflictReasonV1,quiet:Readonly<{quietMilliseconds:number;minimumBytes:number;now?:number}>={quietMilliseconds:0,minimumBytes:0}):boolean{
 const file=logOf(worktree);
 if(!existsSync(file))return false;
 const bytes=readFileSync(file);
 if(bytes.length<quiet.minimumBytes)return false;
 const lines=bytes.toString("utf8").split("\n").filter(line=>line!==""),since=(quiet.now??Date.now())-quiet.quietMilliseconds;
 const busy=lines.some((line,index)=>{const row=rowOfV1(line);return row===undefined?index>=lines.length-RECENT_LINES:row.reason!==reason&&row.atMs>since;});
 if(quiet.quietMilliseconds>0&&busy)return false;
 const open=openConflictsV1(worktree);
 const kept=lines.filter(line=>{
  const row=rowOfV1(line);
  return row===undefined||row.reason!==reason||open.get(row.path)?.hlc===row.hlc;
 });
 const temporary=`${file}.${process.pid}.tmp`,previous=`${file}.${process.pid}.previous`;
 writeFileSync(temporary,kept.map(line=>`${line}\n`).join(""));
 rmSync(previous,{force:true});linkSync(file,previous);
 renameSync(temporary,file);
 Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,20);
 const late=readFileSync(previous).subarray(bytes.length);
 if(late.length>0)appendFileSync(file,late);
 rmSync(previous,{force:true});cache.delete(worktree);
 return true;
}

/** 🫥️ The newest row of each path that another writer detected under another reason and nobody resolved: a row of `reason` written over it must not make it disappear. */
export function foreignConflictsV1(worktree:string,reason:ConflictReasonV1):ReadonlyMap<string,ConflictEventV1>{
 const file=logOf(worktree),foreign=new Map<string,ConflictEventV1>();
 if(!existsSync(file))return foreign;
 for(const line of readFileSync(file,"utf8").split("\n")){
  const row=rowOfV1(line);
  if(row===undefined||row.reason===reason)continue;
  if(row.event==="conflict-detected")foreign.set(row.path,row);
  else if(foreign.get(row.path)?.hlc===row.hlc)foreign.delete(row.path);
 }
 return foreign;
}

/** 📚️ The open conflicts by path: the newest `conflict-detected` of a path that no later `conflict-resolved` of the same incoming event closed. */
export function openConflictsV1(worktree:string):ReadonlyMap<string,ConflictEventV1>{
 const file=logOf(worktree);
 if(!existsSync(file))return new Map();
 const info=statSync(file),held=cache.get(worktree);
 if(held!==undefined&&held.mtimeMs===info.mtimeMs&&held.size===info.size)return held.open;
 const open=new Map<string,ConflictEventV1>();
 for(const line of readFileSync(file,"utf8").split("\n")){
  if(line==="")continue;
  const row=rowOfV1(line);
  if(row===undefined)continue;
  if(row.event==="conflict-detected")open.set(row.path,row);
  else if(open.get(row.path)?.hlc===row.hlc)open.delete(row.path);
 }
 cache.set(worktree,{mtimeMs:info.mtimeMs,size:info.size,open});
 return open;
}

/** 🔒️ Whether `path` has a held conflict (opt-in worktrees only): its local file is not published until the conflict is resolved. */
export const conflictedV1=(worktree:string,path:string):boolean=>openConflictsV1(worktree).get(path)?.held===true;

/** 🔒️ Whether this worktree opted in to hold conflicts (`.cache/f/conflicts/hold` exists); off by default, so unattended machines converge to the fleet head and keep their bytes under `lost/`. */
export const holdsConflictsV1=(worktree:string):boolean=>existsSync(join(worktree,".cache","f","conflicts","hold"));

/** ⌨️ The command side of the resolution (CQRS): writes `.cache/f/conflicts/resolve/<n>.json` that the replica takes on its next apply turn; a command for a path without an open conflict is dropped. */
export function queueResolutionV1(worktree:string,path:string,choice:ConflictChoiceV1,now=Date.now()):void{
 const dir=commandsOf(worktree);mkdirSync(dir,{recursive:true});
 const file=join(dir,`${now}-${Math.random().toString(36).slice(2,8)}.json`);
 writeFileSync(`${file}.tmp`,JSON.stringify({version:1,path,choice}));renameSync(`${file}.tmp`,file);
}

/** 📥️ Takes (and removes) the queued resolution commands, oldest first. */
export function takeResolutionsV1(worktree:string):readonly Readonly<{path:string;choice:ConflictChoiceV1}>[]{
 const dir=commandsOf(worktree);
 if(!existsSync(dir))return [];
 const rows:{path:string;choice:ConflictChoiceV1}[]=[];
 for(const name of readdirSync(dir).filter(each=>each.endsWith(".json")).sort()){
  const file=join(dir,name);
  try{const row=JSON.parse(readFileSync(file,"utf8")) as {path?:unknown;choice?:unknown};if(typeof row.path==="string"&&(row.choice==="keep-local"||row.choice==="take-theirs"||row.choice==="merge"))rows.push({path:row.path,choice:row.choice});}catch{}
  rmSync(file,{force:true});
 }
 return rows;
}
