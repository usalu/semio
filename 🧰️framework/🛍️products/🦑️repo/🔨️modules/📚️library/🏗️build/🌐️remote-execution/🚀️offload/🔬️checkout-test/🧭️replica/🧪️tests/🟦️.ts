import {afterAll,expect,test} from "bun:test";
import readiness from "../../../../🛰️sidecar/🚦️ready/🧬️schema/🔣️.json" with {type:"json"};
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {checkoutReplicaIncompleteV1,fleetCheckoutReplicaV1,type CheckoutPollReadV1} from "../🟦️.ts";
import {checkoutTestGateV1} from "../../🚦️gate/🟦️.ts";
import {fileSharedVerdictPortV1} from "../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🗝️shared-verdict/🟦️.ts";

/** 🧭️ Contract: the replica view observes the fleet from the fleet store itself, so no machine is "not Ready (Incomplete fleet observation)" because of the `repo` binary an account happens to have; an observation that cannot finish names the missing part and the source in English and German. */
const now=1_700_000_000_000,oracle=join(import.meta.dir,"🐍️.py"),roots:string[]=[];
const fleet=(origins:Readonly<Record<string,{platform:string;ready:boolean;state:string;ageMs:number;refusal?:Readonly<{code:string;en:string;de:string}>}|null>>,self:string)=>{
 const root=mkdtempSync(join(tmpdir(),"fr2-")),store=join(root,"store");
 roots.push(root);
 mkdirSync(join(root,".cache","f"),{recursive:true});
 writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({originId:self,groupId:"g1",storeRoot:store}));
 for(const [name,row] of Object.entries(origins)){
  const directory=join(store,"v1","origins",name);
  mkdirSync(directory,{recursive:true});
  if(row!==null)writeFileSync(join(directory,"ready.json"),JSON.stringify({version:1,origin:name,platform:row.platform,ready:row.ready,state:row.state,updatedMs:now-row.ageMs,stage:"workspace",...row.refusal===undefined?{}:{refusal:row.refusal}}));
 }
 return {root,store};
};
const truth=(store:string,self:string)=>JSON.parse(spawnSync("python3",[oracle,store,String(now),self],{encoding:"utf8"}).stdout) as {peers:Record<string,string[]>;ready:{ready:boolean;detail:string};count:number};
const origins={
 "g1-self":{platform:"windows",ready:true,state:"ready",ageMs:4000},
 "g1-peer":{platform:"windows",ready:true,state:"ready",ageMs:9000},
 "g1-peer2":{platform:"windows",ready:true,state:"ready",ageMs:1000},
 "g1-busy":{platform:"windows",ready:false,state:"running",ageMs:2000},
 "g1-gone":{platform:"windows",ready:true,state:"ready",ageMs:700_000},
 "g1-other":{platform:"linux",ready:true,state:"ready",ageMs:3000},
 "g1-blank":null,
 "g1-server":null,
};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("the Ready peers and the own readiness come from the fleet store and equal the independent oracle",async()=>{
 const {root,store}=fleet(origins,"g1-self"),view=fleetCheckoutReplicaV1(root,()=>now)!,expected=truth(store,"g1-self");
 expect(expected.count).toBe(7);
 expect([...await view.peers!("win32-x64")].sort()).toEqual(expected.peers["win32-x64"]);
 expect([...await view.peers!("linux-x64")].sort()).toEqual(expected.peers["linux-x64"]);
 expect(await view.ready()).toEqual(expected.ready);
 expect(expected.peers["win32-x64"]).toEqual(["g1-peer","g1-peer2"]);
 expect(await view.peers!("win32-x64",undefined,"g1-peer")).toEqual(["g1-peer"]);
 expect(await view.peers!("win32-x64",undefined,"g1-busy")).toEqual([]);
 expect(await view.peers!("win32-x64",undefined,"g1-missing")).toEqual([]);
});

