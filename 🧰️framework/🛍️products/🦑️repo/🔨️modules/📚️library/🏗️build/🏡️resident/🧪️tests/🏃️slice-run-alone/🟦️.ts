/** 🏃️ Contract: a slice load that is already minimal is never refused only because the capacity broker's spare memory lies below it: when nothing else of the plan runs it is admitted alone with the largest grant the broker can give and may grow under the memory warden up to a hard ceiling (the lesser of 90% of the physical memory and the memory less 2048 MB), says so in English and German, and a load bigger than the machine still fails with the typed `plan-grant-unfundable`.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs
 * @see ../../🧬️schema/🔣️.json `sliceRunAlone` */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {createSlicePoolV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {sliceRunAloneV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs";
import {HOST_POLICY_V1,renderBothV1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import {GRAPH_MEMORY_POLICY_V1} from "../../../🧠️memory/🟨️.mjs";
import fixture from "./🔣️.json" with {type:"json"};

delete process.env.SEMIO_HOST_CAPACITY;
const MiB=1048576,wait=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
const elasticity=HOST_POLICY_V1.sliceHostElasticity,guard=HOST_POLICY_V1.slicePlanGuard,growth=HOST_POLICY_V1.sliceGrantGrowth;
type Ask={megabytes:number;minimumMegabytes?:number};
type Fake={emit:(event:string,...values:unknown[])=>void;env:Record<string,string|undefined>;calls:string[]};

const harness=(options:{hostMegabytes:number;capMegabytes:number;footprint:number;starve?:number;waitMilliseconds?:number}) => {
 const workers:Fake[]=[],asks:Ask[]=[],lines:string[]=[],decisions:string[]=[];let starved=0;
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum:2,graceMilliseconds:50,sampleMilliseconds:10,heartbeatMilliseconds:30,hostMegabytes:options.hostMegabytes,elasticity,unlearnedMegabytes:2048,
  planGuard:{...guard,settleWaitMilliseconds:20},...options.waitMilliseconds===undefined?{}:{growth:{...growth,admissionWaitMilliseconds:options.waitMilliseconds}},hostPressure:()=>"normal",wardenHold:()=>undefined,report:(line:string)=>{lines.push(line);},claims:{claim:()=>undefined,release:()=>undefined},
  headroom:()=>({limitBytes:Infinity,currentBytes:0,availableBytes:8000*MiB}),
  reserve:async(ask:Ask&{signal?:AbortSignal})=>{asks.push(ask);if(options.starve!==undefined&&lines.some(line=>line.includes("runs alone now"))&&starved<options.starve){starved++;await new Promise<never>((_,reject)=>{ask.signal?.addEventListener("abort",()=>reject(ask.signal!.reason),{once:true});});}if((ask.minimumMegabytes??0)>options.capMegabytes)throw new Error("the broker can give at most "+options.capMegabytes+" MB");return{megabytes:Math.min(ask.megabytes,options.capMegabytes),attach:()=>undefined,grow:async()=>{throw new Error("the broker has no more");},release:()=>undefined};},
  observe:async()=>options.footprint,
  createWorker:(_url:unknown,_data:unknown,env:Record<string,string|undefined>)=>{const listeners:Record<string,(...values:unknown[])=>void>={},calls:string[]=[],fake:Fake={emit:(event,...values)=>listeners[event]?.(...values),env,calls};workers.push(fake);
   return{pid:4242,on:(event:string,listener:(...values:unknown[])=>void)=>{listeners[event]=listener;},send:(message:{type:string})=>{if(message.type==="settle")queueMicrotask(()=>fake.emit("message",{type:"settled"}));return true;},suspend:()=>{calls.push("suspend");},resume:()=>{calls.push("resume");},terminate:async()=>{calls.push("terminate");return 0;}};}});
 return{pool,workers,asks,lines,decisions};
};

test("the verdict equals an independent Python oracle on every language-agnostic case and carries the documented numbers",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as unknown[];
 fixture.verdicts.forEach((row,index)=>{
  const got=sliceRunAloneV1({...row.input,...fixture.policy});
  expect(got,row.id).toEqual({alone:row.alone,reason:row.reason,ceilingMegabytes:row.ceilingMegabytes,wantedMegabytes:row.wantedMegabytes});
  expect(got,row.id+" (oracle)").toEqual(expected[index]);
 });
});

