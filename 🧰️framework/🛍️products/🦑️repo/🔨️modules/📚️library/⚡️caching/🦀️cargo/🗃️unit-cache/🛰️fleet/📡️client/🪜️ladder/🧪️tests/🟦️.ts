import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {FLEET_POLICY_V1} from "../../../🪪️identity/🟦️.ts";
import {createFleetProbeGateV1,fleetEpisodeNextV1,fleetEpisodePhaseV1,parseFleetEpisodeV1,type FleetEpisodeV1} from "../🟦️.ts";

const path=join(import.meta.dir,"🧫️vectors.json"),doc=JSON.parse(readFileSync(path,"utf8")) as {policy:typeof FLEET_POLICY_V1.breaker;cases:{name:string;events:[string,number][]}[]};
const run=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py"),path],{encoding:"utf8"}),oracle=JSON.parse(run.stdout) as {results:unknown[][]};
const scratch:string[]=[],directory=()=>{const made=mkdtempSync(join(tmpdir(),"fleet-ladder-"));scratch.push(made);return made;};
afterAll(()=>{for(const made of scratch)rmSync(made,{recursive:true,force:true});});

function replay(events:[string,number][]):unknown[]{
 let episode:FleetEpisodeV1|undefined;const out:unknown[]=[];
 for(const [kind,now] of events){
  if(kind==="fault"){episode=fleetEpisodeNextV1(episode,now,doc.policy);out.push(episode.step);}
  else if(kind==="success")episode=undefined;
  else out.push(fleetEpisodePhaseV1(episode,now,doc.policy));
 }
 return out;
}

test("the independent oracle ran and answered every vector",()=>{expect(run.status).toBe(0);expect(oracle.results.length).toBe(doc.cases.length);});
test("every vector equals the independent oracle",()=>{doc.cases.forEach((scenario,index)=>{expect(replay(scenario.events),scenario.name).toEqual(oracle.results[index]!);});});
test("the shipped policy is the ladder 15 s, 30 s, 1 min, 5 min",()=>{expect(FLEET_POLICY_V1.breaker.ladderMilliseconds).toEqual([15000,30000,60000,300000]);});

test("after the wait exactly one of many concurrent clients probes and a failed probe climbs one rung",()=>{
 const state=directory(),policy=FLEET_POLICY_V1.breaker,gates=Array.from({length:12},()=>createFleetProbeGateV1(state,"episode","probe",policy));
 const t0=1_000_000;
 expect(gates.every(gate=>gate.usable(t0))).toBe(true);
 gates[0]!.fault(t0);
 expect(gates.some(gate=>gate.usable(t0+14999))).toBe(false);
 const after=gates.map(gate=>gate.usable(t0+15000));
 expect(after.filter(Boolean).length).toBe(1);
 gates[0]!.fault(t0+15100);
 expect(parseFleetEpisodeV1(readFileSync(join(state,"episode"),"utf8"))?.step).toBe(1);
 expect(gates.some(gate=>gate.usable(t0+15100+29999))).toBe(false);
 expect(gates.filter(gate=>gate.usable(t0+15100+30000)).length).toBe(1);
});

test("a probe that never reports is replaced after its time to live and a success closes the episode for everyone",()=>{
 const state=directory(),policy=FLEET_POLICY_V1.breaker,first=createFleetProbeGateV1(state,"episode","probe",policy),second=createFleetProbeGateV1(state,"episode","probe",policy);
 writeFileSync(join(state,"episode"),"0 100 0\n");
 expect(first.usable(200)).toBe(true);
 expect(second.usable(201)).toBe(false);
 const stale=Date.now()/1000-60;
 utimesSync(join(state,"probe"),stale,stale);
 expect(second.usable(Date.now()+1)).toBe(true);
 first.success();
 expect(second.usable(300)).toBe(true);
 expect(second.open(300)).toBe(false);
});
