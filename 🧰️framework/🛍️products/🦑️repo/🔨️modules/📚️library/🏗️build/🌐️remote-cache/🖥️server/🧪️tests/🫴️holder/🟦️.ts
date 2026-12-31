/** 🫴️ Contract: a running cache server keeps one file of its directory open, so whoever asks whether the folder above it is in use hears `open-file` from this process, also while nothing is asked of the server; after its end, orderly or killed, nobody holds it.
 * @see ../../🟦️.ts, ../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🔎️holders/🟨️.mjs `partitionUseV1` */
import {afterEach,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync} from "node:fs";
import {createServer} from "node:net";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {partitionUseV1} from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🔎️holders/🟨️.mjs";
import {holdRemoteCacheDirectoryV1,REMOTE_CACHE_HOLDER_FILE_V1} from "../../🟦️.ts";

const serve=join(import.meta.dir,"..","🔁️restart","🚀️serve.ts"),scratch:string[]=[],children:ReturnType<typeof Bun.spawn>[]=[];
afterEach(()=>{for(const child of children.splice(0))child.kill("SIGKILL");for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const free=():Promise<number>=>new Promise(resolve=>{const server=createServer();server.listen(0,"127.0.0.1",()=>{const port=(server.address() as {port:number}).port;server.close(()=>resolve(port));});});
const partition=():Readonly<{base:string;store:string}>=>{const base=realpathSync(mkdtempSync(join(tmpdir(),"cache-holder-"))),store=join(base,"m","fleet","cache-server");scratch.push(base);mkdirSync(store,{recursive:true});return{base,store};};
const start=async(directory:string)=>{
 const child=Bun.spawn([process.execPath,serve],{stdout:"pipe",stderr:"inherit",env:{...process.env,CACHE_DIRECTORY:directory,CACHE_PORT:String(await free())}});children.push(child);
 const reader=child.stdout.getReader();let text="";
 while(!text.includes("listening")){const row=await reader.read();if(row.done)throw Error("the cache server did not start");text+=new TextDecoder().decode(row.value);}
 reader.releaseLock();return child;
};
const holders=(base:string)=>{const use=partitionUseV1({paths:[base],quietMs:0,timeoutMs:30_000}) as {state:string;holders?:readonly {by:string;path:string;pid?:number}[]};return{state:use.state,open:(use.holders??[]).filter(row=>row.by==="open-file").map(row=>[row.pid,row.path])};};

test.skipIf(process.platform==="win32")("an idle server is seen through its open file, an ended one is not",async()=>{
 for(const end of ["SIGTERM","SIGKILL"] as const){
  const {base,store}=partition(),server=await start(store);
  await Bun.sleep(300);
  const seen=holders(base);
  expect(seen.state).toBe("in-use");expect(seen.open).toContainEqual([server.pid,join(store,"v1",REMOTE_CACHE_HOLDER_FILE_V1)]);
  server.kill(end);await server.exited;
  expect(holders(base).open).toEqual([]);
 }
},120_000);

test.skipIf(process.platform==="win32")("lsof, asked for the one file, names the holder and nobody after the release",()=>{
 const {store}=partition(),letGo=holdRemoteCacheDirectoryV1(store),ask=()=>spawnSync("lsof",["-t","--",join(store,REMOTE_CACHE_HOLDER_FILE_V1)],{encoding:"utf8"}).stdout.trim();
 expect(ask()).toBe(String(process.pid));letGo();letGo();expect(ask()).toBe("");
});
