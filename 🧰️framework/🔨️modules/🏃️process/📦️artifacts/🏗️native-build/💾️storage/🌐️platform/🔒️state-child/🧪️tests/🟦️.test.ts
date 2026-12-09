import {test,expect,mock} from "bun:test";
import {Database} from "bun:sqlite";
import corpus from "./🔣️.json" with {type:"json"};
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import schema from "../../../../../../💾️state/🧬️schema/🔣️.json" with {type:"json"};
const policy=schema.definitions.Policy.const,digest=createHash("sha256").update(JSON.stringify(policy)).digest("hex"),control={},parent={root:resolve("/owner/m"),maximumPhysicalBytes:4000000000},envelope={root:parent.root,capacityBytes:parent.maximumPhysicalBytes,leaseDirectory:"/leases"};
const backing={identity:"backing",root:parent.root,maximumPhysicalBytes:parent.maximumPhysicalBytes},charge={backing,allocation:{kind:"persistent-state",owner:policy.owner+":"+digest,bytes:policy.chargeBytes,phase:"committed"},recheck:async()=>{}};
mock.module("../../../🟦️.ts",()=>({requireNativeStorageReservationV1:(c:unknown,k:unknown)=>{if(c!==charge||k!==control)throw Error("unissued charge")},readNativeStorageReservationPolicyV1:(c:unknown,k:unknown)=>{if(c!==charge||k!==control)throw Error("unissued charge");return envelope}}));
let observedBacking=backing;
mock.module("../../🟦️.ts",()=>({readNativePlatformImageBackingV1:async()=>observedBacking,requireNativePlatformImageV1:(p:unknown,k:unknown)=>{if(p!==parent||k!==control)throw Error("unissued parent")}}));
mock.module("../../../../../../📦️packages/🟦️typescript/🧭️routing/🟦️.ts",()=>({requireIssuedResourceControlRefinementV1:(a:unknown,b:unknown)=>{if(a!==control||b!==control)throw Error("unissued control")}}));
const api=await import("../🟦️.ts");
const options={directory:join(parent.root,policy.directory),leaseDirectory:envelope.leaseDirectory,filesystemBytes:policy.filesystemBytes,maximumPhysicalBytes:policy.maximumBackingBytes,control};
test("state authority is exact, scoped and cannot authorize other paths",async()=>{
 expect(api.isNativePersistentStateChildV1(parent as never,options as never)).toBe(false);
 let expired:()=>boolean=()=>false;
 await api.withNativePersistentStateChildAuthorityV1(parent as never,charge as never,control as never,async()=>{
  const db=new Database(":memory:");try{db.exec("create table cases(id text,directory text,filesystem text)");for(const row of corpus.cases){db.query("insert into cases values(?,?,?)").run(row.id,row.directory,row.filesystem);const oracle=db.query<{result:string},[string]>("select case when directory != 'canonical' then 'unrelated' when filesystem != 'exact' then 'refuse' else 'allow' end as result from cases where id=?").get(row.id)!.result;const input={...options,...row.directory==="other"?{directory:join(parent.root,"persistent/other")}:{},...row.filesystem==="changed"?{filesystemBytes:1}:{}};let result:string;try{result=api.isNativePersistentStateChildV1(parent as never,input as never)?"allow":"unrelated"}catch{result="refuse"}expect(result,row.id).toBe(oracle);expect(result,row.id).toBe(row.expected)}}finally{db.close();}
  expect(api.isNativePersistentStateChildV1(parent as never,options as never)).toBe(true);
  expect(api.isNativePersistentStateChildV1(parent as never,{...options,directory:join(parent.root,"persistent/other")} as never)).toBe(false);
  expect(()=>api.isNativePersistentStateChildV1(parent as never,{...options,filesystemBytes:1} as never)).toThrow("envelope");
  expect(()=>api.isNativePersistentStateChildV1(parent as never,{...options,control:{}} as never)).toThrow("unissued control");
  expired=()=>api.isNativePersistentStateChildV1(parent as never,options as never);
  await new Promise<void>(resolve=>setTimeout(resolve,1));
  const deferred=new Promise<void>(resolve=>setTimeout(()=>{expect(expired).toThrow("Live persistent");resolve()},20));
  void deferred;
 });
 await new Promise<void>(resolve=>setTimeout(resolve,30));
 await expect(api.withNativePersistentStateChildAuthorityV1(parent as never,{} as never,control as never,async()=>{})).rejects.toThrow("unissued charge");
 observedBacking={...backing,identity:"other"};await expect(api.withNativePersistentStateChildAuthorityV1(parent as never,charge as never,control as never,async()=>{})).rejects.toThrow("parent backing");
});
