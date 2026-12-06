import {afterAll,expect,test} from "bun:test";
import readiness from "../../../../🛰️sidecar/🚦️ready/🧬️schema/🔣️.json" with {type:"json"};
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {checkoutReplicaIncompleteV1,fleetCheckoutReplicaV1} from "../🟦️.ts";
import {checkoutTestGateV1} from "../../🚦️gate/🟦️.ts";

/** 🧭️ Contract: the replica view observes the fleet from the fleet store itself, so no machine is "not Ready (Incomplete fleet observation)" because of the `repo` binary an account happens to have; an observation that cannot finish names the missing part and the source in English and German. */
const now=1_700_000_000_000,oracle=join(import.meta.dir,"🐍️.py"),roots:string[]=[];
const fleet=(origins:Readonly<Record<string,{platform:string;ready:boolean;state:string;ageMs:number}|null>>,self:string)=>{
 const root=mkdtempSync(join(tmpdir(),"fr2-")),store=join(root,"store");
 roots.push(root);
 mkdirSync(join(root,".cache","f"),{recursive:true});
 writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({originId:self,groupId:"g1",storeRoot:store}));
 for(const [name,row] of Object.entries(origins)){
  const directory=join(store,"v1","origins",name);
  mkdirSync(directory,{recursive:true});
  if(row!==null)writeFileSync(join(directory,"ready.json"),JSON.stringify({version:1,origin:name,platform:row.platform,ready:row.ready,state:row.state,updatedMs:now-row.ageMs,stage:"workspace"}));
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