test("an asker that is not Ready itself, or has no record, still sees the Ready peers; only the worker side judges its own readiness",async()=>{
 for(const self of ["g1-busy","g1-blank","g1-server"]){
  const {root,store}=fleet(origins,self),view=fleetCheckoutReplicaV1(root,()=>now)!,expected=truth(store,self);
  expect([...await view.peers!("win32-x64")].sort()).toEqual(expected.peers["win32-x64"]);
  expect(await view.ready()).toEqual(expected.ready);
  expect(expected.peers["win32-x64"].length).toBeGreaterThan(0);
 }
});

test("the gate dispatch offloads when the fleet store has Ready peers, and keeps the test local when it has none",async()=>{
 const {root}=fleet(origins,"g1-busy"),view=fleetCheckoutReplicaV1(root,()=>now)!;
 expect(await checkoutTestGateV1({mode:"always",host:async()=>"admit",idle:async()=>(await view.peers!("win32-x64")).length})).toMatchObject({offload:true});
 const empty=fleet({"g1-busy":origins["g1-busy"],"g1-gone":origins["g1-gone"]},"g1-busy"),none=fleetCheckoutReplicaV1(empty.root,()=>now)!;
 expect(await checkoutTestGateV1({mode:"always",host:async()=>"admit",idle:async()=>(await none.peers!("win32-x64")).length})).toEqual({offload:false,reason:"no-idle-machine"});
});

test("a store without any worker record names the missing part and the source in both languages",async()=>{
 const {root,store}=fleet({"g1-server":null},"g1-self"),view=fleetCheckoutReplicaV1(root,()=>now)!;
 const failure=await view.peers!("win32-x64").then(()=>"",error=>String(error.message));
 expect(failure).toBe(`Incomplete fleet observation: the readiness records of all workers could not be read from the fleet store ${store} (it holds no worker record) / Unvollständige Flottenbeobachtung: die Bereitschaftsdaten aller Worker konnten nicht aus dem Flottenspeicher ${store} gelesen werden (er enthält keinen Worker-Eintrag)`);
 const named=await view.ready();
 expect(named.ready).toBe(false);
 expect(named.detail).toContain("the readiness record of g1-self");
 expect(named.detail).toContain("Bereitschaftsdaten von g1-self");
});

test("a named reader that ends without a complete answer is named as the missing source",async()=>{
 const {root}=fleet(origins,"g1-self"),view=fleetCheckoutReplicaV1(root,()=>now,process.execPath)!;
 const whole=await view.peers!("win32-x64").then(()=>"",error=>String(error.message));
 expect(whole).toContain(`the fleet reader ${process.execPath}`);
 expect(whole).toContain("it ended without a complete answer");
 expect(whole).toContain(`dem Flottenleser ${process.execPath}`);
 expect(whole).toContain("er endete ohne vollständige Antwort");
 const one=await view.peers!("win32-x64",undefined,"g1-peer").then(()=>"",error=>String(error.message));
 expect(one).toContain("the readiness record of g1-peer");
 expect(one).toContain("die Bereitschaftsdaten von g1-peer");
});

test("the message is a pure function of the part, the source and the cause",()=>{
 const text=checkoutReplicaIncompleteV1({part:"part.worker",source:"source.store",cause:"cause.empty",origin:"g1-m13",path:"/s"}).message;
 expect(text).toBe("Incomplete fleet observation: the readiness record of g1-m13 could not be read from the fleet store /s (it holds no worker record) / Unvollständige Flottenbeobachtung: die Bereitschaftsdaten von g1-m13 konnten nicht aus dem Flottenspeicher /s gelesen werden (er enthält keinen Worker-Eintrag)");
});

