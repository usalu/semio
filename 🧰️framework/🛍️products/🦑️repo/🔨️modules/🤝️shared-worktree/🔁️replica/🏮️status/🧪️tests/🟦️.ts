import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readdirSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import fleetSchema from "../../../../📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json" with {type:"json"};
import {createReplicaStatusPublisherV1,replicaStatusPathV1,requireReplicaStatusV1,writeReplicaStatusV1} from "../🟦️.ts";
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
