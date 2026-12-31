/** 🧪️ The exchange of the launcher for the light front: every byte of input arrives once and in order, the process stays the same one, and a launch without the switch or without `execve` serves as it did. */
import {afterEach,describe,expect,test} from "bun:test";
import {spawn,spawnSync,type ChildProcessWithoutNullStreams} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createInterface} from "node:readline";
import {PassThrough,type Duplex} from "node:stream";
import {beginEarlyMcpInputV1,handoffEarlyMcpInputV1} from "../../../🚪️gateway/⏳️early/🟦️.ts";
import {MCP_FRONT_POLICY_V1} from "../../🤝️protocol/🟦️.ts";
import {replaceMcpLaunchWithFrontV1} from "../🟦️.ts";
import prelude from "../../../🚪️gateway/🧬️schema/🔣️.json";

const here=import.meta.dir,launcher=join(here,"👶️launcher.ts"),posix=process.platform!=="win32";
const cleanups:(()=>void|Promise<void>)[]=[];
afterEach(async()=>{for(const cleanup of cleanups.splice(0).reverse())await cleanup();});
const scratch=()=>{const directory=realpathSync(mkdtempSync(join(tmpdir(),"mcp-exchange-")));cleanups.push(()=>rmSync(directory,{recursive:true,force:true}));return directory;};
const until=async(condition:()=>boolean,label:string,milliseconds=20000)=>{const end=Date.now()+milliseconds;while(!condition()){if(Date.now()>end)throw Error("Timed out: "+label);await Bun.sleep(20);}};
const alive=(pid:number)=>{try{process.kill(pid,0);return true;}catch{return false;}};
const digest=(text:string)=>createHash("sha256").update(text).digest("hex");

function launch(extra:NodeJS.ProcessEnv={},preludeBytes?:string){
 const directory=scratch(),log=join(directory,"log.jsonl"),temporary=join(directory,"tmp"),gate=join(directory,"gate");mkdirSync(temporary);
 const environment:NodeJS.ProcessEnv={...process.env,SEMIO_MCP_LIGHT_FRONT:"on",HOME:directory,XDG_CACHE_HOME:join(directory,"cache"),TMPDIR:temporary,SEMIO_HOST_CAPACITY_DIRECTORY:join(directory,"capacity"),SEMIO_OS_MCP_BIN:"",MCP_EXCHANGE_GATE:gate,MCP_FRONT_TEST_LOG:log,
  MCP_FRONT_TEST:JSON.stringify({directory,resource:"native-fixed-image:exchange-test",command:process.execPath,args:[join(here,"../../🧪️tests/👶️server.ts")],copy:false}),...extra};
 for(const name of [MCP_FRONT_POLICY_V1.environment,MCP_FRONT_POLICY_V1.handover,"SEMIO_HOST_CAPACITY_GRANT","SEMIO_HOST_CAPACITY",prelude.definitions.NativePrelude.const.environment])delete environment[name];
 if(preludeBytes!==undefined)environment[prelude.definitions.NativePrelude.const.environment]=`3:${Buffer.byteLength(preludeBytes)}:0`;
 const child=spawn(process.execPath,[launcher,...MCP_FRONT_POLICY_V1.arguments],{env:environment,stdio:preludeBytes===undefined?["pipe","pipe","pipe"]:["pipe","pipe","pipe","pipe"]}) as ChildProcessWithoutNullStreams;
 if(preludeBytes!==undefined)(child.stdio[3] as Duplex).write(preludeBytes);
 let said="",raw="";child.stderr.on("data",data=>said+=data);
 const frames:{id?:number;method?:string;result?:any}[]=[];
 child.stdout.on("data",data=>raw+=data);
 createInterface({input:child.stdout}).on("line",line=>{try{frames.push(JSON.parse(line));}catch{}});
 const exited=new Promise<number|string>(done=>child.on("close",(code,signal)=>done(signal??code!)));
 const events=()=>existsSync(log)?readFileSync(log,"utf8").split("\n").filter(Boolean).map(line=>JSON.parse(line) as{event:string;pid:number;ppid?:number;id?:number}):[];
 cleanups.push(()=>{child.kill("SIGKILL");for(const row of events())if(alive(row.pid))process.kill(row.pid,"SIGKILL");});
 return {child,directory,temporary,events,frames,exited,said:()=>said,raw:()=>raw,open:()=>writeFileSync(gate,""),leftovers:()=>readdirSync(temporary).filter(name=>name.startsWith("semio-mcp-front-input-"))};
}