test.skipIf(!process.env.SEMIO_TEST_FLEET_READER)("named readiness remains available beyond the whole-fleet enumeration bound",async()=>{
 const {root,store}=fleet(origins,"g1-self"),reader=process.env.SEMIO_TEST_FLEET_READER!;
 for(let i=0;i<=readiness.definitions.WorkerReadPolicy.const.maximumOrigins;i++){
  mkdirSync(join(store,"v1","origins","unrelated-"+i));
 }
 const expected=truth(store,"g1-self"),replica=fleetCheckoutReplicaV1(root,()=>now,reader)!;
 expect(await replica.ready()).toEqual(expected.ready);
 expect(await replica.peers!("win32-x64",undefined,"g1-peer")).toEqual(expected.peers["win32-x64"].filter((origin:string)=>origin==="g1-peer"));
 expect(await replica.peers!("linux-x64",undefined,"g1-peer")).toEqual([]);
 expect(await replica.peers!("win32-x64",undefined,"g1-missing")).toEqual([]);
});

const livePolls=(rows:Record<string,{ageSeconds:number;code:string|null;platform:string|null}>,own={code:"c0aeea5b1a458143",platform:"k1"}):CheckoutPollReadV1=>async()=>({own,polls:new Map(Object.entries(rows))});

test("a worker whose record is stale is eligible while it polls live with the code and platform of this machine, and never by its stale record alone",async()=>{
 const {root}=fleet(origins,"g1-self");
 const current={ageSeconds:2,code:"c0aeea5b1a458143",platform:"k1"};
 const view=fleetCheckoutReplicaV1(root,()=>now,undefined,livePolls({"g1-gone":current,"g1-busy":{...current,code:"fefdaabb1a64af6a"},"g1-peer":{...current,code:"fefdaabb1a64af6a"}}))!;
 expect([...await view.peers!("win32-x64")].sort(),"a stale record with a current poll joins; a record that is not ready with other code stays out; other code never excludes a ready record").toEqual(["g1-gone","g1-peer","g1-peer2"]);
 const without=fleetCheckoutReplicaV1(root,()=>now,undefined,async()=>undefined)!;
 expect([...await without.peers!("win32-x64")].sort(),"no poll evidence: only fresh records").toEqual(["g1-peer","g1-peer2"]);
 const stale=fleetCheckoutReplicaV1(root,()=>now,undefined,livePolls({"g1-gone":{...current,ageSeconds:400}}))!;
 expect([...await stale.peers!("win32-x64")].sort()).toEqual(["g1-peer","g1-peer2"]);
 const unknown=fleetCheckoutReplicaV1(root,()=>now,undefined,livePolls({"g1-gone":{...current,code:null}}))!;
 expect([...await unknown.peers!("win32-x64")].sort(),"a poll without a digest is not trusted").toEqual(["g1-peer","g1-peer2"]);
 const failing=fleetCheckoutReplicaV1(root,()=>now,undefined,async()=>{throw Error("scheduler down");})!;
 expect([...await failing.peers!("win32-x64")].sort()).toEqual(["g1-peer","g1-peer2"]);
});

test("a fleet store that answers empty for a moment is read again before the observation is called incomplete",async()=>{
 const {root,store}=fleet({"g1-server":null},"g1-self"),view=fleetCheckoutReplicaV1(root,()=>now)!;
 setTimeout(()=>{const directory=join(store,"v1","origins","g1-peer");mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"ready.json"),JSON.stringify({version:1,origin:"g1-peer",platform:"windows",ready:true,state:"ready",updatedMs:now-1000,stage:"workspace"}));},150);
 expect(await view.peers!("win32-x64")).toEqual(["g1-peer"]);
});

test("a worker whose record publishes a stale launcher is no peer although it polls with the current code; without the refusal it is",async()=>{
 const own={code:"c0aeea5b1a458143",platform:"macos-arm64-312cc5b2932fbb31"},poll:CheckoutPollReadV1=async()=>({own,polls:new Map([["g1-peer",{ageSeconds:2,...own}]])});
 const peers=async(refusal?:{code:string;en:string;de:string}):Promise<readonly string[]>=>{
  const {root}=fleet({"g1-self":{platform:"windows",ready:true,state:"ready",ageMs:4000},"g1-peer":{platform:"windows",ready:false,state:"backoff",ageMs:2000,...refusal===undefined?{}:{refusal}}},"g1-self");
  return await fleetCheckoutReplicaV1(root,()=>now,undefined,poll)!.peers!("win32-x64");
 };
 expect(await peers(),"a polling worker with the current code is a peer").toEqual(["g1-peer"]);
 expect(await peers({code:"stage-failed",en:"e",de:"d"}),"another refusal does not block").toEqual(["g1-peer"]);
 expect(await peers({code:"stale-launcher",en:"e",de:"d"}),"a stale launcher blocks").toEqual([]);
});

