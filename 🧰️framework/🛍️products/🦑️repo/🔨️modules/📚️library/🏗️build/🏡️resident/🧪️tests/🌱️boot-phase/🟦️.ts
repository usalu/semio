/** 🌱️ Contract: while the client waits for a starting graph service it names the phase the service reports in its log (the files it walked included), in both languages, and falls back to the plain wait text while the service has said none.
 * @see ../../🚪️client/🛰️plan/🟨️.mjs */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,join} from "node:path";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {connectHostV1} from "../../🚪️client/🛰️plan/🟨️.mjs";

const platform=process.platform==="win32"?"win32":"linux",base=platform==="win32"?tmpdir():"/tmp";
const privateEnvironment=(directory:string):Record<string,string>=>platform==="win32"?{LOCALAPPDATA:directory}:{XDG_RUNTIME_DIR:directory};

const waitWith=async(log:string|undefined,observeStartupLock?:(path:string)=>void):Promise<Record<string,string>|undefined>=>{
 const directory=mkdtempSync(join(base,"boot-phase-")),controller=new AbortController();let told:Record<string,string>|undefined;
 try{
  await connectHostV1({
   implementation:basename(directory)+"-boot",environment:privateEnvironment(directory),platform,languages:["en","de"],signal:controller.signal,
   spawnService:async({runtime}:{runtime:{log:string;lock:string}})=>{observeStartupLock?.(runtime.lock);if(log!==undefined)writeFileSync(runtime.log,log);return{alive:()=>true};},
   onProgress:frame=>{if(frame.message?.en?.includes("Waiting for the repo graph service")){told??=frame.message;controller.abort();}},
  }).catch(()=>undefined);
  return told;
 }finally{rmSync(directory,{recursive:true,force:true});}
};

test("the wait names the boot phase of the service and the files it walked, in both languages",async()=>{
 let kernelWitnessed=false;
 const said=await waitWith("noise\n[repo] still working after 5 s; last phase started: source.capture\n[repo] still working after 10 s; last phase started: source.capture (walked 432 files, now some/path.ts)\n",path=>{
  if(process.platform==="win32")return;
  const observer=spawnSync("python3",["-I","-c","import fcntl,sys\nwith open(sys.argv[1], 'rb') as f:\n try: fcntl.flock(f, fcntl.LOCK_SH | fcntl.LOCK_NB)\n except BlockingIOError: sys.exit(0)\n sys.exit(1)",path],{encoding:"utf8"});
  kernelWitnessed=observer.status===0;
 });
 if(process.platform!=="win32")expect(kernelWitnessed).toBe(true);
 expect(said?.en).toMatch(/^Waiting for the repo graph service \(\d+ ms\); it is in source\.capture \(432 files\)\.$/u);
 expect(said?.de).toMatch(/^Warte auf den Repo-Graphdienst \(\d+ ms\); er befindet sich in source\.capture \(432 files\)\.$/u);
});

test("a service that has said no phase leaves the plain wait text, and a later phase replaces the earlier one",async()=>{
 const plain=await waitWith("[script] {\"owner\":\"repository:build\"}\n");
 expect(plain?.en).toMatch(/^Waiting for the repo graph service \(\d+ ms\)\.$/u);
 const later=await waitWith("[repo] still working after 5 s; last phase started: source.capture\n[repo] still working after 50 s; last phase started: source.served\n");
 expect(later?.en).toContain("it is in source.served.");
});

test("the wait names the newest report of the service and never a phase it has finished",async()=>{
 for(const row of fixture.cases){
  const said=await waitWith(row.log),literal=(text:string)=>new RegExp("^"+text.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&").replace("\\{ms\\}","\\d+")+"$","u");
  expect(said?.en,row.name).toMatch(literal(row.en));
  expect(said?.de,row.name).toMatch(literal(row.de));
 }
});
