import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { loadProductFunctionsV1 } from "../../../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import { resolve } from "node:path";
import { selectObsoleteDarwinCompilerChildV1 } from "../⚓️funded.ts";
import { DARWIN_RUST_SUBSTRATE_RECEIPT_V1 as receipt } from "../../🧾️receipt/🟦️.ts";
import type { NativeStorageAllocationV1 } from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts";
import corpus from "./⚓️.json";
import schema from "./⚓️schema.json";

test("only one exact obsolete compiler child can make room for the current placement",()=>{
 expect(new Ajv().compile(schema)(corpus)).toBe(true);
 const db=new Database(":memory:");
 const parent=resolve("/native-parent"),unit=receipt.metadataBytes,identity="[11,101,440,22]";
 const child={directory:parent+"-bbbbbbbb",filesystemBytes:unit,maximumPhysicalBytes:2*unit};
 const placement={parent:{directory:parent},child};
 try{
  db.exec("create table charges(kind text, bytes integer)");
  for(const item of corpus){
   db.exec("delete from charges");
   const candidates=item.rows.map((kind,index)=>{
    const id=String(index+1).repeat(32),directory=kind==="active"?child.directory:kind==="foreign-path"?resolve("/foreign"):`${parent}-${String(index+3).repeat(8)}`;
    const phase=kind==="retiring"?"retiring":kind==="unborn"?"reserved":"committed";
    const bytes=kind==="artifact"?unit:kind==="foreign-charge"?2*unit:3*unit;
    db.query("insert into charges values (?,?)").run(kind,bytes);
    const allocation:NativeStorageAllocationV1={id,owner:kind==="foreign-owner"?"other":receipt.owner,kind:kind==="artifact"?"artifact-publication":"compiler-state",phase,bytes,...kind==="artifact"?{}:{child:{version:1,allocation:id,parentIdentity:kind==="foreign-parent"?"[11,102,440,22]":kind==="rebound"?"[33,101,440,44]":identity,directory,filesystemBytes:kind==="foreign-geometry"?2*unit:unit,maximumPhysicalBytes:2*unit,policySha256:kind==="foreign-policy"?"a".repeat(64):receipt.policySha256}}};
    return allocation;
   });
   const capacity=item.capacity*unit;
   const want=db.query(`with total as (select sum(bytes) used, count(*) filter (where kind='active') active from charges),
    candidates as (select kind from charges,total where kind in ('obsolete','retiring','other-obsolete','rebound') and active=0 and ?1> ?2-used and ?1<=?2-used+bytes)
    select case when count(*)=1 then min(kind) end kind from candidates`).get(3*unit,capacity) as {kind:string|null};
   expect(want.kind).toBe(item.selected);
   const id=selectObsoleteDarwinCompilerChildV1({placement,parentIdentity:identity,capacityBytes:capacity,state:{version:1,sequence:candidates.length,allocations:candidates}});
   expect(id===undefined?null:item.rows[candidates.findIndex(row=>row.id===id)]).toBe(item.selected);
  }
 }finally{db.close();}
});

test("the compiler rechecks the candidate under its writer before recovering an allocation",async()=>{
 const source=new URL("../⚓️funded.ts",import.meta.url);
 const control={publish:async()=>{}},original="original",replacement="replacement",workspace=process.cwd();
 for(const moves of [[undefined],[original,undefined],[original,replacement],[original,original]]){
  const calls:string[]=[];
  let reading=0;
  const body=(await loadProductFunctionsV1(source,["makeRoomForDarwinCompilerChildV1"],{
   requireRepositoryCacheStoreV1:()=>{},readNativeStorageReservationPolicyV1:()=>({leaseDirectory:"/leases",capacityBytes:200}),
   observeNativeStorageStateV1:async()=>{calls.push("read");return moves[reading++];},
   selectObsoleteDarwinCompilerChildV1:({state}:{state:string|undefined})=>state,
   acquireQueuedResourceLease:async()=>{calls.push("writer");return {release:()=>{calls.push("release");}};},
   randomBytes:()=>({toString:()=>"owner"}),protocol:{resourcePrefix:"rust:",partition:"rust"},repositoryPartitionBaseDirectoryV1:()=>"/compiler",
   recoverNativeStorageReservationV1:async({id}:{id:string})=>{calls.push("recover:"+id);return id;},
   retireRepositoryCacheStoreFundedChildStorageV1:async(_parent:object,id:string,_reservation:unknown,_control:unknown,mode:string)=>{expect(mode).toBe("recoverable");calls.push("retire:"+id);},
  })).makeRoomForDarwinCompilerChildV1;
  await body(workspace,{storage:{backing:{identity:"parent",maximumPhysicalBytes:200}},image:{port:{}}},{},control);
  const old=moves[0],current=moves[1];
  expect(calls).toEqual(!old?["read"]:["read","writer","read",...current?["recover:"+current,"retire:"+current]:[],"release"]);
 }
});
