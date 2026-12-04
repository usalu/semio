import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import * as owner from "../🟦️.ts";
import {fleetCollectArgumentsV1,runFleetCollectCliV1} from "../⌨️command/🟦️.ts";
import cases from "./dry-run-cancel.json" with {type:"json"};
import recovery from "./withdrawal-recovery.json" with {type:"json"};
import collectSchema from "../🧬️schema/🔣️.json" with {type:"json"};
const hash=(s:string)=>createHash("sha256").update(s).digest("hex");
const signing=(origin:string)=>({sign:(role:string,label:string,text:string)=>({origin,signature:hash(origin+role+label+text)}),verify:async(who:string,role:string,label:string,text:string,sig:string)=>sig===hash(who+role+label+text)});

test("only the exact signed running dry-run receipt can withdraw its own request",async()=>{
 const schema={type:"object",required:["cases"],properties:{cases:{type:"array",minItems:6,items:{type:"object",required:["name","dryRun","requestSigned","receiptSigned","receiptMatches","state","withdraw"],properties:{name:{type:"string"},dryRun:{type:"boolean"},requestSigned:{type:"boolean"},receiptSigned:{type:"boolean"},receiptMatches:{type:"boolean"},state:{enum:["running","done"]},withdraw:{type:"boolean"}}}}}};
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of cases.cases){
  const files=new Map<string,string>(),key=(origin:string,name:string)=>origin+"/"+name;let removals=0;
  const io={origins:()=>["req","worker"],files:()=>[],read:(o:string,n:string)=>files.get(key(o,n)),present:(o:string,n:string)=>files.has(key(o,n)),write:(o:string,n:string,t:string)=>{files.set(key(o,n),t);},remove:(o:string,n:string)=>{removals++;files.delete(key(o,n));}};
  const request=owner.createFleetCollectRequestV1({requester:"req",target:"worker",classes:["content-store"],dryRun:row.dryRun,nowMs:100,id:"123456abcdef"});
  owner.writeFleetCollectRequestV1(io,signing("req"),request,100);
  const requestKey=key("req",owner.fleetCollectNamesV1.request(request.id));
  if(!row.requestSigned){const env=JSON.parse(files.get(requestKey)!);env.signature="bad";files.set(requestKey,JSON.stringify(env));}
  const result={version:1,kind:"collect-result",id:request.id,requester:"req",origin:"worker",dryRun:row.dryRun,startedAtMs:100,updatedAtMs:101,state:row.state,progress:{done:0,total:1,current:"content-store"},classes:[]};
  const signature=row.receiptSigned?signing("worker").sign(owner.FLEET_COLLECT_POLICY_V1.resultRole,owner.FLEET_COLLECT_POLICY_V1.resultLabel,owner.fleetCollectSignedTextV1(result as never)).signature:"bad";
  const text=JSON.stringify({result,signature}),resultKey=key("worker",owner.fleetCollectNamesV1.result(request.id));files.set(resultKey,text);
  const expected=row.receiptMatches?hash(text):"0".repeat(64);let accepted=false;
  try{const answer=await (owner as any).withdrawFleetCollectDryRunV1({io,signing:signing("req"),requester:"req",id:request.id,resultSha256:expected});accepted=answer.outcome==="withdrawn";}catch{}
  const oracle=db.query("select ?1 and ?2 and ?3 and ?4 and ?5='running' ok").get(Number(row.dryRun),Number(row.requestSigned),Number(row.receiptSigned),Number(row.receiptMatches),row.state) as {ok:number};
  expect(accepted,row.name).toBe(row.withdraw);expect(Number(accepted),row.name).toBe(oracle.ok);expect(removals,row.name).toBe(Number(row.withdraw));expect(files.has(requestKey),row.name).toBe(!row.withdraw);
 }}finally{db.close();}
});

test("the command accepts only an id and exact receipt digest",()=>{
 expect(fleetCollectArgumentsV1(["collect","cancel","123456abcdef","a".repeat(64),"--json"])).toEqual({kind:"cancel",id:"123456abcdef",resultSha256:"a".repeat(64),json:true});
 expect(()=>fleetCollectArgumentsV1(["collect","cancel","123456abcdef","bad"])).toThrow();
});


