/** 🔍️ Bounded read-only preparation for a proposed held-rebaseline reconciliation. */
import { existsSync, realpathSync } from "node:fs";
import { lstat, readlink } from "node:fs/promises";
import { dirname, join, parse } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

let root=realpathSync(dirname(fileURLToPath(import.meta.url)));
while(!existsSync(join(root,".git"))){const parent=dirname(root);if(parent===root||parent===parse(root).root)throw Error("Repository root unavailable");root=parent;}
const boundary=await import(pathToFileURL(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🟦️.ts")).href);

type Head=Readonly<{operation:"put"|"delete"|"link";sha256?:string;target?:string}>;
type Ports=Readonly<{tree:string;ignore:string;heads:Readonly<Record<string,Head>>;epoch:()=>string;pending:()=>number;signal?:AbortSignal;maxEntries?:number;afterHash?:(path:string)=>void|Promise<void>}>;
type Row=Readonly<{path:string;kind:"file"|"link";local:string;mtimeMs:number;bytes:number;executable:boolean;head:Head|null;matches:boolean}>;
type Prepared=Readonly<{epoch:string;rows:readonly Row[];missing:readonly string[]}>;
const stamp=(info:Awaited<ReturnType<typeof lstat>>):string=>[info.dev,info.ino,info.mode,info.size,info.mtimeMs,info.ctimeMs].join(":");

/** 🧾️ Collects comparison inputs without writing the tree, store, queue or marker. */
export async function prepareHeldInboundV1(ports:Ports):Promise<Prepared>{
 const {tree,signal}=ports,max=ports.maxEntries??100_000;
 if(!Number.isSafeInteger(max)||max<1)throw Error("invalid entry bound");
 signal?.throwIfAborted();
 const epoch=ports.epoch();if(!epoch||ports.pending()!==0)throw Error("unsettled input");
 const heads=structuredClone(ports.heads),headInput=JSON.stringify(ports.heads);
 const entries:any[]=[],directories=new Map<string,number>();
 const scan=await boundary.scanSharedV1(tree,boundary.compileIgnoreV1(ports.ignore),signal,(entry:any)=>{if(entries.length>=max)throw Error("entry bound");entries.push(entry);},(path:string,mtime:number)=>directories.set(path,mtime));
 if(scan.refused.length)throw Error("refused path");
 const rows:Row[]=[],seen=new Set<string>(),stamps=new Map<string,string>();
 for(const entry of entries){
  signal?.throwIfAborted();const path=entry.path as string,target=join(tree,...path.split("/")),before=await lstat(target);
  if(before.mtimeMs!==entry.mtimeMs||before.size!==entry.bytes)throw Error("changed entry");
  let local:string;
  if(entry.kind==="file"){
   if(!before.isFile())throw Error("changed kind");
   const hash=await boundary.hashFileV1(target,{signal});if(!hash.stable||hash.bytes!==entry.bytes)throw Error("unstable file");local=hash.sha256;
  }else if(entry.kind==="link"){
   if(!before.isSymbolicLink())throw Error("changed kind");local=await readlink(target);if(local!==entry.target)throw Error("changed link");
  }else throw Error("unsupported kind");
  await ports.afterHash?.(path);
  const after=await lstat(target);if(stamp(before)!==stamp(after))throw Error("changed entry");
  stamps.set(path,stamp(after));seen.add(path);
  const raw=heads[path],head=raw===undefined?null:{...raw};
  rows.push({path,kind:entry.kind,local,mtimeMs:entry.mtimeMs,bytes:entry.bytes,executable:entry.executable,head,matches:head!==null&&(entry.kind==="file"?head.operation==="put"&&head.sha256===local:head.operation==="link"&&head.target===local)});
 }
 for(const [path,mtime] of directories){signal?.throwIfAborted();const info=await lstat(path?join(tree,...path.split("/")):tree);if(!info.isDirectory()||info.mtimeMs!==mtime)throw Error("changed directory");}
 for(const [path,expected] of stamps){signal?.throwIfAborted();if(stamp(await lstat(join(tree,...path.split("/"))))!==expected)throw Error("changed entry");}
 if(ports.pending()!==0||ports.epoch()!==epoch||JSON.stringify(ports.heads)!==headInput)throw Error("changed input");
 const missing=Object.entries(heads).filter(([path,head])=>head.operation!=="delete"&&!seen.has(path)).map(([path])=>path).sort();
 rows.sort((a,b)=>a.path.localeCompare(b.path));
 return {epoch,rows,missing};
}