const line=(frame:object)=>JSON.stringify({jsonrpc:"2.0",...frame})+"\n";
const initialize=line({id:1,method:"initialize",params:{protocolVersion:"2025-06-18",capabilities:{},clientInfo:{name:"t",version:"0"}}});
const initialized=line({method:"notifications/initialized",params:{}});
const texts=new Map([[2,"a".repeat(10)],[3,"b".repeat(200000)],[4,"ü€".repeat(40000)],[5,"after"],[6,"c".repeat(100000)]]);
const echo=(id:number)=>line({id,method:"tools/call",params:{name:"echo",arguments:{text:texts.get(id)}}});
const command=(pid:number)=>spawnSync("ps",["-ww","-o","command=","-p",String(pid)],{env:{LC_ALL:"en_US.UTF-8"}}).stdout.toString();

async function answered(session:ReturnType<typeof launch>){
 const ids=[1,...texts.keys()];
 await until(()=>ids.every(id=>session.frames.some(frame=>frame.id===id&&!frame.method)),"answers: "+session.said());
 await Bun.sleep(200);
 expect(session.frames.filter(frame=>!frame.method).map(frame=>frame.id)).toEqual(ids);
 for(const[id,text]of texts) expect(session.frames.find(frame=>frame.id===id)!.result.content[0].text).toBe(digest(text));
 expect(session.events().filter(row=>row.event==="echo").map(row=>row.id)).toEqual([...texts.keys()]);
}

describe.skipIf(!posix)("exchange",()=>{
 for(const ending of ["end of input","SIGTERM"] as const)test(`input read before and after the exchange arrives once and in order; ${ending} ends the front`,async()=>{
  const session=launch(),all=initialize+initialized+echo(2)+echo(3)+echo(4),cut=all.length-30000;
  await until(()=>session.events().some(row=>row.event==="launcher"),"launcher");
  session.child.stdin.write(all.slice(0,cut));
  await Bun.sleep(300);session.open();
  session.child.stdin.write(all.slice(cut)+echo(5)+echo(6));
  await answered(session);
  const server=session.events().find(row=>row.event==="server")!;
  expect(session.events()[0]!.pid).toBe(session.child.pid!);
  expect(server.ppid).toBe(session.child.pid!);
  expect(command(session.child.pid!)).toContain("🪶️front/🟦️.ts");
  expect(session.leftovers()).toEqual([]);
  if(ending==="SIGTERM")session.child.kill("SIGTERM");else session.child.stdin.end();
  expect(await session.exited).toBe(ending==="SIGTERM"?143:0);
  await until(()=>session.events().every(row=>!alive(row.pid)),"processes");
  expect(session.leftovers()).toEqual([]);
 },60000);

 test("input that keeps arriving while the launcher is exchanged is neither lost nor doubled",async()=>{
  for(const delay of [0,3,20]){
   const session=launch();
   await until(()=>session.events().some(row=>row.event==="launcher"),"launcher");
   const all=initialize+initialized+[...texts.keys()].map(echo).join("");
   session.open();await Bun.sleep(delay);
   for(let at=0;at<all.length;at+=8191){session.child.stdin.write(all.slice(at,at+8191));await Bun.sleep(1);}
   await answered(session);
   session.child.stdin.end();
   expect(await session.exited).toBe(0);
  }
 },120000);

 test("what the native prelude had read stays ahead of the rest",async()=>{
  const session=launch({},initialize);
  await until(()=>session.events().some(row=>row.event==="launcher"),"launcher");
  session.child.stdin.write(initialized+echo(2)+echo(3));
  await Bun.sleep(100);session.open();
  session.child.stdin.write(echo(4)+echo(5)+echo(6));
  await answered(session);
  session.child.stdin.end();
  expect(await session.exited).toBe(0);
 },60000);

 for(const[name,extra,asked]of [["not set",{SEMIO_MCP_LIGHT_FRONT:undefined},false],["empty",{SEMIO_MCP_LIGHT_FRONT:""},false],["another value",{SEMIO_MCP_LIGHT_FRONT:"1"},false],["on without execve",{MCP_EXCHANGE_WITHOUT_EXECVE:"1"},true]] as const)test(`switch ${name}: the same process serves the client, with every byte and no hand-over file`,async()=>{
  const session=launch(extra),all=initialize+initialized+echo(2)+echo(3)+echo(4),cut=all.length-30000;
  await until(()=>session.events().some(row=>row.event==="launcher"),"launcher");
  session.child.stdin.write(all.slice(0,cut));
  await Bun.sleep(200);session.open();
  session.child.stdin.write(all.slice(cut)+echo(5)+echo(6));
  await answered(session);
  expect(session.events().find(row=>row.event==="goes-on")).toMatchObject({pid:session.child.pid!,exchange:asked});
  expect(session.events().find(row=>row.event==="server")!.ppid).toBe(session.child.pid!);
  expect(session.leftovers()).toEqual([]);
  session.child.stdin.end();
  expect(await session.exited).toBe(0);
 },60000);
});

