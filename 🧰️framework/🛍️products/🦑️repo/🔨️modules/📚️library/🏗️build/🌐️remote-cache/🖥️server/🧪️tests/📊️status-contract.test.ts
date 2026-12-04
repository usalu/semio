/** 📊️ Checks the served counter ledger against both schema validators. */
import {expect,spyOn,test} from "bun:test";
import * as partition from "../../../🗄️cas/🌡️partition/🟦️.ts";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import {startRemoteCacheServerV1} from "../🟦️.ts";
import {createCasStoreV1} from "../../../🗄️cas/🗃️store/🟦️.ts";
import {requireRemoteCacheShapeV1} from "../../🟦️.ts";
import schema from "../../../🏃️execution/🧬️schema/🌐️remote-cache.json";
import cases from "./📊️status-contract.json";

test("served ledger status is closed and independently valid",async()=>{
 const folder=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"cache-status-"));
 const server=await startRemoteCacheServerV1({directory:folder,host:"127.0.0.1",port:0,maximumBytes:1048576,maximumEntryBytes:65536,maximumAgeDays:30,defaultInstance:"main",tokens:{}});
 try{const response=await fetch(`http://127.0.0.1:${server.port}/status`),status=await response.json(),validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/ServerStatus"});expect(response.status).toBe(200);expect(status.session).toBeDefined();expect(status.ledger).toBeDefined();expect(validate(status)).toBe(true);expect(()=>requireRemoteCacheShapeV1("ServerStatus",status,"closed")).not.toThrow();const withoutLedger=structuredClone(status);delete withoutLedger.session;delete withoutLedger.ledger;expect(validate(withoutLedger)).toBe(true);expect(()=>requireRemoteCacheShapeV1("ServerStatus",withoutLedger,"closed")).not.toThrow();for(const row of cases){const invalid=structuredClone(status);const keys=row.path.split("."),leaf=keys.pop()!;let target=invalid;for(const key of keys)target=target[key];target[leaf]=row.value;expect(validate(invalid),row.name).toBe(false);expect(()=>requireRemoteCacheShapeV1("ServerStatus",invalid,"closed"),row.name).toThrow();}}
 finally{await server.stop();rmSync(folder,{recursive:true,force:true});}
});

test("authenticated status exposes measured CAS free bytes and the physical reserve",async()=>{
 const folder=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"cache-host-partition-"));
 const hostStore=createCasStoreV1({root:join(folder,"cas")});
 const server=await startRemoteCacheServerV1({directory:join(folder,"remote"),host:"127.0.0.1",port:0,maximumBytes:1048576,maximumEntryBytes:65536,maximumAgeDays:30,defaultInstance:"main",tokens:{read:"fixture"},hostStore});
 try{
  expect((await fetch(server.url+"/status")).status).toBe(401);
  const started=Date.now(), response=await fetch(server.url+"/status",{headers:{authorization:"Bearer fixture"}}), status=await response.json();
  expect(response.status).toBe(200);
  expect(status.casCapacity).toBeDefined();
  expect(status.casCapacity.sampledAtMs).toBeGreaterThanOrEqual(started);
  expect(status.casCapacity.freeBytes).toBeGreaterThanOrEqual(0);
  expect(status.casCapacity.reserveBytes).toBeGreaterThan(0);
  const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/ServerStatus"});
  expect(validate(status)).toBe(true);
  expect(()=>requireRemoteCacheShapeV1("ServerStatus",status,"closed")).not.toThrow();
  for(const invalid of [{...status.casCapacity,freeBytes:-1},{...status.casCapacity,reserveBytes:1.5},{...status.casCapacity,extra:true}]){
   const document={...status,casCapacity:invalid};
   expect(validate(document)).toBe(false);
   expect(()=>requireRemoteCacheShapeV1("ServerStatus",document,"closed")).toThrow();
  }
 }finally{await server.stop();rmSync(folder,{recursive:true,force:true});}
});


test("authenticated status distinguishes a constrained backing disk from a full image",async()=>{
 const folder=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"cache-owned-capacity-"));
 const hostStore=createCasStoreV1({root:join(folder,"cas")}),original=partition.measureCasPartitionV1,GiB=2**30;
 const volume={partition:"/test-image",totalBytes:83*GiB,freeBytes:60*GiB},backing={totalBytes:926*GiB,freeBytes:GiB};
 const measurement=partition.casOwnedVolumePartitionV1(volume,backing,"cache-host",hostStore.policy);
 const measure=spyOn(partition,"measureCasPartitionV1").mockImplementation((path,ports)=>path===hostStore.root?measurement:original(path,ports));
 let server:Awaited<ReturnType<typeof startRemoteCacheServerV1>>|undefined;
 try{
  server=await startRemoteCacheServerV1({directory:join(folder,"remote"),host:"127.0.0.1",port:0,maximumBytes:1048576,maximumEntryBytes:65536,maximumAgeDays:30,defaultInstance:"main",tokens:{read:"fixture"},hostStore});
  expect((await fetch(server.url+"/status")).status).toBe(401);
  const response=await fetch(server.url+"/status",{headers:{authorization:"Bearer fixture"}}),status=await response.json(),capacity=status.casCapacity;
  expect(response.status).toBe(200);
  expect(capacity.freeBytes).toBe(capacity.reserveBytes);
  expect(capacity.ownedVolume).toEqual({freeBytes:volume.freeBytes,backing:{freeBytes:backing.freeBytes,reserveBytes:partition.casReserveBytesV1(hostStore.policy,{totalBytes:backing.totalBytes,role:"cache-host"})}});
  const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/ServerStatus"});
  expect(validate(status)).toBe(true);
  expect(()=>requireRemoteCacheShapeV1("ServerStatus",status,"closed")).not.toThrow();
  const invalid=structuredClone(status);invalid.casCapacity.ownedVolume.backing.freeBytes=-1;
  expect(validate(invalid)).toBe(false);
  expect(()=>requireRemoteCacheShapeV1("ServerStatus",invalid,"closed")).toThrow();
 }finally{measure.mockRestore();await server?.stop();rmSync(folder,{recursive:true,force:true});}
});
