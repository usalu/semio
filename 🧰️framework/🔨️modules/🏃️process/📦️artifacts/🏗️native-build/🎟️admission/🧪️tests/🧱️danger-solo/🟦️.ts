/** 🧱️ Contract: under warden danger a head unit that fits the grant of its build and waits with nothing running is admitted alone before the wrapper's tempfail bound, so `repo cargo` never reruns for a unit the broker could have started.
 * @see ../../🟦️.ts (`startAdmissionBrokerV1`, `ADMISSION_POLICY_V1.bounds`) */
import {expect,test} from "bun:test";
import {createConnection} from "node:net";
import {ADMISSION_POLICY_V1,startAdmissionBrokerV1,unitKeyV1,type AdmitRequestV1,type UnitObservationV1} from "../../🟦️.ts";
import requests from "../🧫️fixtures/🔣️.json" with {type:"json"};

const MiB=1<<20,base=requests.requests.valid[0]! as unknown as AdmitRequestV1,pass={id:"wasm-release-00",profile:"release",target:"host"};
const unit=(crate:string,pid:number):AdmitRequestV1=>({...base,crate,package:crate,crateTypes:["lib"],target:"host",externs:[],pid});
const history=(crates:readonly string[],peak:number)=>new Map<string,readonly UnitObservationV1[]>(crates.map(crate=>{
 const key=unitKeyV1(unit(crate,1),pass.profile);
 return [key,[{v:1,key,peakRssBytes:peak*MiB,peakChargedBytes:peak*MiB,pressured:false,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]];
}));
const connect=(endpoint:string,request:AdmitRequestV1)=>{
 const socket=createConnection(endpoint),replies:Record<string,unknown>[]=[];
 let partial="";
 socket.on("error",()=>undefined);
 socket.on("connect",()=>socket.write(JSON.stringify(request)+"\n"));
 socket.on("data",chunk=>{partial+=chunk;let next:number;while((next=partial.indexOf("\n"))>=0){replies.push(JSON.parse(partial.slice(0,next)));partial=partial.slice(next+1);}});
 return {socket,replies};
};

test("the stall bound of the broker lies well inside the wrapper's tempfail bound so a solo admission can still answer in time",()=>{
 const {stallMilliseconds,tempfailMilliseconds,heartbeatMilliseconds}=ADMISSION_POLICY_V1.bounds;
 expect(stallMilliseconds+2*ADMISSION_POLICY_V1.waits.publishMilliseconds+heartbeatMilliseconds).toBeLessThanOrEqual(tempfailMilliseconds);
});

for(const units of [1,4])test(`${units} unit(s) of 620 MB in a 1792 MB grant beside 85 MB of driver run one after the other at warden danger while nothing runs`,async()=>{
 const crates=Array.from({length:units},(_,index)=>`danger${index}`),started=Date.now();
 const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history:history(crates,620),parentMemoryAllowanceBytes:1792*MiB,now:()=>started+Math.floor(performance.now()),available:()=>4000*MiB,warden:()=>"danger",cancels:()=>[],waits:{progressMilliseconds:20,publishMilliseconds:20},bounds:{stallMilliseconds:300,heartbeatMilliseconds:100,growthGraceMilliseconds:20}});
 broker.registerPass(pass);
 broker.observe({nonRustcBytes:85*MiB,swapOutBytesPerSecond:null});
 const clients=crates.map((crate,index)=>connect(broker.endpoint,unit(crate,10+index)));
 try{
  const begun=Date.now(),admitted=new Set<number>();
  while(admitted.size<units&&Date.now()-begun<5000){
   clients.forEach((client,index)=>{if(client.replies.some(reply=>reply.admitted===true)&&!admitted.has(index)){admitted.add(index);client.socket.destroy();}});
   await new Promise(done=>setTimeout(done,10));
  }
  expect(admitted.size).toBe(units);
 }finally{for(const client of clients)client.socket.destroy();await broker.close();}
});

test("a unit that arrives while the first one runs alone at danger follows it at once and does not wait its own stall bound",async()=>{
 const started=Date.now(),stall=400,crates=["lateA","lateB"];
 const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history:history(crates,620),parentMemoryAllowanceBytes:1792*MiB,now:()=>started+Math.floor(performance.now()),available:()=>4000*MiB,warden:()=>"danger",cancels:()=>[],waits:{progressMilliseconds:20,publishMilliseconds:20},bounds:{stallMilliseconds:stall,heartbeatMilliseconds:100,growthGraceMilliseconds:20}});
 broker.registerPass(pass);
 broker.observe({nonRustcBytes:85*MiB,swapOutBytesPerSecond:null});
 const first=connect(broker.endpoint,unit("lateA",10));
 await new Promise(done=>setTimeout(done,stall/2));
 const second=connect(broker.endpoint,unit("lateB",11));
 try{
  const begun=Date.now();
  while(!first.replies.some(reply=>reply.admitted===true)&&Date.now()-begun<5000)await new Promise(done=>setTimeout(done,5));
  const firstAt=Date.now();
  expect(first.replies.some(reply=>reply.admitted===true)).toBe(true);
  expect(second.replies.some(reply=>reply.admitted===true)).toBe(false);
  first.socket.destroy();
  while(!second.replies.some(reply=>reply.admitted===true)&&Date.now()-begun<5000)await new Promise(done=>setTimeout(done,5));
  expect(second.replies.some(reply=>reply.admitted===true)).toBe(true);
  expect(Date.now()-firstAt).toBeLessThan(stall/2);
 }finally{first.socket.destroy();second.socket.destroy();await broker.close();}
});