test("signed withdrawal remains followable until the real worker signs cancellation",async()=>{
 const files=new Map<string,string>(),key=(origin:string,name:string)=>origin+"/"+name;
 const io={origins:()=>["req","worker"],files:(o:string)=>[...files.keys()].filter(k=>k.startsWith(o+"/")).map(k=>k.slice(o.length+1)),read:(o:string,n:string)=>files.get(key(o,n)),present:(o:string,n:string)=>files.has(key(o,n)),write:(o:string,n:string,t:string)=>{files.set(key(o,n),t);},remove:(o:string,n:string)=>{files.delete(key(o,n));}};
 const request=owner.createFleetCollectRequestV1({requester:"req",target:"worker",classes:["content-store"],dryRun:true,nowMs:100,id:"123456abcdef"});owner.writeFleetCollectRequestV1(io,signing("req"),request,100);
 const entered=Promise.withResolvers<void>();
 const worker={origin:"worker",io,signing:signing("worker"),now:()=>101,busy:()=>null,report:()=>{},collectors:{"content-store":async({signal}:{signal:AbortSignal})=>{entered.resolve();await new Promise<void>((_resolve,reject)=>signal.addEventListener("abort",()=>reject(Error("aborted")),{once:true}));return {bytes:0};}}};
 const running=owner.pickUpFleetCollectV1(worker,owner.createFleetCollectWorkerStateV1());
 await entered.promise;
 const text=io.read("worker",owner.fleetCollectNamesV1.result(request.id))!;const receiptHash=hash(text),output:string[]=[],ports={io,signing:signing("req"),machine:{originId:"req",storeRoot:"unused"},now:()=>102};
 expect(await runFleetCollectCliV1("/checkout",["collect","cancel",request.id,receiptHash,"--json"],{SEMIO_LANGUAGE:"en"},line=>output.push(line),ports)).toBe(0);
 expect(JSON.parse(output.pop()!).outcome).toBe("withdrawn");
 expect(io.present("req",owner.fleetCollectNamesV1.request(request.id))).toBe(false);
 const tombstone=await owner.readFleetCollectWithdrawalV1(io,signing("req"),"req",request.id);expect(tombstone).toBeDefined();
 expect(new Ajv({strict:false}).validate({definitions:collectSchema.definitions,$ref:"#/definitions/WithdrawalEnvelope"},tombstone)).toBe(true);
 expect(await runFleetCollectCliV1("/checkout",["collect","status",request.id,"--json"],{SEMIO_LANGUAGE:"en"},line=>output.push(line),ports)).toBe(2);
 const pending=JSON.parse(output.pop()!);expect(pending.state).toBe("running");expect(pending.withdrawalDisposition).toBe("withdrawn");expect(pending.withdrawal.resultSha256).toBe(receiptHash);
 expect(await running).toBe(1);
 expect(await runFleetCollectCliV1("/checkout",["collect","status",request.id,"--json"],{SEMIO_LANGUAGE:"en"},line=>output.push(line),ports)).toBe(1);
 expect(JSON.parse(output.pop()!).state).toBe("cancelled");
 const tomb=key("req",owner.fleetCollectNamesV1.withdrawal(request.id)),value=JSON.parse(files.get(tomb)!);value.withdrawal.target="other";files.set(tomb,JSON.stringify(value));
 expect(await owner.readFleetCollectWithdrawalV1(io,signing("req"),"req",request.id)).toBeUndefined();
},10000);


