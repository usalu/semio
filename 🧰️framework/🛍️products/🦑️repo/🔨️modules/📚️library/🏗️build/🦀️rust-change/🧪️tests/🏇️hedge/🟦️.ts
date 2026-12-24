import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import workspaces from "../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {validateRustDocumentV1} from "../../🟦️.ts";
import {rustHedgeV1,type RustAfterV1} from "../../🚦️gate/🏇️hedge/🟦️.ts";
import {rustNativeBatcherV1} from "../../🌬️fanout/🟦️.ts";
import {rustGateV1,type RustFleetOutcomeV1} from "../../🚦️gate/🟦️.ts";

const clock=()=>{
 let now=0,serial=0;
 const timers:{at:number;serial:number;fire:()=>void}[]=[];
 const after:RustAfterV1=(milliseconds,signal)=>new Promise<void>(resolve=>{
  if(signal.aborted){resolve();return;}
  const row={at:now+milliseconds,serial:serial++,fire:()=>resolve()};
  timers.push(row);
  signal.addEventListener("abort",()=>{const at=timers.indexOf(row);if(at>=0)timers.splice(at,1);resolve();},{once:true});
 });
 const run=async(settled:()=>boolean):Promise<void>=>{
  for(;;){
   await new Promise<void>(done=>{setImmediate(done);});
   if(settled())return;
   timers.sort((a,b)=>a.at-b.at||a.serial-b.serial);
   const next=timers.shift();
   if(next===undefined)throw Error("nothing left to wait for");
   now=next.at;next.fire();
  }
 };
 return {after,run,seconds:()=>now/1000};
};

const decide=async(row:typeof fixture.cases[number])=>{
 const time=clock(),stop=new AbortController(),never=new AbortController().signal;
 if(row.cancelAt!==null)void time.after(row.cancelAt*1000,never).then(()=>stop.abort());
 let localStartsAt:number|null=null,outcome:{winner:string;endsAt:number}|undefined;
 const fleet=async(signal:AbortSignal,executing:()=>void):Promise<RustFleetOutcomeV1>=>{
  if(row.executingAt!==null)void time.after(row.executingAt*1000,signal).then(()=>{if(!signal.aborted)executing();});
  await time.after(row.fleetAnswersAt*1000,signal);
  if(signal.aborted)return {kind:"unavailable",reason:"cancelled",detail:""};
  return row.fleetAnswer==="done"?{kind:"done",worker:"g1-m03",seconds:1,exitCode:0,errors:{},built:[],tail:""}:{kind:"unavailable",reason:"no-idle-machine",detail:""};
 };
 const local=async(signal:AbortSignal):Promise<Readonly<{signal?:string}>>=>{
  localStartsAt=time.seconds();
  await time.after(row.localSeconds*1000,signal);
  if(signal.aborted)throw Object.assign(Error("cancelled"),{code:"cancelled"});
  return row.localKilled?{signal:"SIGKILL"}:{};
 };
 void rustHedgeV1({hedge:fixture.hedge,after:time.after,signal:stop.signal,fleet,local}).then(result=>{outcome={winner:result.kind,endsAt:time.seconds()};},error=>{outcome={winner:(error as {code?:string}).code??String(error),endsAt:time.seconds()};});
 await time.run(()=>outcome!==undefined);
 return {winner:outcome!.winner,localStartsAt,endsAt:outcome!.endsAt};
};

test("the hedge of a group follows the fixture (no eligible worker, a busy worker that frees up, cancel, a deadline during the compile) and an independent Python reading agrees",async()=>{
 expect(validateRustDocumentV1("Hedge",policy.gate.hedge)).toEqual([]);
 expect(validateRustDocumentV1("Hedge",{queuedSeconds:0,executingSeconds:1}).length).toBeGreaterThan(0);
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(python.status).toBe(0);
 const oracle=JSON.parse(python.stdout) as Record<string,unknown>;
 for(const row of fixture.cases){
  expect<Record<string,unknown>>({id:row.id,...await decide(row)}).toEqual({id:row.id,...row.expect});
  expect<Record<string,unknown>>({id:row.id,...oracle[row.id] as object}).toEqual({id:row.id,...row.expect});
 }
});

test("a shared local run ends only once every group in it is cancelled",async()=>{
 let shared:AbortSignal|undefined,finish=():void=>{};
 const batcher=rustNativeBatcherV1(request=>{shared=request.signal;return new Promise(done=>{finish=()=>done({exitCode:0,output:""});});},{sleep:async()=>{}});
 const first=new AbortController(),second=new AbortController(),group=(id:number)=>({id,crates:["c"+id],jobs:1,workspace:"Cargo.toml"});
 const runs=[first,second].map((stop,id)=>batcher({root:".",overlay:".",group:group(id),phase:"check",signal:stop.signal}));
 while(shared===undefined)await new Promise<void>(done=>{setImmediate(done);});
 first.abort();
 expect(shared.aborted).toBe(false);
 second.abort();
 expect(shared.aborted).toBe(true);
 finish();
 await Promise.all(runs);
});

test("the gate runs a group here when no worker starts it in time, says so in both languages and cancels the request",async()=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-rust-hedge-"));
 try{
  const edit=workspaces.edits[0]!.files as unknown as Record<string,string>,build=(name:string,files:Readonly<Record<string,string>>)=>{const root=join(directory,name);for(const [path,text] of Object.entries({...workspaces.workspace,...files})){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}return root;};
  const live=build("live",{}),overlay=build("overlay",edit);
  const changeset={stage:{version:1 as const,id:"stage",lane:"agent",title:"t",bases:{},deletes:[]},entries:Object.keys(edit).map(path=>({path,op:"write" as const,base:existsSync(join(live,path))?createHash("sha256").update(readFileSync(join(live,path))).digest("hex"):null,after:createHash("sha256").update(edit[path]!).digest("hex"),area:"other"})),bytes:new Map(Object.entries(edit).map(([path,text])=>[path,new TextEncoder().encode(text)] as const))};
  for(const [language,words] of [["en","no worker has started it after 60 s"],["de","nach 60 s hat kein Worker sie begonnen"]] as const){
   const notices:string[]=[];let withdrawn=false;
   const result=await rustGateV1({root:live,overlay,changeset,language},{environment:{},after:async()=>{},notice:line=>notices.push(line),
    fleet:request=>new Promise(resolve=>{request.signal!.addEventListener("abort",()=>{withdrawn=true;resolve({kind:"unavailable",reason:"cancelled",detail:""});},{once:true});}),
    local:async()=>({exitCode:0,output:JSON.stringify({reason:"compiler-artifact",package_id:"path+file:///x/base#0.1.0"})+"\n"})});
   expect(result.passed).toBe(true);expect(withdrawn).toBe(true);expect(notices.join("\n")).toContain(words);
  }
 }finally{rmSync(directory,{recursive:true,force:true});}
});
