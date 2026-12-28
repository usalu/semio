import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {expect,test} from "bun:test";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema.json" with {type:"json"};
import loadSchema from "../../../../🌡️load/🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {placementIdleCountV1,placementSparedV1,placementRequiredV1,planDispatchV1,type PlacementOperationV1,type PlacementWorkerV1,type RemoteExecutionLoadEntryV1} from "../../🟦️.ts";
import {placementStandingV1} from "../../🗣️standing/🟦️.ts";

type Case=(typeof fixture.cases)[number];
const now=1_000_000;
const properties=(names:readonly string[])=>names.map(name=>({name,value:"1"}));
const operation=(item:Case):PlacementOperationV1=>({id:"op",platform:properties(item.operation.requires),tried:new Set(),requester:item.operation.requester??undefined,peakMegabytes:item.operation.peakMegabytes});
const workers=(item:Case):PlacementWorkerV1[]=>item.workers.map(row=>({id:row.origin,name:row.origin,origin:row.origin,properties:[...properties(row.properties),{name:"Arch",value:"arm64"},{name:"OSFamily",value:"macos"}],concurrency:4,running:0,waiting:true,draining:row.draining,refusedUntilMs:0}));
const table=(item:Case)=>new Map<string,RemoteExecutionLoadEntryV1>(item.workers.map(row=>[row.origin,{receivedAtMs:now,offloadedIn:0,offloadedOut:0,refused:0,report:{version:1,origin:row.origin,platform:{key:"k",os:"macos",arch:"arm64",toolchain:null,target:null},capacity:{cores:row.cores,memoryMegabytes:row.memoryMegabytes},running:0,queued:0,pressure:"normal",freeMegabytes:row.freeMegabytes,load:row.load,headroom:row.headroom,wallMs:now,worker:{state:"idle",concurrency:4,running:0,sandbox:null,confinement:null,network:null},counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0}}}}]));

test("the fixture is of its schema and states the live policy",()=>{
 expect(validateJsonSchemaSubset(schema,fixture,schema)).toEqual([]);
 const {coordinatorOriginSuffix,coordinatorBusyCeilingPermille,coordinatorKeptMegabytes}=loadSchema.definitions.Policy.const;
 expect(fixture.policy).toEqual({coordinatorOriginSuffix,coordinatorBusyCeilingPermille,coordinatorKeptMegabytes});
});

test("a strained coordinator is placed on only when no other machine can take the action",()=>{
 for(const item of fixture.cases){
  const all=workers(item),loads=table(item),wanted=operation(item),required=placementRequiredV1(wanted.platform,undefined);
  const spared=all.some(worker=>placementSparedV1(wanted,worker,all,loads,required,now));
  const assigned=planDispatchV1([wanted],all,loads,now)[0]?.worker??null;
  const placed:{name:string;spared:boolean;assigned:string|null}={name:item.name,spared,assigned},wantedPlacement:typeof placed={name:item.name,...item.expected};
  expect(placed).toEqual(wantedPlacement);
  expect(placementIdleCountV1(wanted,all,loads,now).candidates>0).toBe(assigned!==null);
 }
});

test("a spared coordinator says why in English and German",()=>{
 const item=fixture.cases.find(row=>row.expected.spared)!,standing=placementStandingV1(operation(item),workers(item),table(item),now),row=standing.rows.find(each=>each.key==="g1-server")!;
 expect(row.state).toBe("reserved");
 expect(row.why).toContain("coordinator");
 expect(row.why).toContain("Koordinator");
 expect(standing.fit).toBe(1);
});

test("the Python oracle agrees with every case",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.stdout+run.stderr).toContain('"failures": []');
 expect(run.status).toBe(0);
});
