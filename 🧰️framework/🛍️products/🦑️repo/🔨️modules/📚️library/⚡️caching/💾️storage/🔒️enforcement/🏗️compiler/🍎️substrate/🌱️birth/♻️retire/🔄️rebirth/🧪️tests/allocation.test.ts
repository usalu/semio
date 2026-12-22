import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {nativeStorageFundedChildChargeV1} from "../../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌱️birth/🟦️.ts";
import type {NativeStorageAllocationV1} from "../../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts";
import {DARWIN_RUST_SUBSTRATE_RECEIPT_V1 as receipt} from "../../../🧾️receipt/🟦️.ts";
import {selectDarwinCompilerChildAllocationV1} from "../🧾️allocation.ts";
import fixture from "./🟦️.json";

const unit=1048576,directory="/native/parent-aaaaaaaa",identity="[11,101,440,22]",pinned={filesystemBytes:11776*unit,maximumPhysicalBytes:11777*unit};
const charge=nativeStorageFundedChildChargeV1({version:1,maximumPhysicalBytes:pinned.maximumPhysicalBytes,metadataBytes:receipt.metadataBytes});

test.each(fixture.allocations)("the funded child allocation is selected only when every binding agrees: $id",row=>{
 using db=new Database(":memory:");
 db.exec("create table rows(position integer, kind text, matches integer)");
 const allocations=row.rows.map((kind,index):NativeStorageAllocationV1=>{
  const id=String(index+1).repeat(32),artifact=kind==="artifact";
  db.query("insert into rows values (?,?,?)").run(index,kind,Number(kind==="child"));
  return {id,owner:kind==="foreign-owner"?"other":receipt.owner,kind:artifact?"artifact-publication":"compiler-state",phase:kind==="retiring"?"retiring":kind==="reserved"?"reserved":"committed",bytes:kind==="foreign-charge"?charge+unit:artifact?unit:charge,
   ...artifact?{}:{child:{version:1,allocation:id,parentIdentity:kind==="foreign-parent"?"[11,102,440,22]":identity,directory:kind==="foreign-path"?"/native/other-bbbbbbbb":directory,
    filesystemBytes:kind==="foreign-geometry"?pinned.filesystemBytes+unit:pinned.filesystemBytes,maximumPhysicalBytes:pinned.maximumPhysicalBytes,policySha256:kind==="foreign-policy"?"a".repeat(64):receipt.policySha256}}};
 });
 const want=db.query("select case when count(*)=1 then min(position) end as position from rows where matches=1").get() as {position:number|null};
 const id=selectDarwinCompilerChildAllocationV1({directory,pinned,parentIdentity:identity,state:{version:1,sequence:allocations.length,allocations}});
 expect(id===undefined?null:allocations.findIndex(item=>item.id===id)).toBe(want.position);
 expect(id===undefined?null:row.rows[allocations.findIndex(item=>item.id===id)]).toBe(row.selected);
});
