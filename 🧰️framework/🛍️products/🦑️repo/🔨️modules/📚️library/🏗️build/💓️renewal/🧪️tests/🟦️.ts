/** 💓️ Contract: no long-lived link of the build waits unbounded. A real TCP service that drops the connection, stays silent, shows life by a heartbeat or resumes a partly delivered answer is renewed, resumed or given up within the declared bounds; a run that ignores its signal still ends at the deadline; a cancellation is the caller's own reason; every renewal and the final failure are told in English and German; and for each link of the build (graph service, capacity broker, cache sidecar, scheduler) the numbers it really uses satisfy the declared invariants.
 * @see ../🟦️.ts
 * @see ../🧬️schema/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {createConnection,createServer,type Server,type Socket} from "node:net";
import {RENEWAL_DEFAULTS_V1,RENEWAL_LINKS_V1,RenewalFailedErrorV1,renewalTextV1,renewedLinkV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {HOST_POLICY_V1} from "../../🏡️resident/📨️protocol/🎚️policy/🟨️.mjs";
import {HOST_LOST_START_RESTARTS_V1} from "../../🏡️resident/🚪️client/🛰️plan/🟨️.mjs";
import {OFFLOAD_POLICY_V1} from "../../🌐️remote-execution/🚀️offload/📐️policy/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import {NX_PROBE_BACKOFF_MILLISECONDS_V1,NX_PROBE_RETRIES_V1} from "../../🌐️remote-cache/🧶️nx/🟦️.ts";

const servers:Server[]=[],sockets=new Set<Socket>();
afterAll(()=>{for(const socket of sockets)socket.destroy();for(const server of servers)server.close();});
const listen=(onConnection:(socket:Socket,count:number)=>void):Promise<{port:number;connections:()=>number}>=>new Promise(done=>{
 let count=0;const server=createServer(socket=>{sockets.add(socket);socket.on("close",()=>sockets.delete(socket));socket.on("error",()=>undefined);onConnection(socket,++count);});
 servers.push(server);server.listen(0,"127.0.0.1",()=>done({port:(server.address() as {port:number}).port,connections:()=>count}));
});
const lost=(message:string)=>Object.assign(new Error(message),{lost:true});
const pause=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));

function exchange(port:number,request:string,attempt:{heard():void;signal:AbortSignal;resume:unknown;keep(token:unknown):void}):Promise<string>{
 return new Promise((resolve,reject)=>{
  const socket=createConnection({port,host:"127.0.0.1"});let text="";
  const end=(error:Error):void=>{socket.destroy();reject(error);};
  attempt.signal.addEventListener("abort",()=>end(attempt.signal.reason as Error),{once:true});
  socket.on("connect",()=>socket.write(request+" "+String(attempt.resume??0)+"\n"));
  socket.on("data",chunk=>{attempt.heard();text+=chunk.toString();for(const line of text.split("\n").slice(0,-1)){if(line.startsWith("part:"))attempt.keep(Number(line.slice(5)));if(line.startsWith("done:")){socket.destroy();resolve(line.slice(5));return;}}});
  socket.on("error",error=>end(lost(error.message)));
  socket.on("close",()=>end(lost("connection closed before the answer")));
 });
}

test("a connection that drops twice is renewed twice and the third one is answered; each renewal is told in both languages",async()=>{
 const server=await listen((socket,count)=>{socket.once("data",()=>{if(count<=2)socket.destroy();else socket.end("done:answer\n");});});
 const said:string[]=[],slept:number[]=[];
 const answer=await renewedLinkV1({name:"graph service",backoffInitialMilliseconds:40,backoffMaximumMilliseconds:100},attempt=>exchange(server.port,"ask",attempt),{say:line=>said.push(line),sleep:async milliseconds=>{slept.push(milliseconds);}});
 expect(answer).toBe("answer");
 expect(server.connections()).toBe(3);
 expect(slept).toEqual([40,80]);
 expect(said.length).toBe(2);
 expect(said[0]).toBe("The connection to the graph service dropped (connection closed before the answer); connecting again (2 of 4). / Die Verbindung zu graph service brach ab (connection closed before the answer); sie wird erneuert (2 von 4).");
});

test("a partly delivered answer is resumed from what the last attempt kept, not started again",async()=>{
 const asked:string[]=[];
 const server=await listen((socket,count)=>{socket.once("data",chunk=>{asked.push(chunk.toString().trim());if(count===1){socket.write("part:5\n");setTimeout(()=>socket.destroy(),10);}else socket.end("done:rest\n");});});
 const answer=await renewedLinkV1({name:"scheduler"},attempt=>exchange(server.port,"wait",attempt),{sleep:async()=>undefined});
 expect(answer).toBe("rest");
 expect(asked).toEqual(["wait 0","wait 5"]);
});

test("a service that stays silent is given up after the declared tries inside the bound, with a bilingual reason; one that shows life by a heartbeat is not",async()=>{
 const quiet=await listen(()=>undefined),said:string[]=[],started=Date.now();
 const failure=await renewedLinkV1({name:"cache sidecar",silenceMilliseconds:80,maximumAttempts:3,backoffInitialMilliseconds:10,backoffMaximumMilliseconds:20},attempt=>exchange(quiet.port,"ask",attempt),{say:line=>said.push(line)}).then(()=>undefined,error=>error as RenewalFailedErrorV1);
 expect(failure).toBeInstanceOf(RenewalFailedErrorV1);
 expect([failure!.reason,failure!.attempts,failure!.link]).toEqual(["exhausted",3,"cache sidecar"]);
 expect(Date.now()-started).toBeLessThan(3000);
 expect(quiet.connections()).toBe(3);
 expect(said[0]).toBe("The cache sidecar sent nothing for 1 s; connecting again (2 of 3). / Die Verbindung zu cache sidecar blieb 1 s still; sie wird erneuert (2 von 3).");
 expect(failure!.message).toBe("The cache sidecar did not answer after 3 tries in 1 s (silent); going on without it. / cache sidecar antwortete nach 3 Versuchen in 1 s nicht (silent); es geht ohne den Dienst weiter.");
 const beating=await listen(socket=>{socket.once("data",()=>{const timer=setInterval(()=>socket.write(".\n"),20);setTimeout(()=>{clearInterval(timer);socket.end("done:late\n");},400);});});
 expect(await renewedLinkV1({name:"graph service",silenceMilliseconds:1500},attempt=>exchange(beating.port,"ask",attempt))).toBe("late");
 expect(beating.connections()).toBe(1);
});

test("a run that ignores its signal and never settles still ends at the deadline with a typed bilingual failure",async()=>{
 const started=Date.now(),said:string[]=[];
 const failure=await renewedLinkV1({name:"capacity broker",silenceMilliseconds:60000,deadlineMilliseconds:150},()=>new Promise<never>(()=>undefined),{say:line=>said.push(line)}).then(()=>undefined,error=>error as RenewalFailedErrorV1);
 expect(failure).toBeInstanceOf(RenewalFailedErrorV1);
 expect(failure!.reason).toBe("deadline");
 expect(Date.now()-started).toBeLessThan(2000);
 expect(said).toEqual([failure!.message]);
 expect(failure!.message).toBe("The capacity broker used up its time of 1 s; going on without it. / capacity broker hat seine Zeit von 1 s aufgebraucht; es geht ohne den Dienst weiter.");
});

test("a cancellation is the caller's own reason and starts no further attempt; a failure that is no drop is thrown as it is after one attempt",async()=>{
 const controller=new AbortController();let runs=0;
 const running=renewedLinkV1({name:"scheduler"},async attempt=>{runs++;await new Promise((_ok,fail)=>attempt.signal.addEventListener("abort",()=>fail(attempt.signal.reason)));return 1;},{signal:controller.signal});
 await pause(20);controller.abort(new Error("stopped by the user"));
 await expect(running).rejects.toThrow("stopped by the user");
 expect(runs).toBe(1);
 let refused=0;
 await expect(renewedLinkV1({name:"graph service"},async()=>{refused++;throw Object.assign(new Error("invalid request"),{code:"invalid"});})).rejects.toThrow("invalid request");
 expect(refused).toBe(1);
});

test("the pause grows by doubling up to its ceiling and the tries never exceed the declared maximum",async()=>{
 const slept:number[]=[];let runs=0;
 const failure=await renewedLinkV1({name:"graph service",maximumAttempts:6,backoffInitialMilliseconds:100,backoffMaximumMilliseconds:350},async()=>{runs++;throw lost("down");},{sleep:async milliseconds=>{slept.push(milliseconds);}}).then(()=>undefined,error=>error as RenewalFailedErrorV1);
 expect(slept).toEqual([100,200,350,350,350]);
 expect(runs).toBe(6);
 expect(failure!.attempts).toBe(6);
});

test("the declared defaults, links and texts are the ones the schema states",()=>{
 expect(RENEWAL_DEFAULTS_V1).toEqual({silenceMilliseconds:30000,maximumAttempts:4,backoffInitialMilliseconds:250,backoffMaximumMilliseconds:5000,deadlineMilliseconds:300000});
 expect(RENEWAL_LINKS_V1.map(row=>row.id)).toEqual(["graph-service","capacity-broker","cache-sidecar","scheduler"]);
 expect(Object.keys(schema.definitions.Texts.const.en).sort()).toEqual(Object.keys(schema.definitions.Texts.const.de).sort());
 expect(renewalTextV1("deadline",{link:"x",seconds:2})).toContain(" / ");
});

type Facts={silence:number;heartbeat?:number;reconnects:number;bound:number};
const facts:Record<string,Facts>={
 "graph-service":{silence:HOST_POLICY_V1.planSilenceMilliseconds,heartbeat:HOST_POLICY_V1.requestKeepaliveMilliseconds,reconnects:HOST_POLICY_V1.reattachMaximum+HOST_POLICY_V1.generationFollowMaximum+HOST_LOST_START_RESTARTS_V1.maximum,bound:HOST_POLICY_V1.quietHoldMilliseconds},
 "capacity-broker":{silence:UNIT_CACHE_POLICY_V1.broker.timeoutMilliseconds,reconnects:UNIT_CACHE_POLICY_V1.broker.recallAttempts,bound:UNIT_CACHE_POLICY_V1.broker.headroomMaximumWaitMilliseconds},
 "cache-sidecar":{silence:1500,reconnects:NX_PROBE_RETRIES_V1,bound:NX_PROBE_RETRIES_V1*(1500+NX_PROBE_BACKOFF_MILLISECONDS_V1*NX_PROBE_RETRIES_V1)},
 "scheduler":{silence:OFFLOAD_POLICY_V1.deadline.silenceMilliseconds,reconnects:OFFLOAD_POLICY_V1.limits.repairRounds+1,bound:OFFLOAD_POLICY_V1.timeouts.rideThroughMilliseconds},
};

for(const link of RENEWAL_LINKS_V1)test("link "+link.id+": its real numbers satisfy the declared invariants",()=>{
 const row=facts[link.id]!;
 expect(schema.definitions.Invariants.const.length).toBe(4);
 expect(Number.isFinite(row.silence)&&row.silence>0).toBe(true);
 if(row.heartbeat!==undefined)expect(row.heartbeat*3).toBeLessThanOrEqual(row.silence);
 expect(Number.isFinite(row.reconnects)&&row.reconnects>0).toBe(true);
 expect(Number.isFinite(row.bound)&&row.bound>0).toBe(true);
 expect(link.heartbeat.length>0&&link.resume.length>0).toBe(true);
});
