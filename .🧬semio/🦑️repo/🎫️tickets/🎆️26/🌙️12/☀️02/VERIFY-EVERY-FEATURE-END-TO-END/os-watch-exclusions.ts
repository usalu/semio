import {spawn} from "node:child_process";
import {EventEmitter} from "node:events";
import {mkdirSync,rmSync,writeFileSync,renameSync} from "node:fs";
import {join,resolve} from "node:path";
import {PassThrough} from "node:stream";
import {pathToFileURL} from "node:url";
const root=process.cwd(),load=async(path:string)=>import(pathToFileURL(join(root,path)).href);
const {findInstalledResidentWatcherV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔭️watch/🏗️provision/🔌️tools/🟨️.mjs");
const {superviseStudioWatchV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧩️os/👁️watch/🧵️supervision/🟦️.ts");
const watcher=await findInstalledResidentWatcherV1(root);if(!watcher)throw Error("No installed watcher");
const bundle=resolve(import.meta.dir,"🗑️generated","os-watch-exclusions-"+process.pid);for(const path of ["runs","cache","artifacts"])mkdirSync(join(bundle,path),{recursive:true});
class Reader extends EventEmitter {stdin=new PassThrough();stdout=new PassThrough();exitCode:number|null=null;signalCode:null=null;constructor(){super();this.stdin.on("finish",()=>{this.exitCode=0;this.emit("close",0,null);});}kill(){this.exitCode=1;this.emit("close",1,null);return true;}}
const reader=new Reader(),controller=new AbortController(),events:any[]=[];let pending="",ready=false;
reader.stdin.on("data",chunk=>{pending+=chunk.toString();let at:number;while((at=pending.indexOf("\n"))>=0){const line=JSON.parse(pending.slice(0,at));pending=pending.slice(at+1);if(line.ready===true)ready=true;else events.push(line);}});
const running=superviseStudioWatchV1({watcher,executable:process.execPath,bundle,cwd:root,args:["--watch"],env:process.env,signal:controller.signal,spawnProcess:((name:string,args:string[],options:object)=>name===watcher?spawn(name,args,options):reader) as never});
const delay=(ms:number)=>new Promise(resolve=>setTimeout(resolve,ms));
async function until(check:()=>boolean){for(let i=0;i<150&&!check();i++)await delay(100);if(!check())throw Error("Native watch deadline exceeded");}
try{await until(()=>ready);writeFileSync(join(bundle,"runs","run.pack"),"result");writeFileSync(join(bundle,"cache","cache.pack"),"cached");await delay(1000);writeFileSync(join(bundle,"artifacts","input.pack"),"authored");await until(()=>events.some(event=>event.paths.some((row:any)=>row.path==="artifacts/input.pack")));renameSync(join(bundle,"artifacts","input.pack"),join(bundle,"artifacts","renamed.pack"));await until(()=>events.some(event=>event.paths.some((row:any)=>row.path==="artifacts/renamed.pack")));await delay(1000);if(events.some(event=>event.paths.some((row:any)=>/^(runs|cache)(\/|$)/.test(row.path))))throw Error("Output/cache event escaped native exclusion");controller.abort();await running;if(reader.exitCode!==0)throw Error("Runner did not receive EOF");console.log(JSON.stringify({ready,events,exitCode:reader.exitCode}));}finally{controller.abort();await running.catch(()=>undefined);rmSync(bundle,{recursive:true,force:true});}
