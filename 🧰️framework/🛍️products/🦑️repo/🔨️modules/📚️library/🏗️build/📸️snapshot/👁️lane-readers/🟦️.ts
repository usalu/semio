import {randomBytes} from "node:crypto";
import {mkdirSync,readdirSync,readFileSync,rmSync,writeFileSync,existsSync} from "node:fs";
import {join} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {processIdentityForPidV1,processRecordAliveV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

const storage=policy.storage;
const folder=(base:string,lane:string):string=>join(base,storage.readersDirectory,lane);
const aliveRecord=(file:string):boolean=>{
 try{const {pid,startMs}=JSON.parse(readFileSync(file,"utf8")) as {pid?:unknown;startMs?:unknown};return processRecordAliveV1(pid,startMs);}catch{return false;}
};
const mark=(pid:number):string=>JSON.stringify({pid,startMs:processIdentityForPidV1(pid).startMs});

/** 👁️ Whether a live process still retires this lane: a marker of a dead pruner never blocks a reader. */
const retiring=(base:string,lane:string):boolean=>aliveRecord(join(folder(base,lane),storage.retiringMarker));

/** 👁️ Registers the calling process as a reader of the lane `lane` below `base`: a command that reads project source from a lane it does not necessarily lease (a child or worker that inherited the receipt, a long command that outlives its launcher). The registration is the pid with its start time, so it lasts exactly as long as that process and is void the moment it ends, whatever the command runs (no age limit: a 15 minute command keeps its lane). Registering first and checking the retiring marker second pairs with {@link snapshotLaneRetireBeginV1} so either the retirement sees the reader or the reader sees the retirement. Returns the release, or `undefined` when the lane is being retired or gone.
 * @see snapshotLaneRetireBeginV1 */
export function snapshotLaneReaderEnterV1(base:string,lane:string,pid:number=process.pid):(()=>void)|undefined{
 const directory=folder(base,lane),file=join(directory,pid+"-"+randomBytes(4).toString("hex"));
 mkdirSync(directory,{recursive:true});writeFileSync(file,mark(pid));
 if(retiring(base,lane)||!existsSync(join(base,lane))){rmSync(file,{force:true});return undefined;}
 return ()=>rmSync(file,{force:true});
}

/** 👁️ The live readers of one lane (registrations of ended processes are removed). */
export function snapshotLaneReadersV1(base:string,lane:string):number{
 const directory=folder(base,lane);let names:string[];
 try{names=readdirSync(directory);}catch{return 0;}
 let live=0;
 for(const name of names){
  if(name===storage.retiringMarker)continue;
  const file=join(directory,name);
  if(aliveRecord(file))live++;else rmSync(file,{force:true});
 }
 return live;
}

/** 👁️ The lanes of `base` that a live reader holds. */
export function snapshotReadLanesV1(base:string):readonly string[]{
 let names:string[];try{names=readdirSync(join(base,storage.readersDirectory));}catch{return [];}
 return names.filter(lane=>snapshotLaneReadersV1(base,lane)>0);
}

/** 🪦️ Starts the retirement of a lane the caller leases: publishes the retiring marker first, then looks for live readers and gives the lane back (`undefined`) when there is one, so a lane is never removed while any live reader holds it and a reader that registers meanwhile is refused instead of losing its files. `commit` ends it after the lane is gone, `abort` withdraws the marker.
 * @see snapshotLaneReaderEnterV1 */
export function snapshotLaneRetireBeginV1(base:string,lane:string,pid:number=process.pid):Readonly<{commit:()=>void;abort:()=>void}>|undefined{
 const directory=folder(base,lane),marker=join(directory,storage.retiringMarker);
 mkdirSync(directory,{recursive:true});writeFileSync(marker,mark(pid));
 const abort=()=>{rmSync(marker,{force:true});};
 if(snapshotLaneReadersV1(base,lane)>0){abort();return undefined;}
 return {commit:()=>{rmSync(directory,{recursive:true,force:true});},abort};
}

/** 👁️ Whether any lane of `base` has a live reader, for the removals of a whole base. */
export const snapshotAnyReaderV1=(base:string):boolean=>existsSync(join(base,storage.readersDirectory))&&snapshotReadLanesV1(base).length>0;
