import{readdir}from"node:fs/promises";
import{join,resolve}from"node:path";
import{nativeDirectoryProtocolV1}from"../📋️contract/🟦️.ts";
const protocol=nativeDirectoryProtocolV1();
const foldKey=(name:string,map:(text:string)=>string)=>map(name.normalize("NFC")).normalize("NFC");
/** 🪞️ Groups canonical names with equal Unicode case mappings, including mappings that expand to several code points. */
export function nativeDirectoryFoldCollisionsV1(names:readonly string[]):readonly(readonly string[])[]{
 const classes=new Map<string,string>(),parent=new Map<string,string>(),find=(name:string):string=>{while(parent.get(name)!==name){const next=parent.get(name)!;parent.set(name,parent.get(next)!);name=next;}return name;};
 for(const name of names)parent.set(name,name);
 for(const map of[(text:string)=>text.toLowerCase(),(text:string)=>text.toUpperCase()])for(const name of parent.keys()){const key=foldKey(name,map),seen=classes.get(key);if(seen===undefined)classes.set(key,name);else parent.set(find(name),find(seen));}
 const groups=new Map<string,string[]>();for(const name of parent.keys()){const root=find(name),group=groups.get(root)??[];group.push(name);groups.set(root,group);}
 return Object.freeze([...groups.values()].filter(group=>group.length>1).map(group=>Object.freeze([...group].sort())).sort((a,b)=>a[0]!<b[0]!?-1:1));
}
/** 🧾️ One directory whose entries would merge on a folding filesystem: its path and each group of merging names. */
export type NativeDirectoryFoldCollisionV1=Readonly<{directory:string;groups:readonly(readonly string[])[]}>;
/** 🚫️ The refusal that names the first colliding directories in English; the collisions travel on the error. */
export function nativeDirectoryFoldRefusalV1(collisions:readonly NativeDirectoryFoldCollisionV1[]):Error{
 const guard=protocol.foldGuard,limit=guard.maximumGroups,first=collisions.slice(0,limit).map(row=>row.directory+": "+row.groups.slice(0,limit).map(group=>group.slice(0,limit).join(" = ")).join(", ")).join("; ");
 return Object.assign(Error(guard.texts.en.replace("{directory}",collisions[0]!.directory).replace("{groups}",first)),{foldCollisions:collisions});
}
/** 🛡️ Refuses one planned set of sibling names that a fold-safe partition could not keep apart. */
export function requireNativeDirectoryFoldFreeNamesV1(directory:string,names:readonly string[]):void{
 const groups=nativeDirectoryFoldCollisionsV1(names);if(groups.length)throw nativeDirectoryFoldRefusalV1([{directory,groups}]);
}
/** 🔌️ Lists one directory as names with their directory flag; the system lister reads the real filesystem, a fixture lister reads a virtual tree. */
export type NativeDirectoryFoldListerV1=(path:string)=>Promise<readonly Readonly<{name:string;directory:boolean}>[]>;
const systemLister:NativeDirectoryFoldListerV1=async path=>(await readdir(path,{withFileTypes:true})).map(row=>({name:row.name,directory:row.isDirectory()}));
/** 🔭️ Walks a tree read-only and reports every directory whose entries would merge on a folding filesystem; links are not followed and the entry and depth bounds are the partition's. */
export async function scanNativeDirectoryFoldCollisionsV1(root:string,options:Readonly<{signal?:AbortSignal;maximumEntries?:number;list?:NativeDirectoryFoldListerV1}>={}):Promise<readonly NativeDirectoryFoldCollisionV1[]>{
 const maximum=options.maximumEntries??protocol.maximumEntries,found:NativeDirectoryFoldCollisionV1[]=[],stack=[{path:resolve(root),depth:0}];let entries=0;
 for(let item=stack.pop();item;item=stack.pop()){
  options.signal?.throwIfAborted();
  let rows;try{rows=await(options.list??systemLister)(item.path);}catch(error){const code=(error as NodeJS.ErrnoException).code;if(code==="ENOENT"||code==="ENOTDIR")continue;throw error;}
  if((entries+=rows.length)>maximum)throw Error("Directory fold scan entry bound exceeded");
  const groups=nativeDirectoryFoldCollisionsV1(rows.map(row=>row.name));if(groups.length)found.push(Object.freeze({directory:item.path,groups}));
  if(item.depth>=protocol.maximumDepth){if(rows.some(row=>row.directory))throw Error("Directory fold scan depth bound exceeded");continue;}
  for(const row of rows)if(row.directory)stack.push({path:join(item.path,row.name),depth:item.depth+1});
 }
 return Object.freeze(found.sort((a,b)=>a.directory<b.directory?-1:1));
}
/** 🛡️ Refuses a tree that holds any merging names, so a fold-safe partition never publishes a pair that could alias. */
export async function requireNativeDirectoryFoldFreeTreeV1(root:string,signal?:AbortSignal):Promise<void>{
 const found=await scanNativeDirectoryFoldCollisionsV1(root,{signal});if(found.length)throw nativeDirectoryFoldRefusalV1(found);
}
