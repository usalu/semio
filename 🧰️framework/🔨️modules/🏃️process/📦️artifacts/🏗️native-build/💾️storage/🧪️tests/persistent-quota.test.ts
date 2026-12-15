import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./persistent-quota.json" with {type:"json"};
import {nativeStorageEventV1,requireNativeStorageDisjointQuotaV1} from "../📜️journal/🟦️.ts";

test("persistent and other charges stay disjoint against SQLite",()=>{
 const db=new Database(":memory:");try{for(const row of cases){db.exec("drop table if exists charges; create table charges(kind text, bytes integer)");for(const item of [...row.held,row.request])db.query("insert into charges values (?,?)").run(item.kind,item.bytes);const result=db.query("select coalesce(sum(case when kind=\"persistent-state\" then bytes else 0 end),0) as persistent,coalesce(sum(case when kind!=\"persistent-state\" then bytes else 0 end),0) as other from charges").get() as {persistent:number;other:number};const oracle=row.artifact<=row.workspace-row.persistent&&result.persistent<=row.persistent&&result.other<=row.artifact;let allowed=true;try{requireNativeStorageDisjointQuotaV1({maximumWorkspaceBytes:row.workspace,maximumArtifactBytes:row.artifact,maximumPersistentBytes:row.persistent},row.held,row.request)}catch{allowed=false}expect(allowed).toBe(row.allowed);expect(allowed).toBe(oracle);}}finally{db.close();}
});
test("both state quota producers are admitted by the closed schema",()=>{
 const validate=new Ajv({strict:false}).compile(schema.definitions.Policy);for(const [artifact,persistent] of [[40,60],[0,100]])expect(validate({version:1,root:"/state",leaseDirectory:"/leases",capacityBytes:110,maximumWorkspaceBytes:100,maximumArtifactBytes:artifact,maximumPersistentBytes:persistent})).toBe(true);
 const source=readFileSync(new URL("../../../../💾️state/🟦️.ts",import.meta.url),"utf8");expect(source).toContain("maximumArtifactBytes:0,maximumPersistentBytes:policy.filesystemBytes");expect(source).toContain("(parentPolicy.maximumPersistentBytes??0)<policy.chargeBytes");
});

test("regrowth beyond the disjoint budget refuses before journal mutation",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),event=source.indexOf("const next=nativeStorageEventV1(state,event,capacityBytes)"),guard=source.indexOf("requireNativeStorageDisjointQuotaV1",event),write=source.indexOf("mutate();const fd=openSync",event);expect(event).toBeGreaterThan(-1);expect(guard).toBeGreaterThan(event);expect(guard).toBeLessThan(write);
 const original={version:1 as const,sequence:1,allocations:[{id:"a".repeat(32),owner:"x",kind:"artifact-publication" as const,bytes:40,phase:"committed" as const},{id:"b".repeat(32),owner:"s",kind:"persistent-state" as const,bytes:60,phase:"committed" as const}]},policy={maximumWorkspaceBytes:100,maximumArtifactBytes:40,maximumPersistentBytes:60};
 const grown={...original,allocations:[{...original.allocations[0]!,bytes:41},original.allocations[1]!]};expect(()=>requireNativeStorageDisjointQuotaV1(policy,grown.allocations)).toThrow();expect(original.allocations[0]!.bytes).toBe(40);
});

test("a tighter policy still permits retiring a nonpersistent charge",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8");expect(source).toContain("event.type===\"reserved\"||event.type===\"regrown\"||event.type===\"funding-reserved\"");
 const id="a".repeat(32),state={version:1 as const,sequence:1,allocations:[{id,owner:"x",kind:"artifact-publication" as const,bytes:41,phase:"committed" as const},{id:"b".repeat(32),owner:"s",kind:"persistent-state" as const,bytes:60,phase:"committed" as const}]};
 expect(()=>requireNativeStorageDisjointQuotaV1({maximumWorkspaceBytes:100,maximumArtifactBytes:40,maximumPersistentBytes:60},state.allocations)).toThrow();const pending=nativeStorageEventV1(state,{type:"retiring",id},110),settled=nativeStorageEventV1(pending,{type:"retired",id},110);expect(settled.allocations).toHaveLength(1);expect(settled.allocations[0]!.kind).toBe("persistent-state");expect(()=>requireNativeStorageDisjointQuotaV1({maximumWorkspaceBytes:100,maximumArtifactBytes:40,maximumPersistentBytes:60},settled.allocations)).not.toThrow();
});
