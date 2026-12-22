/** 🎭️ Contract: the role-state record of the build agent is closed by its schema (the own validator and Ajv agree on every shared record), the switches, the folding of decisions and the readiness state of the gate equal the shared vectors and an independent Python oracle, and the recorder writes the local record at once and publishes it to the store only through the store gate, folding the decisions made meanwhile into one write.
 * @see ../🧬️schema/🔣️.json @see ./🧫️cases.json @see ./🐍️.py */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {STORE_GATE_POLICY_V1,createStoreGateV1} from "../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {AGENT_ROLES_POLICY_V1,agentRoleStateErrorsV1,agentRoleStateNextV1,agentRoleSwitchedOffV1,agentRolesFileV1,agentRolesStoreV1,createAgentRoleStateV1,type AgentRoleStateV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./🧫️cases.json" with {type:"json"};

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const temporary=(name:string):string=>{const path=mkdtempSync(join(tmpdir(),name));scratch.push(path);return path;};
const oracle=():{records:boolean[];switches:(string|null)[];next:unknown[];gate:unknown[]}=>{
 const run=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout);
};

test("every shared record is judged alike by the own validator, by Ajv and by the Python oracle",()=>{
 const ajv=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/RoleState"}),model=oracle();
 cases.records.forEach((row,index)=>{
  expect(agentRoleStateErrorsV1(row.record).length===0,row.name).toBe(row.valid);
  expect(ajv(row.record),row.name).toBe(row.valid);
  expect(model.records[index],row.name).toBe(row.valid);
 });
});

test("the switches, the folding of decisions and the readiness state of a restarting gate equal the vectors and the Python oracle",()=>{
 const model=oracle();
 cases.switches.forEach((row,index)=>{expect(agentRoleSwitchedOffV1(row.role as "ready",row.environment),row.name).toBe(row.expected as never);expect(model.switches[index],row.name).toBe(row.expected);});
 cases.next.forEach((row,index)=>{
  const previous=(row.previous??undefined) as AgentRoleStateV1|undefined,next=agentRoleStateNextV1(previous,row.input as never);
  expect(next,row.name).toEqual(row.expected as never);
  expect(model.next[index],row.name).toEqual(row.expected);
  expect(agentRoleStateErrorsV1(next),row.name).toEqual([]);
  if(previous!==undefined&&JSON.stringify(row.expected)===JSON.stringify(previous))expect(next,row.name).toBe(previous);
 });
 cases.gate.forEach((row,index)=>expect(model.gate[index],row.name).toEqual(row.expected));
 expect(new Set(cases.gate.map(row=>row.expected.readyState))).toEqual(new Set(schema.definitions.ReadyState.enum));
});

test("the recorder writes the local record at once and publishes it beside ready.json through the store gate, one write for the decisions made meanwhile, and none while the store does not pass",async()=>{
 const root=temporary("roles-root-"),storeRoot=temporary("roles-store-"),environment={SEMIO_FLEET_STORE_ROOT:storeRoot,SEMIO_FLEET_ORIGIN:"g1-m01"},store=agentRolesStoreV1(environment)!;
 expect(store).toEqual({root:storeRoot,file:join(storeRoot,"v1","origins","g1-m01",AGENT_ROLES_POLICY_V1.storeName)});
 expect(agentRolesStoreV1({SEMIO_FLEET_ORIGIN:"g1-m01"})).toBeUndefined();
 let access:"ok"|"unreachable"="unreachable",probes=0;
 const gate=createStoreGateV1({probe:async()=>{probes++;return access;},policy:{...STORE_GATE_POLICY_V1,verdictMilliseconds:1}});
 const lines:string[]=[],recorder=createAgentRoleStateV1({file:agentRolesFileV1(root),store,pid:4242,agentVersion:"abc",gate,report:line=>lines.push(line)});
 recorder.decide("ready",{state:"off",switch:"SEMIO_READY",atMs:1000});
 expect(JSON.parse(readFileSync(agentRolesFileV1(root),"utf8")).roles.ready).toEqual({state:"off",switch:"SEMIO_READY",atMs:1000});
 await recorder.published();
 expect(existsSync(store.file),"a store that does not pass the gate gets nothing").toBe(false);
 access="ok";
 recorder.decide("graph",{state:"started",atMs:1100});recorder.decide("pool",{state:"started",atMs:1200});recorder.decide("spool",{state:"failed",exit:1,reason:"boom",atMs:1300});
 await recorder.published();
 const published=JSON.parse(readFileSync(store.file,"utf8"));
 expect(published).toEqual(recorder.current() as never);
 expect(Object.keys(published.roles).sort()).toEqual(["graph","pool","ready","spool"]);
 expect(probes,"the folded decisions cost one gate question each publication round, not one per decision").toBeLessThanOrEqual(3);
 recorder.decide("graph",{state:"started",atMs:1400});
 expect(recorder.current()?.wallMs,"a repeated decision writes nothing").toBe(1300);
 expect(lines).toEqual([]);
});