test("a replica that finds no peer says for each worker of the platform what it is doing and what its previous attempt failed with, in both languages",async()=>{
 const {root,store}=fleet({"g1-self":{platform:"windows",ready:true,state:"ready",ageMs:4000},"g1-peer":{platform:"windows",ready:false,state:"running",ageMs:2000},"g1-mac":{platform:"macos",ready:false,state:"running",ageMs:2000}},"g1-self");
 const file=join(store,"v1","origins","g1-peer","ready.json"),record=JSON.parse(readFileSync(file,"utf8"));
 writeFileSync(file,JSON.stringify({...record,stage:"native",stageIndex:1,stageCount:5,lastFailure:{stage:"native",atMs:1,exit:1,code:"stage-failed",fault:"error: could not compile `semio-framework-repo-cli`"}}));
 const view=fleetCheckoutReplicaV1(root,()=>now)!;
 expect(await view.peers!("win32-x64")).toEqual([]);
 expect(await view.refused!("win32-x64")).toEqual({en:": g1-peer working in stage native 1/5: its previous attempt failed with: error: could not compile `semio-framework-repo-cli`",de:": g1-peer working in Stufe native 1/5: sein voriger Versuch scheiterte mit: error: could not compile `semio-framework-repo-cli`"});
});

test("a degraded worker is a peer for every capability it does not withhold and none for the ones it withholds, and the replica says why in both languages",async()=>{
 const {root,store}=fleet({"g1-self":{platform:"windows",ready:true,state:"ready",ageMs:4000},"g1-peer":{platform:"windows",ready:true,state:"ready",ageMs:2000},"g1-whole":{platform:"windows",ready:true,state:"ready",ageMs:2000}},"g1-self");
 const file=join(store,"v1","origins","g1-peer","ready.json"),record=JSON.parse(readFileSync(file,"utf8"));
 writeFileSync(file,JSON.stringify({...record,stage:"native",stageIndex:1,stageCount:5,lastFailure:{stage:"native",atMs:1,exit:1,code:"stage-failed",fault:"error: could not compile"},degraded:{stage:"native",fault:"error: could not compile",attempts:3,capabilitiesWithheld:["tools","cargo"],skippedStages:[],nextAttemptMs:null,en:"e",de:"d"}}));
 const view=fleetCheckoutReplicaV1(root,()=>now)!;
 expect([...await view.peers!("win32-x64",undefined,undefined,"test")].sort()).toEqual(["g1-peer","g1-whole"]);
 expect([...await view.peers!("win32-x64",undefined,undefined,"typecheck")].sort()).toEqual(["g1-peer","g1-whole"]);
 expect(await view.peers!("win32-x64",undefined,undefined,"cargo")).toEqual(["g1-whole"]);
 expect(await view.peers!("win32-x64",undefined,undefined,"tools")).toEqual(["g1-whole"]);
 expect(await view.peers!("win32-x64",undefined,"g1-peer","cargo")).toEqual([]);
 expect(await view.peers!("win32-x64",undefined,"g1-peer")).toEqual(["g1-peer"]);
 expect(await view.refused!("win32-x64",undefined,"g1-peer","cargo")).toEqual({en:": g1-peer ready but withholds tools, cargo: its previous attempt failed with: error: could not compile",de:": g1-peer ready, hält aber tools, cargo zurück: sein voriger Versuch scheiterte mit: error: could not compile"});
});

