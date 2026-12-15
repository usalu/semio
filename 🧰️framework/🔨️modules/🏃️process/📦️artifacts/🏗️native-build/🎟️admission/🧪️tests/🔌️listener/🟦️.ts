/** 🔌️ Contract: a broker that is alive keeps accepting. A listener that stopped, whose socket file vanished or was replaced by a file nobody listens on is replaced on the same endpoint within `Policy.bounds.listenerCheckMilliseconds`, the replacement is told in English and German, and the socket files of ended brokers are removed.
 * @see ../../🟦️.ts (`startAdmissionBrokerV1`, `removeStaleBrokerEndpointsV1`)
 * @see ../../🦀️.rs (`admit_with_retries`, `unreachable_broker`) */
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {createConnection} from "node:net";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {expect,test} from "bun:test";
import {ADMISSION_POLICY_V1,brokerEndpointV1,formatListenerV1,removeStaleBrokerEndpointsV1,staleBrokerEndpointsV1,startAdmissionBrokerV1} from "../../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

const MiB=1<<20,common={available:()=>undefined,warden:()=>"calm" as const,cancels:()=>[],history:new Map()};
const reachable=(endpoint:string)=>new Promise<boolean>(done=>{const socket=createConnection(endpoint);socket.once("connect",()=>{socket.destroy();done(true);});socket.once("error",()=>done(false));});
const eventually=async(check:()=>boolean|Promise<boolean>,limit=6000)=>{const started=Date.now();while(!await check()&&Date.now()-started<limit)await new Promise(done=>setTimeout(done,20));return check();};
const directory=()=>mkdtempSync(join(tmpdir(),"semio-listener-"));

test("stale broker sockets: only a socket of an ended process goes",()=>{
 const live=new Set(cases.stale.live);
 expect(staleBrokerEndpointsV1(cases.stale.names,pid=>live.has(pid))).toEqual(cases.stale.expected);
});

test("stale broker sockets are removed from a directory, live and foreign files stay",()=>{
 const root=directory(),live=new Set(cases.stale.live);
 try{
  for(const name of cases.stale.names)writeFileSync(join(root,name),"");
  expect(removeStaleBrokerEndpointsV1(root,pid=>live.has(pid))).toEqual(cases.stale.expected);
  for(const name of cases.stale.names)expect(existsSync(join(root,name))).toBe(!cases.stale.expected.includes(name));
  expect(removeStaleBrokerEndpointsV1(join(root,"missing"))).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the name a broker gets is the name the stale sweep recognises",()=>{
 const name=brokerEndpointV1("linux","/tmp").slice("/tmp/".length);
 expect(staleBrokerEndpointsV1([name],()=>false)).toEqual([name]);
 expect(staleBrokerEndpointsV1([name],pid=>pid===process.pid)).toEqual([]);
});

for(const damage of cases.damage)test(`a live broker whose endpoint ${damage.name} accepts again, told in both languages`,async()=>{
 if(process.platform==="win32")return;
 const root=directory(),endpoint=join(root,"b.sock"),lines:string[]=[];
 const broker=await startAdmissionBrokerV1({physicalBytes:1024*MiB,reserveBytes:0,endpoint,...common,log:line=>lines.push(line),bounds:{listenerCheckMilliseconds:40,listenerProbeMilliseconds:500}});
 try{
  expect(await reachable(endpoint)).toBe(true);
  rmSync(endpoint,{force:true});
  if(damage.replacement==="file")writeFileSync(endpoint,"");
  const en=formatListenerV1("en","reopened",{endpoint,reason:"@"}).split("@")[0]!,de=formatListenerV1("de","reopened",{endpoint,reason:"@"}).split("@")[0]!;
  expect(await eventually(async()=>lines.some(line=>line.includes(en)&&line.includes(de))&&await reachable(endpoint))).toBe(true);
 }finally{await broker.close();rmSync(root,{recursive:true,force:true});}
});

test("a broker that closes removes its endpoint and stops watching it",async()=>{
 if(process.platform==="win32")return;
 const root=directory(),endpoint=join(root,"b.sock"),broker=await startAdmissionBrokerV1({physicalBytes:1024*MiB,reserveBytes:0,endpoint,...common,bounds:{listenerCheckMilliseconds:20}});
 try{
  await broker.close();
  await new Promise(done=>setTimeout(done,150));
  expect(existsSync(endpoint)).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("messages exist in both languages and the retry pauses of the scheduler outlast one check and one probe",()=>{
 for(const name of ["reopened","stale"] as const)expect(formatListenerV1("de",name,{})).not.toBe(formatListenerV1("en",name,{}));
 const source=readFileSync(new URL("../../🦀️.rs",import.meta.url),"utf8"),minimum=Number(/\.min\((\d+)\)\)\)\.map_err\(\|error\| unreachable_broker/u.exec(source)?.[1]);
 const pauses=Array.from({length:ADMISSION_POLICY_V1.bounds.attempts-1},(_,index)=>Math.min(2**(index+1),minimum)*1000).reduce((sum,pause)=>sum+pause,0);
 expect(pauses).toBeGreaterThan(ADMISSION_POLICY_V1.bounds.listenerCheckMilliseconds+ADMISSION_POLICY_V1.bounds.listenerProbeMilliseconds);
 expect(ADMISSION_POLICY_V1.bounds.backlog).toBeGreaterThan(128);
});

test("closing the broker retires clients that have not completed a request",async()=>{
 const row=cases.shutdown;
 const oracle=spawnSync(requireTestToolV1("python"),["-I","-c",`import json,sqlite3,sys; row=json.load(sys.stdin); print(json.dumps(sqlite3.connect(':memory:').execute("select count(*), coalesce(sum(case when json_valid(value) then length(value) else 0 end), 0) from json_each(?)",(json.dumps(row['requests']),)).fetchone()))`],{input:JSON.stringify(row),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual([row.closed,row.replyBytes]);
 const broker=await startAdmissionBrokerV1({physicalBytes:1024*MiB,reserveBytes:0,...common});
 const clients=row.requests.map(()=>createConnection(broker.endpoint));
 let closed=0,replyBytes=0,settled=false,stop:Promise<void>|undefined;
 try{
  await Promise.all(clients.map((socket,index)=>new Promise<void>((ready,fail)=>{
   socket.on("data",chunk=>{replyBytes+=chunk.length;});
   socket.once("close",()=>{closed++;});
   socket.once("error",fail);
   socket.once("connect",()=>{const request=row.requests[index]!;if(request)socket.write(request,()=>ready());else ready();});
  })));
  stop=broker.close().then(()=>{settled=true;});
  expect(await eventually(()=>settled&&closed===row.closed,600)).toBe(true);
  expect([closed,replyBytes]).toEqual([row.closed,row.replyBytes]);
 }finally{
  for(const socket of clients)socket.destroy();
  await (stop??broker.close());
 }
});
