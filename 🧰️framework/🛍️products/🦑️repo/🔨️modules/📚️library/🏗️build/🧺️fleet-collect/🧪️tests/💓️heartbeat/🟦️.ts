/** 💓️ Contract: a running collection keeps its result alive on its own. A collector that never calls `advance` (a long scan or a child process) is not stalled: the run publishes `running` again every `pollMilliseconds` and the requester never derives `expired` while the worker lives; a collector that blocks is bounded by the same stall window.
 * @see ../../🟦️.ts */
import{expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{FLEET_COLLECT_POLICY_V1 as P,createFleetCollectRequestV1,fleetCollectNamesV1,fleetCollectStateV1,readFleetCollectResultV1,runFleetCollectRequestV1,writeFleetCollectRequestV1}from"../../🟦️.ts";

const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
const signing=(origin:string)=>({sign:(role:string,label:string,text:string)=>({origin,signature:hash(origin+role+label+text)}),verify:async(who:string,role:string,label:string,text:string,sig:string)=>sig===hash(who+role+label+text)});

test("a collector that never advances still refreshes the result, so the stall window never closes on a living worker",async()=>{
 const files=new Map<string,string>(),key=(origin:string,name:string)=>origin+"/"+name;
 const io={origins:()=>["req","worker"],files:(origin:string)=>[...files.keys()].filter(row=>row.startsWith(origin+"/")).map(row=>row.slice(origin.length+1)),read:(origin:string,name:string)=>files.get(key(origin,name)),present:(origin:string,name:string)=>files.has(key(origin,name)),write:(origin:string,name:string,text:string)=>{files.set(key(origin,name),text);},remove:(origin:string,name:string)=>{files.delete(key(origin,name));}};
 const clock={at:1_000};
 const request=createFleetCollectRequestV1({requester:"req",target:"worker",classes:["leaked-processes"],dryRun:true,nowMs:clock.at,id:"123456abcdef"});
 writeFleetCollectRequestV1(io,signing("req"),request,clock.at);
 const release=Promise.withResolvers<void>(),entered=Promise.withResolvers<void>();
 const ports={origin:"worker",io,signing:signing("worker"),now:()=>clock.at,busy:()=>null,report:()=>{},collectors:{"leaked-processes":async()=>{entered.resolve();await release.promise;return{bytes:0};}}};
 const running=runFleetCollectRequestV1(ports as never,request);
 await entered.promise;
 const first=await readFleetCollectResultV1(io,signing("req"),request);
 expect(first?.updatedAtMs).toBe(1_000);
 clock.at+=P.stallMilliseconds-1;
 await new Promise(done=>setTimeout(done,P.waitPollMilliseconds+500));
 const refreshed=await readFleetCollectResultV1(io,signing("req"),request);
 expect(refreshed?.state).toBe("running");expect(refreshed?.updatedAtMs).toBe(clock.at);
 expect(fleetCollectStateV1({expiresAtMs:request.expiresAtMs,nowMs:clock.at+P.stallMilliseconds-1,result:refreshed!})).toBe("running");
 release.resolve();
 expect((await running).state).toBe("done");
 expect(io.present("worker",fleetCollectNamesV1.result(request.id))).toBe(true);
},15000);