test("named setup requires the selected origin's own current operation-ready record",async()=>{
 const vectors=join(import.meta.dir,"🔣️setup.json"),source=join(import.meta.dir,"../../../../🛰️sidecar/🚦️ready/🧬️schema/🔣️.json");
 const result=spawnSync("python3",[join(import.meta.dir,"🐍️setup.py"),vectors,source,join(import.meta.dir,"../🪪️eligibility/🔣️.json")],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const checked=JSON.parse(result.stdout) as Record<string,boolean>;
 const cases=JSON.parse(readFileSync(vectors,"utf8")) as ReadonlyArray<{id:string;ageMs:number|null;allow:boolean;recordOrigin?:string;version?:number;ready?:boolean;state?:string;refusal?:string;platform?:string;withheld?:string;refreshing?:boolean}>;
 const own={code:"tested",platform:"win32-x64"},polls=new Map([["g1-peer",{...own,ageSeconds:2}]]);
 let polled=0;
 const {root,store}=fleet({"g1-self":origins["g1-self"],"g1-peer":null},"g1-self"),directory=join(store,"v1","origins","g1-peer");
 const poll=async()=>{polled++;return{own,polls};},replica=fleetCheckoutReplicaV1(root,()=>now,undefined,poll)!;
 const heartbeat=join(directory,"pool.json");
 writeFileSync(heartbeat,"{}");utimesSync(heartbeat,now/1000,now/1000);
 const caller=new AbortController(),identity={origin:"g1-peer",capability:"tools",platform:"win32-x64"} as const;
 for(const vector of cases){
  writeFileSync(join(directory,"ready.json"),JSON.stringify({version:vector.version??1,origin:vector.recordOrigin??identity.origin,platform:vector.platform??"windows",state:vector.state??"ready",ready:vector.ready??true,
   updatedMs:vector.ageMs===null?undefined:now-vector.ageMs,beatMilliseconds:30000,refreshing:vector.refreshing,refusal:vector.refusal===undefined?null:{code:vector.refusal,en:"e",de:"d"},
   degraded:vector.withheld===undefined?undefined:{stage:"tools",capabilitiesWithheld:[vector.withheld]}}));
  expect(checked[vector.id],vector.id).toBe(vector.allow);
  expect((await replica.namedSetup!(identity,caller.signal)).ready,vector.id).toBe(vector.allow);
 }
 expect(polled).toBe(0);
 writeFileSync(join(directory,"ready.json"),JSON.stringify({version:1,origin:identity.origin,platform:"windows",state:"running",ready:false,updatedMs:now}));
 expect(await replica.peers!(identity.platform,caller.signal,identity.origin)).toEqual([identity.origin]);
 expect(polled).toBe(1);
 expect(await replica.roster!(caller.signal)).toEqual(["g1-peer"]);
 caller.abort(Error("cancelled setup observation"));
 await expect(replica.namedSetup!(identity,caller.signal)).rejects.toThrow("cancelled setup observation");
});

test("a slow store skips the fleet only while there is no census record, and is reported as slow",async()=>{
 const bare=fleet(origins,"g1-self"),recorded=fleet(origins,"g1-self");
 for(const {store} of [bare,recorded])fileSharedVerdictPortV1().write(store,{access:"slow",atMs:Date.now()});
 writeFileSync(join(recorded.root,".cache","f","ready-census.json"),JSON.stringify({version:1,store:recorded.store,takenMs:now-1000,rows:[{origin:"g1-peer",platform:"windows",liveness:"ready",refusal:null}]}));
 const failure=await fleetCheckoutReplicaV1(bare.root,()=>now)!.peers!("win32-x64").then(()=>"",error=>String(error.message));
 expect(failure).toContain("the shared fleet store is slow");
 expect(failure).toContain("der gemeinsame Flottenspeicher ist langsam");
 expect(failure).not.toContain("consent");
 expect(await fleetCheckoutReplicaV1(recorded.root,()=>now)!.peers!("win32-x64")).toEqual(["g1-peer"]);
});
