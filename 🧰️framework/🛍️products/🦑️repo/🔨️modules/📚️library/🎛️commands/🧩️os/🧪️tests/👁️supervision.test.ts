import {expect,test} from "bun:test";
import {PassThrough,Readable,Writable} from "node:stream";
import {EventEmitter} from "node:events";
import {spawn} from "node:child_process";
import {resolve} from "node:path";
import cases from "./👁️watch-frames.json";
import {forwardStudioFramesV1,superviseStudioWatchV1} from "../👁️watch/🧵️supervision/🟦️.ts";

const source=(rows:unknown[])=>Readable.from(rows.map(row=>Buffer.from(JSON.stringify(row)+"\n")));

test("ready precedes ordered fixture events and writes wait for backpressure",async()=>{
 const writes:string[]=[],starts:string[]=[];
 const input=new Writable({highWaterMark:1,write(chunk,_encoding,done){setTimeout(()=>{writes.push(chunk.toString());done();},1);}});
 await forwardStudioFramesV1(source(cases.map(row=>row.frame)),()=>{starts.push("ready");return input;});
 expect(starts).toEqual(["ready"]);
 expect(writes.map(row=>JSON.parse(row))).toEqual([{version:1,ready:true},...cases.slice(1).map(row=>row.event)]);
});

test("a batch before ready, duplicate ready, malformed and incomplete frames are refused",async()=>{
 const sink=()=>new Writable({write(_chunk,_encoding,done){done();}});
 for(const stream of [source([{v:1,t:"batch",c:[]}]),source([{v:1,t:"ready"},{v:1,t:"ready"}]),Readable.from([Buffer.from("not json\n")]),Readable.from([Buffer.from("{")])]){
  await expect(forwardStudioFramesV1(stream,sink)).rejects.toThrow();
 }
});


test("supervision waits for ready and cancellation closes both owned processes",async()=>{
 class Fake extends EventEmitter{
  stdout=new PassThrough();stdin=new PassThrough();exitCode:number|null=null;signalCode:null=null;
  constructor(){super();this.stdin.on("finish",()=>{this.stdout.end();this.exitCode=0;this.emit("close",0,null);});}
  kill(){this.exitCode=1;this.emit("close",1,null);return true;}
 }
 const watcher=new Fake(),runner=new Fake(),spawned:string[]=[],received:string[]=[];
 runner.stdin.on("data",chunk=>received.push(chunk.toString()));
 const controller=new AbortController();
 const run=superviseStudioWatchV1({watcher:"/watcher",executable:"/runner",bundle:"/bundle.studio",cwd:"/",args:["--watch"],env:{},signal:controller.signal,spawnProcess:((name:string)=>{spawned.push(name);return name==="/watcher"?watcher:runner;}) as never});
 expect(spawned).toEqual(["/watcher"]);
 watcher.stdout.write(JSON.stringify(cases[0]!.frame)+"\n"+JSON.stringify(cases[1]!.frame)+"\n");
 await new Promise(resolve=>setTimeout(resolve,20));
 expect(spawned).toEqual(["/watcher","/runner"]);
 expect(received.map(row=>JSON.parse(row))).toEqual([{version:1,ready:true},cases[1]!.event]);
 controller.abort();await run;
 expect(watcher.exitCode).toBe(0);expect(runner.exitCode).toBe(0);
});


test("malformed native input closes the runner and reports failure",async()=>{
 class Fake extends EventEmitter{
  stdout=new PassThrough();stdin=new PassThrough();exitCode:number|null=null;signalCode:null=null;
  constructor(){super();this.stdin.on("finish",()=>{this.stdout.end();this.exitCode=0;this.emit("close",0,null);});}
  kill(){this.exitCode=1;this.emit("close",1,null);return true;}
 }
 const watcher=new Fake(),runner=new Fake(),controller=new AbortController();
 const run=superviseStudioWatchV1({watcher:"/watcher",executable:"/runner",bundle:"/bundle.studio",cwd:"/",args:["--watch"],env:{},signal:controller.signal,spawnProcess:((name:string)=>name==="/watcher"?watcher:runner) as never});
 watcher.stdout.write(JSON.stringify(cases[0]!.frame)+"\ninvalid\n");
 await expect(run).rejects.toThrow();expect(watcher.exitCode).toBe(0);expect(runner.exitCode).toBe(0);
});


test("unexpected watcher and runner exits report failure and clean up their peer",async()=>{
 class Fake extends EventEmitter{
  stdout=new PassThrough();stdin=new PassThrough();exitCode:number|null=null;signalCode:null=null;
  constructor(){super();this.stdin.on("finish",()=>{if(this.exitCode===null){this.exitCode=0;this.stdout.end();this.emit("close",0,null);}});}
  exit(code:number){this.exitCode=code;this.stdout.end();this.emit("close",code,null);}
  kill(){this.exit(1);return true;}
 }
 for(const failing of ["watcher","runner","runner-zero"]){
  const watcher=new Fake(),runner=new Fake(),controller=new AbortController();let started=false;
  const run=superviseStudioWatchV1({watcher:"/watcher",executable:"/runner",bundle:"/bundle.studio",cwd:"/",args:["--watch"],env:{},signal:controller.signal,spawnProcess:((name:string)=>{if(name==="/runner")started=true;return name==="/watcher"?watcher:runner;}) as never});
  if(failing!=="watcher"){watcher.stdout.write(JSON.stringify(cases[0]!.frame)+"\n");await new Promise(resolve=>setTimeout(resolve,10));expect(started).toBe(true);runner.exit(failing==="runner"?7:0);}
  else watcher.exit(3);
  await expect(run).rejects.toThrow(failing==="watcher"?"Native watcher exited":"OS runner exited: "+(failing==="runner"?7:0));
  if(failing!=="watcher")expect(watcher.exitCode).toBe(0);else expect(started).toBe(false);
 }
});

test("real child runner exit zero stops the watch with an error",async()=>{
 const watcher=resolve("watcher"),runner=resolve("runner"),children:ReturnType<typeof spawn>[]=[];
 const start=(name:string)=>{const script=name===watcher?'process.stdout.write(JSON.stringify({v:1,t:"ready"})+String.fromCharCode(10));process.stdin.resume();process.stdin.on("end",()=>process.exit(0));':'process.exit(0)';const child=spawn(process.execPath,["-e",script],{stdio:["pipe","pipe","pipe"],windowsHide:true});children.push(child);return child;};
 try{await expect(superviseStudioWatchV1({watcher,executable:runner,bundle:resolve("bundle.studio"),cwd:process.cwd(),args:["--watch"],env:process.env,signal:AbortSignal.timeout(30000),spawnProcess:start as never})).rejects.toThrow("OS runner exited: 0");expect(children).toHaveLength(2);expect(children.every(child=>child.exitCode!==null)).toBe(true);}finally{for(const child of children)if(child.exitCode===null)child.kill();}
},40000);
