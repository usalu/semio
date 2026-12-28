import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,lstatSync,readFileSync,readdirSync,realpathSync,statSync} from "node:fs";
import {basename,isAbsolute,join,sep} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** ⚙️ The declared rules of the question whether somebody works in a partition: the time limit and where the leases of a checkout lie. */
export const PARTITION_USE_POLICY_V1=schema.definitions.PartitionPolicy.const;

const under=(path,root)=>path===root||path.startsWith(root+sep);

/** 🔎️ The open files of a `lsof -n -P -Fpcfn` listing: one row per open path with the pid and command of its process and the descriptor (`cwd`, `txt`, a number). */
export function parseOpenFilesV1(text){
 const rows=[];let pid=null,command="",fd="";
 for(const line of text.split("\n")){
  if(/^p\d+$/u.test(line)){pid=Number(line.slice(1));command="";}
  else if(line.startsWith("c"))command=line.slice(1);
  else if(line.startsWith("f"))fd=line.slice(1);
  else if(line.startsWith("n")&&pid!==null)rows.push({pid,command,fd,path:line.slice(1)});
 }
 return rows;
}

/** 👥️ The live processes that hold a file at or below one of `roots` (the listing only names live processes, `self` is never a holder), sorted. A row whose descriptor is `cwd` is only a reference to a directory vnode, which a rename and a removal do not disturb, so it does not hold; an open file, a mapped file or a binary being executed (`txt`) does. */
export const openHoldersV1=(rows,roots,self=[],includeCwd=false)=>[...new Set(rows.filter(row=>(includeCwd||row.fd!=="cwd")&&!self.includes(row.pid)&&roots.some(root=>under(row.path,root))).map(row=>row.pid))].sort((left,right)=>left-right);

/** 📍️ The processes that only have their working directory at or below one of `roots` and hold no file there, as `pid command` texts. */
export const cwdOnlyHoldersV1=(rows,roots,self=[])=>{const blocking=new Set(openHoldersV1(rows,roots,self));return [...new Set(rows.filter(row=>row.fd==="cwd"&&!blocking.has(row.pid)&&!self.includes(row.pid)&&roots.some(root=>under(row.path,root))).map(row=>`${row.pid} ${row.command}`))].sort();};

/** 🔒️ The lease database of a resource (`<sha256 of the resource>.sqlite`, the name `resourceLeasePathV1` derives). */
export const leaseDatabaseNameV1=resource=>`${createHash("sha256").update(resource).digest("hex")}.sqlite`;

/** 🧾️ The resource texts that start with `prefix` inside the bytes of a lease database. */
export function leaseResourcesV1(text,prefix){
 const found=[];let at=text.indexOf(prefix);
 while(at>=0){let end=at+prefix.length;while(end<text.length&&text.charCodeAt(end)>=32&&text.charCodeAt(end)!==127)end++;found.push(text.slice(at,end));at=text.indexOf(prefix,end);}
 return found;
}

/** 🔒️ Whether a live lease covers a partition: a lease database of the lease directory that a live process holds open and whose resource names the partition (or a path below it), or a queue of the partition's own lease with a ticket younger than `queueFreshMs`. `held` is the resource texts of the held databases, `queued` the resources whose queue directory holds a fresh ticket. */
export function leaseLiveV1(directories,prefix,held,queued){
 return directories.some(directory=>held.some(resource=>resource.startsWith(prefix)&&under(resource.slice(prefix.length),directory))||queued.some(resource=>resource===prefix+directory||resource===leaseDatabaseNameV1(prefix+directory).replace(/\.sqlite$/u,"")));
}

/** 🔌️ The lease databases of the lease directory that a live process holds open, as resource texts, and the resources whose queue holds a fresh ticket; `null` when the directory cannot be read (nothing is then known about the leases). */
export function heldLeasesV1(worktree,policy,ports,nowMs){
 const directory=join(worktree,policy.nativeRoot,...policy.leaseDirectory),partition=join(worktree,policy.nativeRoot,...policy.leasePartitionDirectory),nested=join(partition,...policy.leaseMountedDirectory),rows=ports.open();
 const image=ports.exists(join(partition,policy.leaseMountedBacking)),directoryBacking=ports.exists(join(partition,policy.leaseDirectoryBacking));
 if(rows===null||ports.exists(join(partition,policy.leaseReceipt))&&(!ports.exists(nested)||!image&&!directoryBacking||image&&(ports.device(nested)===undefined||ports.device(nested)===ports.device(partition))))return null;
 const directories=[directory,nested].filter(path=>ports.exists(path));
 const files=new Set(rows.filter(row=>directories.some(path=>under(row.path,path))&&/^[a-f0-9]{64}\.sqlite(?:-(?:journal|wal|shm))?$/u.test(basename(row.path))).map(row=>row.path.replace(/-(journal|wal|shm)$/u,"")));
 const held=[],queued=[],owners=[];for(const file of files){const content=ports.readKnown(file);if(content===null)return null;const resources=leaseResourcesV1(content,policy.leaseResourcePrefix);held.push(...resources);queued.push(basename(file).replace(/\.sqlite$/u,""));for(const row of rows)if(row.path.replace(/-(journal|wal|shm)$/u,"")===file)for(const resource of resources)owners.push({resource,pid:row.pid,command:row.command});}
 for(const directory of directories){const entries=ports.listKnown(directory);if(entries===null)return null;for(const item of entries)if(item.isDirectory()&&item.name.endsWith(".queue")){
  const queue=join(directory,item.name),tickets=ports.listKnown(queue);if(tickets===null)return null;
  if(tickets.some(ticket=>nowMs-ports.mtime(join(queue,ticket.name))<policy.leaseQueueFreshMilliseconds))queued.push(item.name.replace(/\.queue$/u,""));
 }}
 return {held,queued,owners,known:true};
}

