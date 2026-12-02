import {spawn} from "node:child_process";
import {EventEmitter} from "node:events";
import {mkdirSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {PassThrough} from "node:stream";
import {pathToFileURL} from "node:url";
const root=process.cwd(),load=async(path:string)=>import(pathToFileURL(join(root,path)).href);
const {findInstalledResidentWatcherV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔭️watch/🏗️provision/🔌️tools/🟨️.mjs");
const {superviseStudioWatchV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧩️os/👁️watch/🧵️supervision/🟦️.ts");
const watcher=await findInstalledResidentWatcherV1(root);if(!watcher)throw Error("No installed watcher");
const bundle=resolve(import.meta.dir,"🗑️generated","os-watch-smoke-"+process.pid);mkdirSync(bundle,{recursive:true});
class Reader extends EventEmitter {stdin=new PassThrough();stdout=new PassThrough();exitCode:number|null=null;signalCode:null=null;constructor(){super();this.stdin.on("finish",()=>{this.exitCode=0;this.emit("close",0,null);});}kill(){this.exitCode=1;this.emit("close",1,null);return true;}}
const reader=new Reader(),controller=new AbortController();let pending="",seenReady=false,resolveReady:()=>void=()=>{},resolveChange:()=>void=()=>{};
const ready=new Promise<void>(resolve=>resolveReady=resolve),change=new Promise<void>(resolve=>resolveChange=resolve);
reader.stdin.on("data",chunk=>{pending+=chunk.toString();let at:number;while((at=pending.indexOf("\n"))>=0){const line=JSON.parse(pending.slice(0,at));pending=pending.slice(at+1);if(line.ready===true){seenReady=true;resolveReady();}else if(line.paths?.some((row:{path:string})=>row.path==="space.space.pack"))resolveChange();}});
const running=superviseStudioWatchV1({watcher,executable:process.execPath,bundle,cwd:root,args:["--watch"],env:process.env,signal:controller.signal,spawnProcess:((name:string,args:string[],options:object)=>name===watcher?spawn(name,args,options):reader) as never});
const limit=<T>(promise:Promise<T>)=>Promise.race([promise,new Promise<never>((_,reject)=>setTimeout(()=>reject(Error("Smoke timed out")),15000))]);
try{await limit(ready);writeFileSync(join(bundle,"space.space.pack"),"watch smoke");await limit(change);controller.abort();await limit(running);if(!seenReady||reader.exitCode!==0)throw Error("Incomplete shutdown");console.log("Native watcher handshake, change forwarding and EOF shutdown passed");}finally{controller.abort();await running.catch(()=>undefined);rmSync(bundle,{recursive:true,force:true});}
