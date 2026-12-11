import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {READY_POLICY_V1 as P,createReadyStatusV1,startReadyLivenessV1} from "../../🟦️.ts";
import {readySidecarSilenceV1} from "../../💔️silence/🟦️.ts";
import {storeGateV1} from "../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";

/** 💓️ Contract: the record `ready.json` of a worker that owes beats is renewed on a clock of its own, whatever the work does; a worker that owes none is not written. */
const rig=async(patch:Record<string,unknown>)=>{
 const store=mkdtempSync(join(tmpdir(),"ready-liveness-")),w={clock:1_000_000};
 expect(await storeGateV1.settle(store)).toBe("ok");
 const status=createReadyStatusV1({store,origin:"g1-m95",platform:"linux",now:()=>w.clock}),timers:(()=>void)[]=[];
 const file=join(store,"v1","origins","g1-m95","ready.json"),read=()=>JSON.parse(readFileSync(file,"utf8")) as {updatedMs:number;state:string};
 status.update(patch);
 const liveness=startReadyLivenessV1(status,P.livenessMilliseconds,run=>{timers.push(run);return timers.length;},()=>undefined);
 return{store,w,read,fire:()=>timers[0]!(),liveness,count:()=>timers.length};
};

test("a stage that makes no progress for ten minutes keeps its record fresh: it is never silent for the watchdog",async()=>{
 const world=await rig({state:"running",ready:false,stage:"workspace"});
 try{
  const started=world.read().updatedMs;
  for(let beat=1;beat<=60;beat++){
   world.w.clock+=P.livenessMilliseconds;world.fire();
   const silence=readySidecarSilenceV1({status:world.read(),nowMs:world.w.clock});
   expect(silence.state,`beat ${beat}`).toBe("fresh");expect(silence.missedBeats).toBeLessThan(P.silentBeatsMaximum);
  }
  expect(world.read().updatedMs-started).toBeGreaterThanOrEqual(P.statusHeartbeatMilliseconds);
  expect(world.count()).toBe(1);
 }finally{rmSync(world.store,{recursive:true,force:true});}
});

test("the same silence without the liveness timer is what the launcher ended every 5.5 minutes",async()=>{
 const world=await rig({state:"running",ready:false,stage:"workspace"});
 try{
  world.w.clock+=10*P.statusHeartbeatMilliseconds;
  expect(readySidecarSilenceV1({status:world.read(),nowMs:world.w.clock}).state).toBe("silent");
 }finally{rmSync(world.store,{recursive:true,force:true});}
});

test("a ready worker writes nothing on the timer, and the timer stops",async()=>{
 const world=await rig({state:"ready",ready:true});
 try{
  const written=world.read().updatedMs;
  world.w.clock+=10*P.statusHeartbeatMilliseconds;world.fire();
  expect(world.read().updatedMs).toBe(written);
 }finally{world.liveness.stop();rmSync(world.store,{recursive:true,force:true});}
});

test("a write the closed store gate skipped is retried by the next beat and does not use up the heartbeat slot, whatever the state",async()=>{
 const store=mkdtempSync(join(tmpdir(),"ready-liveness-gate-")),w={clock:1_000_000};
 try{
  const status=createReadyStatusV1({store,origin:"g1-m94",platform:"linux",now:()=>w.clock}),file=join(store,"v1","origins","g1-m94","ready.json");
  status.update({state:"ready",ready:true});
  expect(()=>readFileSync(file,"utf8")).toThrow();
  expect(await storeGateV1.settle(store)).toBe("ok");
  status.heartbeat();
  expect(JSON.parse(readFileSync(file,"utf8")).state).toBe("ready");
 }finally{rmSync(store,{recursive:true,force:true});}
});