/** ✍️ Whether a file below one of `paths` was written after `sinceMs`, without it within the last `quietMs`: the first such file with its age (a time ahead of the clock counts as just now), else `quiet`, or `cut` when the deadline comes first. Folders that changed last are walked first and the files of a folder before its subfolders, so a running build shows early; only `quiet` costs the whole walk. Content times of files and links only (never of folders, never the change time, so a renamed partition looks as before); bookkeeping and system entries do not count; a link is not followed; the backing file beside a mounted image is skipped, because the walk reads the mounted files themselves. A missing path (an old name) holds nothing. */
export function freshWriteV1(paths,{quietMs,sinceMs,deadline,now=Date.now,policy=PARTITION_USE_POLICY_V1}){
 const books=new Set(policy.bookkeepingFiles),ignored=new Set(policy.ignoredEntries),seen=new Set(),look=path=>{try{return lstatSync(path);}catch(error){if(error.code==="ENOENT"||error.code==="ENOTDIR")return undefined;throw error;}};
 const stack=[];
 for(const path of paths){const info=look(path);if(info?.isDirectory()&&!seen.has(info.dev+":"+info.ino)){seen.add(info.dev+":"+info.ino);stack.push(path);}}
 let count=0;
 while(stack.length){
  if(now()>=deadline)return Object.freeze({cut:true});
  const folder=stack.pop();
  let names;try{names=readdirSync(folder);}catch(error){if(error.code==="ENOENT"||error.code==="ENOTDIR")continue;throw error;}
  const mounted=names.includes(policy.mountFolder)&&look(join(folder,policy.mountFolder))?.dev!==look(folder)?.dev,folders=[];
  for(const name of names){
   if(ignored.has(name))continue;
   if(++count%256===0&&now()>=deadline)return Object.freeze({cut:true});
   const path=join(folder,name),info=look(path);
   if(info===undefined)continue;
   if(info.isDirectory()){folders.push({path,at:info.mtimeMs});continue;}
   if(books.has(name)||mounted&&name===policy.backingFile)continue;
   const clock=now(),at=Math.min(info.mtimeMs,clock);
   if(sinceMs===undefined?clock-at<quietMs:at>sinceMs)return Object.freeze({path,ageMs:Math.round(clock-at)});
  }
  for(const row of folders.sort((left,right)=>left.at-right.at))stack.push(row.path);
 }
 return Object.freeze({quiet:true});
}

/** 🔌️ What the machine is asked; a test replaces it. `open` answers the open files or the reason it cannot, `lockRecord` the process a lock folder names, `leases` the live leases of one checkout (`null`: unreadable). */
export const systemPartitionPortsV1=Object.freeze({
 platform:process.platform,
 now:()=>Date.now(),
 alive:pid=>{try{process.kill(pid,0);return true;}catch(error){return error?.code==="EPERM";}},
 open:timeoutMs=>{
  const ran=spawnSync("lsof",["-n","-P","-Fpcfn"],{encoding:"utf8",timeout:timeoutMs,maxBuffer:256*2**20,windowsHide:true});
  if(ran.error?.code==="ETIMEDOUT"||ran.signal)return {fault:"time-out"};
  if(ran.error!==undefined||ran.status!==0&&ran.status!==1||String(ran.stdout??"").length===0)return {fault:"open-files-unreadable"};
  return {rows:parseOpenFilesV1(ran.stdout)};
 },
 realpath:path=>{try{return realpathSync(path);}catch(error){if(error.code==="ENOENT"||error.code==="ENOTDIR")return undefined;throw error;}},
 lockRecord:path=>{
  let info;try{info=lstatSync(path);}catch(error){if(error.code==="ENOENT"||error.code==="ENOTDIR")return undefined;throw error;}
  if(!info.isDirectory())return undefined;
  let pid;try{pid=Number(readFileSync(join(path,PARTITION_USE_POLICY_V1.lockRecord),"utf8"));}catch{return "unreadable";}
  return Number.isSafeInteger(pid)&&pid>0?{pid}:"unreadable";
 },
 written:(paths,quietMs,deadline,sinceMs)=>freshWriteV1(paths,{quietMs,deadline,sinceMs}),
 leases:(worktree,rows,now)=>heldLeasesV1(worktree,PARTITION_USE_POLICY_V1,{
  open:()=>rows,
  exists:path=>existsSync(path),
  device:path=>{try{return lstatSync(path).dev;}catch{return undefined;}},
  readKnown:path=>{try{return readFileSync(path,"utf8");}catch{return null;}},
  listKnown:path=>{try{return readdirSync(path,{withFileTypes:true});}catch{return null;}},
  mtime:path=>{try{return statSync(path).mtimeMs;}catch{return 0;}}
 },now)
});

