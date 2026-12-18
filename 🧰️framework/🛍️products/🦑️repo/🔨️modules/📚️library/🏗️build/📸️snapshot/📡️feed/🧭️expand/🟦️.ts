/** 🗂️ The file system as the expansion reads it: what a path is now, and the entries of a directory. */
export type SnapshotFeedDiskV1=Readonly<{kind:(path:string)=>"directory"|"other"|undefined;list:(path:string)=>readonly Readonly<{name:string;directory:boolean}>[]|undefined}>;

const prefixScanMaximum=16;
const clean=(path:string):boolean=>path!==""&&!path.startsWith("/")&&path.split("/").every(part=>part!==""&&part!=="."&&part!=="..");

/** 🧭️ The files whose identity must be compared with the persistent snapshot after the change feed named paths (the caller stats each one, so the answer is a superset and never a verdict): a file path is itself; a directory that is gone or is no directory any more names every held file below it; a directory whose entries changed names its files, and when the snapshot holds nothing below it (a directory moved in, whose children the feed does not name) its whole tree. Paths outside the closure (`belongs`) and unclean paths never enter.
 * @see ../🧪️tests/🟦️.test.ts */
export function snapshotFeedExpandV1(input:Readonly<{events:readonly string[];belongs:(path:string)=>boolean;known:(path:string)=>boolean;keys:()=>Iterable<string>;disk:SnapshotFeedDiskV1}>):ReadonlySet<string>{
 const found=new Set<string>(),gone=new Set<string>(),changed:string[]=[];
 for(const event of input.events){
  const directory=event.endsWith("/"),path=directory?event.slice(0,-1):event;
  if(!clean(path)||!input.belongs(path))continue;
  if(!directory){found.add(path);continue;}
  if(input.disk.kind(path)==="directory")changed.push(path);else{gone.add(path);found.add(path);}
 }
 const below=(directories:ReadonlySet<string>,visit:(directory:string,key:string)=>void):void=>{
  if(directories.size===0)return;
  if(directories.size<=prefixScanMaximum){
   const prefixes=[...directories].map(directory=>[directory,directory+"/"] as const);
   for(const key of input.keys())for(const [directory,prefix] of prefixes)if(key.startsWith(prefix))visit(directory,key);
   return;
  }
  for(const key of input.keys())for(let end=key.indexOf("/");end>=0;end=key.indexOf("/",end+1)){const directory=key.slice(0,end);if(directories.has(directory))visit(directory,key);}
 };
 below(gone,(_,key)=>{found.add(key);});
 const tree=(root:string):void=>{
  const stack=[root];
  while(stack.length){
   const directory=stack.pop()!;
   for(const entry of input.disk.list(directory)??[]){
    const path=directory+"/"+entry.name;
    if(!input.belongs(path))continue;
    if(entry.directory)stack.push(path);else found.add(path);
   }
  }
 };
 const unheld=new Set<string>();
 for(const directory of changed){
  const members=(input.disk.list(directory)??[]).filter(entry=>input.belongs(directory+"/"+entry.name));
  let anyHeld=false;
  for(const entry of members){
   const path=directory+"/"+entry.name;
   if(entry.directory)continue;
   found.add(path);
   if(input.known(path))anyHeld=true;
  }
  if(members.length&&!anyHeld)unheld.add(directory);
 }
 const held=new Set<string>();
 below(unheld,directory=>{held.add(directory);});
 for(const directory of unheld)if(!held.has(directory))tree(directory);
 return found;
}
