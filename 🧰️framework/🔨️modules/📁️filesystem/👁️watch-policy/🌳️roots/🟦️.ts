import {lstatSync,readdirSync,watch,type FSWatcher} from "node:fs";
import {dirname,join,sep} from "node:path";
import {nestedNamesV1,unwatchedSegmentsV1,type WatchConsumerV1} from "../🟦️.ts";

export type WatchEntryV1=Readonly<{name:string;directory:boolean}>;
export type WatchLayoutV1=Readonly<{excluded:readonly string[];expanded?:Readonly<Record<string,readonly string[]>>;nested?:readonly string[]}>;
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
 return Object.freeze({excluded:unwatchedSegmentsV1(consumer).filter(name=>!(name in expanded)),expanded,nested:nestedNamesV1(consumer)});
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

const plainName=(name:string):string=>name.normalize("NFC").replaceAll("\uFE0F","");
/** ✅️ Whether a path (worktree-relative, POSIX) belongs to a watched tree: every entry of the root itself, nothing below an excluded name, nothing that has a nested name (`layout.nested`) as any component, an expanded directory only for its direct children and the listed subtrees, everything below any other top-level directory. Twin of `Layout::accepts`. */
export function watchLayoutAcceptsV1(layout:WatchLayoutV1,path:string):boolean{
 const parts=path.normalize("NFC").split("/");
 if(parts.length===1)return true;
 if(layout.excluded.map(name=>name.normalize("NFC")).includes(parts[0]!))return false;
 const nested=new Set((layout.nested??[]).map(plainName));
 if(parts.some(part=>nested.has(plainName(part))))return false;
 const children=layout.expanded?.[parts[0]!];
 return children===undefined||parts.length===2||children.includes(parts[1]!);
}

const posix=(name:string):string=>name.split(sep).join("/").normalize("NFC");
const directoryOf=(path:string):boolean=>{try{return lstatSync(path).isDirectory();}catch{return false;}};

const siblingLimit=5000,siblingSlackMilliseconds=1000;

/** 👁️ Opens the watches of the plan and reports `(kind, path relative to the root)` like one recursive watch would, minus the excluded trees. A symbolic link is never followed (a link into a build output base would watch that whole tree). A top-level directory that appears later gets its own recursive watch (its event is reported first, so a consumer sweeps it), one that disappears loses it, so a recreated directory is watched again. A recursive watch of Bun on macOS names only one path of a batch of coalesced events (a rename reports the old name twice, a link made right after a write reports the write), so after every `rename` event the other children of its directory changed since the last such event are reported too (directories above 5,000 entries are left to the scans). Any watch error goes to `onError` once; the caller decides whether to stop. */
export function openWatchSetV1(options:WatchSetOptionsV1):WatchSetV1{
 const {root,layout,listener,onError}=options,open=options.watchImpl??watch,handles=new Map<string,FSWatcher>(),excluded=new Set(layout.excluded.map(name=>name.normalize("NFC"))),expanded=layout.expanded??{};
 let closed=false,failed=false;const started=Date.now();
 const fail=(error:unknown):void=>{if(failed||closed)return;failed=true;onError(error);};
 const attach=(relative:string,recursive:boolean):void=>{
  const key=recursive?`${relative}/**`:relative;
  if(handles.has(key)||!directoryOf(join(root,relative)))return;
  const handle=open(join(root,relative),{recursive,persistent:false},(kind,name)=>{
   if(closed||name===null||name===undefined)return;
   const child=posix(String(name)),path=relative===""?child:`${relative}/${child}`;
   if(relative===""&&!recursive)follow(child);
   listener(String(kind),path);
   if(String(kind)==="rename")siblings(path);
  });
  handle.on("error",fail);
  handles.set(key,handle);
 };
 const quiet=new Map<string,number>();
 const siblings=(path:string):void=>{
  const parent=dirname(path),directory=parent==="."?"":parent,since=quiet.get(directory)??started,now=Date.now();
  quiet.set(directory,now);
  let names:string[];
  try{names=readdirSync(join(root,directory));}catch{return;}
  if(names.length>siblingLimit)return;
  for(const name of names){
   const child=directory===""?name.normalize("NFC"):`${directory}/${name.normalize("NFC")}`;
   if(child===path||!watchLayoutAcceptsV1(layout,child))continue;
   try{const stat=lstatSync(join(root,child));if(Math.max(stat.ctimeMs,stat.birthtimeMs)>=since-siblingSlackMilliseconds)listener("rename",child);}catch{}
  }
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
