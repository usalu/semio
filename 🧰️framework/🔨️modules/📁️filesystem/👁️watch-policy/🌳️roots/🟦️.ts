import {lstatSync,readdirSync,watch,type FSWatcher} from "node:fs";
import {join,sep} from "node:path";
import {unwatchedSegmentsV1,type WatchConsumerV1} from "../🟦️.ts";

export type WatchEntryV1=Readonly<{name:string;directory:boolean}>;
export type WatchLayoutV1=Readonly<{excluded:readonly string[];expanded?:Readonly<Record<string,readonly string[]>>}>;
export type WatchPlanV1=Readonly<{shallow:readonly string[];recursive:readonly string[]}>;
export type WatchSetV1=Readonly<{roots:()=>readonly string[];close:()=>void}>;
export type WatchSetOptionsV1=Readonly<{
 root:string;
 layout:WatchLayoutV1;
 listener:(kind:string,path:string)=>void;
 onError:(error:unknown)=>void;
 watchImpl?:typeof watch;
}>;

/** 🌳️ Derives the layout of one consumer: the top-level names it never watches (from the watch policy) and the directories that are watched only partially, as `{directory: [children watched recursively]}`; the directory itself is then watched shallow.
 * @see https://developer.apple.com/documentation/coreservices/1443980-fseventstreamsetexclusionpaths */
export function watchLayoutV1(consumer:WatchConsumerV1,expanded:Readonly<Record<string,readonly string[]>>={}):WatchLayoutV1{
 return Object.freeze({excluded:unwatchedSegmentsV1(consumer).filter(name=>!(name in expanded)),expanded});
}

/** 🗺️ Splits a recursive watch of the root into the roots that carry no generated tree: the root itself shallow, every other top-level directory recursive (a recursive watch of the whole root would make the operating system deliver every event below an excluded tree, FSEvents filters by stream path only), expanded directories shallow plus their listed children, excluded names not at all. */
export function planWatchRootsV1(entries:readonly WatchEntryV1[],layout:WatchLayoutV1):WatchPlanV1{
 const excluded=new Set(layout.excluded.map(name=>name.normalize("NFC"))),expanded=layout.expanded??{},shallow=[""],recursive:string[]=[];
 for(const entry of [...entries].sort((left,right)=>left.name<right.name?-1:left.name>right.name?1:0)){
  if(!entry.directory||excluded.has(entry.name.normalize("NFC")))continue;
  const children=expanded[entry.name];
  if(children===undefined)recursive.push(entry.name);
  else{shallow.push(entry.name);recursive.push(...children.map(child=>`${entry.name}/${child}`));}
 }
 return Object.freeze({shallow:Object.freeze(shallow),recursive:Object.freeze(recursive)});
}

const posix=(name:string):string=>name.split(sep).join("/").normalize("NFC");
const directoryOf=(path:string):boolean=>{try{return lstatSync(path).isDirectory();}catch{return false;}};

/** 👁️ Opens the watches of the plan and reports `(kind, path relative to the root)` like one recursive watch would, minus the excluded trees. A symbolic link is never followed (a link into a build output base would watch that whole tree). A top-level directory that appears later gets its own recursive watch (its event is reported first, so a consumer sweeps it), one that disappears loses it, so a recreated directory is watched again. Any watch error goes to `onError` once; the caller decides whether to stop. */
export function openWatchSetV1(options:WatchSetOptionsV1):WatchSetV1{
 const {root,layout,listener,onError}=options,open=options.watchImpl??watch,handles=new Map<string,FSWatcher>(),excluded=new Set(layout.excluded.map(name=>name.normalize("NFC"))),expanded=layout.expanded??{};
 let closed=false,failed=false;
 const fail=(error:unknown):void=>{if(failed||closed)return;failed=true;onError(error);};
 const attach=(relative:string,recursive:boolean):void=>{
  const key=recursive?`${relative}/**`:relative;
  if(handles.has(key)||!directoryOf(join(root,relative)))return;
  const handle=open(join(root,relative),{recursive,persistent:false},(kind,name)=>{
   if(closed||name===null||name===undefined)return;
   const child=posix(String(name)),path=relative===""?child:`${relative}/${child}`;
   if(relative===""&&!recursive)follow(child);
   listener(String(kind),path);
  });
  handle.on("error",fail);
  handles.set(key,handle);
 };
 const follow=(name:string):void=>{
  if(excluded.has(name)||name in expanded)return;
  const key=`${name}/**`,present=directoryOf(join(root,name)),known=handles.get(key);
  if(present&&known===undefined)try{attach(name,true);}catch(error){fail(error);}
  else if(!present&&known!==undefined){known.close();handles.delete(key);}
 };
 try{
  const entries=readdirSync(root,{withFileTypes:true}).map(entry=>({name:entry.name,directory:entry.isDirectory()})),plan=planWatchRootsV1(entries,layout);
  for(const relative of plan.shallow)attach(relative,false);
  for(const relative of plan.recursive)attach(relative,true);
 }catch(error){close();throw error;}
 function close():void{closed=true;for(const handle of handles.values())try{handle.close();}catch{}handles.clear();}
 return Object.freeze({roots:()=>Object.freeze([...handles.keys()].sort()),close});
}
