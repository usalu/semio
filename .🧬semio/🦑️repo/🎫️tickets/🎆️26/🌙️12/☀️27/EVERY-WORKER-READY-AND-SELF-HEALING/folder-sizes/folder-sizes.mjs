/** 📏️ What fills a disk, by size alone: folders down to the third level and the largest files, without reading a single content, starting a program, following a link or leaving the disk of the start folder.
 * @see ./policy.json */
import {lstatSync,readdirSync,statfsSync} from "node:fs";
import {join} from "node:path";

const portsV1={lstat:path=>lstatSync(path),readdir:path=>readdirSync(path),statfs:path=>statfsSync(path),now:()=>Date.now()};

/** 🚪️ The start folders below `home`: every child that `closedHome` does not name, the children of `Library` that `openLibrary` names, and the worktree, which alone is entered below a closed folder. Names are compared in NFC without case. The worktree comes first, then the folders of `firstHome`: a walk that runs out of time has those. */
export function folderSizesRootsV1(home,worktree,policy,given={}){
 const ports={...portsV1,...given},same=name=>name.normalize("NFC").toLowerCase(),closed=new Set(policy.closedHome.map(same));
 const roots=ports.readdir(home).filter(name=>!closed.has(same(name))).map(name=>join(home,name));
 return [worktree,...policy.firstHome.map(name=>join(home,name)).filter(path=>roots.includes(path)),...roots,...policy.openLibrary.map(name=>join(home,"Library",name))].filter((path,index,all)=>all.indexOf(path)===index);
}

/** 📏️ Walks `roots` with one `lstat` per entry and answers `folders` (path, allocated bytes, newest modification of a file inside, files; only those of at least `minimumRowBytes`, largest first), the `files` largest single files, and the disk as the system counts it. A file with several names counts once; a folder on another disk is not entered; what could not be read is counted in `closed`. Ends at the deadline with what it has (`complete: false`; `rest` names the start folders not walked to the end, their sizes are lower bounds). `elsewhereBytes` is the used part of the disk that no walked folder explains: closed folders, system and snapshots in one sum. Copies that share blocks are counted once per copy, so the sum may exceed what clearing would free. */
export function folderSizesV1(home,worktree,policy,given={}){
 const ports={...portsV1,...given},start=ports.now(),end=start+policy.deadlineMilliseconds,hidden=policy.closedNames.map(text=>new RegExp(text,"u")),folders=new Map(),largest=[],seen=new Set(),device=ports.lstat(home).dev;
 const report={version:1,atMs:start,complete:true,rest:[],entries:0,closed:0,bytes:0};
 const keep=(path,bytes,mtimeMs)=>{
  if(largest.length===policy.files&&bytes<=largest.at(-1).bytes)return;
  largest.push({path,bytes,mtimeMs});largest.sort((left,right)=>right.bytes-left.bytes);largest.length=Math.min(largest.length,policy.files);
 };
 const roots=folderSizesRootsV1(home,worktree,policy,ports),stack=roots.map(path=>({path,owners:[],depth:1,root:path})).reverse();
 while(stack.length>0){
  if(ports.now()>=end){report.complete=false;report.rest=[...new Set(stack.map(({root})=>root))].reverse();break;}
  const {path,owners,depth,root}=stack.pop();let info;
  try{info=ports.lstat(path);}catch(error){if(error?.code!=="ENOENT")report.closed++;continue;}
  report.entries++;
  if(info.isSymbolicLink()||info.dev!==device)continue;
  if(info.isDirectory()){
   const inside=depth<=policy.depth?[...owners,path]:owners;
   if(depth<=policy.depth)folders.set(path,{path,bytes:0,newestMs:0,files:0});
   let names;try{names=ports.readdir(path);}catch{report.closed++;continue;}
   for(const name of names)if(!hidden.some(pattern=>pattern.test(name))&&!roots.includes(join(path,name)))stack.push({path:join(path,name),owners:inside,depth:depth+1,root});
   continue;
  }
  if(!info.isFile())continue;
  if(info.nlink>1){if(seen.has(info.ino))continue;seen.add(info.ino);}
  const bytes=info.blocks*512;
  report.bytes+=bytes;keep(path,bytes,info.mtimeMs);
  for(const owner of owners){const row=folders.get(owner);row.bytes+=bytes;row.files++;row.newestMs=Math.max(row.newestMs,info.mtimeMs);}
 }
 const disk=ports.statfs(home),freeBytes=disk.bavail*disk.bsize,totalBytes=disk.blocks*disk.bsize;
 const rows=[...folders.values()].filter(row=>row.bytes>=policy.minimumRowBytes).sort((left,right)=>right.bytes-left.bytes);
 return {...report,milliseconds:ports.now()-start,totalBytes,freeBytes,elsewhereBytes:Math.max(0,totalBytes-freeBytes-report.bytes),folders:rows.slice(0,policy.maximumRows),files:largest};
}
