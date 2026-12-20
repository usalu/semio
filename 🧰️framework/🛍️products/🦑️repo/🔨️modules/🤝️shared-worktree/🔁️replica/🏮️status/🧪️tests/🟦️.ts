import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdtempSync,readdirSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import fleetSchema from "../../../../📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json" with {type:"json"};
import {REPLICA_STATUS_POLICY_V1,REPLICA_STATUS_REFUSAL_V1,createReplicaStatusPublisherV1,replicaStatusPathV1,replicaStatusRefusalV1,requireReplicaStatusV1,writeReplicaStatusV1} from "../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const worktree=():string=>{const root=mkdtempSync(join(tmpdir(),"replica-status-"));scratch.push(root);return root;};
const read=(root:string):Record<string,unknown>=>JSON.parse(readFileSync(replicaStatusPathV1(root),"utf8")) as Record<string,unknown>;

test("the publisher writes on a changed state and on the heartbeat, and reads the store only when the facts are due",async()=>{
 const root=worktree();let clock=cases.start,reads=0;
 const publisher=createReplicaStatusPublisherV1({worktree:root,storeRoot:"unused",origin:"m",now:()=>clock,heartbeatMilliseconds:cases.heartbeatMilliseconds,factsMilliseconds:cases.factsMilliseconds,facts:async()=>{reads++;return cases.facts;},dirModes:async()=>cases.dirModes});
 for(const step of cases.steps){
  clock+=step.advance;publisher.note(step.note);
  expect(await publisher.tick()).toBe(step.published);
  expect(reads).toBe(step.reads);
 }
 expect(read(root)).toEqual({version:1,source:"daemon",origin:"m",wallMs:clock,reason:"fresh",backlog:cases.facts,dirModes:cases.dirModes});
 expect(readdirSync(join(root,".cache","f")).filter(name=>name.endsWith(".tmp"))).toEqual([]);
});

test("a record validates against the schema with a third-party validator, and a damaged one is refused",async()=>{
 const root=worktree(),record={version:1,source:"daemon",origin:"m",wallMs:1,reason:"fresh",backlog:cases.facts,dirModes:cases.dirModes,changes:cases.changes} as const;
 expect(await writeReplicaStatusV1(root,record)).toBe(true);
 const ajv=new Ajv({strict:false});
 expect(ajv.validate({$ref:"#/definitions/ReplicaStatusRecord",definitions:fleetSchema.definitions},read(root))).toBe(true);
 expect(()=>requireReplicaStatusV1({...record,origin:""})).toThrow();
 expect(await writeReplicaStatusV1(root,{...record,source:"nobody"} as never)).toBe(false);
 expect(read(root).source).toBe("daemon");
});

test("a failed store read publishes nothing, so the record goes stale instead of lying",async()=>{
 const root=worktree();
 const publisher=createReplicaStatusPublisherV1({worktree:root,storeRoot:"unused",origin:"m",now:()=>cases.start,facts:async()=>{throw Error("nfs down");}});
 publisher.note(cases.failure.note);
 expect(await publisher.tick()).toBe(cases.failure.published);
 expect(()=>readFileSync(replicaStatusPathV1(root))).toThrow();
});

test("the bound policy and refusal equal the schema, and four behind-schema shapes refuse and publish nothing",async()=>{
 const held=fleetSchema.definitions.NativeBacklogReadPolicy.const as Record<string,unknown>;
 for(const [key,value] of Object.entries(REPLICA_STATUS_POLICY_V1))expect(held[key],key).toBe(value);
 expect<unknown>(REPLICA_STATUS_REFUSAL_V1).toEqual(fleetSchema.definitions.ReplicaStatusRefusal.const);
 expect(replicaStatusRefusalV1()).toBeUndefined();
 const behind=[{definitions:{}},{},{definitions:{ReplicaStatusRecord:fleetSchema.definitions.ReplicaStatusRecord}},{definitions:{ReplicaStatusRecord:fleetSchema.definitions.ReplicaStatusRecord,NativeBacklogReadPolicy:{const:{...held,statusFreshMilliseconds:1}}}}];
 for(const schema of behind){
  expect(replicaStatusRefusalV1(schema)).toEqual(REPLICA_STATUS_REFUSAL_V1);
  const root=worktree(),publisher=createReplicaStatusPublisherV1({worktree:root,storeRoot:"unused",origin:"m",now:()=>cases.start,facts:async()=>cases.facts,schema});
  publisher.note("x");
  expect(publisher.refusal()).toEqual(REPLICA_STATUS_REFUSAL_V1);
  expect(await publisher.tick()).toBe(false);
  expect(existsSync(replicaStatusPathV1(root))).toBe(false);
  expect(()=>requireReplicaStatusV1({},schema)).toThrow(REPLICA_STATUS_REFUSAL_V1.code);
 }
});

test("a child process imports the module against an old schema file and fails nothing at load",()=>{
 const code=`import("${join(import.meta.dir,"..","🟦️.ts").replaceAll("\\\\","/")}").then(module=>{const refusal=module.replicaStatusRefusalV1({definitions:{}});process.exit(refusal?.code==="replica-status-schema-behind"?0:3);},()=>process.exit(2));`;
 expect(spawnSync(process.execPath,["-e",code],{encoding:"utf8"}).status).toBe(0);
});