test("an interrupted signed intent can be safely resumed against the exact current running receipt",async()=>{
 const schema={type:"object",required:["cases"],properties:{cases:{type:"array",minItems:3,items:{type:"object",required:["name","fault","state","retry"],properties:{name:{type:"string"},fault:{enum:["crash","drift"]},state:{enum:["running","done"]},retry:{type:"boolean"}}}}}};
 expect(new Ajv().validate(schema,recovery)).toBe(true);
 const db=new Database(":memory:");
 try{for(const scenario of recovery.cases){
  const files=new Map<string,string>(),key=(origin:string,name:string)=>origin+"/"+name;let injected=false,removals=0;
  const request=owner.createFleetCollectRequestV1({requester:"req",target:"worker",classes:["content-store"],dryRun:true,nowMs:100,id:"123456abcdef"});
  const result=(state:string,at:number)=>{const row={version:1,kind:"collect-result",id:request.id,requester:"req",origin:"worker",dryRun:true,startedAtMs:100,updatedAtMs:at,state,progress:{done:0,total:1,current:state==="running"?"content-store":null},classes:[],...state==="done"?{finishedAtMs:at,durationMs:at-100,bytes:0}:{}};return JSON.stringify({result:row,signature:signing("worker").sign(owner.FLEET_COLLECT_POLICY_V1.resultRole,owner.FLEET_COLLECT_POLICY_V1.resultLabel,owner.fleetCollectSignedTextV1(row as never)).signature});};
  const resultKey=key("worker",owner.fleetCollectNamesV1.result(request.id)),requestKey=key("req",owner.fleetCollectNamesV1.request(request.id)),tombKey=key("req",owner.fleetCollectNamesV1.withdrawal(request.id));files.set(resultKey,result("running",101));
  const io={origins:()=>["req","worker"],files:()=>[],read:(o:string,n:string)=>files.get(key(o,n)),present:(o:string,n:string)=>files.has(key(o,n)),write:(o:string,n:string,t:string)=>{files.set(key(o,n),t);if(key(o,n)===tombKey&&!injected){injected=true;if(scenario.fault==="crash")throw Error("injected crash");files.set(resultKey,result(scenario.state,102));}},remove:(o:string,n:string)=>{removals++;files.delete(key(o,n));}};
  owner.writeFleetCollectRequestV1(io,signing("req"),request,100);
  await expect(owner.withdrawFleetCollectDryRunV1({io,signing:signing("req"),requester:"req",id:request.id,resultSha256:hash(files.get(resultKey)!)})).rejects.toThrow();
  expect(files.has(requestKey),scenario.name).toBe(true);expect(await owner.readFleetCollectWithdrawalV1(io,signing("req"),"req",request.id)).toBeDefined();
  const lines:string[]=[],ports={io,signing:signing("req"),machine:{originId:"req",storeRoot:"unused"},now:()=>103};
  await runFleetCollectCliV1("/checkout",["collect","status",request.id,"--json"],{SEMIO_LANGUAGE:"en"},line=>lines.push(line),ports);expect(JSON.parse(lines.pop()!).withdrawalDisposition).toBe("intent");
  let done=false;try{await owner.withdrawFleetCollectDryRunV1({io,signing:signing("req"),requester:"req",id:request.id,resultSha256:hash(files.get(resultKey)!)});done=true;}catch{}
  const oracle=db.query("select ?1='running' ok").get(scenario.state) as {ok:number};expect(done,scenario.name).toBe(scenario.retry);expect(Number(done),scenario.name).toBe(oracle.ok);expect(removals,scenario.name).toBe(Number(scenario.retry));
 }}finally{db.close();}
});


test("an invalid prior intent cannot authorize retry or replace the request",async()=>{
 const files=new Map<string,string>(),key=(o:string,n:string)=>o+"/"+n;let injected=false,removals=0;
 const io={origins:()=>["req","worker"],files:()=>[],read:(o:string,n:string)=>files.get(key(o,n)),present:(o:string,n:string)=>files.has(key(o,n)),write:(o:string,n:string,t:string)=>{files.set(key(o,n),t);if(n.startsWith(owner.FLEET_COLLECT_POLICY_V1.withdrawalPrefix)&&!injected){injected=true;throw Error("injected crash");}},remove:(o:string,n:string)=>{removals++;files.delete(key(o,n));}};
 const request=owner.createFleetCollectRequestV1({requester:"req",target:"worker",classes:["content-store"],dryRun:true,nowMs:100,id:"123456abcdef"});owner.writeFleetCollectRequestV1(io,signing("req"),request,100);
 const result={version:1,kind:"collect-result",id:request.id,requester:"req",origin:"worker",dryRun:true,startedAtMs:100,updatedAtMs:101,state:"running",progress:{done:0,total:1,current:"content-store"},classes:[]},signature=signing("worker").sign(owner.FLEET_COLLECT_POLICY_V1.resultRole,owner.FLEET_COLLECT_POLICY_V1.resultLabel,owner.fleetCollectSignedTextV1(result as never)).signature,text=JSON.stringify({result,signature});files.set(key("worker",owner.fleetCollectNamesV1.result(request.id)),text);
 const ask={io,signing:signing("req"),requester:"req",id:request.id,resultSha256:hash(text)};await expect(owner.withdrawFleetCollectDryRunV1(ask)).rejects.toThrow();
 const tomb=key("req",owner.fleetCollectNamesV1.withdrawal(request.id)),bad=JSON.parse(files.get(tomb)!);bad.signature="forged";files.set(tomb,JSON.stringify(bad));
 await expect(owner.withdrawFleetCollectDryRunV1(ask)).rejects.toThrow();expect(removals).toBe(0);expect(io.present("req",owner.fleetCollectNamesV1.request(request.id))).toBe(true);
});