test("the policy numbers live in the schema and the run-alone message is the same in English and German",()=>{
 expect(HOST_POLICY_V1.sliceRunAlone).toEqual(fixture.policy);
 const text=renderBothV1("host-slice-run-alone",{peak:fixture.messages.peak,cap:fixture.messages.cap,ceiling:fixture.messages.ceiling})!;
 expect(text.en).toBe(fixture.messages.en);expect(text.de).toBe(fixture.messages.de);
});

test("a minimal load measured above what the broker can give runs alone with the largest grant, is not ended for outgrowing it, and the decision is reported in English and German",async()=>{
 const{pool,workers,asks,lines}=harness({hostMegabytes:16384,capMegabytes:3480,footprint:4127}),run=pool.run({root:"/tmp/run-alone"},{});
 for(let tries=0;!lines.some(line=>line.includes("runs alone now"))&&tries<600;tries++)await wait(10);
 expect(lines.some(line=>line.includes("runs alone now")),"English").toBe(true);expect(lines.some(line=>line.includes("läuft jetzt allein")),"German").toBe(true);
 for(let tries=0;tries<100;tries++){const last=workers.at(-1);if(last!==undefined&&asks.length>0&&workers.length>=2)break;await wait(10);}
 const before=pool.stats().overGrant;await wait(300);
 expect(pool.stats().overGrant,"an alone load is not ended again for passing its grant").toBe(before);
 const last=workers.at(-1)!;expect(last.calls).not.toContain("terminate");
 expect(asks.at(-1)!.megabytes,"it asks for what it will take").toBeGreaterThanOrEqual(Math.ceil(4127*HOST_POLICY_V1.sliceRunAlone.headroomBasisPoints/10000));
 expect(asks.at(-1)!.minimumMegabytes!,"and accepts the largest grant the broker can give").toBeLessThanOrEqual(3480);
 expect(Number(last.env[GRAPH_MEMORY_POLICY_V1.budgetEnvironment]),"its own budget follows what it may take, not the grant").toBeGreaterThanOrEqual(Math.floor(Math.ceil(4127*HOST_POLICY_V1.sliceRunAlone.headroomBasisPoints/10000)*GRAPH_MEMORY_POLICY_V1.grantShare));
 last.emit("message",{type:"done",graph:{ok:true}});expect(await run).toEqual({graph:{ok:true}});await pool.close();
},30000);

test("a load bigger than the machine never runs alone and still fails typed",async()=>{
 const{pool,lines}=harness({hostMegabytes:16384,capMegabytes:3480,footprint:15000}),run=pool.run({root:"/tmp/run-alone-impossible"},{});
 const failure=await Promise.race([run.then(()=>undefined,error=>error),wait(20000).then(()=>({code:"HUNG"}))]);await pool.close();
 expect(failure?.code).not.toBe("HUNG");expect(failure?.code).toBeDefined();
 expect(lines.some(line=>line.includes("runs alone now"))).toBe(false);
},30000);

test("an alone load whose capacity wait expires keeps waiting, says so in English and German, is then admitted with what the broker gives and runs: the expiry never becomes unfundable",async()=>{
 const{pool,workers,lines}=harness({hostMegabytes:16384,capMegabytes:3480,footprint:4127,starve:2,waitMilliseconds:80}),run=pool.run({root:"/tmp/run-alone-expiry"},{});
 for(let tries=0;!lines.some(line=>line.includes("has not granted memory yet"))&&tries<600;tries++)await wait(10);
 expect(lines.some(line=>line.includes("has not granted memory yet")),"English").toBe(true);expect(lines.some(line=>line.includes("noch keinen Speicher zugeteilt")),"German").toBe(true);
 const settled=await Promise.race([run.then(()=>"done",error=>error),wait(300).then(()=>"waiting")]);expect(settled,"still waiting, not failed").toBe("waiting");
 for(let tries=0;workers.length<2&&tries<600;tries++)await wait(10);
 expect(workers.length).toBeGreaterThanOrEqual(2);
 workers.at(-1)!.emit("message",{type:"done",graph:{ok:true}});expect(await run).toEqual({graph:{ok:true}});await pool.close();
},30000);
