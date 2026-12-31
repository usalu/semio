import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {cargoReplicaBehindV1} from "../../../../📚️library/🗂️workspaces/🦀️cargo/🧭️membership/🟦️.ts";
import {fleetDeletionsSyncV1} from "../🟦️.ts";
import policy from "../../../../📚️library/🏗️build/🌐️remote-cache/🛜️store-reach/🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

for(const row of fixture.cases)test(row.id,()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"deletion-reach-")),previous=process.env.SEMIO_FLEET_STORE_ROOT,db=new Database(":memory:");
 try{
  const store=join(root,"store");
  if(row.recorded){mkdirSync(join(root,".cache/f"),{recursive:true});writeFileSync(join(root,".cache/f/machine.json"),JSON.stringify({storeRoot:store}));mkdirSync(join(store,"v1/origins/g1"),{recursive:true});}
  if(row.disabled)process.env.SEMIO_FLEET_STORE_ROOT=policy.definitions.Policy.const.unreachableRoot;else delete process.env.SEMIO_FLEET_STORE_ROOT;
  const oracle=db.query("select case when ?1=0 then ?3 when ?2=1 then ?4 else ?5 end as kind").get(Number(row.recorded),Number(row.disabled),"no-replica","unreachable","answered") as {kind:string};
  expect(oracle.kind).toBe(row.expected);
  expect(fleetDeletionsSyncV1(root,[{path:"Cargo.toml",writtenMs:0}]).kind).toBe(row.expected);
 }finally{if(previous===undefined)delete process.env.SEMIO_FLEET_STORE_ROOT;else process.env.SEMIO_FLEET_STORE_ROOT=previous;db.close();rmSync(root,{recursive:true,force:true});}
});

test("disabled store skips attestation",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"attestation-reach-")),previous=process.env.SEMIO_FLEET_STORE_ROOT,store=join(root,"store"),now=Date.now();
 try{
  mkdirSync(join(root,".cache/f"),{recursive:true});writeFileSync(join(root,".cache/f/machine.json"),JSON.stringify({storeRoot:store,originId:"g1"}));
  mkdirSync(join(store,"v1/origins/g1"),{recursive:true});writeFileSync(join(store,"v1/origins/g1/attest.json"),JSON.stringify({wallMs:now,queue:{checkout:1000}}));
  delete process.env.SEMIO_FLEET_STORE_ROOT;expect(cargoReplicaBehindV1(root,now)).toBe(true);
  process.env.SEMIO_FLEET_STORE_ROOT=policy.definitions.Policy.const.unreachableRoot;expect(cargoReplicaBehindV1(root,now)).toBe(false);
 }finally{if(previous===undefined)delete process.env.SEMIO_FLEET_STORE_ROOT;else process.env.SEMIO_FLEET_STORE_ROOT=previous;rmSync(root,{recursive:true,force:true});}
});
