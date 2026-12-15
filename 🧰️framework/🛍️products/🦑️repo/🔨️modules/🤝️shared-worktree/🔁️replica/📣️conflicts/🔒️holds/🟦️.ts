import {appendFileSync,existsSync,mkdirSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";

/** 🔒️ Why an inbound put was refused and the local file kept (schema `BaseGuardCase` verdicts and `set`: a member of a change set that was held). */
export type ConflictReasonV1="diverged"|"stale-base"|"local-deleted"|"set";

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

/** 📚️ The open conflicts by path: the newest `conflict-detected` of a path that no later `conflict-resolved` of the same incoming event closed. */
export function openConflictsV1(worktree:string):ReadonlyMap<string,ConflictEventV1>{
 const file=logOf(worktree);
 if(!existsSync(file))return new Map();
 const info=statSync(file),held=cache.get(worktree);
 if(held!==undefined&&held.mtimeMs===info.mtimeMs&&held.size===info.size)return held.open;
 const open=new Map<string,ConflictEventV1>();
 for(const line of readFileSync(file,"utf8").split("\n")){
  if(line==="")continue;
  let row:ConflictEventV1;try{row=JSON.parse(line) as ConflictEventV1;}catch{continue;}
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
