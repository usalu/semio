/** 🎭️ An invented native watcher for the laws above the event source: it speaks the frames of `repo-watch` from inside the test and finds its events by comparing the tree, so a host whose event daemon loses events (macOS `fseventsd`) judges those laws too. What it stands in for is the program alone; the supervisor, the journal and the client are the real ones.
 * @see ../../🔭️watch/🟨️.mjs */
import {EventEmitter} from "node:events";
import {lstatSync,readdirSync} from "node:fs";
import {join} from "node:path";
import {encodeFrameV1} from "../../📨️protocol/🟨️.mjs";

type Entry=Readonly<{directory:0|1;identity:string;state:string}>;
type Row=readonly["a"|"m"|"r"|"n",0|1,string];

/** 🌳️ Every entry below the root that is not excluded: its kind, which file it is and what a change of it moves (a folder: its mode alone, because its times follow its entries). */
function treeOf(root:string,rooted:ReadonlySet<string>,names:ReadonlySet<string>):Map<string,Entry>{
 const found=new Map<string,Entry>(),visit=(base:string):void=>{
  let entries:string[];try{entries=readdirSync(join(root,base));}catch{return;}
  for(const name of entries){
   const path=base===""?name:base+"/"+name;
   if(names.has(name)||rooted.has(path))continue;
   let facts;try{facts=lstatSync(join(root,path),{bigint:true});}catch{continue;}
   const directory=facts.isDirectory()?1:0;
   found.set(path,{directory,identity:`${directory}:${facts.dev}:${facts.ino}`,state:directory===1?String(facts.mode):`${facts.mode}:${facts.size}:${facts.mtimeNs}:${facts.ctimeNs}`});
   if(directory===1)visit(path);
  }
 };
 visit("");return found;
}

/** 🧾️ The rows between two trees as a kernel reports them: a folder that came, went or was replaced is one row and its entries are none. */
export function inventedRowsV1(before:ReadonlyMap<string,Entry>,after:ReadonlyMap<string,Entry>):Row[]{
 const rows:Row[]=[],covered=new Set<string>(),below=(path:string):boolean=>{for(let at=path.lastIndexOf("/");at>0;at=path.lastIndexOf("/",at-1))if(covered.has(path.slice(0,at)))return true;return false;};
 for(const path of [...new Set([...before.keys(),...after.keys()])].sort((left,right)=>left.length-right.length||(left<right?-1:1))){
  if(below(path))continue;
  const old=before.get(path),now=after.get(path);
  if(old!==undefined&&now!==undefined&&old.identity===now.identity){if(old.state!==now.state)rows.push(["m",now.directory,path]);continue;}
  const directory=(old?.directory===1||now?.directory===1)?1:0;
  if(directory===1)covered.add(path);
  rows.push([old===undefined?"a":now===undefined?"r":"n",directory,path]);
 }
 return rows;
}

const equal=(left:ReadonlyMap<string,Entry>,right:ReadonlyMap<string,Entry>):boolean=>left.size===right.size&&[...left].every(([path,entry])=>{const other=right.get(path);return other!==undefined&&other.identity===entry.identity&&other.state===entry.state;});

/** 🎭️ Stands in for `spawnProcess` of the watch supervisor. It reports only once two walks in a row agree, so a fence never overtakes a change made before it. */
export function inventedWatcherV1(_binary:string,args:readonly string[]):unknown{
 const value=(flag:string)=>args.flatMap((argument,at)=>argument===flag?[args[at+1]!]:[]),root=value("--root")[0]!,rooted=new Set(value("--exclude")),names=new Set(value("--exclude-name"));
 const stdout=new EventEmitter(),child=new EventEmitter(),read=()=>treeOf(root,rooted,names);
 let known=read(),cursor=0,over=false,timer:ReturnType<typeof setTimeout>|undefined;
 const send=(frame:unknown)=>stdout.emit("data",Buffer.from(encodeFrameV1(frame)));
 const end=(code:number)=>{if(over)return;over=true;clearTimeout(timer);setImmediate(()=>child.emit("exit",code));};
 const look=()=>{
  if(over)return;
  let now=read();
  if(!equal(known,now)){
   for(let again=read();!equal(now,again);again=read())now=again;
   const rows=inventedRowsV1(known,now);known=now;
   if(rows.length>0)send({t:"batch",at:Date.now(),cursor:String(++cursor),c:rows});
  }
  timer=setTimeout(look,5);
 };
 setImmediate(()=>{if(over)return;send({t:"ready",backend:"fsevents",cursor:"0",uuid:"invented",replay:false});look();});
 return Object.assign(child,{pid:undefined,stdout,stdin:{end:()=>end(0)},kill:()=>{end(137);return true;}});
}
