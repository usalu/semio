import {expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {join} from "node:path";
import {RemoteCacheLedgerV1,retentionBoundV1} from "../m114.ts";

const python=testPythonV1(),oracle="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H197/proof/s2/m115.py",HOUR=3600000,MINUTE=60000;
const seeded=(seed:number)=>()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};
type EventV1={type:"put"}|{type:"volume";bytes:number}|{type:"drop";reason:"dangling"|"stale"|"age"|"budget";storedAt?:number};
type ScenarioV1={now:number;window:number;targetHours:number;present:number;events:(EventV1&{at:number})[]};

const scenario=(seed:number):ScenarioV1=>{
 const random=seeded(seed),now=1_800_000_000_000,events:(EventV1&{at:number})[]=[];
 for(let index=0;index<200;index++){
  const at=now-Math.floor(random()*40*HOUR),kind=random();
  if(kind<0.4)events.push({type:"put",at});
  else if(kind<0.7)events.push({type:"volume",bytes:1+Math.floor(random()*5000),at});
  else events.push({type:"drop",reason:(["dangling","stale","age","budget"] as const)[Math.floor(random()*4)]!,...random()<0.8?{storedAt:at-Math.floor(random()*5*HOUR)}:{},at});
 }
 return {now,window:24*HOUR,targetHours:1+Math.floor(random()*72),present:Math.floor(random()*80),events:events.sort((left,right)=>left.at-right.at)};
};

const replay=(input:ScenarioV1)=>{
 let now=0;const ledger=new RemoteCacheLedgerV1({clock:()=>now,windowMilliseconds:input.window,keepHours:100});
 for(const event of input.events){
  now=event.at;
  if(event.type==="put")ledger.put();else if(event.type==="volume")ledger.volume(event.bytes);
  else ledger.drop({key:"k",reason:event.reason,storedAt:event.storedAt,bytes:1});
 }
 now=input.now;
 return ledger.status({present:input.present,minimumAgeSeconds:86400,targetHours:input.targetHours,boundBytes:null});
};

test("the ledger counts puts, volume and drops and the status reads the window",()=>{
 let now=10*HOUR;const ledger=new RemoteCacheLedgerV1({clock:()=>now});
 ledger.put();ledger.put();ledger.volume(4000);
 now+=HOUR;ledger.put();ledger.volume(2000);
 const row=ledger.drop({key:"main/ac/00/x",reason:"budget",origin:"g1-m07",storedAt:now-90*MINUTE,accessed:now-30*MINUTE,bytes:5});
 expect(row).toMatchObject({kind:"drop",reason:"budget",origin:"g1-m07",ageMs:90*MINUTE,lastReadMs:30*MINUTE,bytes:5});
 const status=ledger.status({present:2,minimumAgeSeconds:86400,targetHours:48,boundBytes:120000});
 expect(status).toMatchObject({puts:3,putBytes:6000,present:2,drops:{budget:1,dangling:0,stale:0,age:0},medianAgeMilliseconds:90*MINUTE,bytesPerHour:3000,needBytes:144000,fundedHours:40});
 expect(status.presentShare).toBeCloseTo(2/3,10);
});

test("an hour outside the window is forgotten and a persisted state restores",()=>{
 let now=0;const ledger=new RemoteCacheLedgerV1({clock:()=>now,windowMilliseconds:2*HOUR,keepHours:4});
 ledger.put();now=3*HOUR;ledger.put();ledger.drop({key:"k",reason:"age",storedAt:now-MINUTE,bytes:1});
 expect(ledger.status({present:0,minimumAgeSeconds:0,targetHours:1,boundBytes:null}).puts).toBe(1);
 const copy=new RemoteCacheLedgerV1({clock:()=>now,windowMilliseconds:2*HOUR,keepHours:4});copy.restore(JSON.parse(JSON.stringify(ledger.snapshot())));
 expect(copy.status({present:1,minimumAgeSeconds:0,targetHours:1,boundBytes:null})).toEqual(ledger.status({present:1,minimumAgeSeconds:0,targetHours:1,boundBytes:null}));
 copy.restore({version:2,hours:{}});copy.restore(null);copy.restore({version:1,hours:{x:{puts:1,bytes:1}}});
 expect(copy.status({present:0,minimumAgeSeconds:0,targetHours:1,boundBytes:null}).puts).toBe(1);
});

test.skipIf(!python)("status and bound equal an independent Python model on 120 seeded windows and 200 bound cases",()=>{
 const scenarios=Array.from({length:120},(_,index)=>scenario(index+1)),random=seeded(99),bounds=Array.from({length:200},()=>({share:Math.floor(random()*1e9),need:Math.floor(random()*2e9),room:Math.floor(random()*1.5e9),floor:Math.floor(random()*2e8),perHour:random()<0.1?0:1+Math.floor(random()*5e7)}));
 const run=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({status:scenarios.map(input=>({...input,events:input.events})),bound:bounds})),stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);
 const answers=JSON.parse(new TextDecoder().decode(run.stdout)) as {status:Record<string,unknown>[];bound:{boundBytes:number;fundedHours:number|null}[]};
 scenarios.forEach((input,index)=>{
  const got=replay(input),expected=answers.status[index]!;
  expect({puts:got.puts,putBytes:got.putBytes,presentShare:got.presentShare,drops:got.drops,medianAgeMilliseconds:got.medianAgeMilliseconds,bytesPerHour:got.bytesPerHour,needBytes:got.needBytes}).toEqual(expected);
 });
 bounds.forEach((input,index)=>expect(retentionBoundV1({shareBytes:input.share,needBytes:input.need,roomBytes:input.room,floorBytes:input.floor,bytesPerHour:input.perHour})).toEqual(answers.bound[index]!));
});