describe("hand-over",()=>{
 const arguments_=[...MCP_FRONT_POLICY_V1.arguments],switched={SEMIO_MCP_LIGHT_FRONT:"on"};
 test.skipIf(!posix)("the input travels in a private file, and a refused call leaves the input and no file",async()=>{
  for(const sent of ["one\ntwo",""]){
   const input=new PassThrough(),seen:{mode?:number;text?:string;file?:string}={};
   beginEarlyMcpInputV1(input);
   if(sent)input.write(sent);
   await Bun.sleep(10);
   await replaceMcpLaunchWithFrontV1(arguments_,import.meta.url,{env:{...switched},input,execve:(_file,_args,env)=>{
    const file=env[MCP_FRONT_POLICY_V1.handover];
    if(file){seen.file=file;seen.mode=statSync(file).mode&0o777;seen.text=readFileSync(file,"utf8");}
    throw Error("refused");
   }});
   expect([seen.mode,seen.text]).toEqual(sent?[0o600,"null\n"+sent]:[undefined,undefined]);
   if(seen.file)expect(existsSync(seen.file)).toBe(false);
   input.end(" three");
   handoffEarlyMcpInputV1(input);
   const chunks:Buffer[]=[];for await(const chunk of input)chunks.push(chunk as Buffer);
   expect(Buffer.concat(chunks).toString()).toBe(sent+" three");
  }
 });
 test("only the front's own launch is exchanged",async()=>{
  let calls=0;
  const run=(args:readonly string[],env:NodeJS.ProcessEnv=switched)=>replaceMcpLaunchWithFrontV1(args,import.meta.url,{env,input:new PassThrough(),execve:()=>void calls++});
  await run([...arguments_,"--help"]);await run(["dev","mcp","http","os"]);await run(arguments_,{...switched,[MCP_FRONT_POLICY_V1.environment]:"1"});
  for(const env of [{},{SEMIO_MCP_LIGHT_FRONT:""},{SEMIO_MCP_LIGHT_FRONT:"ON"}])await run(arguments_,env);
  expect(calls).toBe(0);
  await run(arguments_);
  expect(calls).toBe(posix?1:0);
 });
});