/** 🧑‍🔧️ Whether somebody works in a partition. `paths` are all the names it has or had (after a rename open files show the new name, leases and locks the old one); `self` is never a holder. A file open or mapped below a path, a working directory there, a held lock beside it (`<path>.lock`, a file somebody has open or a folder whose `pid` lives) and a live lease of the checkout that names it each mean `in-use`. A build between two compiler calls is recognised by the locks its builder holds for the whole run (Cargo's `.cargo-lock`, the lane claim of `repo cargo`: open files) or a working directory inside; where it holds none, by its last write: with no other holder, a file written within `quietMs` (`freshWriteV1`) answers `in-use` with the holder `recent-write` (the path and its age, no process), so that a caller can say when to ask again, and a walk the deadline cuts answers `unknown`. `writesSinceMs` counts only the writes after that time instead, for a second question after a rename. `free` is therefore proven by a walk of every file. Every error, a time-out, an unreadable listing or lock and Windows answer `unknown`, never `free`. The open files of other users are invisible to this process.
 * @see ./🧪️tests/🗂️partition.json */
export function partitionUseV1({paths,self=[process.pid,process.ppid],timeoutMs=PARTITION_USE_POLICY_V1.timeoutMilliseconds,quietMs=PARTITION_USE_POLICY_V1.quietMilliseconds,writesSinceMs},ports=systemPartitionPortsV1){
 const unknown=reason=>Object.freeze({state:"unknown",reason});
 try{
  if(!Array.isArray(paths)||paths.length===0||!paths.every(path=>typeof path==="string"&&isAbsolute(path)))return unknown("paths");
  if(ports.platform==="win32")return unknown("platform");
  const deadline=ports.now()+timeoutMs,names=[...new Set(paths.flatMap(path=>{const real=ports.realpath(path);return real===undefined?[path]:[path,real];}))];
  const listed=ports.open(timeoutMs);
  if(listed.fault!==undefined)return unknown(listed.fault);
  const holders=new Map(),add=(by,path,pid,command)=>holders.set(by+"\0"+pid+"\0"+path,Object.freeze({by,path,...pid===undefined?{}:{pid},...command===undefined?{}:{command}})),commandOf=pid=>listed.rows.find(row=>row.pid===pid)?.command;
  for(const row of listed.rows){
   if(self.includes(row.pid))continue;
   if(names.some(name=>under(row.path,name)))add(row.fd==="cwd"?"working-directory":"open-file",row.path,row.pid,row.command);
   else if(names.some(name=>under(row.path,name+PARTITION_USE_POLICY_V1.lockSuffix)))add("lock",row.path,row.pid,row.command);
  }
  for(const name of names){
   const path=name+PARTITION_USE_POLICY_V1.lockSuffix,record=ports.lockRecord(path);
   if(record==="unreadable")return unknown("lock-unreadable");
   if(record!==undefined&&!self.includes(record.pid)&&ports.alive(record.pid))add("lock",path,record.pid,commandOf(record.pid));
  }
  const marker=sep+PARTITION_USE_POLICY_V1.nativeRoot+sep;
  for(const worktree of new Set(names.flatMap(name=>{const at=name.lastIndexOf(marker);return at<0?[]:[name.slice(0,at)];}))){
   const leases=ports.leases(worktree,listed.rows,ports.now());
   if(leases===null)return unknown("leases-unreadable");
   for(const name of names)if(leaseLiveV1([name],PARTITION_USE_POLICY_V1.leaseResourcePrefix,leases.held,leases.queued)){
    const owners=leases.owners.filter(owner=>!self.includes(owner.pid)&&under(owner.resource.slice(PARTITION_USE_POLICY_V1.leaseResourcePrefix.length),name));
    if(owners.length)for(const owner of owners)add("lease",name,owner.pid,owner.command);
    else add("lease",name);
   }
  }
  if(holders.size)return Object.freeze({state:"in-use",holders:Object.freeze([...holders.values()])});
  const written=ports.written(names,quietMs,deadline,writesSinceMs);
  if(written.cut)return unknown("walk-cut-off");
  if(written.path!==undefined)return Object.freeze({state:"in-use",holders:Object.freeze([Object.freeze({by:"recent-write",path:written.path,ageMs:written.ageMs})])});
  return ports.now()>deadline?unknown("time-out"):Object.freeze({state:"free"});
 }catch(error){return unknown(String(error?.code??error?.message??error));}
}
